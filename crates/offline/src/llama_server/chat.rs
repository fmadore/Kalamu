//! What the features that ask `llama-server` for a chat completion share (the OCR models and the
//! language models): the server's arguments, and its `/v1/chat/completions` answer read back.
//! The request itself stays with each feature.

use serde_json::Value;

use super::Reply;
use crate::llama::RunError;

/// What a chat server is started with.
pub(crate) struct ChatServer<'a> {
    pub model: &'a str,
    pub encoder: &'a str,
    pub context: u32,
    pub batch: u32,
    pub image_max_tokens: u32,
    pub threads: i32,
}

impl ChatServer<'_> {
    /// The server's arguments: model + multimodal projector, Jinja chat template, fixed context
    /// and batch sizes, single slot (`-np 1`), `--reasoning off` (greedy-ready, and keeps
    /// Qwen3.5-based OCR models such as LightOnOCR-3 4B and Soma-1X Lite from emitting `<think>`
    /// reasoning), fixed image-token budget, GPU layer auto-fitting (`-ngl auto --fit on`), and
    /// loopback-only isolation (`--offline`, `--no-webui`, `--no-slots`, `--no-warmup`).
    pub fn arguments(&self) -> Vec<String> {
        let context = self.context.to_string();
        let batch = self.batch.to_string();
        let threads = self.threads.to_string();
        let image_tokens = self.image_max_tokens.to_string();
        [
            "-m",
            self.model,
            "--mmproj",
            self.encoder,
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
            "--reasoning",
            "off",
            "--image-max-tokens",
            &image_tokens,
            "--no-warmup",
            "--offline",
            "--no-webui",
            "--no-slots",
        ]
        .iter()
        .map(|a| (*a).to_owned())
        .collect()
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
    let parsed: Value = serde_json::from_slice(&reply.body)
        .map_err(|e| RunError::Failed(format!("The {model}'s engine sent unreadable JSON: {e}")))?;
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
}
