//! A model downloaded by Ollama on this computer, asked from Kalamu (#374): `POST /api/pull`
//! with `stream: true`, its JSON lines read as they come (docs.ollama.com/api/pull): first
//! `{"status": "pulling manifest"}`, then for each of the model's files `{"status": "pulling
//! <digest>", "digest", "total", "completed"}` (`completed` left out until some of it came),
//! then `verifying sha256 digest`, `writing manifest`, `removing any unused layers` and
//! `success`. A failure is an `{"error": …}` line, or an HTTP error before the stream starts.
//!
//! Only to an Ollama whose address is this computer, refused here for any other address: a
//! server on the network is someone else's disk. The address alone is read, not the server's
//! box *This address leads to another computer*: an SSH tunnel's `localhost` leads to the
//! researcher's own account on the other computer, where the maintainer chose to let a model be
//! downloaded (#502); the shell words it as the server's disk. The download is Ollama's, from ollama.com; Kalamu sends nothing but
//! the model's name. A stop closes the connection, which ends Ollama's download; Ollama keeps
//! what came down, and "cancelled pulls are resumed from where they left off" (Ollama's API
//! documentation), so asking again goes on from there.
//!
//! No real answer of `/api/pull` has been recorded: the fixtures (`tests/fixtures/own/
//! ollama_pull*.ndjson`) are written from that documentation's shapes.

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::time::Duration;

use kalamu_core::pull::{PullEnd, PullProgress, PullStage};
use kalamu_core::{ProviderError, StopSignal};
use reqwest::{Client, Response};
use serde_json::{Value, json};
use thiserror::Error;

use super::address::client_for;
use super::stream::{Chunks, Waited, watched};
use super::{checked_address, host_of, on_this_computer};
use crate::frames::{Frames, LINE};
use crate::http::{STREAMED_IDLE, error_message, exchanged, shortened};

/// The longest a download may take in all: a model of several gigabytes on a slow connection
/// takes hours, and silence ([`STREAMED_IDLE`]), not length, is what ends a download that no
/// longer moves.
const PULL_LIMIT: Duration = Duration::from_secs(24 * 60 * 60);

/// Why a model was not downloaded, in words a researcher can act on. Each has a stable
/// [`code`](Self::code) the interface words, with the values [`params`](Self::params) gives.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PullError {
    #[error("Kalamu downloads a model only to Ollama on this computer, not to {host}")]
    NotThisComputer { host: String },
    #[error("Nothing answers at {host}: check that Ollama is running")]
    NothingAnswers { host: String },
    #[error("Ollama could not download {model}: {words}")]
    Refused { model: String, words: String },
    /// Ollama could not look up ollama.com's registry by name (`dial tcp: lookup
    /// registry.ollama.ai: no such host`): a fault on the side of the computer Ollama runs on.
    #[error("Ollama could not reach ollama.com to download {model}: its name lookup failed")]
    RegistryLookup { model: String, words: String },
    /// Ollama found the registry's address but could not connect to it (`dial tcp …`).
    #[error("Ollama could not reach ollama.com to download {model}")]
    RegistryUnreachable { model: String, words: String },
    #[error("Ollama sent nothing for ten minutes while downloading {model}")]
    Silent { model: String },
    #[error("The download of {model} stopped before its end")]
    Unfinished { model: String },
}

impl PullError {
    /// The id the interface looks the sentence up by.
    pub fn code(&self) -> &'static str {
        match self {
            Self::NotThisComputer { .. } => "ollama.pull_not_here",
            Self::NothingAnswers { .. } => "ollama.pull_nothing_answers",
            Self::Refused { .. } => "ollama.pull_refused",
            Self::RegistryLookup { .. } => "ollama.pull_registry_lookup",
            Self::RegistryUnreachable { .. } => "ollama.pull_registry_unreachable",
            Self::Silent { .. } => "ollama.pull_silent",
            Self::Unfinished { .. } => "ollama.pull_unfinished",
        }
    }

    /// The values the sentence names; Ollama's own words, where it gave some, are the detail.
    pub fn params(&self) -> Vec<(&'static str, String)> {
        match self {
            Self::NotThisComputer { host } | Self::NothingAnswers { host } => {
                vec![("host", host.clone())]
            }
            Self::Refused { model, .. }
            | Self::RegistryLookup { model, .. }
            | Self::RegistryUnreachable { model, .. }
            | Self::Silent { model }
            | Self::Unfinished { model } => {
                vec![("model", model.clone())]
            }
        }
    }

    /// Ollama's own words, for the detail after the sentence.
    pub fn words(&self) -> Option<&str> {
        match self {
            Self::Refused { words, .. }
            | Self::RegistryLookup { words, .. }
            | Self::RegistryUnreachable { words, .. } => Some(words),
            _ => None,
        }
    }

    /// Ollama could not reach ollama.com: the fault is on the side of the computer Ollama runs
    /// on, which the shell names (this computer, or the server).
    pub fn registry_unreachable(&self) -> bool {
        matches!(
            self,
            Self::RegistryLookup { .. } | Self::RegistryUnreachable { .. }
        )
    }

    /// A failure Ollama gave in its own `words`, told apart where it says Ollama could not
    /// reach ollama.com's registry (Go's `dial tcp` before `registry.ollama.ai` or
    /// `ollama.com`): its name lookup failed, or the connection did.
    fn from_ollama(model: &str, words: String) -> Self {
        let lower = words.to_lowercase();
        // Its hosts as Go writes them in an address or a lookup, never a bare `"host.tld"`
        // literal, which `errors.test.ts` would read as an error id.
        let registry = ["registry.ollama.ai", "//ollama.com", "lookup ollama.com"]
            .iter()
            .any(|host| lower.contains(host));
        let model = model.to_string();
        if registry && lower.contains("dial tcp: lookup ") {
            Self::RegistryLookup { model, words }
        } else if registry && lower.contains("dial tcp") {
            Self::RegistryUnreachable { model, words }
        } else {
            Self::Refused { model, words }
        }
    }
}

/// Where Ollama keeps its models unless told otherwise, on Windows and macOS alike: `.ollama`
/// in the home folder, its `models` inside (Ollama's FAQ, *Where are models stored?*); or the
/// folder `OLLAMA_MODELS` names, as Kalamu's own environment gives it (`setting`). Ollama may
/// have been started with another environment, so this is where Ollama is likely to write,
/// never known for sure.
pub fn ollama_models_folder(home: Option<&Path>, setting: Option<&OsStr>) -> Option<PathBuf> {
    match setting.filter(|s| !s.is_empty()) {
        Some(folder) => Some(PathBuf::from(folder)),
        None => home.map(|home| home.join(".ollama").join("models")),
    }
}

/// Asks Ollama at `address`, which must be this computer by its address (an SSH tunnel's end
/// included), to download `model`, telling
/// `progress` how far it has come. Ends when Ollama says `success`, when `stop` is stopped
/// (the connection closed: Ollama keeps what came down), or with the failure Ollama gave.
pub async fn pull(
    client: &Client,
    address: &str,
    model: &str,
    stop: &StopSignal,
    mut progress: impl FnMut(PullProgress) + Send,
) -> Result<PullEnd, PullError> {
    let host = host_of(address);
    let address =
        checked_address(address).map_err(|_| PullError::NotThisComputer { host: host.clone() })?;
    if !on_this_computer(&address) {
        return Err(PullError::NotThisComputer { host });
    }
    let client = client_for(client, &address);
    let request = client
        .post(format!("{address}/api/pull"))
        .timeout(PULL_LIMIT)
        .json(&json!({ "model": model, "stream": true }));
    let response = match watched(request.send(), stop, STREAMED_IDLE).await {
        Waited::Got(Ok(response)) => response,
        Waited::Got(Err(e)) if e.is_connect() || e.is_timeout() => {
            return Err(PullError::NothingAnswers { host });
        }
        Waited::Got(Err(e)) => {
            return Err(PullError::Refused {
                model: model.to_string(),
                words: shortened(&e.to_string()),
            });
        }
        Waited::Stopped => return Ok(PullEnd::Stopped),
        Waited::Silent => {
            return Err(PullError::Silent {
                model: model.to_string(),
            });
        }
    };
    if !response.status().is_success() {
        let words = match watched(exchanged(response), stop, STREAMED_IDLE).await {
            Waited::Got(Ok(answer)) => error_message(&answer.body, answer.status, "Ollama"),
            Waited::Got(Err(e)) => shortened(&e.to_string()),
            Waited::Stopped => return Ok(PullEnd::Stopped),
            Waited::Silent => {
                return Err(PullError::Silent {
                    model: model.to_string(),
                });
            }
        };
        return Err(PullError::from_ollama(model, words));
    }
    let mut body = Body { response };
    // Dropped on every ending: on a stop, that closes the connection and ends the download.
    read_pull(&mut body, stop, STREAMED_IDLE, model, &mut progress).await
}

/// A response's body, a connection lost on the way said in its own words.
struct Body {
    response: Response,
}

impl Chunks for Body {
    async fn chunk(&mut self) -> Result<Option<Vec<u8>>, ProviderError> {
        match self.response.chunk().await {
            Ok(bytes) => Ok(bytes.map(|b| b.to_vec())),
            Err(e) => Err(ProviderError::Other(e.to_string())),
        }
    }
}

/// Reads a download's lines until `success`, a stop, a silence of `idle`, an error line or the
/// end of the answer.
pub(super) async fn read_pull(
    chunks: &mut impl Chunks,
    stop: &StopSignal,
    idle: Duration,
    model: &str,
    progress: &mut (impl FnMut(PullProgress) + Send),
) -> Result<PullEnd, PullError> {
    let mut frames = Frames::default();
    let mut tally = Tally::new(model);
    loop {
        let bytes = match watched(chunks.chunk(), stop, idle).await {
            Waited::Got(Ok(bytes)) => bytes,
            Waited::Got(Err(e)) => {
                let raw = match &e {
                    ProviderError::Other(msg) | ProviderError::Transient(msg) => msg.as_str(),
                    _ => "",
                };
                let words = if raw.is_empty() {
                    shortened(&e.to_string())
                } else {
                    shortened(raw)
                };
                return Err(PullError::Refused {
                    model: model.to_string(),
                    words,
                });
            }
            Waited::Stopped => return Ok(PullEnd::Stopped),
            Waited::Silent => {
                return Err(PullError::Silent {
                    model: model.to_string(),
                });
            }
        };
        let Some(bytes) = bytes else {
            // A last line without its line break.
            if let Some(rest) = frames.rest()
                && let Some(end) = tally.line(&rest, progress)?
            {
                return Ok(end);
            }
            return Err(PullError::Unfinished {
                model: model.to_string(),
            });
        };
        frames.push(&bytes);
        while let Some(line) = frames.next(LINE) {
            if let Some(end) = tally.line(&line, progress)? {
                return Ok(end);
            }
            if stop.is_stopped() {
                return Ok(PullEnd::Stopped);
            }
        }
    }
}

/// The download as Ollama has said it so far: the stage, and each file's bytes by its digest.
struct Tally {
    model: String,
    stage: PullStage,
    files: BTreeMap<String, (u64, u64)>,
    /// What was last told, in thousandths, so that the hundreds of lines a second Ollama may
    /// send are told only when something shows.
    told: Option<(PullStage, u64)>,
}

impl Tally {
    fn new(model: &str) -> Self {
        Self {
            model: model.to_string(),
            stage: PullStage::Starting,
            files: BTreeMap::new(),
            told: None,
        }
    }

    /// Reads one line; `Some` once the download has ended.
    fn line(
        &mut self,
        line: &str,
        progress: &mut (impl FnMut(PullProgress) + Send),
    ) -> Result<Option<PullEnd>, PullError> {
        if line.trim().is_empty() {
            return Ok(None);
        }
        let value: Value = serde_json::from_str(line).map_err(|e| PullError::Refused {
            model: self.model.clone(),
            words: format!("Ollama sent a line that is not JSON: {e}"),
        })?;
        if let Some(error) = value.get("error") {
            let words = error
                .as_str()
                .map_or_else(|| error.to_string(), str::to_string);
            return Err(PullError::from_ollama(&self.model, shortened(&words)));
        }
        let status = value.get("status").and_then(Value::as_str).unwrap_or("");
        if let Some(stage) = PullStage::of(status) {
            self.stage = stage;
        }
        if let (Some(digest), Some(total)) = (
            value.get("digest").and_then(Value::as_str),
            value.get("total").and_then(Value::as_u64),
        ) {
            let prev = self.files.get(digest).map_or(0, |(_, c)| *c);
            let completed = value
                .get("completed")
                .and_then(Value::as_u64)
                .unwrap_or(prev);
            self.files
                .insert(digest.to_string(), (total, completed.min(total)));
        }
        self.tell(progress);
        Ok((self.stage == PullStage::Done).then_some(PullEnd::Done))
    }

    fn tell(&mut self, progress: &mut (impl FnMut(PullProgress) + Send)) {
        let (total, completed) = self.files.values().fold((0u64, 0u64), |(t, c), (ft, fc)| {
            (t.saturating_add(*ft), c.saturating_add(*fc))
        });
        let thousandths = completed
            .saturating_mul(1000)
            .checked_div(total)
            .unwrap_or(0);
        let now = (self.stage, thousandths);
        if self.told == Some(now) {
            return;
        }
        self.told = Some(now);
        progress(PullProgress {
            model: self.model.clone(),
            stage: self.stage,
            total,
            completed,
        });
    }
}

#[cfg(test)]
#[path = "pull_tests.rs"]
mod tests;
