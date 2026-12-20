//! Offline language models on this computer, for analyses, tables of contents, corrections and
//! translations: a curated, RAM-tiered ladder of Apache 2.0 vision-language models (Gemma 4 E2B,
//! E4B, 12B, 26B-A4B, 31B dense and Qwen 4 35B-A3B) that read texts and page images and answer in
//! structured JSON fields, with nothing sent anywhere and no key (#543).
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

use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use kalamu_core::{
    ApiKey, LanguageChoice, ModelIdentity, ProcessOutput, ProcessRequest, Provider, ProviderError,
    ProviderId, RequestSetting, Task, Tuning, structured,
};

use crate::cpu::{self, threads};
use crate::decide::{self, Decider};
use crate::device::{Backend, Placement};
use crate::hardware::MemoryRequirement;
use crate::host::{self, Checked, IDLE_UNLOAD, LlamaHost, Work, fingerprint, lock};
use crate::llama::{Run, RunError, SILENCE, page_image};
use crate::llama_server::Server;
use crate::models::{ModelFile, ModelManager, ModelSet, Release};

use command::{chat_body, is_context_overflow, parse_reply, server_arguments};

pub const LLM_ID: &str = "local-llm";

/// Pinned Hugging Face repositories (Apache 2.0, ungated).
const E4B: &str = "https://huggingface.co/google/gemma-4-E4B-it-qat-q4_0-gguf/resolve/4b4a2c1d584be7264f87aac328a1bc739ce81b6c";
const E2B: &str = "https://huggingface.co/google/gemma-4-E2B-it-qat-q4_0-gguf/resolve/675cff42a74c774d6cb76f76d8eacb49b48c9b93";
const G12B: &str = "https://huggingface.co/google/gemma-4-12B-it-qat-q4_0-gguf/resolve/29d097773436b69ff9feafd636ab4cf873786537";
const G26B: &str = "https://huggingface.co/google/gemma-4-26B-A4B-it-qat-q4_0-gguf/resolve/d1c082be9cf3c8a514acf63b8761f4b41935842e";
const G31B: &str = "https://huggingface.co/google/gemma-4-31B-it-qat-q4_0-gguf/resolve/59dde24573e7e61570dba08b18a2e1fe246955ed";
const QWEN4_35B: &str = "https://huggingface.co/bartowski/Qwen4-35B-A3B-GGUF/resolve/beca70cfdea28322e3ed11e224848936fb0ccfc6";

static E4B_ENCODER: ModelFile = ModelFile {
    id: "gemma-4-e4b-encoder",
    file: "gemma-4-E4B-it-mmproj.gguf",
    bytes: 991_552_256,
    sha256: "7498a37cb619e55f2fcf87eb931f56e99389ed6d432e4c5c66110694c0d65578",
    source: E4B,
    languages: &[],
    pair: None,
    memory: None,
};

static E2B_ENCODER: ModelFile = ModelFile {
    id: "gemma-4-e2b-encoder",
    file: "gemma-4-E2B-it-mmproj.gguf",
    bytes: 986_833_664,
    sha256: "021059cce659fe7f9170d5599761d7bbaf644b798dab9503aca30dc43e6beb14",
    source: E2B,
    languages: &[],
    pair: None,
    memory: None,
};

static G12B_ENCODER: ModelFile = ModelFile {
    id: "gemma-4-12b-encoder",
    file: "mmproj-gemma-4-12b-it-qat-q4_0.gguf",
    bytes: 175_115_616,
    sha256: "cb018338a7538a9814d994bfe54644c71eb7ed54e31eae2f721e45fd3c260da7",
    source: G12B,
    languages: &[],
    pair: None,
    memory: None,
};

static G26B_ENCODER: ModelFile = ModelFile {
    id: "gemma-4-26b-encoder",
    file: "gemma-4-26B-it-mmproj.gguf",
    bytes: 1_194_828_160,
    sha256: "a359953a076b877db30c31dbbb4c6d93b4a6e017ee5db5784247e4d4c0dd4f3b",
    source: G26B,
    languages: &[],
    pair: None,
    memory: None,
};

static G31B_ENCODER: ModelFile = ModelFile {
    id: "gemma-4-31b-encoder",
    file: "gemma-4-31B-it-mmproj.gguf",
    bytes: 1_200_726_368,
    sha256: "6bd60bdb958548b4093196d38744b0f2290c12503a3fddd7486bffa9c5eb07a4",
    source: G31B,
    languages: &[],
    pair: None,
    memory: None,
};

static QWEN4_35B_ENCODER: ModelFile = ModelFile {
    id: "qwen-4-35b-a3b-encoder",
    file: "mmproj-Qwen4-35B-A3B-f16.gguf",
    bytes: 899_283_168,
    sha256: "96366d806953a079b225b2357bda77c5bed90712d0147e2815f6747667c7bbad",
    source: QWEN4_35B,
    languages: &[],
    pair: None,
    memory: None,
};

/// The curated offline language models, each paired with its multimodal projector.
/// `id` matches the model id in `crates/catalog/catalog.json`.
pub static LLM_MODELS: [ModelFile; 6] = [
    ModelFile {
        id: "gemma-4-e4b",
        file: "gemma-4-E4B_q4_0-it.gguf",
        bytes: 5_154_941_280,
        sha256: "676c35070db6dbe52f93e9c864ee0fba4eddea94b9c875d9cb10daff453fbaee",
        source: E4B,
        languages: &[],
        pair: Some(&E4B_ENCODER),
        memory: Some(MemoryRequirement::new(7.0, 8, true)),
    },
    ModelFile {
        id: "gemma-4-e2b",
        file: "gemma-4-E2B_q4_0-it.gguf",
        bytes: 3_349_516_256,
        sha256: "fa401b55b07ee70a54c6dae3903c783a6e65064312529ea57175cb5f8dec6634",
        source: E2B,
        languages: &[],
        pair: Some(&E2B_ENCODER),
        memory: Some(MemoryRequirement::new(5.0, 8, true)),
    },
    ModelFile {
        id: "gemma-4-12b",
        file: "gemma-4-12b-it-qat-q4_0.gguf",
        bytes: 6_975_879_296,
        sha256: "93567e57a8fe10b23569b9d9ec38cd005deedf71e29477c421a4b83f418a538b",
        source: G12B,
        languages: &[],
        pair: Some(&G12B_ENCODER),
        memory: Some(MemoryRequirement::new(9.5, 16, true)),
    },
    ModelFile {
        id: "gemma-4-26b",
        file: "gemma-4-26B_q4_0-it.gguf",
        bytes: 14_439_363_584,
        sha256: "3eca3b8f6d7baf218a7dd6bba5fb59a56ee25fe2d567b6f5f589b4f697eca51d",
        source: G26B,
        languages: &[],
        pair: Some(&G26B_ENCODER),
        memory: Some(MemoryRequirement::new(17.5, 32, true)),
    },
    ModelFile {
        id: "gemma-4-31b",
        file: "gemma-4-31B_q4_0-it.gguf",
        bytes: 17_651_001_568,
        sha256: "179cfb99212709597eae5929112cfca677e1bbf566178b479ae1da0c4772874b",
        source: G31B,
        languages: &[],
        pair: Some(&G31B_ENCODER),
        // Peak RSS measured at 23.76 GiB on Apple Silicon at -c 32768: tight on 32 GB
        // (24 GiB comfortable Metal budget), comfortable on 48–64 GB.
        memory: Some(MemoryRequirement::new(24.5, 32, true)),
    },
    ModelFile {
        id: "qwen-4-35b-a3b",
        file: "Qwen4-35B-A3B-Q4_K_M.gguf",
        bytes: 37_308_182_816,
        sha256: "e460b427a02773d2efb8f7c267460763333991ef46fb7e6db632894f7a2da3e7",
        source: QWEN4_35B,
        languages: &[],
        pair: Some(&QWEN4_35B_ENCODER),
        memory: Some(MemoryRequirement::new(38.0, 64, true)),
    },
];

pub static LLM: ModelSet = ModelSet {
    files: &LLM_MODELS,
    companion: None,
};

/// How one curated language model runs inside `llama-server`.
#[derive(Debug)]
pub(super) struct Recipe {
    pub model: &'static str,
    pub quantisation: &'static str,
    pub parameters: &'static str,
    pub context_tokens: u32,
    pub image_max_tokens: u32,
    pub image_max_side: u32,
    /// Graphics backends this model may run on via `llama-server` (`--fit on`).
    pub graphics: &'static [Backend],
}

/// The context window: 32K tokens holds ~20 pages of text plus instructions and JSON output
/// without ballooning KV cache memory on laptops.
const CONTEXT: u32 = 32_768;
/// The most an answer may run to, matching `max_output_tokens` in `catalog.json`.
const MAX_TOKENS: u32 = 8192;
/// Below this an analysis's fields with their reasons would not fit.
const MIN_TOKENS: u32 = 512;
/// Read in batches this large: fewer passes over a long text.
pub(super) const BATCH: u32 = 2048;
/// Default page image budget and longest side (Gemma 4's highest text-reading budget; verified
/// on Qwen 4 35B-A3B as well on `samples/bulletin-page.jpg`).
const IMAGE_TOKENS: u32 = 1120;
const IMAGE_MAX_SIDE: u32 = 1536;
/// How long `llama-server` may take to load up to ~38 GB weights from disk, or answer one piece.
const START_LIMIT: Duration = SILENCE;
const ASK_LIMIT: Duration = SILENCE;

pub(super) const RECIPES: [Recipe; 6] = [
    Recipe {
        model: "gemma-4-e4b",
        quantisation: "Q4_0 (QAT)",
        parameters: "E4B",
        context_tokens: CONTEXT,
        image_max_tokens: IMAGE_TOKENS,
        image_max_side: IMAGE_MAX_SIDE,
        graphics: &[Backend::Vulkan],
    },
    Recipe {
        model: "gemma-4-e2b",
        quantisation: "Q4_0 (QAT)",
        parameters: "E2B",
        context_tokens: CONTEXT,
        image_max_tokens: IMAGE_TOKENS,
        image_max_side: IMAGE_MAX_SIDE,
        graphics: &[Backend::Vulkan],
    },
    Recipe {
        model: "gemma-4-12b",
        quantisation: "Q4_0 (QAT)",
        parameters: "12B",
        context_tokens: CONTEXT,
        image_max_tokens: IMAGE_TOKENS,
        image_max_side: IMAGE_MAX_SIDE,
        graphics: &[Backend::Vulkan],
    },
    Recipe {
        model: "gemma-4-26b",
        quantisation: "Q4_0 (QAT)",
        parameters: "26B-A4B",
        context_tokens: CONTEXT,
        image_max_tokens: IMAGE_TOKENS,
        image_max_side: IMAGE_MAX_SIDE,
        graphics: &[Backend::Vulkan],
    },
    Recipe {
        model: "gemma-4-31b",
        quantisation: "Q4_0 (QAT)",
        parameters: "31B",
        context_tokens: CONTEXT,
        image_max_tokens: IMAGE_TOKENS,
        image_max_side: IMAGE_MAX_SIDE,
        graphics: &[Backend::Vulkan],
    },
    Recipe {
        model: "qwen-4-35b-a3b",
        quantisation: "Q4_K_M",
        parameters: "35B-A3B",
        context_tokens: CONTEXT,
        image_max_tokens: IMAGE_TOKENS,
        image_max_side: IMAGE_MAX_SIDE,
        graphics: &[Backend::Vulkan],
    },
];

fn recipe(model: &str) -> Option<&'static Recipe> {
    RECIPES.iter().find(|r| r.model == model)
}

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

struct RunningServer {
    server: Server,
    placement: Placement,
}

pub struct LocalLlm {
    inner: Arc<Inner>,
    /// The decision models, once given.
    decider: Option<Decider>,
}

struct Inner {
    models: ModelManager,
    host: Arc<LlamaHost>,
    checked: Checked,
    /// Warm `llama-server` holding the active language model and its multimodal projector.
    server: Mutex<Option<RunningServer>>,
    janitor: Mutex<bool>,
}

impl LocalLlm {
    pub fn new(models: ModelManager, host: Arc<LlamaHost>) -> Self {
        let inner = Arc::new(Inner {
            models,
            host,
            checked: Checked::default(),
            server: Mutex::new(None),
            janitor: Mutex::new(false),
        });
        let releaser: std::sync::Weak<dyn Release> = Arc::downgrade(&inner) as _;
        inner.models.on_remove(releaser);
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

    /// Unloads the warm language model server once idle for [`IDLE_UNLOAD`], returning its RAM
    /// and VRAM to the system.
    fn sweep(&self) {
        let mut slot = lock(&self.server);
        if slot
            .as_ref()
            .is_some_and(|r| r.server.last_used.elapsed() >= IDLE_UNLOAD)
        {
            drop(slot.take());
            tracing::info!("offline language model's engine stopped after it was left unused");
        }
    }
}

impl Release for Inner {
    /// Removing a model in Settings stops the warm server first so Windows can unlink the files
    /// and memory is freed immediately.
    fn release(&self, id: &'static str) {
        let mut slot = lock(&self.server);
        let holds = slot.as_ref().is_some_and(|r| {
            find(r.server.model)
                .is_ok_and(|(file, _)| file.id == id || file.pair.is_some_and(|p| p.id == id))
        });
        if holds {
            drop(slot.take());
        }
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
    Page {
        system: String,
        user: String,
        image: Vec<u8>,
        mime: &'static str,
    },
}

impl Reading {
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
            let (image, extension) = page_image(&input.bytes, &input.mime, recipe.image_max_side)?;
            let mime = if extension == "png" {
                "image/png"
            } else {
                "image/jpeg"
            };
            Ok(Self::Page {
                system,
                user: request.user_prompt.to_owned(),
                image,
                mime,
            })
        } else {
            Err(ProviderError::Unsupported(format!(
                "Offline language models read texts and page images, not {}",
                input.mime
            )))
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
            if request.input.mime.starts_with("image/") {
                settings.push(RequestSetting::new("image_max_side", recipe.image_max_side));
                settings.push(RequestSetting::new(
                    "image_max_tokens",
                    recipe.image_max_tokens,
                ));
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
        let body = match &reading {
            Reading::Text { system, user } => {
                chat_body(recipe.model, system, user, None, &schema_value, limit)?
            }
            Reading::Page {
                system,
                user,
                image,
                mime,
            } => chat_body(
                recipe.model,
                system,
                user,
                Some((image.as_slice(), mime)),
                &schema_value,
                limit,
            )?,
        };
        let req_fp = fingerprint(&[recipe.model.as_bytes(), &body]);
        let planned = self.inner.placement(recipe, true);
        host::sweep_idle(&self.inner, &self.inner.janitor, Inner::sweep);
        let inner = self.inner.clone();
        let stop = request.stop.clone();
        let (answer, version) = tokio::task::spawn_blocking(move || {
            let _turn = inner.host.turn();
            if stop.is_stopped() {
                return Err(ProviderError::Interrupted);
            }
            // Under way from here: a pause lets it finish, only a stop at once ends it.
            let stop = stop.in_flight();
            let placement = inner.placement(recipe, true);
            if placement != planned {
                return Err(ProviderError::Transient(
                    "Offline language models moved to another device; the request is sent again there"
                        .into(),
                ));
            }
            let leases = inner.checked.leases(&inner.models, model)?;
            let mut slot = lock(&inner.server);
            if slot
                .as_ref()
                .is_some_and(|r| r.server.model != model.id || r.placement != placement)
            {
                // Different model or device: unload the previous server first to free memory.
                drop(slot.take());
            }
            if slot.is_none() {
                let llama = inner.host.program(&placement)?;
                let (program, mut command) = llama.server_command().ok_or_else(|| {
                    ProviderError::Unsupported(
                        "This copy of Kalamu has no engine for offline language models".into(),
                    )
                })?;
                let logical = std::thread::available_parallelism().map_or(2, usize::from);
                let path = |p: &std::path::Path| p.to_string_lossy().into_owned();
                command.args(server_arguments(
                    &path(leases[0].path()),
                    &path(leases[1].path()),
                    recipe,
                    threads(logical),
                ));
                command.args(placement.arguments());
                let started = Server::start(
                    program,
                    command,
                    model.id,
                    ENGINE_LABEL,
                    &stop,
                    START_LIMIT,
                );
                let server = match started {
                    Ok(server) => server,
                    Err(err) => {
                        let _ = inner.host.settle(&placement, req_fp, Err(err), Work::Request)?;
                        unreachable!("settle returns Err for Err input");
                    }
                };
                *slot = Some(RunningServer {
                    server,
                    placement: placement.clone(),
                });
            }
            let Some(running) = slot.as_mut() else {
                return Err(ProviderError::Other(
                    "The offline language model did not start".into(),
                ));
            };
            let replied = running
                .server
                .post("/v1/chat/completions", &body, &stop, ASK_LIMIT);
            if let Ok(reply) = &replied
                && is_context_overflow(reply.status, &reply.body)
            {
                // Prompt exceeded the 32K window: the request's own fault, never the GPU's.
                if inner.host.graphics(&placement).is_none() {
                    let _ = inner.host.settle(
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
            let parsed = replied.and_then(|reply| parse_reply(&reply, limit));
            if parsed.is_err() {
                // Ended or broken: drop the server so the next attempt starts clean.
                drop(slot.take());
            }
            let run_outcome = match &parsed {
                Ok(_) => Ok(Run {
                    text: String::new(),
                    generated: None,
                    read: None,
                    elapsed: Duration::ZERO,
                }),
                Err(e) => Err(e.clone()),
            };
            let _ = inner
                .host
                .settle(&placement, req_fp, run_outcome, Work::Request)?;
            let answer = parsed.map_err(ProviderError::from)?;
            Ok((answer, inner.host.version().to_owned()))
        })
        .await
        .map_err(|e| {
            ProviderError::Other(format!(
                "The offline language model stopped unexpectedly: {e}"
            ))
        })??;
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
            model_version: Some(format!(
                "{} llama.cpp {version}",
                model.file.trim_end_matches(".gguf")
            )),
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
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use crate::llama::Llama;
    use kalamu_core::{AnalysisSchema, Field, FieldKind, PieceRef, PreparedInput};

    /// As for the OCR models: results are cached under the model's id, which holds neither the
    /// files' revision nor llama.cpp's build. When this fails, decide whether the new files
    /// answer differently; if they may, give the model a new id (here and in the catalogue).
    #[test]
    fn a_new_model_file_is_a_decision_about_the_model_id() {
        let files: Vec<(&str, &str)> = LLM_MODELS
            .iter()
            .flat_map(|m| std::iter::once(m).chain(m.pair))
            .map(|f| (f.id, &f.sha256[..8]))
            .collect();
        assert_eq!(
            files,
            [
                ("gemma-4-e4b", "676c3507"),
                ("gemma-4-e4b-encoder", "7498a37c"),
                ("gemma-4-e2b", "fa401b55"),
                ("gemma-4-e2b-encoder", "021059cc"),
                ("gemma-4-12b", "93567e57"),
                ("gemma-4-12b-encoder", "cb018338"),
                ("gemma-4-26b", "3eca3b8f"),
                ("gemma-4-26b-encoder", "a359953a"),
                ("gemma-4-31b", "179cfb99"),
                ("gemma-4-31b-encoder", "6bd60bdb"),
                ("qwen-4-35b-a3b", "e460b427"),
                ("qwen-4-35b-a3b-encoder", "96366d80"),
            ]
        );
    }

    #[test]
    fn every_model_has_a_recipe_and_an_encoder() {
        for model in &LLM_MODELS {
            assert!(recipe(model.id).is_some(), "{} has no recipe", model.id);
            assert!(model.pair.is_some(), "{} has no encoder", model.id);
        }
        assert_eq!(RECIPES.len(), LLM_MODELS.len());
    }

    #[test]
    fn the_catalogue_matches_what_the_models_can_do() {
        let catalog = kalamu_catalog::Catalog::bundled();
        let llm = LocalLlm::new(
            ModelManager::new(".".into(), &LLM),
            Arc::new(LlamaHost::none()),
        );
        for recipe in &RECIPES {
            let model = catalog
                .model(&ProviderId::new(LLM_ID), recipe.model)
                .unwrap();
            assert_eq!(model.tasks, [Task::Analysis], "{}", model.id);
            assert_eq!(
                model.limits.max_output_tokens,
                Some(MAX_TOKENS),
                "{}",
                model.id
            );
            assert!(model.reasoning.is_none(), "{}", model.id);
            assert_eq!(
                output_limit(&model.tuning(Task::Analysis, None)),
                MAX_TOKENS
            );
            for input in &model.inputs {
                assert!(
                    llm.accepted_inputs(Task::Analysis)
                        .contains(&input.as_str()),
                    "{input}"
                );
            }
        }
    }

    #[test]
    fn a_model_needs_the_server_and_both_files() {
        let dir = tempfile::tempdir().unwrap();
        let without = LocalLlm::new(
            ModelManager::new(dir.path().to_owned(), &LLM),
            Arc::new(LlamaHost::none()),
        );
        assert!(!without.available());
        assert!(matches!(
            without.check_ready("gemma-4-e4b", &LanguageChoice::Auto),
            Err(ProviderError::Unsupported(_))
        ));
        // The multimodal program alone, without `llama-server`.
        let multimodal = LocalLlm::new(
            ModelManager::new(dir.path().to_owned(), &LLM),
            Arc::new(LlamaHost::new(
                Some(Llama::at(dir.path().join("llama-mtmd-cli"))),
                Vec::new(),
                true,
                None,
                dir.path().to_owned(),
                dir.path().join("scratch"),
            )),
        );
        assert!(!multimodal.available());
        assert!(matches!(
            multimodal.check_ready("gemma-4-e4b", &LanguageChoice::Auto),
            Err(ProviderError::Unsupported(_))
        ));
    }

    fn request<'a>(
        input: &'a PreparedInput,
        fields: &'a AnalysisSchema,
        options: &'a kalamu_core::SetupOptions,
        tuning: &'a Tuning,
        stop: &'a kalamu_core::StopSignal,
    ) -> ProcessRequest<'a> {
        ProcessRequest {
            questions: None,
            task: Task::Analysis,
            model: "gemma-4-e4b",
            prompt: "You analyse historical documents.",
            user_prompt: "Fill in the fields.",
            input,
            languages: &LanguageChoice::Auto,
            options,
            tuning,
            analysis: Some(fields),
            stop,
        }
    }

    pub(super) fn summary() -> AnalysisSchema {
        let mut schema = AnalysisSchema {
            fields: vec![Field {
                key: String::new(),
                label: "Summary".into(),
                instructions: String::new(),
                kind: FieldKind::Text,
                reason: false,
                no_dictionary: false,
            }],
        };
        schema.assign_keys();
        schema
    }

    #[test]
    fn a_text_is_sent_whole_after_its_name_and_a_long_one_is_refused() {
        let fields = summary();
        let (options, tuning, stop) = Default::default();
        let input = PreparedInput {
            piece: PieceRef::Whole,
            mime: "text/plain".into(),
            bytes: "Le conseil s'est réuni.".as_bytes().to_vec(),
            file_name: "lettre.txt".into(),
        };
        let Reading::Text { system, user } = Reading::of(
            &request(&input, &fields, &options, &tuning, &stop),
            &RECIPES[0],
        )
        .unwrap() else {
            panic!("a text reads as a text");
        };
        assert_eq!(system, "You analyse historical documents.");
        assert_eq!(
            user,
            "<document name=\"lettre.txt\">\nLe conseil s'est réuni.\n</document>\n\nFill in the fields."
        );
        let long = PreparedInput {
            bytes: "mot ".repeat(MAX_CHARS / 4 + 1).into_bytes(),
            ..input
        };
        let Err(ProviderError::InvalidRequest(message)) = Reading::of(
            &request(&long, &fields, &options, &tuning, &stop),
            &RECIPES[0],
        ) else {
            panic!("a long text is refused");
        };
        assert!(message.contains("too long"), "{message}");
    }

    #[test]
    fn the_output_limit_follows_the_catalogue_within_bounds() {
        let tuning = |n| Tuning {
            max_output_tokens: n,
            ..Tuning::default()
        };
        assert_eq!(output_limit(&tuning(None)), MAX_TOKENS);
        assert_eq!(output_limit(&tuning(Some(2048))), 2048);
        assert_eq!(output_limit(&tuning(Some(100))), MIN_TOKENS);
        assert_eq!(output_limit(&tuning(Some(128_000))), MAX_TOKENS);
    }

    #[tokio::test]
    #[ignore = "needs the engine and a model"]
    async fn smoke() {
        let dir = std::env::var("LLM_SMOKE_DIR").unwrap();
        let llama = Llama::locate(&[]).expect("KALAMU_LLAMA_DIR names the engine's folder");
        assert!(llama.serves(), "llama-server is beside llama-mtmd-cli");
        let host = Arc::new(LlamaHost::new(
            Some(llama),
            Vec::new(),
            true,
            None,
            std::env::temp_dir(),
            std::env::temp_dir().join("kalamu-offline-scratch"),
        ));
        let llm = LocalLlm::new(ModelManager::new(dir.into(), &LLM), host);
        let fields = summary();
        let (options, tuning, stop) = Default::default();
        let input = PreparedInput {
            piece: PieceRef::Whole,
            mime: "text/plain".into(),
            bytes: "Dakar, le 3 mai 1957. Le Gouverneur général a reçu ce matin les délégués \
                    des syndicats, qui lui ont remis un mémoire sur les salaires."
                .as_bytes()
                .to_vec(),
            file_name: "bulletin.txt".into(),
        };
        for model in LLM_MODELS.iter().filter(|m| llm.models().is_ready(m)) {
            let started = std::time::Instant::now();
            let mut req = request(&input, &fields, &options, &tuning, &stop);
            req.model = model.id;
            let output = llm.process(&ApiKey::new(""), req).await.unwrap();
            println!(
                "== {} ({:.1} s)\n{}",
                model.id,
                started.elapsed().as_secs_f32(),
                output.text
            );
            assert!(!output.fields.is_empty());
        }
    }
}
