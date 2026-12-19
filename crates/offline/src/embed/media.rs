//! Multimodal embeddings on this computer: Google's EmbeddingGemma 2 paired with its optional
//! vision and audio projector (`mmproj-embeddinggemma-2-Q8_0.gguf`), run in Kalamu's bundled
//! `llama-server` on `127.0.0.1`.
//!
//! Because `llama-embedding` reads text alone, images, audio clips and sampled video frames go
//! through `llama-server --embedding --mmproj`: it loads both weights once, reports its
//! per-process anti-injection `media_marker` from `GET /props`, and answers `POST /embedding`
//! with a 768-dimension vector in the exact same normalised space as `llama-embedding` (measured
//! cosine similarity 1.000000 on Metal and 0.999940 on CPU against `llama-embedding`).

use std::time::Duration;

use base64::Engine as _;
use kalamu_core::{MediaEmbedItem, ProviderError, StopSignal};
use serde_json::{Value, json};

use crate::llama::SILENCE;
use crate::llama_server::{Reply, Server};

/// Human-readable engine label for `Server` diagnostics and errors.
pub(super) const ENGINE_LABEL: &str = "offline multimodal embedding engine";
/// Full 8,192-token context of EmbeddingGemma 2: holds up to ~5 minutes of audio (25 tok/s) or
/// several video frames alongside the document prefix.
const MEDIA_CONTEXT: u32 = 8192;
/// Batch size large enough for a full image (280–1,120 tokens) or audio chunk.
const MEDIA_BATCH: u32 = 2048;
/// Fallback media marker if `/props` omits one.
const DEFAULT_MARKER: &str = "<__media__>";
/// How long `llama-server` may take to load both files or embed one media item.
pub(super) const START_LIMIT: Duration = SILENCE;
pub(super) const EMBED_LIMIT: Duration = SILENCE;
const PROPS_LIMIT: Duration = Duration::from_secs(30);

/// A warm multimodal embedding server paired with the per-start `media_marker` read from `/props`.
pub(super) struct MediaServer {
    pub(super) server: Server,
    pub(super) media_marker: String,
}

impl MediaServer {
    pub(super) fn start(
        program: std::path::PathBuf,
        mut command: std::process::Command,
        model_id: &'static str,
        model_path: &str,
        projector_path: &str,
        threads: i32,
        stop: &StopSignal,
    ) -> Result<Self, ProviderError> {
        command.args(arguments(model_path, projector_path, threads));
        let mut server =
            Server::start(program, command, model_id, ENGINE_LABEL, stop, START_LIMIT)?;
        let props = server.get("/props", stop, PROPS_LIMIT)?;
        let media_marker = read_media_marker(&props)?;
        Ok(Self {
            server,
            media_marker,
        })
    }

    /// Embeds one non-text item, returning its raw 768-dimension vector before truncation/renorm.
    pub(super) fn embed_one(
        &mut self,
        item: &MediaEmbedItem,
        stop: &StopSignal,
    ) -> Result<Vec<f32>, ProviderError> {
        let body = build_request_body(&self.media_marker, item)?;
        let reply = self.server.post("/embedding", &body, stop, EMBED_LIMIT)?;
        parse_embedding_reply(&reply)
    }
}

/// Arguments for `llama-server` running EmbeddingGemma 2 with its multimodal projector.
pub(super) fn arguments(model: &str, projector: &str, threads: i32) -> Vec<String> {
    let ctx = MEDIA_CONTEXT.to_string();
    let batch = MEDIA_BATCH.to_string();
    let threads = threads.to_string();
    [
        "-m",
        model,
        "--mmproj",
        projector,
        "--embedding",
        "--pooling",
        "mean",
        "--embd-normalize",
        "2",
        "-c",
        &ctx,
        "-b",
        &batch,
        "-ub",
        &batch,
        "-t",
        &threads,
        "-ngl",
        "99",
        "--no-warmup",
        "--offline",
        "--no-webui",
    ]
    .iter()
    .map(|a| (*a).to_owned())
    .collect()
}

/// Extracts `media_marker` from `GET /props` (`<__media_…__>` in llama.cpp v1.2.0).
pub(super) fn read_media_marker(reply: &Reply) -> Result<String, ProviderError> {
    if reply.status != 200 {
        return Err(ProviderError::Other(format!(
            "The {ENGINE_LABEL} could not describe its capabilities ({})",
            reply.status
        )));
    }
    let parsed: Value = serde_json::from_slice(&reply.body).map_err(|e| {
        ProviderError::Other(format!(
            "The {ENGINE_LABEL} sent unreadable properties: {e}"
        ))
    })?;
    Ok(parsed
        .get("media_marker")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .unwrap_or(DEFAULT_MARKER)
        .to_owned())
}

/// Serialises a single `/embedding` request body for `llama-server` using EmbeddingGemma 2's
/// document prefix (`title: none | text: <marker>…`) and base64 `multimodal_data`.
pub(super) fn build_request_body(
    marker: &str,
    item: &MediaEmbedItem,
) -> Result<Vec<u8>, ProviderError> {
    let b64 = base64::engine::general_purpose::STANDARD;
    let (count, data): (usize, Vec<String>) = match item {
        MediaEmbedItem::Image { bytes } => {
            if bytes.is_empty() {
                return Err(ProviderError::InvalidRequest(
                    "Cannot embed an empty image".into(),
                ));
            }
            (1, vec![b64.encode(bytes)])
        }
        MediaEmbedItem::Audio { wav_bytes } => {
            if wav_bytes.is_empty() {
                return Err(ProviderError::InvalidRequest(
                    "Cannot embed an empty audio clip".into(),
                ));
            }
            (1, vec![b64.encode(wav_bytes)])
        }
        MediaEmbedItem::Frames(frames) => {
            if frames.is_empty() || frames.iter().any(Vec::is_empty) {
                return Err(ProviderError::InvalidRequest(
                    "Cannot embed an empty sequence of video frames".into(),
                ));
            }
            (frames.len(), frames.iter().map(|f| b64.encode(f)).collect())
        }
    };
    let prompt_string = format!("title: none | text: {}", marker.repeat(count));
    serde_json::to_vec(&json!({
        "content": {
            "prompt_string": prompt_string,
            "multimodal_data": data,
        }
    }))
    .map_err(|e| ProviderError::Other(format!("Could not encode embedding request: {e}")))
}

/// Reads the single vector returned by `llama-server` `POST /embedding`, handling both the
/// pooled `[{"embedding": [[f32, …]]}]` and flat `[{"embedding": [f32, …]}]` shapes.
pub(super) fn parse_embedding_reply(reply: &Reply) -> Result<Vec<f32>, ProviderError> {
    if reply.status != 200 {
        let detail = String::from_utf8_lossy(&reply.body);
        return Err(ProviderError::Other(format!(
            "The {ENGINE_LABEL} failed ({}): {}",
            reply.status,
            detail.trim()
        )));
    }
    let parsed: Value = serde_json::from_slice(&reply.body).map_err(|e| {
        ProviderError::Other(format!(
            "The {ENGINE_LABEL} sent an unreadable embedding answer: {e}"
        ))
    })?;
    let entry = parsed
        .as_array()
        .and_then(|arr| arr.first())
        .and_then(|v| v.get("embedding"))
        .ok_or_else(|| {
            ProviderError::Other(format!("The {ENGINE_LABEL} returned no embedding vector"))
        })?;
    let numbers = if let Some(nested) = entry
        .as_array()
        .and_then(|a| a.first())
        .and_then(Value::as_array)
    {
        nested
    } else if let Some(flat) = entry.as_array() {
        flat
    } else {
        return Err(ProviderError::Other(format!(
            "The {ENGINE_LABEL} returned an unexpected embedding shape"
        )));
    };
    let mut out = Vec::with_capacity(numbers.len());
    for v in numbers {
        let Some(f) = v.as_f64() else {
            return Err(ProviderError::Other(format!(
                "The {ENGINE_LABEL} returned a non-numeric vector element"
            )));
        };
        #[allow(clippy::cast_possible_truncation)]
        out.push(f as f32);
    }
    Ok(out)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn server_arguments_enable_embedding_mmproj_and_loopback_isolation() {
        let args = arguments("model.gguf", "mmproj.gguf", 6);
        let pair = |flag: &str| {
            let i = args.iter().position(|a| a == flag).unwrap();
            args[i + 1].clone()
        };
        assert_eq!(pair("-m"), "model.gguf");
        assert_eq!(pair("--mmproj"), "mmproj.gguf");
        assert_eq!(pair("--pooling"), "mean");
        assert_eq!(pair("--embd-normalize"), "2");
        assert_eq!(pair("-c"), "8192");
        assert_eq!(pair("-t"), "6");
        assert!(args.iter().any(|a| a == "--embedding"));
        assert!(args.iter().any(|a| a == "--offline"));
        assert!(args.iter().any(|a| a == "--no-webui"));
    }

    #[test]
    fn props_extracts_per_start_media_marker_with_fallback() {
        let ok = Reply {
            status: 200,
            body: br#"{"media_marker":"<__media_abc123__>","modalities":{"vision":true,"audio":true}}"#
                .to_vec(),
        };
        assert_eq!(read_media_marker(&ok).unwrap(), "<__media_abc123__>");
        let fallback = Reply {
            status: 200,
            body: br#"{"modalities":{"vision":true}}"#.to_vec(),
        };
        assert_eq!(read_media_marker(&fallback).unwrap(), "<__media__>");
        let err = Reply {
            status: 500,
            body: b"boom".to_vec(),
        };
        assert!(read_media_marker(&err).is_err());
    }

    #[test]
    fn request_body_matches_llama_server_multimodal_format() {
        let marker = "<__media_xyz__>";
        let body = build_request_body(
            marker,
            &MediaEmbedItem::Frames(vec![b"frame1".to_vec(), b"frame2".to_vec()]),
        )
        .unwrap();
        let json: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(
            json["content"]["prompt_string"],
            "title: none | text: <__media_xyz__><__media_xyz__>"
        );
        let data = json["content"]["multimodal_data"].as_array().unwrap();
        assert_eq!(data.len(), 2);
        assert_eq!(data[0], "ZnJhbWUx");
        assert_eq!(data[1], "ZnJhbWUy");

        assert!(build_request_body(marker, &MediaEmbedItem::Image { bytes: Vec::new() }).is_err());
        assert!(build_request_body(marker, &MediaEmbedItem::Frames(Vec::new())).is_err());
    }

    #[test]
    fn embedding_reply_reads_both_nested_and_flat_arrays() {
        let nested = Reply {
            status: 200,
            body: br#"[{"index":0,"embedding":[[0.25,-0.5,0.75]]}]"#.to_vec(),
        };
        assert_eq!(
            parse_embedding_reply(&nested).unwrap(),
            vec![0.25, -0.5, 0.75]
        );

        let flat = Reply {
            status: 200,
            body: br#"[{"index":0,"embedding":[0.5,0.5]}]"#.to_vec(),
        };
        assert_eq!(parse_embedding_reply(&flat).unwrap(), vec![0.5, 0.5]);

        let bad = Reply {
            status: 500,
            body: b"Failed to tokenize prompt".to_vec(),
        };
        assert!(parse_embedding_reply(&bad).is_err());
    }
}
