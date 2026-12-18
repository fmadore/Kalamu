use std::collections::BTreeMap;
use std::fmt;
use std::time::Duration;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use ts_rs::TS;

pub use crate::stop::StopSignal;
use crate::{
    AnalysisSchema, BatchContext, BatchLimits, BatchProgress, CutReason, FailureReason,
    LanguageChoice, PieceRef, ProcessOutput, ProviderId, SetupOptions, Task, Usage,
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
    pub bytes: Vec<u8>,
    /// File name to give the provider where it asks for one.
    pub file_name: String,
}

/// What a request asks of the model beyond the prompt, per model: how much to think, how long
/// its answer may be, and what the model is where that shapes the request. The engine fills it
/// from the catalogue and the set-up, so a provider never decides by a model's name. A provider
/// falls back to its own setting where a field is `None` for a model the catalogue lacks, and
/// such a model has none of the abilities below.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Tuning {
    /// The reasoning level, in the provider's words; `None` for a model that does not reason.
    pub reasoning: Option<String>,
    /// The model's output limit; `None` when its provider documents none.
    pub max_output_tokens: Option<u32>,
    /// A refusal may be answered again by another of the provider's models, on the provider's
    /// side (Claude's server-side fallback): the catalogue's `refusal_fallback`.
    #[serde(default)]
    pub refusal_fallback: bool,
    /// Labels who speaks, which a provider may ask for in a response format of its own (OpenAI's
    /// diarizing model): the catalogue's `speakers`.
    #[serde(default)]
    pub speakers: bool,
    /// Takes no instructions: a dedicated OCR or speech-to-text model, to which a provider may
    /// send the input alone (Gemini's speech-to-text request). The catalogue's `accepts_prompt`
    /// turned round, so that a model the catalogue lacks is sent the ordinary request.
    #[serde(default)]
    pub no_prompt: bool,
    /// How finely a page sent as a picture is read, in the provider's words (OpenAI's
    /// `original`): the catalogue's `image_detail`; for a decision model, the resolution the
    /// set-up settled ([`crate::SetupOptions::resolution`]), else its default. `None`: the
    /// provider's own setting.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub image_detail: Option<String>,
    /// Its API is told only languages with a two-letter ISO 639-1 code, and those of
    /// [`Self::language_codes`]: the catalogue's `two_letter_codes`.
    #[serde(default)]
    pub two_letter_codes: bool,
    /// The longer codes such a model's API is documented to take as well (`yue`, `zh-tw`): the
    /// catalogue's `language_codes`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub language_codes: Vec<String>,
    /// The value of `think` a server of the researcher's own is sent for a model without
    /// reasoning levels (one tried before they were read): `false` for a model its server says
    /// thinks and takes `false`; `None`, nothing sent, for one that does not think or cannot be
    /// told not to. The catalogue's `think`, written from what the server said. A model with
    /// levels is sent the one in [`Self::reasoning`] instead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub think: Option<bool>,
    /// The server takes the reasoning level's own name as `think` (`low`, `medium`, `high`);
    /// otherwise `none` is sent as `false` and any other level as `true`. The catalogue's
    /// `think_levels`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub think_levels: bool,
    /// The longest side, in pixels, of a picture the model is sent: the engine makes a page
    /// smaller to fit before it is sent, and the provider records it. The catalogue's
    /// `image_max_side`; `None`, the picture as prepared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub image_max_side: Option<u32>,
    /// Opt out of automatic prompt-cache writes (`cacheControl.mode = "OFF"` on Gemini 4), so
    /// single-turn requests with unique pages or documents are billed at the base input rate
    /// rather than 1.25×: the catalogue's `disable_cache_writes`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub disable_cache_writes: bool,
}

impl Tuning {
    /// Whether the model's API may be told the language `code`: any code, unless it takes only
    /// two-letter codes and those the catalogue lists.
    pub fn takes_language(&self, code: &str) -> bool {
        !self.two_letter_codes
            || code.len() == 2
            || self
                .language_codes
                .iter()
                .any(|c| c.eq_ignore_ascii_case(code))
    }
}

/// Everything a provider needs for one call.
#[derive(Debug)]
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

/// Why a call failed, sorted by what the engine should do about it.
#[derive(Debug, Clone, Error, PartialEq)]
pub enum ProviderError {
    #[error("The API key was rejected: {0}")]
    Auth(String),
    /// Out of credit or over a daily quota: retrying the next piece will fail too.
    #[error("The provider account has no credit or quota left: {0}")]
    QuotaExhausted(String),
    #[error("The provider's rate limit was reached: {message}")]
    RateLimited {
        retry_after: Option<Duration>,
        message: String,
    },
    #[error("Temporary problem reaching the provider: {0}")]
    Transient(String),
    /// No connection could be made: the request never reached the provider, so nothing was
    /// billed. Several in a row pause the job until a request passes again.
    #[error("The provider could not be reached: {0}")]
    Unreachable(String),
    /// A proxy or a firewall between this computer and the provider answered in its place: the
    /// key was not checked, and every further call would be stopped the same way.
    #[error("{0}")]
    Proxy(String),
    /// A filter or the model declined. `usage` is what the provider reported consuming before
    /// it stopped, when it did, which the engine adds to the job's cost.
    #[error("The provider refused to return this text: {reason}")]
    Blocked {
        reason: String,
        usage: Option<Usage>,
    },
    #[error("The provider rejected the request: {0}")]
    InvalidRequest(String),
    #[error("Not supported: {0}")]
    Unsupported(String),
    #[error("Unexpected response from the provider: {0}")]
    Other(String),
    /// An analysis answer that breaks its schema; another try usually gives a good one. The
    /// provider billed it all the same: `usage` is what it consumed, which the engine adds to
    /// the job's cost.
    #[error("The answer did not fit the analysis: {reason}")]
    InvalidAnswer { reason: String, usage: Usage },
    /// A structured answer the model stopped writing before its end, so it cannot be read: at
    /// its output limit, or stopped by a filter or for another reason the provider gave.
    /// Asking again would stop at the same place and be billed again; `usage` is what this one
    /// consumed, which the engine adds to the job's cost. Also any answer Kalamu stopped for
    /// repeating itself ([`CutReason::Repetition`]), a page's included: nothing of it is kept,
    /// and the researcher reads it again by hand, rather than the engine at once.
    #[error("{}", cut_off_message(*reason))]
    CutOff { usage: Usage, reason: CutReason },
    /// An offline engine whose model has not been downloaded.
    #[error("Not installed: {0}")]
    NotInstalled(String),
    /// A model its provider no longer serves, asked for a piece Kalamu no longer keeps the
    /// earlier answer of (a comparison's set-up copied from finished work, its results cleared
    /// since): nothing is sent, and the piece fails saying so. The field is the model's name.
    #[error(
        "{0} is no longer served by its provider, and its earlier answer for this part is no \
         longer kept, so it cannot be read again"
    )]
    Retired(String),
    /// Stopped part-way because the job was paused or cancelled; the piece is done again later.
    #[error("Stopped before the end")]
    Interrupted,
    /// An offline engine ran short of memory, most often the graphics processor's (Metal's
    /// `kIOGPUCommandBufferCallbackErrorOutOfMemory`, Vulkan's `ErrorOutOfDeviceMemory`). The
    /// field is the engine's own line, for the log; the researcher reads what to do (#380).
    #[error(
        "The computer ran short of memory, or of graphics memory, for the offline model. Close \
         other apps, then click Retry failed pages"
    )]
    OutOfMemory(String),
}

/// What [`ProviderError::CutOff`] says, by why the answer stopped.
fn cut_off_message(reason: CutReason) -> &'static str {
    match reason {
        CutReason::Limit => {
            "The answer stopped at the model's output limit before it was complete: send fewer \
             pages in each call, ask for fewer or shorter fields, or choose a model that can \
             write a longer answer"
        }
        CutReason::Filter => {
            "The provider's filter stopped the answer before it was complete, so it cannot be \
             read: the provider will not write about something in this text; try another model \
             or provider"
        }
        CutReason::Other => {
            "The provider stopped the answer before it was complete, for a reason other than \
             the output limit, so it cannot be read: try again later, or choose another model"
        }
        CutReason::Repetition => {
            "The model wrote the same words over and over, so Kalamu stopped its answer before \
             the longest answer and kept nothing of it: try another model, or turn or crop the \
             page so that it is easier to read, then click Retry failed pages"
        }
    }
}

impl ProviderError {
    /// A stable id the interface translates (`provider.rate_limited`…).
    pub fn code(&self) -> &'static str {
        match self {
            Self::Auth(_) => "provider.auth",
            Self::QuotaExhausted(_) => "provider.quota",
            Self::RateLimited { .. } => "provider.rate_limited",
            Self::Transient(_) => "provider.transient",
            Self::Unreachable(_) => "provider.unreachable",
            Self::Proxy(_) => "provider.proxy",
            Self::Blocked { .. } => "provider.blocked",
            Self::InvalidRequest(_) => "provider.invalid_request",
            Self::Unsupported(_) => "provider.unsupported",
            Self::Other(_) => "provider.other",
            Self::InvalidAnswer { .. } => "provider.invalid_answer",
            Self::CutOff { reason, .. } => match reason {
                CutReason::Limit => "provider.cut_off",
                CutReason::Filter => "provider.cut_off_filter",
                CutReason::Other => "provider.cut_off_other",
                CutReason::Repetition => "provider.cut_off_repetition",
            },
            Self::NotInstalled(_) => "provider.not_installed",
            Self::Retired(_) => "provider.retired_unkept",
            Self::Interrupted => "provider.interrupted",
            Self::OutOfMemory(_) => "provider.out_of_memory",
        }
    }

    /// The failure as the interface words it: [`Self::code`], with the technical part the
    /// provider gave (its message, a reason) as the detail, never Kalamu's own English sentence.
    /// An offline engine's line for the log stays out; a model no longer served is named.
    pub fn reason(&self) -> FailureReason {
        let detail = match self {
            Self::Auth(s)
            | Self::QuotaExhausted(s)
            | Self::Transient(s)
            | Self::Unreachable(s)
            | Self::InvalidRequest(s)
            | Self::Unsupported(s)
            | Self::Other(s)
            | Self::NotInstalled(s) => Some(s.as_str()),
            Self::RateLimited { message, .. } => Some(message.as_str()),
            Self::Blocked { reason, .. } | Self::InvalidAnswer { reason, .. } => {
                Some(reason.as_str())
            }
            // A whole sentence in English, naming the provider: the id's sentence says it.
            Self::Proxy(_)
            | Self::CutOff { .. }
            | Self::Retired(_)
            | Self::Interrupted
            | Self::OutOfMemory(_) => None,
        };
        let params = match self {
            Self::Retired(model) => Some(BTreeMap::from([("model".to_string(), model.clone())])),
            _ => None,
        };
        FailureReason {
            id: self.code().to_string(),
            detail: detail
                .map(str::trim)
                .filter(|d| !d.is_empty())
                .map(str::to_string),
            params,
        }
    }

    /// Worth trying again after a delay.
    pub fn is_retryable(&self) -> bool {
        matches!(
            self,
            Self::RateLimited { .. }
                | Self::Transient(_)
                | Self::Unreachable(_)
                | Self::InvalidAnswer { .. }
        )
    }

    /// What a failed call was billed for: an answer the provider wrote but the engine could
    /// not keep, or one a filter stopped after the provider counted its tokens. Other failures
    /// were refused before the model answered.
    pub fn billed(&self) -> Option<&Usage> {
        match self {
            Self::InvalidAnswer { usage, .. } | Self::CutOff { usage, .. } => Some(usage),
            Self::Blocked { usage, .. } => usage.as_ref(),
            _ => None,
        }
    }

    /// What a failed call was billed for, to mark it as billed at a batch's price.
    pub fn billed_mut(&mut self) -> Option<&mut Usage> {
        match self {
            Self::InvalidAnswer { usage, .. } | Self::CutOff { usage, .. } => Some(usage),
            Self::Blocked { usage, .. } => usage.as_mut(),
            _ => None,
        }
    }

    /// A refusal with nothing reported consumed.
    pub fn blocked(reason: impl Into<String>) -> Self {
        Self::Blocked {
            reason: reason.into(),
            usage: None,
        }
    }

    /// The failure will not change on retry and affects every piece (stop the job).
    pub fn is_fatal_for_job(&self) -> bool {
        matches!(
            self,
            Self::Auth(_) | Self::QuotaExhausted(_) | Self::NotInstalled(_) | Self::Proxy(_)
        )
    }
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
    /// code that builds the request, so the record cannot claim what was not sent.
    fn sent_settings(&self, request: &ProcessRequest<'_>, batched: bool) -> Vec<RequestSetting> {
        let _ = batched;
        self.request_settings(request.task, request.model, request.tuning)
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

    /// Whether `model` can take `task` through the provider's batch service (economy mode).
    /// Providers without one, and offline engines, keep the default.
    fn batches(&self, task: Task, model: &str) -> bool {
        let _ = (task, model);
        false
    }

    /// How much one batch may carry; the engine splits larger sets into several batches.
    fn batch_limits(&self) -> BatchLimits {
        BatchLimits::default()
    }

    /// Sends prepared pieces as one batch, each under its id, and returns the provider's batch
    /// id. Every request shares the task, model and prompt of one set-up.
    async fn submit_batch(
        &self,
        key: &ApiKey,
        requests: &[(String, ProcessRequest<'_>)],
    ) -> Result<String, ProviderError> {
        let _ = (key, requests);
        Err(ProviderError::Unsupported("batches".into()))
    }

    /// Uploads a batch's requests as a file first, where the provider takes them so (for a
    /// batch too large to send in one request, or one whose requests name files uploaded
    /// before them), and returns the requests file's id; `None`, the default, when the batch
    /// goes with [`Provider::submit_batch`]. Every file uploaded, the requests file and any it
    /// names, is told to `log` as soon as it exists and before the next is uploaded, so a
    /// batch refused or stopped, or a file whose deletion fails, still has it deleted later.
    /// The batch is then made with [`Provider::submit_uploaded_batch`].
    async fn upload_batch(
        &self,
        key: &ApiKey,
        requests: &[(String, ProcessRequest<'_>)],
        log: &dyn crate::UploadLog,
    ) -> Result<Option<String>, ProviderError> {
        let _ = (key, requests, log);
        Ok(None)
    }

    /// Makes a batch from the file [`Provider::upload_batch`] uploaded for these requests, and
    /// returns the provider's batch id. Never uploads again.
    async fn submit_uploaded_batch(
        &self,
        key: &ApiKey,
        file: &str,
        requests: &[(String, ProcessRequest<'_>)],
    ) -> Result<String, ProviderError> {
        let _ = (key, file, requests);
        Err(ProviderError::Unsupported(
            "batches made from a file".into(),
        ))
    }

    /// Where a batch stands; once it has ended, its answers, read as [`Provider::process`]
    /// reads one. `ids` are the items' ids in the order they were sent.
    async fn poll_batch(
        &self,
        key: &ApiKey,
        batch_id: &str,
        context: BatchContext<'_>,
        ids: &[String],
    ) -> Result<BatchProgress, ProviderError> {
        let _ = (key, batch_id, context, ids);
        Err(ProviderError::Unsupported("batches".into()))
    }

    /// Asks the provider to stop a batch. Answers already written may still be billed.
    async fn cancel_batch(&self, key: &ApiKey, batch_id: &str) -> Result<(), ProviderError> {
        let _ = (key, batch_id);
        Err(ProviderError::Unsupported("batches".into()))
    }

    /// The files an ended batch left in the account's storage (the requests uploaded or kept,
    /// the answers, the errors), by the ids the provider gives for them, for
    /// [`Provider::delete_batch_file`]. Read from the batch itself, by its id: never a listing
    /// of the account's storage, so only what that batch made is named. Where the provider keeps
    /// the batch itself, with its requests and answers, until it is deleted (Claude's, and
    /// Gemini's beside its files), the batch is what is named, by its own id. `None` while the batch can still change (running,
    /// being cancelled), to ask again later; none for a batch the provider no longer knows.
    /// Providers whose batches leave nothing to delete keep the default, which names none.
    async fn batch_files(
        &self,
        key: &ApiKey,
        batch_id: &str,
    ) -> Result<Option<Vec<String>>, ProviderError> {
        let _ = (key, batch_id);
        Ok(Some(Vec::new()))
    }

    /// Deletes one file (or batch) named by [`Provider::batch_files`]. One already gone counts
    /// as deleted.
    async fn delete_batch_file(&self, key: &ApiKey, file_id: &str) -> Result<(), ProviderError> {
        let _ = (key, file_id);
        Err(ProviderError::Unsupported("deleting batch files".into()))
    }
}
