//! What every Chat Completions request and answer share, written once for the two providers that
//! speak it: Mistral's chat ([`crate::mistral`]) and a server of the researcher's own
//! ([`crate::own`]). Each keeps what is its own: Mistral's documents and cache key, a server's
//! thinking tags and its check for a text read in part.

use kalamu_core::{CutReason, ProcessOutput, ProviderError, Usage};
use serde_json::{Value, json};

/// The strict JSON schema an analysis's answer must follow, as `response_format`.
pub(crate) fn response_format(schema: Value) -> Value {
    json!({
        "type": "json_schema",
        "json_schema": {
            "name": "analysis",
            "schema": schema,
            "strict": true,
        },
    })
}

/// The answer's text in `choices[0].message.content`. Empty when there is none.
pub(crate) fn text(response: &Value) -> String {
    written(response.pointer("/choices/0/message/content"))
}

/// The text of a message's `content`, or of what a streamed one added to it: one string, or the
/// text chunks of an answer given with its thinking, whose thinking chunks are left out.
pub(crate) fn written(content: Option<&Value>) -> String {
    match content {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Array(chunks)) => chunks
            .iter()
            .filter(|c| c.get("type").and_then(Value::as_str) == Some("text"))
            .filter_map(|c| c.get("text").and_then(Value::as_str))
            .collect(),
        _ => String::new(),
    }
}

/// Why the model stopped, as `choices[0].finish_reason` says.
pub(crate) fn finish(response: &Value) -> Option<&str> {
    response
        .pointer("/choices/0/finish_reason")
        .and_then(Value::as_str)
}

/// A count under `usage`, such as `prompt_tokens` or `prompt_tokens_details/cached_tokens`.
pub(crate) fn count(response: &Value, key: &str) -> Option<u64> {
    response
        .pointer(&format!("/usage/{key}"))
        .and_then(Value::as_u64)
}

/// What the answer consumed. Cached tokens are part of `prompt_tokens`.
pub(crate) fn usage(response: &Value) -> Usage {
    let count = |key| count(response, key).unwrap_or(0);
    Usage {
        input_tokens: count("prompt_tokens"),
        output_tokens: count("completion_tokens"),
        cached_input_tokens: count("prompt_tokens_details/cached_tokens"),
        ..Usage::default()
    }
}

/// The refusal of an answer with no text, naming the provider and why the model stopped, with
/// what the answer consumed: it is billed all the same.
pub(crate) fn no_text(name: &str, response: &Value) -> ProviderError {
    ProviderError::Unusable {
        reason: format!(
            "{name} returned no text (finish reason: {})",
            finish(response).unwrap_or("unknown")
        ),
        usage: usage(response),
    }
}

/// The answer kept, with `text` as the caller read it. Any early stop with text keeps it,
/// marked as cut off: by a filter (`content_filter`), at the limit of the answer (`length`) or
/// of the model's context (`model_length`), or for another reason (`error`).
pub(crate) fn output(response: &Value, text: String) -> ProcessOutput {
    let finish = finish(response);
    ProcessOutput {
        text,
        truncated: !matches!(finish, None | Some("stop" | "tool_calls")),
        cut_reason: match finish {
            Some("content_filter") => CutReason::Filter,
            Some("length" | "model_length") | None => CutReason::Limit,
            Some(_) => CutReason::Other,
        },
        usage: usage(response),
        model_version: response
            .get("model")
            .and_then(Value::as_str)
            .map(str::to_string),
        ..ProcessOutput::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(content: Value, finish: &str) -> Value {
        json!({
            "model": "mistral-small-2603",
            "choices": [{ "index": 0, "finish_reason": finish,
                "message": { "role": "assistant", "content": content } }],
            "usage": { "prompt_tokens": 120, "completion_tokens": 8,
                "prompt_tokens_details": { "cached_tokens": 100 } },
        })
    }

    #[test]
    fn reads_the_text_from_a_string_or_from_text_chunks() {
        let chunks = json!([
            { "type": "thinking", "thinking": [{ "type": "text", "text": "Hmm." }] },
            { "type": "text", "text": "{\"summary\":\"x\"}" },
        ]);
        for content in [json!("{\"summary\":\"x\"}"), chunks] {
            assert_eq!(text(&answer(content, "stop")), "{\"summary\":\"x\"}");
        }
        assert_eq!(text(&json!({ "choices": [] })), "");
    }

    #[test]
    fn reads_the_counts_and_the_model() {
        let response = answer(json!("{}"), "stop");
        let out = output(&response, text(&response));
        assert_eq!(
            (
                out.usage.input_tokens,
                out.usage.output_tokens,
                out.usage.cached_input_tokens
            ),
            (120, 8, 100)
        );
        assert_eq!(out.model_version.as_deref(), Some("mistral-small-2603"));
        assert!(!out.truncated);
    }

    #[test]
    fn an_early_stop_keeps_the_text_and_says_why() {
        for (finish, reason) in [
            ("length", CutReason::Limit),
            ("model_length", CutReason::Limit),
            ("content_filter", CutReason::Filter),
            ("error", CutReason::Other),
        ] {
            let out = output(&answer(json!("{\"summary\":\"Bamako"), finish), "x".into());
            assert!(out.truncated, "{finish}");
            assert_eq!(out.cut_reason, reason, "{finish}");
        }
    }

    #[test]
    fn no_text_names_the_provider_and_the_reason() {
        let err = no_text("Lab", &answer(json!(""), "length"));
        assert_eq!(
            err,
            ProviderError::Unusable {
                reason: "Lab returned no text (finish reason: length)".into(),
                usage: Usage {
                    input_tokens: 120,
                    output_tokens: 8,
                    cached_input_tokens: 100,
                    ..Usage::default()
                },
            },
            "billed all the same"
        );
    }
}
