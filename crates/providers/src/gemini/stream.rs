//! Gemini's `:streamGenerateContent?alt=sse` response reassembled into the single
//! `GenerateContentResponse` JSON shape [`super::Gemini::parse`] reads.
//!
//! Streaming unlocks 65,536 output tokens on Gemini 4 Carbon (non-streaming caps at 32,768) and
//! avoids the 900-second total HTTP timeout on long reasoning calls.

use kalamu_core::ProviderError;
use reqwest::StatusCode;
use serde_json::{Value, json};

use crate::http::{SseCollector, status_error};

/// Collects Gemini SSE chunks into one merged `GenerateContentResponse`.
#[derive(Default)]
pub(super) struct Events {
    pending: Vec<u8>,
    parts: Vec<Value>,
    finish_reason: Option<Value>,
    prompt_feedback: Option<Value>,
    usage_metadata: Option<Value>,
    model_version: Option<Value>,
    saw_candidate: bool,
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
        let blocked = self
            .prompt_feedback
            .as_ref()
            .and_then(|f| f.get("blockReason"))
            .is_some();
        if !blocked && self.finish_reason.is_none() {
            return Err(ProviderError::Transient(
                "Gemini's answer stopped before its end".into(),
            ));
        }
        let mut response = json!({});
        if let Some(feedback) = self.prompt_feedback {
            response["promptFeedback"] = feedback;
        }
        if self.saw_candidate {
            let mut candidate = json!({ "content": { "parts": self.parts } });
            if let Some(finish) = self.finish_reason {
                candidate["finishReason"] = finish;
            }
            response["candidates"] = json!([candidate]);
        }
        if let Some(usage) = self.usage_metadata {
            response["usageMetadata"] = usage;
        }
        if let Some(model) = self.model_version {
            response["modelVersion"] = model;
        }
        Ok(response)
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
        let raw = data.join("\n");
        let chunk: Value = serde_json::from_str(&raw).map_err(|e| {
            ProviderError::Other(format!("Gemini streamed an unreadable event: {e}"))
        })?;
        if let Some(error) = chunk.get("error") {
            let code = error
                .get("code")
                .and_then(Value::as_u64)
                .and_then(|c| u16::try_from(c).ok())
                .and_then(|c| StatusCode::from_u16(c).ok())
                .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
            return Err(status_error(code, None, &raw, "Google"));
        }
        if let Some(feedback) = chunk.get("promptFeedback") {
            self.prompt_feedback = Some(feedback.clone());
        }
        if let Some(usage) = chunk.get("usageMetadata") {
            self.usage_metadata = Some(usage.clone());
        }
        if let Some(model) = chunk.get("modelVersion") {
            self.model_version = Some(model.clone());
        }
        if let Some(candidate) = chunk.pointer("/candidates/0") {
            self.saw_candidate = true;
            if let Some(parts) = candidate
                .pointer("/content/parts")
                .and_then(Value::as_array)
            {
                for part in parts {
                    self.parts.push(part.clone());
                }
            }
            if let Some(finish) = candidate.get("finishReason").filter(|v| !v.is_null()) {
                self.finish_reason = Some(finish.clone());
            }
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

    const STREAM: &str = "data: {\"candidates\":[{\"content\":{\"parts\":[{\"thought\":true,\"text\":\"Thinking...\"}]}}],\"modelVersion\":\"gemini-4-carbon\"}\r\n\r\n\
data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"Bonjour, \"}]}}]}\r\n\r\n\
data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"le monde\"}],\"role\":\"model\"},\"finishReason\":\"STOP\"}],\"usageMetadata\":{\"promptTokenCount\":100,\"candidatesTokenCount\":5,\"thoughtsTokenCount\":20}}\r\n\r\n";

    #[test]
    fn reassembles_streamed_chunks_however_cut() {
        for cut in [1, 11, 64, STREAM.len()] {
            let response = read(STREAM, cut).unwrap();
            let parsed = crate::Gemini::parse(&response).unwrap();
            assert_eq!(parsed.text, "Bonjour, le monde");
            assert_eq!(parsed.usage.input_tokens, 100);
            assert_eq!(parsed.usage.output_tokens, 25);
            assert_eq!(parsed.model_version.as_deref(), Some("gemini-4-carbon"));
            assert!(!parsed.truncated);
        }
    }

    #[test]
    fn handles_blocked_prompts_cut_streams_and_inline_errors() {
        let blocked = "data: {\"promptFeedback\":{\"blockReason\":\"PROHIBITED_CONTENT\"}}\n\n";
        let response = read(blocked, 15).unwrap();
        assert!(matches!(
            crate::Gemini::parse(&response),
            Err(ProviderError::Blocked { .. })
        ));

        let cut = "data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"Half\"}]}}]}\n\n";
        assert!(matches!(read(cut, 20), Err(ProviderError::Transient(_))));

        let err = "data: {\"error\":{\"code\":503,\"message\":\"Overloaded\"}}\n\n";
        assert!(matches!(read(err, 12), Err(ProviderError::Transient(_))));
    }
}
