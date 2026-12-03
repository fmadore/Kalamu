//! Claude's answer streamed as server-sent events, put back together into the message a request
//! answered whole would have returned, so the same code reads both.
//!
//! A long answer (up to 128,000 tokens) takes longer than an HTTP request should wait for its
//! whole body; streamed, it arrives as it is written, and only a silence too long ends it
//! ([`super::IDLE`]). The events kept are those that shape the message: `message_start` (the
//! message with its first usage), `content_block_start` and `content_block_delta` (its blocks,
//! the text appended as it comes), `message_delta` (the stop reason, its details and the final
//! usage, `usage.iterations` included after a fallback) and `message_stop`. An `error` event
//! ends the answer with the error it names; `ping` and kinds this build does not know are
//! skipped.
//!
//! After a refusal mid-answer, the fallback model goes on from the text already written, after a
//! `fallback` block; `message_start` named the requested model, so the model that finished the
//! answer is read from the last `fallback` block's `to.model`.

use std::time::Duration;

use kalamu_core::ProviderError;
use serde_json::{Value, json};

use crate::http::{SseCollector, account_spent};

/// The events read so far, and what is left of a part-received one.
#[derive(Default)]
pub(super) struct Events {
    pending: Vec<u8>,
    message: Option<Value>,
    stopped: bool,
}

impl Events {
    /// Reads the bytes received, event by event; an incomplete event waits for the next bytes.
    pub(super) fn feed(&mut self, bytes: &[u8]) -> Result<(), ProviderError> {
        // Lines may end in CR LF; JSON escapes any carriage return in its strings.
        self.pending.extend(bytes.iter().filter(|b| **b != b'\r'));
        while let Some(end) = self.pending.windows(2).position(|w| w == b"\n\n") {
            let event: Vec<u8> = self.pending.drain(..end + 2).collect();
            self.event(&String::from_utf8_lossy(&event))?;
        }
        Ok(())
    }

    /// The message once the stream has ended: an error when it ended before `message_stop`.
    pub(super) fn finish(mut self) -> Result<Value, ProviderError> {
        if !self.pending.iter().all(u8::is_ascii_whitespace) {
            let rest = String::from_utf8_lossy(&std::mem::take(&mut self.pending)).into_owned();
            self.event(&rest)?;
        }
        match self.message {
            Some(mut message) if self.stopped => {
                let served = message
                    .get("content")
                    .and_then(Value::as_array)
                    .and_then(|blocks| {
                        blocks
                            .iter()
                            .rev()
                            .find(|b| b.get("type").and_then(Value::as_str) == Some("fallback"))
                    })
                    .and_then(|b| b.pointer("/to/model"))
                    .cloned();
                if let Some(model) = served {
                    message["model"] = model;
                }
                Ok(message)
            }
            _ => Err(ProviderError::Transient(
                "Claude's answer stopped before its end".into(),
            )),
        }
    }

    /// One event: its `data` lines read as JSON, by the `type` they carry.
    fn event(&mut self, event: &str) -> Result<(), ProviderError> {
        let data: Vec<&str> = event
            .lines()
            .filter_map(|line| line.strip_prefix("data:"))
            .map(|d| d.strip_prefix(' ').unwrap_or(d))
            .collect();
        if data.is_empty() {
            return Ok(());
        }
        let data: Value = serde_json::from_str(&data.join("\n")).map_err(|e| {
            ProviderError::Other(format!("Claude streamed an unreadable event: {e}"))
        })?;
        match data.get("type").and_then(Value::as_str) {
            Some("message_start") => {
                let mut message = data.get("message").cloned().unwrap_or_else(|| json!({}));
                if !message.get("content").is_some_and(Value::is_array) {
                    message["content"] = json!([]);
                }
                self.message = Some(message);
            }
            Some("content_block_start") => {
                let block = data.get("content_block").cloned().unwrap_or(Value::Null);
                if let Some(blocks) = self.blocks() {
                    let at = index(&data).unwrap_or(blocks.len());
                    if blocks.len() <= at {
                        blocks.resize(at + 1, Value::Null);
                    }
                    blocks[at] = block;
                }
            }
            Some("content_block_delta") => {
                let delta = data.get("delta");
                if delta.and_then(|d| d.get("type")).and_then(Value::as_str) == Some("text_delta")
                    && let Some(text) = delta.and_then(|d| d.get("text")).and_then(Value::as_str)
                    && let Some(at) = index(&data)
                    && let Some(block) = self.blocks().and_then(|b| b.get_mut(at))
                {
                    let mut whole = block
                        .get("text")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string();
                    whole.push_str(text);
                    block["text"] = Value::String(whole);
                }
            }
            Some("message_delta") => {
                if let Some(message) = self.message.as_mut() {
                    for key in ["stop_reason", "stop_sequence", "stop_details"] {
                        if let Some(value) = data.pointer(&format!("/delta/{key}")) {
                            message[key] = value.clone();
                        }
                    }
                    // The counts given here are the final ones: each replaces the start's.
                    if let Some(Value::Object(usage)) = data.get("usage") {
                        if !message.get("usage").is_some_and(Value::is_object) {
                            message["usage"] = json!({});
                        }
                        for (key, value) in usage {
                            message["usage"][key] = value.clone();
                        }
                    }
                }
            }
            Some("message_stop") => self.stopped = true,
            Some("error") => return Err(streamed_error(&data)),
            _ => {}
        }
        Ok(())
    }

    fn blocks(&mut self) -> Option<&mut Vec<Value>> {
        self.message
            .as_mut()
            .and_then(|m| m.get_mut("content"))
            .and_then(Value::as_array_mut)
    }
}

fn index(data: &Value) -> Option<usize> {
    data.get("index")
        .and_then(Value::as_u64)
        .and_then(|i| usize::try_from(i).ok())
}

impl SseCollector for Events {
    fn feed(&mut self, bytes: &[u8]) -> Result<(), ProviderError> {
        Events::feed(self, bytes)
    }

    fn finish(self) -> Result<Value, ProviderError> {
        Events::finish(self)
    }
}

/// An error Claude sent in the stream, after the answer had begun: a spend limit stops the job,
/// an overload or a fault on its side is tried again, a rate limit waits, anything else is
/// reported as it is worded.
fn streamed_error(data: &Value) -> ProviderError {
    let error = data.get("error");
    let message = error
        .and_then(|e| e.get("message"))
        .and_then(Value::as_str)
        .unwrap_or("Claude stopped its answer with an error")
        .to_string();
    if account_spent(data) {
        return ProviderError::QuotaExhausted(message);
    }
    match error.and_then(|e| e.get("type")).and_then(Value::as_str) {
        Some("overloaded_error" | "api_error" | "timeout_error") => {
            ProviderError::Transient(message)
        }
        Some("rate_limit_error") => ProviderError::RateLimited {
            retry_after: None::<Duration>,
            message,
        },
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

    const ANSWER: &str = "event: message_start\r\n\
data: {\"type\":\"message_start\",\"message\":{\"id\":\"m\",\"type\":\"message\",\"model\":\"claude-opus-5-5\",\"content\":[],\"stop_reason\":null,\"usage\":{\"input_tokens\":20,\"output_tokens\":1}}}\r\n\r\n\
event: ping\r\ndata: {\"type\":\"ping\"}\r\n\r\n\
event: content_block_start\r\ndata: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"thinking\",\"thinking\":\"\"}}\r\n\r\n\
event: content_block_stop\r\ndata: {\"type\":\"content_block_stop\",\"index\":0}\r\n\r\n\
event: content_block_start\r\ndata: {\"type\":\"content_block_start\",\"index\":1,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\r\n\r\n\
event: content_block_delta\r\ndata: {\"type\":\"content_block_delta\",\"index\":1,\"delta\":{\"type\":\"text_delta\",\"text\":\"Bonjour, \"}}\r\n\r\n\
event: content_block_delta\r\ndata: {\"type\":\"content_block_delta\",\"index\":1,\"delta\":{\"type\":\"text_delta\",\"text\":\"le monde\"}}\r\n\r\n\
event: content_block_stop\r\ndata: {\"type\":\"content_block_stop\",\"index\":1}\r\n\r\n\
event: message_delta\r\ndata: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\",\"stop_sequence\":null},\"usage\":{\"output_tokens\":15}}\r\n\r\n\
event: message_stop\r\ndata: {\"type\":\"message_stop\"}\r\n\r\n";

    #[test]
    fn a_streamed_answer_is_the_message_however_it_is_cut() {
        for cut in [1, 7, 64, ANSWER.len()] {
            let message = read(ANSWER, cut).unwrap();
            assert_eq!(
                message["content"][1]["text"], "Bonjour, le monde",
                "cut {cut}"
            );
            assert_eq!(message["stop_reason"], "end_turn");
            assert_eq!(message["usage"]["input_tokens"], 20);
            assert_eq!(message["usage"]["output_tokens"], 15);
            assert_eq!(message["model"], "claude-opus-5-5");
        }
    }

    #[test]
    fn an_answer_cut_off_or_failed_is_an_error() {
        let cut = ANSWER.replace("event: message_stop", "event: other");
        let cut = cut.replace("\"type\":\"message_stop\"", "\"type\":\"other\"");
        assert!(matches!(read(&cut, 50), Err(ProviderError::Transient(_))));
        let overloaded = "event: error\ndata: {\"type\":\"error\",\"error\":{\"type\":\"overloaded_error\",\"message\":\"Overloaded\"}}\n\n";
        assert_eq!(
            read(overloaded, 9),
            Err(ProviderError::Transient("Overloaded".into()))
        );
    }
}
