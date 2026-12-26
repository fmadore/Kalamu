//! Offline language models on this computer, for analyses, tables of contents, corrections and
//! translations: a curated, RAM-tiered ladder of vision-language models (Gemma 4 E2B, E4B, 12B,
//! 26B-A4B, 31B dense and Qwen 4 35B-A3B under Apache 2.0, plus Mistral 5 Nano 95B-A7B under the
//! Mistral 5 Ecosystem Open-Weight License) that read texts and page images, and one for African
//! languages that reads texts only (AfriqueQwen 8B, CC BY 4.0). They answer in structured JSON
//! fields, with nothing sent anywhere and no key (#543).
//!
//! They run warm inside Kalamu's loopback `llama-server` (`llama_server/`), shared with the OCR
//! and embedding engines through [`LlamaHost`] so one run uses the computer at a time. The server
//! loads a model and its multimodal projector once per job, answers both texts and page images
//! over `POST /v1/chat/completions` with strict JSON schema decoding and greedy sampling
//! (`temperature: 0`), unloads after [`IDLE_UNLOAD`] (3 minutes) of inactivity or when its model
//! is removed in Settings, and falls back to the processor if Vulkan fails.
//!
//! The same provider also answers quick decisions on this computer with a decision model run in
//! `llama-server` (`decide/`), once the shell gives it the decision models' folder
//! ([`LocalLlm::with_decisions`]): the catalogue lists them under this provider.

mod command;
mod models;

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use kalamu_core::{
    ApiKey, LanguageChoice, ModelIdentity, ProcessOutput, ProcessRequest, Provider, ProviderError,
    ProviderId, RequestSetting, Task, Tuning, structured,
};

use serde_json::Value;

use crate::cpu::{self, threads};
use crate::decide::{self, Decider};
use crate::device::Placement;
use crate::host::{LlamaHost, Work, fingerprint};
use crate::llama::{RunError, SILENCE, page_image};
use crate::llama_server::{
    Server, Wanted, Warm, off_the_runtime, same_device, take_turn, version_of,
};
use crate::models::{ModelFile, ModelManager};

use command::{chat_body, is_context_overflow, parse_reply, server_arguments};
pub use models::{LICENCE_NAME, LICENCE_URL, LLM, LLM_MODELS, has_non_free_licence};
use models::{RECIPES, Recipe, recipe};

pub const LLM_ID: &str = "local-llm";

/// The most an answer may run to, matching `max_output_tokens` in `catalog.json`.
const MAX_TOKENS: u32 = 8192;
/// Below this an analysis's fields with their reasons would not fit.
const MIN_TOKENS: u32 = 512;
/// Read in batches this large: fewer passes over a long text.
pub(super) const BATCH: u32 = 2048;
/// How long `llama-server` may take to load up to ~38 GB weights from disk.
const START_LIMIT: Duration = SILENCE;

/// The output limit for a request: the catalogue's, as the engine passes it, within the room the
/// context leaves.
fn output_limit(tuning: &Tuning) -> u32 {
    tuning
        .max_output_tokens
        .map_or(MAX_TOKENS, |n| n.clamp(MIN_TOKENS, MAX_TOKENS))
}

/// The most characters of text sent: what fits in the 32K context beside the answer and the
/// instructions at about three characters a token. The catalogue's `max_input_tokens` for these
/// models is this at four characters a token, so a text this long is refused before its job
/// starts (an engine test holds the two together).
pub const MAX_CHARS: usize = 66_000;
/// Characters taken for one word in the sentence a researcher reads, as the catalogue takes it.
pub const CHARS_PER_WORD: usize = 6;

const ENGINE_LABEL: &str = "offline language model's engine";

/// A request whose text passed the model's context: its own fault, with the server sound.
struct TooLong;

pub struct LocalLlm {
    inner: Arc<Inner>,
    /// The decision models, once given.
    decider: Option<Decider>,
}

struct Inner {
    models: ModelManager,
    host: Arc<LlamaHost>,
    /// Warm `llama-server` holding the active language model and its multimodal projector.
    warm: Warm,
}

impl LocalLlm {
    pub fn new(models: ModelManager, host: Arc<LlamaHost>) -> Self {
        let inner = Arc::new(Inner {
            warm: Warm::new(&host, &models, ENGINE_LABEL),
            models,
            host,
        });
        Self {
            inner,
            decider: None,
        }
    }

    /// The same provider, answering quick decisions too with the decision models kept by
    /// `models`, run in the host's server.
    #[must_use]
    pub fn with_decisions(mut self, models: ModelManager) -> Self {
        self.decider = Some(Decider::new(models, self.inner.host.clone()));
        self
    }

    pub fn models(&self) -> &ModelManager {
        &self.inner.models
    }

    /// The decision models' files, when this provider answers quick decisions.
    pub fn decision_models(&self) -> Option<&ModelManager> {
        self.decider.as_ref().map(Decider::models)
    }

    /// Whether this copy of the app carries the server the decision models run in.
    pub fn decides(&self) -> bool {
        self.decider.as_ref().is_some_and(Decider::available)
    }

    /// The decision models' part, for a quick decision's model.
    fn decider(&self, model: &str) -> Result<&Decider, ProviderError> {
        self.decider.as_ref().ok_or_else(|| {
            ProviderError::Unsupported(format!("Unknown offline language model {model}"))
        })
    }

    /// Whether this copy of the app carries `llama-server` for offline language models.
    pub fn available(&self) -> bool {
        self.inner.host.serves()
    }

    /// Where each model's next request goes, without waiting for the graphics processor to be
    /// found: the processor (or Metal) until it is.
    pub fn placements(&self) -> std::collections::BTreeMap<String, Placement> {
        RECIPES
            .iter()
            .map(|r| (r.model.to_owned(), self.inner.placement(r, false)))
            .collect()
    }
}

impl Inner {
    fn placement(&self, recipe: &Recipe, wait: bool) -> Placement {
        self.host.server_placement(recipe.graphics, wait)
    }
}

fn ensure_cpu() -> Result<(), ProviderError> {
    cpu::ensure("offline language models", "use a cloud model")
}

fn find(model: &str) -> Result<(&'static ModelFile, &'static Recipe), ProviderError> {
    LLM_MODELS
        .iter()
        .find(|m| m.id == model)
        .zip(recipe(model))
        .ok_or_else(|| {
            ProviderError::Unsupported(format!("Unknown offline language model {model}"))
        })
}

/// What one request reads.
enum Reading {
    Text {
        system: String,
        user: String,
    },
    /// A page image as it was given: sized for the model when the request is made, on the
    /// blocking thread ([`Reading::body`]).
    Page {
        system: String,
        user: String,
        bytes: std::sync::Arc<[u8]>,
        mime: String,
        /// The longest side the model reads, in pixels.
        max_side: u32,
    },
}

impl Reading {
    /// What `request` reads, refused at once when the model does not read it or it is too long.
    fn of(request: &ProcessRequest<'_>, recipe: &Recipe) -> Result<Self, ProviderError> {
        let system = request.prompt.to_owned();
        let input = request.input;
        if input.mime == "text/plain" {
            let text = structured::document_text(input);
            let chars = text.chars().count();
            if chars > MAX_CHARS {
                return Err(too_long(chars));
            }
            let user = format!(
                "{}\n\n{}",
                structured::tagged_document(input),
                request.user_prompt
            );
            Ok(Self::Text { system, user })
        } else if input.mime.starts_with("image/") {
            let Some(pages) = recipe.pages else {
                return Err(ProviderError::Unsupported(format!(
                    "{} reads texts, not page images",
                    recipe.model
                )));
            };
            Ok(Self::Page {
                system,
                user: request.user_prompt.to_owned(),
                bytes: input.bytes.clone(),
                mime: input.mime.clone(),
                max_side: pages.max_side,
            })
        } else {
            Err(ProviderError::Unsupported(format!(
                "Offline language models read texts and page images, not {}",
                input.mime
            )))
        }
    }
}

impl Reading {
    /// The request's body. A page is decoded and resized here to what the model reads: run on
    /// a blocking thread.
    fn body(&self, recipe: &Recipe, schema: &Value, limit: u32) -> Result<Vec<u8>, ProviderError> {
        match self {
            Self::Text { system, user } => {
                chat_body(recipe.model, system, user, None, schema, limit)
            }
            Self::Page {
                system,
                user,
                bytes,
                mime,
                max_side,
            } => {
                let (image, extension) = page_image(bytes, mime, *max_side)?;
                let mime = if extension == "png" {
                    "image/png"
                } else {
                    "image/jpeg"
                };
                chat_body(
                    recipe.model,
                    system,
                    user,
                    Some((image.as_slice(), mime)),
                    schema,
                    limit,
                )
            }
        }
    }
}

fn too_long(chars: usize) -> ProviderError {
    ProviderError::InvalidRequest(format!(
        "This text is too long for the offline language models: about {} words, where they read \
         at most about {} at once. Split it into shorter documents, or choose a cloud model.",
        chars / CHARS_PER_WORD,
        MAX_CHARS / CHARS_PER_WORD
    ))
}

#[async_trait]
impl Provider for LocalLlm {
    fn id(&self) -> ProviderId {
        ProviderId::new(LLM_ID)
    }

    fn needs_key(&self) -> bool {
        false
    }

    fn check_ready(&self, model: &str, _languages: &LanguageChoice) -> Result<(), ProviderError> {
        if Decider::knows(model) {
            return self.decider(model)?.check_ready(model);
        }
        self.inner.host.llama()?;
        if !self.available() {
            return Err(ProviderError::Unsupported(
                "This copy of Kalamu has no engine for offline language models".into(),
            ));
        }
        ensure_cpu()?;
        let (file, _) = find(model)?;
        if self.inner.models.is_ready(file) {
            Ok(())
        } else {
            Err(ProviderError::NotInstalled(model.to_owned()))
        }
    }

    fn accepted_inputs(&self, task: Task) -> &'static [&'static str] {
        // A table of contents, a correction and a translation are answers in fields too.
        match task.request_task() {
            Task::Analysis => &["text/plain", "image/png", "image/jpeg"],
            Task::QuickDecision => decide::INPUTS,
            _ => &[],
        }
    }

    fn request_settings(&self, task: Task, model: &str, tuning: &Tuning) -> Vec<RequestSetting> {
        if task == Task::QuickDecision {
            return self
                .decider
                .as_ref()
                .map_or_else(Vec::new, |d| d.request_settings(model));
        }
        let (Task::Analysis, Ok((file, recipe))) = (task.request_task(), find(model)) else {
            return Vec::new();
        };
        let mut settings = vec![
            RequestSetting::new(
                "engine",
                format!("llama.cpp {} (llama-server)", self.inner.host.version()),
            ),
            RequestSetting::new("model_file", file.file),
            RequestSetting::new("model_sha256", file.sha256),
            RequestSetting::new("quantisation", recipe.quantisation),
            RequestSetting::new("temperature", 0),
            RequestSetting::new("thinking", "off"),
            RequestSetting::new("max_output_tokens", output_limit(tuning)),
            RequestSetting::new("context_tokens", recipe.context_tokens),
        ];
        if let Some(encoder) = file.pair {
            settings.push(RequestSetting::new("encoder_file", encoder.file));
            settings.push(RequestSetting::new("encoder_sha256", encoder.sha256));
        }
        settings
    }

    /// The fixed settings, the image's size for a page, and where the model runs on this
    /// computer: `process` runs it there or, if that changed meanwhile, asks for it to be sent
    /// again.
    fn sent_settings(&self, request: &ProcessRequest<'_>, _batched: bool) -> Vec<RequestSetting> {
        if request.task == Task::QuickDecision {
            return self
                .decider
                .as_ref()
                .map_or_else(Vec::new, |d| d.sent_settings(request));
        }
        let mut settings = self.request_settings(request.task, request.model, request.tuning);
        if let (false, Ok((_, recipe))) = (settings.is_empty(), find(request.model)) {
            if let (true, Some(pages)) = (request.input.mime.starts_with("image/"), recipe.pages) {
                settings.push(RequestSetting::new("image_max_side", pages.max_side));
                settings.push(RequestSetting::new("image_max_tokens", pages.max_tokens));
            }
            let placement = self.inner.placement(recipe, true);
            settings.push(RequestSetting::new("device", placement.kind()));
            if let Some(name) = placement.device_name() {
                settings.push(RequestSetting::new("device_name", name));
            }
        }
        settings
    }

    async fn process(
        &self,
        _key: &ApiKey,
        request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        if request.task == Task::QuickDecision {
            return self.decider(request.model)?.decide(&request).await;
        }
        if request.task.request_task() != Task::Analysis {
            return Err(ProviderError::Unsupported(
                "Offline language models answer in fields; they do not read pages or recordings"
                    .into(),
            ));
        }
        let fields = request
            .analysis
            .ok_or_else(|| ProviderError::InvalidRequest("an analysis needs fields".into()))?;
        ensure_cpu()?;
        let (model, recipe) = find(request.model)?;
        let reading = Reading::of(&request, recipe)?;
        let schema_value = structured::schema(fields);
        let limit = output_limit(request.tuning);
        self.inner.warm.keep_swept();
        let inner = self.inner.clone();
        let stop = request.stop.clone();
        let (answer, version) = off_the_runtime("The offline language model", move || {
            // Before the turn: a page is made smaller here, while the request before is answered.
            let body = reading.body(recipe, &schema_value, limit)?;
            drop(reading);
            // Where `sent_settings` said, just before, that this request would run. Asked here,
            // off the runtime's workers: it may wait for the graphics builds to list their
            // devices.
            let planned = inner.placement(recipe, true);
            let (turn, stop) = take_turn(&inner.host, &stop)?;
            let placement = inner.placement(recipe, true);
            same_device(
                &planned,
                &placement,
                "Offline language models moved to another device; the request is sent again there",
            )?;
            let req_fp = fingerprint(&[recipe.model.as_bytes(), &body]);
            let leases = inner.models.verified_leases(model)?;
            let (program, mut command) = inner
                .host
                .program(&placement)?
                .server_command()
                .ok_or_else(|| {
                    ProviderError::Unsupported(
                        "This copy of Kalamu has no engine for offline language models".into(),
                    )
                })?;
            let asked = inner.warm.with(
                &turn,
                Wanted::of(model, &leases, placement.clone()),
                || {
                    let logical = std::thread::available_parallelism().map_or(2, usize::from);
                    let path = |p: &std::path::Path| p.to_string_lossy().into_owned();
                    let encoder = leases.get(1).map(|lease| path(lease.path()));
                    command.args(server_arguments(
                        &path(leases[0].path()),
                        encoder.as_deref(),
                        recipe,
                        threads(logical),
                    ));
                    command.args(placement.arguments());
                    let server = Server::start(
                        program,
                        command,
                        model.id,
                        ENGINE_LABEL,
                        &stop,
                        START_LIMIT,
                    )?;
                    Ok((server, ()))
                },
                |server, ()| {
                    let reply = server.chat(&body, &stop, SILENCE)?;
                    if is_context_overflow(reply.status, &reply.body) {
                        // The server is sound, and kept: the request was too long for it.
                        return Ok(Err(TooLong));
                    }
                    // An answer that cannot be read: the server is ended, so the next attempt
                    // starts clean.
                    parse_reply(&reply, limit).map(Ok)
                },
            );
            let asked = match asked {
                Ok(Err(TooLong)) => {
                    // Prompt exceeded the 32K window: the request's own fault, never the GPU's.
                    if inner.host.graphics(&placement).is_none() {
                        let _ = inner.host.settle::<()>(
                            &placement,
                            req_fp,
                            Err(RunError::Failed("too long".into())),
                            Work::Request,
                        );
                    }
                    return Err(ProviderError::InvalidRequest(
                        "This text is too long for the offline language models. Split it into \
                         shorter documents, or choose a cloud model."
                            .into(),
                    ));
                }
                Ok(Ok(answer)) => Ok(answer),
                Err(e) => Err(e),
            };
            // A failure on the graphics processor sends the request back to the engine, which
            // runs it again on the processor (`device::verdict`).
            let answer = inner
                .host
                .settle(&placement, req_fp, asked, Work::Request)?;
            Ok((answer, inner.host.version().to_owned()))
        })
        .await?;
        // Greedy decoding writes the same again: an answer cut short is not worth retrying.
        if answer.truncated {
            return Err(ProviderError::Other(format!(
                "The answer ran past the offline model's limit of {limit} tokens; ask for \
                 fewer or shorter fields, or choose a cloud model"
            )));
        }
        let output = ProcessOutput {
            text: answer.text,
            usage: answer.usage,
            model_version: Some(version_of(model, &version)),
            ..ProcessOutput::default()
        };
        structured::finish(output, fields)
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        let mut models: Vec<String> = LLM_MODELS
            .iter()
            .filter(|m| self.inner.models.is_ready(m))
            .map(|m| m.id.to_owned())
            .collect();
        if let Some(decider) = &self.decider {
            models.extend(decider.list_models());
        }
        Ok(models)
    }

    async fn identity(&self, _key: &ApiKey, model: &str) -> Option<ModelIdentity> {
        if let Some(id) = self.decider.as_ref().and_then(|d| d.identity(model)) {
            return Some(id);
        }
        let (file, recipe) = find(model).ok()?;
        Some(ModelIdentity {
            digest: Some(format!("sha256:{}", file.sha256)),
            quantisation: Some(recipe.quantisation.to_owned()),
            parameter_size: Some(recipe.parameters.to_owned()),
            server_version: Some(format!("llama.cpp {}", self.inner.host.version())),
            ..ModelIdentity::default()
        })
    }
}

#[cfg(test)]
mod tests;
