//! A server's failures as the engine handles them, each worded with the server's name: one that
//! does not answer, never blamed on the internet connection; one that refuses, its own words
//! read for a text longer than the model reads, a model gone and a lack of memory, whether it
//! said so before its answer (an HTTP error) or in the middle of it (an `{"error": …}` line of
//! Ollama's stream); one gone silent.

use kalamu_core::ProviderError;
use reqwest::StatusCode;

use super::OwnServer;
use crate::http::{Exchange, error_message};

/// The words of the failures that say something no other request to the server would change,
/// written here and looked for by [`refused_for`] and [`gave_up_waiting`] alone.
const NO_MEMORY: &str = "has not the memory to run";
const GONE: &str = "is no longer on";
const IN_TIME: &str = "in time";
const SENT_NOTHING: &str = "sent nothing for";

/// Whether the server refused for want of memory for the model, and whether for want of the
/// model itself.
pub(super) fn refused_for(message: &str) -> (bool, bool) {
    (message.contains(NO_MEMORY), message.contains(GONE))
}

/// Whether the server was given up on, its answer never come.
pub(super) fn gave_up_waiting(message: &str) -> bool {
    message.contains(IN_TIME) || message.contains(SENT_NOTHING)
}

impl OwnServer {
    pub(super) fn unreachable(&self, err: &reqwest::Error) -> ProviderError {
        let (name, host) = (&self.config.name, self.host());
        if let Some(proxy) = crate::http::proxy_refusal(err, name) {
            return proxy;
        }
        // No connection made: tried again without counting, and several in a row pause the
        // job until the server answers again.
        if err.is_connect() {
            return ProviderError::Unreachable(format!(
                "{name} did not answer at {host}: check that the server is running and that \
                 this computer can reach it"
            ));
        }
        ProviderError::Transient(if err.is_timeout() {
            format!("{name} did not answer at {host} {IN_TIME}")
        } else {
            format!("{name} at {host}: {err}")
        })
    }

    /// A streamed answer that sent nothing for [`crate::http::STREAMED_IDLE`]: tried again, as
    /// for the streamed providers.
    pub(super) fn silent(&self) -> ProviderError {
        ProviderError::Transient(format!(
            "{} at {} {SENT_NOTHING} ten minutes",
            self.config.name,
            self.host()
        ))
    }

    /// A failed answer as the engine handles it: a text longer than the model reads, a model
    /// gone from the server and a lack of memory said in plain words and never retried; the
    /// rest as every provider's.
    pub(super) fn refused(&self, answer: &Exchange, model: Option<&str>) -> ProviderError {
        let name = &self.config.name;
        let message = error_message(&answer.body, answer.status, name);
        let lower = message.to_lowercase();
        let model = model.unwrap_or("this model");
        let too_long = matches!(
            answer.status,
            StatusCode::BAD_REQUEST | StatusCode::PAYLOAD_TOO_LARGE
        );
        if let Some(read) = self.read_words(&message, model, too_long) {
            return read;
        }
        if answer.status == StatusCode::NOT_FOUND && lower.contains("model") {
            return ProviderError::InvalidRequest(format!(
                "{model} {GONE} {name}: it may have been removed or renamed there. \
                 ({message})"
            ));
        }
        crate::http::failed(answer.status, &answer.heard, &answer.body, name, false)
    }

    /// An error Ollama wrote as a line of its stream, after its answer had begun: read in the
    /// same words as one it answered with at once; any other is passing (the model's runner
    /// stopped, the connection broke on the server's side) and tried again.
    pub(super) fn failed_mid_answer(&self, message: &str, model: &str) -> ProviderError {
        self.read_words(message, model, true).unwrap_or_else(|| {
            ProviderError::Transient(format!(
                "{} stopped in the middle of its answer: {message}",
                self.config.name
            ))
        })
    }

    /// What a server's own words say, when they say something Kalamu knows: a text longer
    /// than the model reads (only where `too_long` may be meant), a lack of memory.
    fn read_words(&self, message: &str, model: &str, too_long: bool) -> Option<ProviderError> {
        let name = &self.config.name;
        let lower = message.to_lowercase();
        if too_long && overflows(&lower) {
            return Some(ProviderError::InvalidRequest(format!(
                "The page or text is longer than {model} reads on {name}. If the machine has \
                 the memory for it, raise Reads up to for this model in Settings › Other \
                 servers. ({message})"
            )));
        }
        if lower.contains("more system memory") || lower.contains("out of memory") {
            return Some(ProviderError::InvalidRequest(format!(
                "{name} {NO_MEMORY} {model}: {message}"
            )));
        }
        None
    }
}

/// Whether an error's words say the request was longer than the model's context, as Ollama
/// ("the prompt is longer than the context length"), llama.cpp ("exceeds the available context
/// size") and vLLM ("This model's maximum context length is …") word it.
pub(super) fn overflows(lower: &str) -> bool {
    lower.contains("context")
        && (lower.contains("longer than")
            || lower.contains("exceed")
            || lower.contains("maximum context length"))
}
