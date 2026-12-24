//! Mistral's chat answer streamed (`"stream": true`), put back together into the message a request
//! answered whole would have returned, so [`super::chat::parse`] reads both.
//!
//! A long analysis takes longer than an HTTP request should wait for its whole body: answered
//! whole, it was stopped after a quarter of an hour, paid for and lost. Streamed, it runs up to
//! [`crate::http::STREAMED_LIMIT`] as long as something arrives within
//! [`crate::http::STREAMED_IDLE`]. Each event is a chunk whose `choices[0].delta.content` holds
//! what was written since the one before, a string or, with reasoning on, chunks of thinking and
//! of text; the last gives the `finish_reason` and the token counts, before `[DONE]`
//! (docs.mistral.ai/api, `CompletionChunk`).

use kalamu_core::ProviderError;
use reqwest::StatusCode;
use serde_json::{Value, json};

use crate::chat_completions;
use crate::frames::Frames;
use crate::http::{SseCollector, status_error};

/// The chunks read so far, and what is left of a part-received event.
#[derive(Default)]
pub(super) struct Events {
    pending: Frames,
    text: String,
    finish_reason: Option<Value>,
    usage: Option<Value>,
    model: Option<Value>,
}

impl SseCollector for Events {
    fn frames(&mut self) -> &mut Frames {
        &mut self.pending
    }

    fn finished(&self) -> bool {
        self.finish_reason.is_some()
    }

    fn end(self) -> Result<Value, ProviderError> {
        let Some(finish) = self.finish_reason else {
            return Err(ProviderError::Transient(
                "Mistral's answer stopped before its end".into(),
            ));
        };
        let mut response = json!({
            "choices": [{
                "index": 0,
                "finish_reason": finish,
                "message": { "role": "assistant", "content": self.text },
            }],
        });
        if let Some(usage) = self.usage {
            response["usage"] = usage;
        }
        if let Some(model) = self.model {
            response["model"] = model;
        }
        Ok(response)
    }

    fn event(&mut self, payload: &str) -> Result<(), ProviderError> {
        if payload.trim() == "[DONE]" {
            return Ok(());
        }
        let chunk: Value = serde_json::from_str(payload).map_err(|e| {
            ProviderError::Other(format!("Mistral streamed an unreadable event: {e}"))
        })?;
        if chunk.get("error").is_some()
            || chunk.get("object").and_then(Value::as_str) == Some("error")
        {
            // The status Mistral would have answered with, when its error names it; a failure of
            // its own otherwise, which another try may not meet.
            let status = chunk
                .get("raw_status_code")
                .and_then(Value::as_u64)
                .and_then(|code| u16::try_from(code).ok())
                .and_then(|code| StatusCode::from_u16(code).ok())
                .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
            return Err(status_error(status, None, payload, "Mistral"));
        }
        let given = |value: Option<&Value>| value.filter(|v| !v.is_null()).cloned();
        if let Some(usage) = given(chunk.get("usage")) {
            self.usage = Some(usage);
        }
        if let Some(model) = given(chunk.get("model")) {
            self.model = Some(model);
        }
        if let Some(choice) = chunk.pointer("/choices/0") {
            self.text
                .push_str(&chat_completions::written(choice.pointer("/delta/content")));
            if let Some(finish) = given(choice.get("finish_reason")) {
                self.finish_reason = Some(finish);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn read(stream: &str, cut: usize) -> Result<Value, ProviderError> {
        let mut events = Events::default();
        for bytes in stream.as_bytes().chunks(cut) {
            events.feed(bytes)?;
        }
        events.finish()
    }

    const STREAM: &str = "data: {\"id\":\"c1\",\"object\":\"chat.completion.chunk\",\"model\":\"mistral-large-4-0\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"\"},\"finish_reason\":null}]}\n\n\
data: {\"id\":\"c1\",\"model\":\"mistral-large-4-0\",\"choices\":[{\"index\":0,\"delta\":{\"content\":[{\"type\":\"thinking\",\"thinking\":[{\"type\":\"text\",\"text\":\"Hmm.\"}]}]},\"finish_reason\":null}]}\n\n\
data: {\"id\":\"c1\",\"model\":\"mistral-large-4-0\",\"choices\":[{\"index\":0,\"delta\":{\"content\":[{\"type\":\"text\",\"text\":\"{\\\"résumé\\\":\"}]},\"finish_reason\":null}]}\n\n\
data: {\"id\":\"c1\",\"model\":\"mistral-large-4-0\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"\\\"Samory\\\"}\"},\"finish_reason\":null}]}\n\n\
data: {\"id\":\"c1\",\"model\":\"mistral-large-4-0\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"\"},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":120,\"completion_tokens\":8,\"total_tokens\":128,\"prompt_tokens_details\":{\"cached_tokens\":64}}}\n\n\
data: [DONE]\n\n";

    #[test]
    fn a_streamed_answer_reads_as_a_whole_one_however_cut() {
        for cut in [1, 11, 64, STREAM.len()] {
            let out = super::super::chat::parse(&read(STREAM, cut).unwrap()).unwrap();
            assert_eq!(out.text, "{\"résumé\":\"Samory\"}", "the thinking left out");
            assert_eq!(
                (
                    out.usage.input_tokens,
                    out.usage.output_tokens,
                    out.usage.cached_input_tokens
                ),
                (120, 8, 64)
            );
            assert_eq!(out.model_version.as_deref(), Some("mistral-large-4-0"));
            assert!(!out.truncated);
        }
    }

    #[test]
    fn an_answer_cut_short_or_failed_on_its_way_is_an_error() {
        let half =
            "data: {\"choices\":[{\"delta\":{\"content\":\"Bama\"},\"finish_reason\":null}]}\n\n";
        assert!(matches!(read(half, 16), Err(ProviderError::Transient(_))));
        let busy = "data: {\"object\":\"error\",\"message\":\"Service tier capacity exceeded for this model.\",\"type\":\"service_tier_capacity_exceeded\",\"code\":\"3505\",\"raw_status_code\":429}\n\n";
        assert!(
            matches!(read(busy, 16), Err(ProviderError::RateLimited { message, .. })
                if message.contains("capacity exceeded"))
        );
        let failed = "data: {\"error\":{\"message\":\"Internal error\"}}\n\n";
        assert!(matches!(read(failed, 16), Err(ProviderError::Transient(_))));
    }
}
