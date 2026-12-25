//! A server of the researcher's own: Ollama spoken at its own address ([`ollama`]), or any
//! OpenAI-style server through Chat Completions ([`chat`]), found and listed by [`discover`] and
//! each model tried before it is offered ([`trial`]). One provider per server added, under the
//! id the shell made for it once (`own-<8 hex digits>`), so a rename or a changed address keeps
//! its results, cache, consent and key.
//!
//! Never a reading in part: Ollama is sent the model's context, `truncate: false` and
//! `shift: false`, so a text too long is refused rather than cut; an OpenAI-style server's
//! count of the tokens it read is checked against the text sent. Thinking is kept out of the
//! answer, and so is a picture's marker a model echoes at its start or end ([`markers`]). Failures name the server by the researcher's name for it, and one that does not
//! answer is not blamed on the internet connection ([`failure`]).
//!
//! Ollama's answers are streamed ([`stream`]): silence rather than a total time ends a request,
//! a stop at once (not a pause, which lets the answer finish) closes the connection and so stops
//! the server's work, and an answer that repeats itself is stopped. Chat Completions' answers
//! are not streamed yet. A server on this computer is never asked through a proxy.
//!
//! Its embedding models serve the search by meaning ([`embed`], #373): Ollama's `/api/embed`,
//! a text too long refused, each model tried before it is offered ([`embed_trial`]), and the
//! model's digest asked before each preparation and question.
//!
//! A quick decision is asked through System One ([`decide`]), which llama.cpp's server and
//! Ollama answer, each model tried with a decision of known answer before it is offered
//! ([`decide_trial`]).
//!
//! Ollama on this computer is found without a terminal ([`here`], #374), and a model is
//! downloaded there from Kalamu, never to a server on the network ([`pull`]).
//!
//! See `docs/decisions/2026-11-26-a-server-of-the-researchers-own.md`.

mod address;
mod blocks;
mod chat;
mod decide;
mod decide_trial;
mod discover;
mod embed;
mod embed_trial;
mod failure;
mod heard;
mod here;
mod identity;
mod limits;
mod loaded;
mod markers;
mod ollama;
mod page_trial;
mod pull;
mod sampling;
mod stream;
mod transcribe;
mod trial;

use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use async_trait::async_trait;
use kalamu_core::{
    ApiKey, ModelIdentity, ModelLoad, ProcessOutput, ProcessRequest, Provider, ProviderError,
    ProviderId, Reach, RequestSetting, ServerRecord, StopSignal, Task, Tuning,
};
use reqwest::{Client, RequestBuilder};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::{Semaphore, SemaphorePermit};

use crate::analysis;
use crate::http::exchange;
use address::host_is;
use limits::Limits;

pub use address::{AddressError, checked_address, host_of, on_this_computer};
pub use decide_trial::{DecisionTrial, try_decision};
pub use discover::{DiscoverError, Found, FoundModel, Patience, discover};
pub use embed::{TEXTS_PER_CALL, embedders};
pub use embed_trial::{EmbeddingTrial, try_embedding};
pub use here::{OLLAMA_HERE, ollama_here, ollama_version_at};
pub use limits::{
    DEFAULT_ANSWER, DEFAULT_CONTEXT, MAX_SUGGESTED_CONTEXT, TRIAL_CONTEXT, longest_answer,
    suggested_limits,
};
pub use loaded::{KEEP_ALIVE, ServerState};
pub use pull::{PullError, ollama_models_folder, pull};
pub use trial::{TrialFailure, TrialReason, TrialResult, try_model};

/// How a server is spoken to, one type with the catalogue's stored entry.
pub use kalamu_core::Dialect;

/// A server as the shell hands it in, from the researcher's stored entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServerConfig {
    /// `own-<8 hex digits>`, made once and kept through renames and a changed address.
    pub id: ProviderId,
    /// The researcher's name for it, which every failure names.
    pub name: String,
    /// The address requests are written after: [`Found::address`], so for an OpenAI-style
    /// server with `/v1` where discovery found it there. Already [`checked_address`].
    pub address: String,
    pub dialect: Dialect,
    /// A key is saved for it, sent as `Authorization: Bearer` (a reverse proxy, a gateway).
    pub key: bool,
    /// Requests at the same time; at least 1.
    pub at_once: usize,
    pub models: Vec<ModelConfig>,
    /// *This address leads to another computer*: the researcher's word that an address on this
    /// computer (an SSH tunnel's end) leads to another one ([`Self::on_this_computer`]).
    #[serde(default)]
    pub another_computer: bool,
}

impl ServerConfig {
    /// Whether the server is on this computer, by the one rule
    /// (`kalamu_core::address::server_on_this_computer`): its address is, and the researcher has
    /// not said it leads to another computer.
    pub fn on_this_computer(&self) -> bool {
        kalamu_core::address::server_on_this_computer(&self.address, self.another_computer)
    }
}

/// A model of a server, as the researcher kept it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelConfig {
    pub id: String,
    /// *Reads up to*, in tokens: Ollama's `num_ctx`.
    pub context: u32,
}

/// Whether two Ollama model names refer to the same model, treating an omitted tag as `:latest`.
pub(super) fn same_model_name(a: &str, b: &str) -> bool {
    a.strip_suffix(":latest").unwrap_or(a) == b.strip_suffix(":latest").unwrap_or(b)
}

/// The providers for the servers the researcher added, sharing one HTTP client: the
/// registration line.
pub fn providers(client: Client, servers: &[ServerConfig]) -> Vec<Arc<dyn Provider>> {
    servers
        .iter()
        .map(|server| Arc::new(OwnServer::new(client.clone(), server.clone())) as Arc<dyn Provider>)
        .collect()
}

/// One server of the researcher's own, as a provider.
pub struct OwnServer {
    client: Client,
    config: ServerConfig,
    /// Its own limit on requests at the same time, so a request does not run out its time
    /// waiting in the server's queue.
    permits: Semaphore,
    /// A job's requests to a server on this computer keep the model loaded through the job's
    /// pauses ([`loaded`]); a trial's do not.
    pub(crate) keep_loaded: bool,
    /// The speech models found to answer in plain `json` only ([`transcribe`]).
    plain_json: Mutex<HashSet<String>>,
}

/// A lock, one poisoned by a panic taken as it is.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// How often a request waiting for its turn looks whether the job was stopped.
const STOP_CHECK: Duration = Duration::from_millis(200);

impl OwnServer {
    /// A server asked through `client`, or, for one on this computer, through a client that
    /// never goes through a proxy.
    pub fn new(client: Client, config: ServerConfig) -> Self {
        let client = address::client_for(&client, &config.address);
        let permits = Semaphore::new(config.at_once.max(1));
        Self {
            client,
            config,
            permits,
            keep_loaded: true,
            plain_json: Mutex::default(),
        }
    }

    pub fn config(&self) -> &ServerConfig {
        &self.config
    }

    fn base(&self) -> &str {
        self.config.address.trim_end_matches('/')
    }

    fn host(&self) -> String {
        host_of(&self.config.address)
    }

    /// The limits for `model`: its *Reads up to*, from the server's configuration and never
    /// from the piece, so that every request of a job reads in the same context; and the
    /// longest answer the engine asks for.
    pub(crate) fn limits(&self, model: &str, tuning: &Tuning) -> Limits {
        let context = self
            .config
            .models
            .iter()
            .find(|m| m.id == model)
            .map(|m| m.context)
            .filter(|c| *c > 0)
            .unwrap_or(DEFAULT_CONTEXT);
        let answer = tuning
            .max_output_tokens
            .filter(|a| *a > 0)
            .unwrap_or_else(|| longest_answer(context));
        Limits { context, answer }
    }

    fn settings(
        &self,
        task: Task,
        model: &str,
        limits: &Limits,
        tuning: &Tuning,
    ) -> Vec<RequestSetting> {
        if task == Task::QuickDecision {
            return Vec::new();
        }
        if task == Task::AudioTranscription {
            return match self.config.dialect {
                Dialect::OpenAi => transcribe::settings(self.plain_only(model)),
                Dialect::Ollama => Vec::new(),
            };
        }
        match self.config.dialect {
            Dialect::Ollama => ollama::settings(limits, tuning, self.keep_alive()),
            Dialect::OpenAi => chat::settings(limits),
        }
    }

    /// Waits for this server's turn, looking now and then whether the job was stopped.
    async fn turn(&self, stop: &StopSignal) -> Result<SemaphorePermit<'_>, ProviderError> {
        if let Ok(permit) = self.permits.try_acquire() {
            return Ok(permit);
        }
        loop {
            match tokio::time::timeout(STOP_CHECK, self.permits.acquire()).await {
                Ok(Ok(permit)) => return Ok(permit),
                Ok(Err(_)) => return Err(ProviderError::Interrupted),
                Err(_) if stop.is_stopped() => return Err(ProviderError::Interrupted),
                Err(_) => {}
            }
        }
    }

    fn authorised(&self, request: RequestBuilder, key: &ApiKey) -> RequestBuilder {
        if self.config.key && !key.expose().is_empty() {
            request.bearer_auth(key.expose())
        } else {
            request
        }
    }

    /// Sends a request and returns the JSON of a successful answer, every failure worded with
    /// the server's name.
    async fn send(
        &self,
        request: RequestBuilder,
        key: &ApiKey,
        model: Option<&str>,
    ) -> Result<Value, ProviderError> {
        let answer = exchange(self.authorised(request, key))
            .await
            .map_err(|e| self.unreachable(&e))?;
        if !answer.status.is_success() {
            return Err(self.refused(&answer, model));
        }
        serde_json::from_str(&answer.body).map_err(|e| {
            ProviderError::Other(format!(
                "{} answered with something other than JSON: {e}",
                self.config.name
            ))
        })
    }

    async fn ask(
        &self,
        key: &ApiKey,
        request: &ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        let fields = match request.task {
            Task::AudioTranscription => {
                return match self.config.dialect {
                    Dialect::OpenAi => {
                        let _turn = self.turn(request.stop).await?;
                        self.transcribe(key, request).await
                    }
                    Dialect::Ollama => Err(ProviderError::Unsupported(format!(
                        "{} does not transcribe recordings (Ollama has no transcription endpoint)",
                        self.config.name
                    ))),
                };
            }
            // Through System One, which llama.cpp's server and Ollama answer alike.
            Task::QuickDecision => {
                let _turn = self.turn(request.stop).await?;
                return self.decide(key, request).await;
            }
            Task::TextExtraction => None,
            Task::Analysis | Task::Contents | Task::TextCorrection | Task::Translation => {
                Some(analysis::fields(request)?)
            }
        };
        let limits = self.limits(request.model, request.tuning);
        let name = self.config.name.as_str();
        let output = match self.config.dialect {
            Dialect::Ollama => {
                let mut body = ollama::body(request, fields, &limits, name, self.keep_alive())?;
                sampling::apply(&mut body, Dialect::Ollama, request.options);
                let _turn = self.turn(request.stop).await?;
                self.chat_streamed(&body, key, request).await?
            }
            Dialect::OpenAi => {
                let openrouter = host_is(&self.config.address, "openrouter.ai");
                let mut sent = chat::body(request, fields, &limits, openrouter, name)?;
                sampling::apply(&mut sent.body, Dialect::OpenAi, request.options);
                let _turn = self.turn(request.stop).await?;
                let url = format!("{}/chat/completions", self.base());
                let response = self
                    .send(
                        self.client.post(url).json(&sent.body),
                        key,
                        Some(request.model),
                    )
                    .await?;
                chat::parse(
                    &response,
                    name,
                    sent.text_chars,
                    request.options.page_blocks,
                )?
            }
        };
        match fields {
            Some(fields) => analysis::finish(output, fields),
            None if request.options.page_blocks => Ok(blocks::placed(output)),
            None => Ok(output),
        }
    }
}

/// The answer without the thinking some models write before it even when told not to think:
/// a leading `<think>…</think>` block, or reasoning that opens with no tag and ends at a lone
/// `</think>` (qwen3 on Ollama under `think: false`). An unclosed leading block is all
/// thinking, and leaves nothing; a block written after the start of the answer is kept.
pub(crate) fn without_thinking(text: &str) -> &str {
    const OPEN: &str = "<think>";
    const CLOSE: &str = "</think>";
    if let Some(rest) = text.trim_start().strip_prefix(OPEN) {
        return match rest.find(CLOSE) {
            Some(end) => rest[end + CLOSE.len()..].trim_start(),
            None => "",
        };
    }
    match text.find(CLOSE) {
        Some(end) if !text[..end].contains(OPEN) => text[end + CLOSE.len()..].trim_start(),
        _ => text,
    }
}

/// What kind of input a request carries, for the two ways of speaking.
pub(crate) enum Input {
    Text,
    Image,
}

pub(crate) fn input_kind(request: &ProcessRequest<'_>, name: &str) -> Result<Input, ProviderError> {
    match request.input.mime.as_str() {
        "text/plain" => Ok(Input::Text),
        mime if mime.starts_with("image/") => Ok(Input::Image),
        mime => Err(ProviderError::Unsupported(format!(
            "{name} is not sent files of type {mime}"
        ))),
    }
}

#[async_trait]
impl Provider for OwnServer {
    fn id(&self) -> ProviderId {
        self.config.id.clone()
    }

    fn needs_key(&self) -> bool {
        self.config.key
    }

    fn reach(&self) -> Reach {
        // The one rule, never the address alone: a tunnel's `localhost` the researcher said
        // leads to another computer is the network, for consent and a kept project alike.
        if self.config.on_this_computer() {
            Reach::ThisComputer
        } else {
            Reach::Network
        }
    }

    fn server(&self) -> Option<ServerRecord> {
        Some(ServerRecord {
            name: self.config.name.clone(),
            address: self.config.address.clone(),
        })
    }

    async fn identity(&self, key: &ApiKey, model: &str) -> Option<ModelIdentity> {
        self.identity_of(key, model).await
    }

    async fn loaded(&self, key: &ApiKey) -> Option<Vec<ModelLoad>> {
        self.loaded_now(key).await
    }

    /// Such a server loads a model in memory for its requests and, short of memory, unloads
    /// another to make room: Ollama, llama.cpp's server, LM Studio. A job's pieces are sent to
    /// it model by model.
    fn changing_model_is_costly(&self) -> bool {
        true
    }

    /// Every type such a server may read; each model's catalogue entry, written from its trial,
    /// narrows it.
    fn accepted_inputs(&self, task: Task) -> &'static [&'static str] {
        match task {
            Task::AudioTranscription => match self.config.dialect {
                Dialect::OpenAi => &transcribe::AUDIO_INPUTS,
                Dialect::Ollama => &[],
            },
            Task::QuickDecision => &decide::INPUTS,
            Task::TextExtraction
            | Task::Analysis
            | Task::Contents
            | Task::TextCorrection
            | Task::Translation => &["text/plain", "image/png", "image/jpeg"],
        }
    }

    fn request_settings(&self, task: Task, model: &str, tuning: &Tuning) -> Vec<RequestSetting> {
        self.settings(task, model, &self.limits(model, tuning), tuning)
    }

    /// The settings, and for a picture the largest side the engine made it fit
    /// (`image_max_side`, the model's catalogue entry), so provenance says what was sent.
    fn sent_settings(&self, request: &ProcessRequest<'_>, _batched: bool) -> Vec<RequestSetting> {
        let mut settings = self.request_settings(request.task, request.model, request.tuning);
        if let (Some(side), true) = (
            request.tuning.image_max_side,
            request.input.mime.starts_with("image/"),
        ) {
            settings.push(RequestSetting::new("image_max_side", side));
        }
        if request.task == Task::QuickDecision {
            settings.extend(decide::settings(&request.input.mime));
        }
        // The temperature sent, or left to the server, and the seed never sent ([`sampling`]).
        if !matches!(request.task, Task::AudioTranscription | Task::QuickDecision) {
            settings.extend(sampling::recorded(self.config.dialect, request.options));
        }
        settings
    }

    async fn process(
        &self,
        key: &ApiKey,
        request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        self.ask(key, &request).await
    }

    async fn list_models(&self, key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        let (path, list) = match self.config.dialect {
            Dialect::Ollama => ("api/tags", "/models"),
            Dialect::OpenAi => ("models", "/data"),
        };
        let url = format!("{}/{path}", self.base());
        let response = self.send(self.client.get(url), key, None).await?;
        let key = match self.config.dialect {
            Dialect::Ollama => "name",
            Dialect::OpenAi => "id",
        };
        Ok(response
            .pointer(list)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|m| m.get(key).and_then(Value::as_str))
            .map(str::to_string)
            .collect())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn thinking_is_kept_out_of_the_answer() {
        assert_eq!(without_thinking("<think>Hmm.</think>\n\n4729"), "4729");
        assert_eq!(without_thinking("  <think>a</think>b"), "b");
        assert_eq!(without_thinking("<think>never closed"), "");
        assert_eq!(
            without_thinking("4729 <think>x</think>"),
            "4729 <think>x</think>"
        );
        // Reasoning with no opening tag, ended by a lone closing one, as qwen3 writes it
        // under `think: false`.
        assert_eq!(
            without_thinking("We need five words.\n Final answer: \"Hello\"\n</think>\n\nHello"),
            "Hello"
        );
        assert_eq!(without_thinking("All thinking.\n</think>"), "");
        assert_eq!(without_thinking("Bamako, 1957"), "Bamako, 1957");
    }

    #[test]
    fn overflow_is_read_in_each_server_s_words() {
        for words in [
            "the prompt is longer than the context length",
            // Ollama 0.40.21, as recorded.
            "the prompt is longer than the context length currently available to the model; \
             shorten the prompt, adjust the context length in settings, or use a model with a \
             longer context length",
            "the request exceeds the available context size, try increasing it",
            "This model's maximum context length is 8192 tokens. However, you requested 9000",
        ] {
            assert!(failure::overflows(&words.to_lowercase()), "{words}");
        }
        assert!(!failure::overflows("model 'x' not found"));
    }

    #[test]
    fn openrouter_is_known_by_its_host_alone() {
        assert!(host_is("https://openrouter.ai/api/v1", "openrouter.ai"));
        assert!(host_is("https://eu.openrouter.ai/api/v1", "openrouter.ai"));
        assert!(!host_is("https://notopenrouter.ai/v1", "openrouter.ai"));
        assert!(!host_is("http://localhost:8000/v1", "openrouter.ai"));
    }
}
