//! OpenAI Responses API answer streamed as server-sent events, yielding the complete `response`
//! object carried by `response.completed` or `response.incomplete` so the same parser reads both
//! streamed and non-streamed answers.
//!
//! Streaming avoids the 900-second total HTTP timeout on long reasoning / 128K-output calls: the
//! request may run up to [`crate::http::STREAMED_LIMIT`] as long as events arrive within
//! [`crate::http::STREAMED_IDLE`].

use kalamu_core::ProviderError;
use serde_json::{Value, json};

use crate::http::{SseCollector, account_spent};

/// Collects OpenAI Responses SSE frames until `response.completed`, `response.incomplete`,
/// `response.failed`, or an `error` event arrives.
#[derive(Default)]
pub(super) struct Events {
    pending: Vec<u8>,
    response: Option<Value>,
}

impl Events {
    pub(super) fn feed(&mut self, bytes: &[u8]) -> Result<(), ProviderError> {
        self.pending.extend(bytes.iter().filter(|b| **b != b'\r'));
        while let Some(end) = self.pending.windows(2).position(|w| w == b"\n\n") {
            let event: Vec<u8> = self.pending.drain(..end + 2).collect();
            self.event(&String::from_utf8_lossy(&event))?;
        }
        Ok(())
    }

    pub(super) fn finish(mut self) -> Result<Value, ProviderError> {
        if !self.pending.iter().all(u8::is_ascii_whitespace) {
            let rest = String::from_utf8_lossy(&std::mem::take(&mut self.pending)).into_owned();
            self.event(&rest)?;
        }
        self.response.ok_or_else(|| {
            ProviderError::Transient("OpenAI's answer stopped before its end".into())
        })
    }

    fn event(&mut self, event: &str) -> Result<(), ProviderError> {
        let data: Vec<&str> = event
            .lines()
            .filter_map(|line| line.strip_prefix("data:"))
            .map(|d| d.strip_prefix(' ').unwrap_or(d))
            .collect();
        if data.is_empty() {
            return Ok(());
        }
        let payload = data.join("\n");
        if payload.trim() == "[DONE]" {
            return Ok(());
        }
        let data: Value = serde_json::from_str(&payload).map_err(|e| {
            ProviderError::Other(format!("OpenAI streamed an unreadable event: {e}"))
        })?;
        match data.get("type").and_then(Value::as_str) {
            Some("response.completed" | "response.incomplete") => {
                if let Some(response) = data.get("response") {
                    self.response = Some(response.clone());
                }
            }
            Some("response.failed") => {
                let error = data.pointer("/response/error");
                return Err(streamed_error(error));
            }
            Some("error") => {
                let error = data.get("error").unwrap_or(&data);
                return Err(streamed_error(Some(error)));
            }
            _ => {}
        }
        Ok(())
    }
}

impl SseCollector for Events {
    fn feed(&mut self, bytes: &[u8]) -> Result<(), ProviderError> {
        Events::feed(self, bytes)
    }

    fn finish(self) -> Result<Value, ProviderError> {
        Events::finish(self)
    }
}

fn streamed_error(error: Option<&Value>) -> ProviderError {
    let message = error
        .and_then(|e| e.get("message"))
        .and_then(Value::as_str)
        .unwrap_or("OpenAI stopped its answer with an error")
        .to_string();
    if let Some(err) = error
        && account_spent(&json!({ "error": err }))
    {
        return ProviderError::QuotaExhausted(message);
    }
    match error.and_then(|e| e.get("code")).and_then(Value::as_str) {
        Some("rate_limit_exceeded" | "slow_down") => ProviderError::RateLimited {
            retry_after: None,
            message,
        },
        Some("server_error" | "server_is_overloaded" | "timeout") => {
            ProviderError::Transient(message)
        }
        _ => ProviderError::Other(message),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn read(stream: &str, cut: usize) -> Result<Value, ProviderError> {
        let mut events = Events::default();
        for chunk in stream.as_bytes().chunks(cut) {
            events.feed(chunk)?;
        }
        events.finish()
    }

    const COMPLETED: &str = "event: response.created\r\n\
data: {\"type\":\"response.created\",\"response\":{\"id\":\"resp_1\",\"status\":\"in_progress\"}}\r\n\r\n\
event: response.output_text.delta\r\n\
data: {\"type\":\"response.output_text.delta\",\"delta\":\"Bonjour\"}\r\n\r\n\
event: response.completed\r\n\
data: {\"type\":\"response.completed\",\"response\":{\"id\":\"resp_1\",\"model\":\"gpt-6.2-sol\",\"status\":\"completed\",\"output\":[{\"type\":\"message\",\"content\":[{\"type\":\"output_text\",\"text\":\"Bonjour\"}]}],\"usage\":{\"input_tokens\":10,\"output_tokens\":2}}}\r\n\r\n";

    #[test]
    fn reassembles_completed_response_however_chunked() {
        for cut in [1, 13, 64, COMPLETED.len()] {
            let response = read(COMPLETED, cut).unwrap();
            assert_eq!(response["status"], "completed");
            assert_eq!(response["output"][0]["content"][0]["text"], "Bonjour");
            assert_eq!(response["usage"]["output_tokens"], 2);
        }
    }

    #[test]
    fn maps_streamed_failures_and_cut_streams() {
        let cut = "event: response.created\ndata: {\"type\":\"response.created\"}\n\n";
        assert!(matches!(read(cut, 16), Err(ProviderError::Transient(_))));

        let spent = "event: response.failed\ndata: {\"type\":\"response.failed\",\"response\":{\"error\":{\"code\":\"insufficient_quota\",\"message\":\"Out of credit\"}}}\n\n";
        assert_eq!(
            read(spent, 20),
            Err(ProviderError::QuotaExhausted("Out of credit".into()))
        );

        let overloaded = "event: error\ndata: {\"type\":\"error\",\"code\":\"server_is_overloaded\",\"message\":\"Busy\"}\n\n";
        assert_eq!(
            read(overloaded, 10),
            Err(ProviderError::Transient("Busy".into()))
        );
    }
}
