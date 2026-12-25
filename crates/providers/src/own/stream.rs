//! Ollama's answer streamed (`"stream": true`): one JSON line per token or so, read as it comes
//! (docs.ollama.com/api/chat). `message.content` is gathered and `message.thinking` left out;
//! the last line, `"done": true`, carries `done_reason`, the token counts and the durations.
//!
//! Streamed, a request is ended by silence rather than by its length: a slow computer may take
//! more than a quarter of an hour over a page and its answer, as long as something arrives
//! within [`STREAMED_IDLE`] (headers included, a model being loaded sending nothing), up to
//! [`STREAMED_LIMIT`] in all, as for the streamed cloud providers. The stop signal is looked at
//! between lines and while waiting for one; on a stop at once the connection is closed, which
//! is how Ollama is told to stop computing, and the piece is left as any interrupted piece; a
//! pause lets the answer finish, and it is kept. An
//! `{"error": …}` line is the failure it names. An answer that repeats itself
//! ([`crate::repetition`]) is stopped the same way, and fails saying so.

use std::future::Future;
use std::time::Duration;

use kalamu_core::{
    ApiKey, CutReason, ProcessOutput, ProcessRequest, ProviderError, StopSignal, Usage,
};
use reqwest::Response;
use serde_json::Value;
use tokio::time::Instant;

use super::{OwnServer, STOP_CHECK, blocks, ollama};
use crate::frames::{Frames, LINE};
use crate::http::{STREAMED_IDLE, STREAMED_LIMIT, exchanged};
use crate::repetition::{Loop, looping};

impl OwnServer {
    /// Asks Ollama's `/api/chat` with `body` and reads its streamed answer.
    pub(super) async fn chat_streamed(
        &self,
        body: &Value,
        key: &ApiKey,
        request: &ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        // Sent: a pause lets the answer finish, only a stop at once closes the connection.
        let in_flight = request.stop.in_flight();
        let (name, model, stop) = (self.config.name.as_str(), request.model, &in_flight);
        let url = format!("{}/api/chat", self.base());
        let sent = self.authorised(
            self.client.post(url).timeout(STREAMED_LIMIT).json(body),
            key,
        );
        let response = match watched(sent.send(), stop, STREAMED_IDLE).await {
            Waited::Got(response) => response.map_err(|e| self.unreachable(&e))?,
            Waited::Stopped => return Err(ProviderError::Interrupted),
            Waited::Silent => return Err(self.silent()),
        };
        if !response.status().is_success() {
            let answer = match watched(exchanged(response), stop, STREAMED_IDLE).await {
                Waited::Got(answer) => answer.map_err(|e| self.unreachable(&e))?,
                Waited::Stopped => return Err(ProviderError::Interrupted),
                Waited::Silent => return Err(self.silent()),
            };
            return Err(self.refused(&answer, Some(model)));
        }
        let lines = response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .is_some_and(|t| {
                let lower = t.to_ascii_lowercase();
                lower.starts_with("application/x-ndjson") || lower.starts_with("application/ndjson")
            });
        let mut body = Body {
            response,
            server: self,
        };
        // A server that answers whole rather than line by line (a proxy that buffers it) is
        // read as one line.
        let ended = if lines {
            read(&mut body, stop, STREAMED_IDLE, name).await?
        } else {
            read_whole(&mut body, stop, name).await?
        };
        // Dropped here on every ending but the last line: the connection is closed, and Ollama
        // stops computing.
        drop(body);
        match ended {
            Ended::Done {
                content,
                thinking,
                last,
            } => {
                let reading = request
                    .options
                    .page_blocks
                    .then(|| blocks::reading([content.as_str(), thinking.as_str()]))
                    .flatten();
                ollama::parse(reading.unwrap_or(&content), &last, name)
            }
            Ended::Stopped => Err(ProviderError::Interrupted),
            Ended::Silent => Err(self.silent()),
            Ended::Error(message) => Err(self.failed_mid_answer(&message, model)),
            Ended::Unfinished => Err(ProviderError::Transient(format!(
                "{name}'s answer stopped before its end"
            ))),
            Ended::Looping { found, lines } => {
                // How long the stretch is, never its words, which are the document's.
                tracing::info!(
                    characters = found.stretch.chars().count(),
                    repeats = found.repeats,
                    lines,
                    "an answer that repeats itself was stopped"
                );
                Err(ProviderError::CutOff {
                    // What the model wrote until it was stopped: one token a line, as Ollama
                    // sends them; what it read is not said before the last line.
                    usage: Usage {
                        output_tokens: lines,
                        ..Usage::default()
                    },
                    reason: CutReason::Repetition,
                })
            }
        }
    }
}

/// Where the bytes of an answer come from: the response, or in tests a script.
pub(super) trait Chunks: Send {
    /// The next bytes, `None` at the end of the answer.
    fn chunk(&mut self) -> impl Future<Output = Result<Option<Vec<u8>>, ProviderError>> + Send;
}

/// A response's body, a connection lost on the way worded with the server's name.
struct Body<'a> {
    response: Response,
    server: &'a OwnServer,
}

impl Chunks for Body<'_> {
    async fn chunk(&mut self) -> Result<Option<Vec<u8>>, ProviderError> {
        match self.response.chunk().await {
            Ok(bytes) => Ok(bytes.map(|b| b.to_vec())),
            Err(e) => Err(self.server.unreachable(&e)),
        }
    }
}

/// How a streamed answer ended.
#[derive(Debug)]
pub(super) enum Ended {
    /// With its last line (`"done": true`), and the content gathered from every line; the
    /// thinking too, for a page asked for in blocks alone ([`blocks::reading`]).
    Done {
        content: String,
        thinking: String,
        last: Value,
    },
    /// The job was paused or cancelled.
    Stopped,
    /// Nothing arrived for the time allowed.
    Silent,
    /// An `{"error": …}` line, its words.
    Error(String),
    /// The answer ended without its last line.
    Unfinished,
    /// The answer repeats itself; `lines` is how many lines of content had come.
    Looping { found: Loop, lines: u64 },
}

/// What a wait gave.
pub(super) enum Waited<T> {
    Got(T),
    Stopped,
    Silent,
}

/// Waits for `future`, looking every [`STOP_CHECK`] whether the job was stopped, for at most
/// `idle`. A future left unfinished is dropped, closing what it held open.
pub(super) async fn watched<F: Future>(
    future: F,
    stop: &StopSignal,
    idle: Duration,
) -> Waited<F::Output> {
    let started = Instant::now();
    let mut future = std::pin::pin!(future);
    loop {
        if stop.is_stopped() {
            return Waited::Stopped;
        }
        let left = idle.saturating_sub(started.elapsed());
        if left.is_zero() {
            return Waited::Silent;
        }
        if let Ok(output) = tokio::time::timeout(STOP_CHECK.min(left), &mut future).await {
            return Waited::Got(output);
        }
    }
}

/// Reads an answer line by line until its last line, a stop, a silence of `idle`, an error
/// line or a loop.
pub(super) async fn read(
    chunks: &mut impl Chunks,
    stop: &StopSignal,
    idle: Duration,
    name: &str,
) -> Result<Ended, ProviderError> {
    let mut answer = Answer::default();
    loop {
        let bytes = match watched(chunks.chunk(), stop, idle).await {
            Waited::Got(chunk) => chunk?,
            Waited::Stopped => return Ok(Ended::Stopped),
            Waited::Silent => return Ok(Ended::Silent),
        };
        let Some(bytes) = bytes else {
            return answer.finish(name);
        };
        answer.frames.push(&bytes);
        while let Some(line) = answer.frames.next(LINE) {
            if let Some(ended) = answer.line(&line, name)? {
                return Ok(ended);
            }
            // Between two lines: a stop closes the connection rather than wait for the end.
            if stop.is_stopped() {
                return Ok(Ended::Stopped);
            }
        }
    }
}

/// Reads an answer sent whole, as one line.
async fn read_whole(
    chunks: &mut impl Chunks,
    stop: &StopSignal,
    name: &str,
) -> Result<Ended, ProviderError> {
    let mut whole = Vec::new();
    loop {
        match watched(chunks.chunk(), stop, STREAMED_IDLE).await {
            Waited::Got(Ok(Some(bytes))) => whole.extend(bytes),
            Waited::Got(Ok(None)) => break,
            Waited::Got(Err(e)) => return Err(e),
            Waited::Stopped => return Ok(Ended::Stopped),
            Waited::Silent => return Ok(Ended::Silent),
        }
    }
    let value: Value = serde_json::from_slice(&whole).map_err(|e| {
        ProviderError::Other(format!(
            "{name} answered with something other than JSON: {e}"
        ))
    })?;
    let mut answer = Answer::default();
    match answer.value(value)? {
        Some(ended) => Ok(ended),
        None => answer.finish(name),
    }
}

/// The answer as received so far.
#[derive(Default)]
struct Answer {
    frames: Frames,
    content: String,
    thinking: String,
    /// Lines that brought content or thinking.
    lines: u64,
}

impl Answer {
    /// Reads one line; `Some` once the answer has ended or must end.
    fn line(&mut self, line: &str, name: &str) -> Result<Option<Ended>, ProviderError> {
        if line.trim().is_empty() {
            return Ok(None);
        }
        let value: Value = serde_json::from_str(line).map_err(|e| {
            ProviderError::Other(format!("{name} sent a line that is not JSON: {e}"))
        })?;
        self.value(value)
    }

    fn value(&mut self, value: Value) -> Result<Option<Ended>, ProviderError> {
        if let Some(error) = value.get("error") {
            let words = error
                .as_str()
                .map_or_else(|| error.to_string(), str::to_string);
            return Ok(Some(Ended::Error(words)));
        }
        let content = value
            .pointer("/message/content")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let thinking = value
            .pointer("/message/thinking")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if !content.is_empty() {
            self.content.push_str(content);
            self.lines += 1;
        } else if !thinking.is_empty() {
            self.lines += 1;
        }
        if !thinking.is_empty() {
            self.thinking.push_str(thinking);
        }
        // Check for repetition before `done: true` so both streamed and buffered (`read_whole`)
        // answers catch content loops as well as thinking-only loops.
        if !content.is_empty()
            && let Some(found) = looping(&self.content)
        {
            return Ok(Some(Ended::Looping {
                found,
                lines: self.lines,
            }));
        }
        if !thinking.is_empty()
            && let Some(found) = looping(&self.thinking)
        {
            return Ok(Some(Ended::Looping {
                found,
                lines: self.lines,
            }));
        }
        if value.get("done").and_then(Value::as_bool) == Some(true) {
            return Ok(Some(Ended::Done {
                content: std::mem::take(&mut self.content),
                thinking: std::mem::take(&mut self.thinking),
                last: value,
            }));
        }
        Ok(None)
    }

    /// The answer at the end of the bytes: a last line without its line break read, else
    /// unfinished.
    fn finish(mut self, name: &str) -> Result<Ended, ProviderError> {
        if let Some(rest) = self.frames.rest()
            && let Some(ended) = self.line(&rest, name)?
        {
            return Ok(ended);
        }
        Ok(Ended::Unfinished)
    }
}

#[cfg(test)]
#[path = "stream_tests.rs"]
mod tests;
