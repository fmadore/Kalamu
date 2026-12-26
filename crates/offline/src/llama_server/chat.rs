//! What the features that ask `llama-server` for a chat completion share (the OCR models and the
//! language models): the server's arguments, and its `/v1/chat/completions` answer read back.
//! The request itself stays with each feature.

use kalamu_core::ProviderError;
use serde_json::{Value, json};

use super::Reply;
use crate::llama::RunError;

/// What a chat server is started with.
pub(crate) struct ChatServer<'a> {
    pub model: &'a str,
    /// What reads page images; none for a model that reads texts only.
    pub images: Option<Images<'a>>,
    pub context: u32,
    pub batch: u32,
    pub threads: i32,
}

/// A model's multimodal projector, and the most tokens an image is given.
pub(crate) struct Images<'a> {
    pub encoder: &'a str,
    pub max_tokens: u32,
}

impl ChatServer<'_> {
    /// The server's arguments: the model, with its multimodal projector and a fixed image-token
    /// budget when it reads images, Jinja chat template, fixed context and batch sizes, single
    /// slot (`-np 1`), `--reasoning off` (greedy-ready, and keeps Qwen3.5-based OCR models such as
    /// LightOnOCR-3 4B and Soma-1X Lite from emitting `<think>` reasoning), GPU layer auto-fitting
    /// (`-ngl auto --fit on`), and loopback-only isolation (`--offline`, `--no-webui`,
    /// `--no-slots`, `--no-warmup`). Earlier prompts are not kept (`--cache-ram 0`): a job asks
    /// each text once, and by default the server keeps up to 8 GB of them beside the model.
    pub fn arguments(&self) -> Vec<String> {
        let context = self.context.to_string();
        let batch = self.batch.to_string();
        let threads = self.threads.to_string();
        let mut arguments: Vec<String> = [
            "-m",
            self.model,
            "--jinja",
            "-c",
            &context,
            "-b",
            &batch,
            "-ub",
            &batch,
            "-np",
            "1",
            "-t",
            &threads,
            "-ngl",
            "auto",
            "--fit",
            "on",
            "--cache-ram",
            "0",
            "--reasoning",
            "off",
            "--no-warmup",
            "--offline",
            "--no-webui",
            "--no-slots",
        ]
        .iter()
        .map(|a| (*a).to_owned())
        .collect();
        if let Some(images) = &self.images {
            arguments.extend([
                "--mmproj".into(),
                images.encoder.to_owned(),
                "--image-max-tokens".into(),
                images.max_tokens.to_string(),
            ]);
        }
        arguments
    }
}

/// A completion as the server wrote it.
pub(crate) struct Completion {
    /// The answer's text, untouched.
    pub content: String,
    /// The tokens the server says it read and wrote; `None` when it says nothing of them.
    pub prompt_tokens: Option<u64>,
    pub completion_tokens: Option<u64>,
    /// The answer stopped at `limit` tokens, or the server says it stopped for its length.
    pub truncated: bool,
}

/// The bytes of a chat request whose answer is written piece by piece, so that the wait for it
/// is a silence and not the whole answer (`Server::chat`): with its counts at the end, and word
/// of the prompt as it is read, which a slow processor spends minutes on.
pub(crate) fn streamed(mut request: Value) -> Result<Vec<u8>, ProviderError> {
    request["stream"] = json!(true);
    request["stream_options"] = json!({ "include_usage": true });
    request["return_progress"] = json!(true);
    serde_json::to_vec(&request)
        .map_err(|e| ProviderError::Other(format!("Could not write the request: {e}")))
}

/// Why a streamed answer cannot be read.
enum Broken {
    /// The server failed part-way, in its own words.
    Failed(String),
    /// The response ended, whole as HTTP goes, before the model ended its answer: what came is
    /// the beginning of one, and nothing in it says so.
    Unfinished,
}

/// A streamed answer put back together as the server would have written it whole; `Ok(None)`
/// when it was not streamed. The model ended it when a piece says why (`finish_reason`), which
/// neither the last piece nor the counts do.
fn gathered(body: &[u8]) -> Result<Option<Value>, Broken> {
    let Ok(text) = std::str::from_utf8(body) else {
        return Ok(None);
    };
    if !text.lines().any(|l| l.starts_with("data:")) {
        return Ok(None);
    }
    let mut content = String::new();
    let mut finish = None;
    let mut usage = Value::Null;
    let mut answered = false;
    for line in text.lines() {
        let Some(data) = line.strip_prefix("data:").map(str::trim) else {
            continue;
        };
        if data == "[DONE]" {
            break;
        }
        let piece: Value =
            serde_json::from_str(data).map_err(|e| Broken::Failed(format!("unreadable: {e}")))?;
        if let Some(error) = piece.get("error").filter(|e| !e.is_null()) {
            let said = error.get("message").and_then(Value::as_str);
            return Err(Broken::Failed(
                said.map_or_else(|| error.to_string(), str::to_owned),
            ));
        }
        if let Some(choice) = piece.pointer("/choices/0") {
            answered = true;
            if let Some(more) = choice.pointer("/delta/content").and_then(Value::as_str) {
                content.push_str(more);
            }
            if let Some(reason) = choice
                .get("finish_reason")
                .and_then(Value::as_str)
                .filter(|reason| !reason.is_empty())
            {
                finish = Some(reason.to_owned());
            }
        }
        if let Some(counts) = piece.get("usage").filter(|u| !u.is_null()) {
            usage = counts.clone();
        }
    }
    if !answered {
        return Ok(Some(json!({})));
    }
    let finish = finish.ok_or(Broken::Unfinished)?;
    Ok(Some(json!({
        "choices": [{ "finish_reason": finish, "message": { "content": content } }],
        "usage": usage,
    })))
}

/// Reads the answer and token counts from `POST /v1/chat/completions`. `model` names the kind
/// of model in the messages a researcher reads: `offline OCR model`.
pub(crate) fn parse_reply(reply: &Reply, limit: u32, model: &str) -> Result<Completion, RunError> {
    if reply.status != 200 {
        let detail = String::from_utf8_lossy(&reply.body);
        let detail = detail.trim();
        return Err(RunError::Failed(if detail.is_empty() {
            format!("The {model}'s engine returned HTTP {}", reply.status)
        } else {
            format!(
                "The {model}'s engine returned HTTP {}: {detail}",
                reply.status
            )
        }));
    }
    let streamed = gathered(&reply.body).map_err(|broken| {
        RunError::Failed(match broken {
            Broken::Failed(why) => format!("The {model}'s engine failed: {why}"),
            Broken::Unfinished => format!("The {model}'s answer stopped before its end"),
        })
    })?;
    let parsed = match streamed {
        Some(whole) => whole,
        None => serde_json::from_slice(&reply.body).map_err(|e| {
            RunError::Failed(format!("The {model}'s engine sent unreadable JSON: {e}"))
        })?,
    };
    let choice = parsed
        .pointer("/choices/0")
        .ok_or_else(|| RunError::Failed(format!("The {model} returned no answer")))?;
    let content = choice
        .pointer("/message/content")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let finish_reason = choice
        .get("finish_reason")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let tokens = |name: &str| {
        parsed
            .pointer(&format!("/usage/{name}"))
            .and_then(Value::as_u64)
    };
    let completion_tokens = tokens("completion_tokens");
    let truncated =
        finish_reason == "length" || completion_tokens.is_some_and(|n| n >= u64::from(limit));
    Ok(Completion {
        content,
        prompt_tokens: tokens("prompt_tokens"),
        completion_tokens,
        truncated,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn a_refusal_and_an_unreadable_answer_name_the_kind_of_model() {
        let refused = Reply {
            status: 500,
            body: b" out of slots \n".to_vec(),
        };
        let Err(RunError::Failed(message)) = parse_reply(&refused, 10, "offline OCR model") else {
            panic!("a refusal is a failure");
        };
        assert_eq!(
            message,
            "The offline OCR model's engine returned HTTP 500: out of slots"
        );
        let empty = Reply {
            status: 200,
            body: b"{}".to_vec(),
        };
        let Err(RunError::Failed(message)) = parse_reply(&empty, 10, "offline language model")
        else {
            panic!("no answer is a failure");
        };
        assert_eq!(message, "The offline language model returned no answer");
    }

    #[test]
    fn an_answer_without_counts_is_cut_only_when_the_server_says_so() {
        let silent = Reply {
            status: 200,
            body: br#"{"choices":[{"finish_reason":"stop","message":{"content":"a"}}]}"#.to_vec(),
        };
        let read = parse_reply(&silent, 10, "offline OCR model").unwrap();
        assert_eq!((read.completion_tokens, read.truncated), (None, false));
        let full = Reply {
            status: 200,
            body: br#"{"choices":[{"finish_reason":"stop","message":{"content":"a"}}],"usage":{"prompt_tokens":3,"completion_tokens":10}}"#.to_vec(),
        };
        let read = parse_reply(&full, 10, "offline OCR model").unwrap();
        assert_eq!((read.prompt_tokens, read.truncated), (Some(3), true));
    }

    fn stream(pieces: &[&str]) -> Reply {
        Reply {
            status: 200,
            body: pieces
                .iter()
                .flat_map(|p| format!("{p}\n\n").into_bytes())
                .collect(),
        }
    }

    #[test]
    fn a_streamed_answer_is_read_as_the_whole_one() {
        let reply = stream(&[
            r#"data: {"choices":[{"delta":{"role":"assistant","content":null},"finish_reason":null}],"prompt_progress":{"total":9,"processed":4}}"#,
            ":",
            r#"data: {"choices":[{"delta":{"content":"Écrit à "},"finish_reason":null}]}"#,
            r#"data: {"choices":[{"delta":{"content":"Lomé\ndata: 3"},"finish_reason":null}]}"#,
            r#"data: {"choices":[{"delta":{},"finish_reason":"length"}]}"#,
            r#"data: {"choices":[],"usage":{"prompt_tokens":9,"completion_tokens":5}}"#,
            "data: [DONE]",
        ]);
        let read = parse_reply(&reply, 10, "offline OCR model").unwrap();
        assert_eq!(read.content, "Écrit à Lomé\ndata: 3");
        assert_eq!(
            (read.prompt_tokens, read.completion_tokens, read.truncated),
            (Some(9), Some(5), true)
        );
    }

    #[test]
    fn a_failure_in_the_middle_of_a_streamed_answer_is_a_failure() {
        let reply = stream(&[
            r#"data: {"choices":[{"delta":{"content":"half"},"finish_reason":null}]}"#,
            r#"data: {"error":{"code":500,"message":"Compute error."}}"#,
        ]);
        let Err(RunError::Failed(message)) = parse_reply(&reply, 10, "offline OCR model") else {
            panic!("half an answer is a failure");
        };
        assert_eq!(
            message,
            "The offline OCR model's engine failed: Compute error."
        );
    }

    #[test]
    fn a_streamed_answer_the_model_did_not_end_is_a_failure() {
        let half = r#"data: {"choices":[{"delta":{"content":"half"},"finish_reason":null}]}"#;
        for ending in [
            // The response ends there, whole as HTTP goes.
            &[][..],
            &["data: [DONE]"],
            // Counts say how much was written, not that the model was done.
            &[
                r#"data: {"choices":[],"usage":{"prompt_tokens":9,"completion_tokens":1}}"#,
                "data: [DONE]",
            ],
            &[r#"data: {"choices":[{"delta":{},"finish_reason":""}]}"#],
        ] {
            let reply = stream(&[&[half], ending].concat());
            let Err(RunError::Failed(message)) = parse_reply(&reply, 10, "offline OCR model")
            else {
                panic!("half an answer is a failure: {ending:?}");
            };
            assert_eq!(
                message,
                "The offline OCR model's answer stopped before its end"
            );
        }
        // Ended by the model, or at its limit: whole, or cut and said to be.
        for (reason, truncated) in [("stop", false), ("length", true)] {
            let end =
                format!(r#"data: {{"choices":[{{"delta":{{}},"finish_reason":"{reason}"}}]}}"#);
            let read = parse_reply(&stream(&[half, &end]), 10, "offline OCR model").unwrap();
            assert_eq!((read.content.as_str(), read.truncated), ("half", truncated));
        }
    }

    #[test]
    fn a_request_asks_for_its_answer_piece_by_piece() {
        let body: Value =
            serde_json::from_slice(&streamed(json!({ "max_tokens": 3 })).unwrap()).unwrap();
        assert_eq!(body["max_tokens"], 3);
        assert_eq!(body["stream"], true);
        assert_eq!(body["stream_options"]["include_usage"], true);
    }
}
