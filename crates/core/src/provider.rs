use std::fmt;
use std::sync::Arc;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

mod batching;
mod error;
mod tuning;

pub use batching::Batching;
pub use error::ProviderError;
pub use tuning::Tuning;

pub use crate::stop::StopSignal;
use crate::{
    AnalysisSchema, LanguageChoice, PieceRef, ProcessOutput, ProviderId, SetupOptions,
    StoredResult, Task,
};

/// An API key, kept out of `Debug` output and logs.
#[derive(Clone)]
pub struct ApiKey(String);

impl ApiKey {
    pub fn new(key: impl Into<String>) -> Self {
        Self(key.into())
    }

    /// The key itself, for the one request header that needs it.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for ApiKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApiKey(***)")
    }
}

/// Raw 16-bit little-endian PCM, 16 kHz, one channel: what offline speech engines read.
pub const PCM_16K_MONO: &str = "audio/x-pcm-s16le-16k";

/// A setting a provider sends with every request for a task and model, as a pipeline's record
/// reports it. `name` is the API parameter's path in the request (`output_config.effort`), so a
/// provider's tests can check that the request really carries `value`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RequestSetting {
    pub name: String,
    pub value: String,
}

impl RequestSetting {
    pub fn new(name: &str, value: impl ToString) -> Self {
        Self {
            name: name.to_string(),
            value: value.to_string(),
        }
    }
}

/// One piece converted to a form the provider accepts.
#[derive(Debug, Clone)]
pub struct PreparedInput {
    pub piece: PieceRef,
    /// `application/pdf`, `image/png`, `audio/mpeg`…
    pub mime: String,
    /// The piece's bytes, shared: an input cloned for a retry, a batch or a second set-up
    /// counts a reference and never copies a page or a recording. Made from a `Vec<u8>` with
    /// `.into()`.
    pub bytes: Arc<[u8]>,
    /// File name to give the provider where it asks for one.
    pub file_name: String,
}

/// Everything a provider needs for one call.
#[derive(Debug, Clone, Copy)]
pub struct ProcessRequest<'a> {
    pub task: Task,
    pub model: &'a str,
    /// Instructions, sent as the system prompt where the provider has one.
    pub prompt: &'a str,
    /// The per-piece request sent alongside the input.
    pub user_prompt: &'a str,
    pub input: &'a PreparedInput,
    pub languages: &'a LanguageChoice,
    pub options: &'a SetupOptions,
    pub tuning: &'a Tuning,
    /// For an analysis, the fields the answer must have.
    pub analysis: Option<&'a AnalysisSchema>,
    /// For a quick decision, the questions to answer; `None` for every other task.
    pub questions: Option<&'a crate::QuestionSet>,
    pub stop: &'a StopSignal,
}

/// Where what a provider is sent ends up. It decides consent, what provenance calls the engine
/// and whether a project that never leaves the computer may use the provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Reach {
    /// Nothing leaves this computer: an engine inside Kalamu, or a server of the researcher's
    /// own at a local address.
    ThisComputer,
    /// A company's service, under the researcher's account and key.
    Cloud,
    /// A server of the researcher's own at another address: the files leave this computer for
    /// a machine someone runs.
    Network,
}

/// A server of the researcher's own, as provenance records it: the name the researcher gave it
/// and its address, as they stood when the piece was read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ServerRecord {
    pub name: String,
    pub address: String,
}

/// How a server of the researcher's own is spoken to: Ollama at its own address (`/api/chat`),
/// never its `/v1`, which cannot refuse a cut; or the OpenAI-style Chat Completions most other
/// servers speak, at the address discovery settled. One type for the researcher's stored entry
/// (`servers.json`, `"ollama"` or `"open_ai"`) and for the provider that speaks to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Dialect {
    Ollama,
    OpenAi,
}

/// A cloud provider or offline engine. The engine only knows providers through this trait and
/// never matches on a provider's name.
#[async_trait]
pub trait Provider: Send + Sync {
    fn id(&self) -> ProviderId;

    /// Cloud providers need an API key; offline engines do not.
    fn needs_key(&self) -> bool {
        true
    }

    /// Where what this provider is sent ends up. A provider that needs a key is a company's
    /// service and one that needs none runs inside Kalamu, unless it says otherwise: a server of
    /// the researcher's own answers by its address, with or without a key.
    fn reach(&self) -> Reach {
        if self.needs_key() {
            Reach::Cloud
        } else {
            Reach::ThisComputer
        }
    }

    /// The server of the researcher's own this provider is, for provenance. `None` for a
    /// company's service and for an engine inside Kalamu.
    fn server(&self) -> Option<ServerRecord> {
        None
    }

    /// What the provider can say of the exact model it serves as `model`: asked once at a job's
    /// start and at each resume, recorded with each result read in that run, and its digest
    /// part of what the cache serves ([`crate::identity`]). `None` by default: a company's
    /// service names its versions in its answers (`model_version`), and an engine inside Kalamu
    /// in its own.
    async fn identity(&self, key: &ApiKey, model: &str) -> Option<crate::ModelIdentity> {
        let _ = (key, model);
        None
    }

    /// The models the provider's server holds in memory now, and how each runs there
    /// ([`crate::ModelLoad`]: its size, the share of it in the graphics memory, its context,
    /// when it will be unloaded), asked after a model's first answer of a run (#375). `None` by
    /// default, and wherever the server cannot be asked: a company's service and an engine
    /// inside Kalamu say nothing of it.
    async fn loaded(&self, key: &ApiKey) -> Option<Vec<crate::ModelLoad>> {
        let _ = key;
        None
    }

    /// Whether changing from one model to another is costly here, as on a server that holds
    /// one model at a time in memory and loads the next in its place (gigabytes read from the
    /// disk): the engine then sends a job's pieces for this provider model by model rather
    /// than alternating between its set-ups (#375). `false` by default: a company's service
    /// serves every model at once.
    fn changing_model_is_costly(&self) -> bool {
        false
    }

    /// Whether `model` can run now on the job's `languages`: an offline engine checks that its
    /// model and language data were downloaded and that this processor can run it, before the
    /// job starts.
    fn check_ready(&self, model: &str, languages: &LanguageChoice) -> Result<(), ProviderError> {
        let _ = (model, languages);
        Ok(())
    }

    /// Like [`Self::check_ready`], also checking optional per-set-up requirements (for example,
    /// that the offline speaker-labelling models are downloaded when `options.diarize` is set).
    fn check_ready_with_options(
        &self,
        model: &str,
        languages: &LanguageChoice,
        _options: &SetupOptions,
    ) -> Result<(), ProviderError> {
        self.check_ready(model, languages)
    }

    /// MIME types this provider accepts for a task, in order of preference. Media preparation
    /// converts each piece into the first one it can produce.
    fn accepted_inputs(&self, task: Task) -> &'static [&'static str];

    /// MIME types this provider accepts for a task with `tuning`, in order of preference.
    /// Defaults to [`Self::accepted_inputs`]; a provider whose models take different formats for
    /// the same task (Mistral's `/v1/ocr` takes PDFs directly while its multimodal chat models
    /// read rendered page images for text extraction rather than Document QnA's OCR text)
    /// overrides it.
    fn accepted_inputs_for(&self, task: Task, tuning: &Tuning) -> &'static [&'static str] {
        let _ = tuning;
        self.accepted_inputs(task)
    }

    /// The settings sent with a request for `task` and `model` with `tuning` (reasoning effort,
    /// output limit, media resolution) when it reads a page, for the record of a pipeline.
    /// Neither the prompt nor the researcher's own options, which the record states apart.
    fn request_settings(&self, task: Task, model: &str, tuning: &Tuning) -> Vec<RequestSetting> {
        let _ = (task, model, tuning);
        Vec::new()
    }

    /// The settings `request` itself carries, as provenance records them: they may depend on
    /// what it sends (a text, a page, a video) and on whether it goes through the batch service
    /// (`batched`). A provider whose settings vary overrides this, deciding them with the same
    /// code that builds the request, so the record cannot claim what was not sent. A piece's are
    /// asked once it is answered: a server of the researcher's own that refused a format was
    /// sent another within the call.
    fn sent_settings(&self, request: &ProcessRequest<'_>, batched: bool) -> Vec<RequestSetting> {
        let _ = batched;
        self.request_settings(request.task, request.model, request.tuning)
    }

    /// Whether `earlier`, an answer kept from an earlier version of Kalamu, lacks something this
    /// provider would give to the same request now, as its record and its text show. Another job
    /// that makes the request then has it answered again, under a key of its own
    /// ([`crate::CacheKey::renewed`]); the jobs that hold the earlier answer keep it. Never, by
    /// default.
    fn gives_more_now(&self, earlier: &StoredResult) -> bool {
        let _ = earlier;
        false
    }

    async fn process(
        &self,
        key: &ApiKey,
        request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError>;

    /// Like [`Self::process`], reporting intermediate preview text while a long local piece runs
    /// (for example, after each two-minute window of an offline audio transcription). Providers
    /// that answer in one call keep this default.
    async fn process_with_progress(
        &self,
        key: &ApiKey,
        request: ProcessRequest<'_>,
        _on_preview: Option<std::sync::Arc<dyn Fn(String) + Send + Sync>>,
    ) -> Result<ProcessOutput, ProviderError> {
        self.process(key, request).await
    }

    /// Model ids the key can use, for discovering models not yet in the catalogue. Also used to
    /// check that a key works.
    async fn list_models(&self, key: &ApiKey) -> Result<Vec<String>, ProviderError>;

    /// The provider's batch service (economy mode), where it has one: `None`, the default, for
    /// a provider without one and for an offline engine.
    fn batching(&self) -> Option<&dyn Batching> {
        None
    }
}

impl dyn Provider + '_ {
    /// Whether `model` can take `task` through the provider's batch service.
    pub fn batches(&self, task: Task, model: &str) -> bool {
        self.batching().is_some_and(|b| b.batches(task, model))
    }
}
