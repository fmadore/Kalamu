//! Offline OCR vision models on this computer: text extraction from page images with
//! vision-language models (LightOnOCR-3 1B and 4B, GLM-OCR, Soma-1X Lite), for the print and
//! handwriting Tesseract reads badly (degraded type, old newspapers in columns, mixed layouts,
//! tables), with nothing sent anywhere and no key.
//!
//! On CPU, Apple Silicon Metal, and Windows/Linux Vulkan, the models run warm inside Kalamu's
//! loopback `llama-server` (`llama_server/`), staying loaded across every page of a document and
//! unloading after [`IDLE_UNLOAD`] (3 minutes) of inactivity or when removed in Settings. On
//! Snapdragon Adreno (OpenCL, for GLM-OCR), which has no server build, they fall back to
//! `llama-mtmd-cli` one page at a time.
//! Each model is two files from Hugging Face at a pinned revision, the language model and its
//! image encoder, downloaded together and checked against their SHA-256 before use.
//!
//! These models write text, not word positions. LightOnOCR-3, asked for its `grounding` mode,
//! places each block of text on the page, which gives ALTO and a searchable PDF as Mistral OCR's
//! blocks do; Soma-1X Lite returns `<block>` regions; GLM-OCR returns the text alone. Language
//! models can also write text that is not on the page; the catalogue's descriptions say so.

mod answer;
mod command;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use kalamu_core::{
    ApiKey, LanguageChoice, ProcessOutput, ProcessRequest, Provider, ProviderError, ProviderId,
    RequestSetting, Task, Tuning, Usage,
};

use crate::cpu::{self, threads};
use crate::device::{Backend, Placement, Speeds};
use crate::hardware::MemoryRequirement;
use crate::host::{self, Checked, IDLE_UNLOAD, LlamaHost, Work, fingerprint, lock};
use crate::llama::{PageFile, Run, SILENCE, page_image};
use crate::llama_server::Server;
use crate::models::{ModelFile, ModelManager, ModelSet, Release};

use answer::{blocks, grounded, without_runaway};
use command::{chat_body, parse_reply, server_arguments};

pub const VISION_ID: &str = "local-ocr";

/// LightOnOCR-3 1B (Apache 2.0), converted to GGUF by prithivMLmods; LightOn publishes no GGUF
/// of its own. Q8_0: the language model is small enough that a lower quantisation saves little
/// and costs accuracy.
const LIGHTON: &str = "https://huggingface.co/prithivMLmods/LightOnOCR-3-1B-GGUF/resolve/ff5c331ec2cfee9de1c8054c21ccf88b8c5b0faa";
/// LightOnOCR-3 4B (Apache 2.0, Qwen3.5 vision architecture), converted to GGUF by prithivMLmods.
/// Flagship of the LightOnOCR-3 family: stronger on degraded archival print, handwriting, tables,
/// and block grounding (~4.85 GB in Q8_0, recommended for 16 GB+ machines).
const LIGHTON_4B: &str = "https://huggingface.co/prithivMLmods/LightOnOCR-3-4B-GGUF/resolve/8a5f9c3f8687860e052bf30efa043e33ea1ebcb7";
/// GLM-OCR (MIT), converted by llama.cpp's own maintainers (ggml-org).
const GLM: &str =
    "https://huggingface.co/ggml-org/GLM-OCR-GGUF/resolve/65a42de1148dbed2297e922b5dbc7d9b70c36578";
/// Soma-1X Lite 2B (Apache 2.0), Amini's own Q8_0 GGUF conversion (Amini advises against 4-bit
/// quantisation because layout detection degrades).
const SOMA: &str = "https://huggingface.co/AminiTech/Soma-1X-lite-GGUF/resolve/1f69046c9f5e9cd3c5004cbcfe233ac845274812";

/// Soma-1X Lite's trained system prompt, verbatim from `AminiTech/Soma-1X-lite-GGUF`.
const SOMA_SYSTEM_PROMPT: &str = include_str!("soma_system_prompt.txt");
/// Minimal Qwen3.5 non-thinking Jinja template for `llama-mtmd-cli`. Soma's embedded GGUF template
/// both enables `<think>` by default and raises `No user query found in messages.` when
/// `llama-mtmd-cli` formats `-sys` ahead of `-p`; this template passes `-sys` cleanly and
/// prefills an empty `<think>` block, matching Amini's `enable_thinking: false` setting.
const SOMA_CHAT_TEMPLATE: &str = concat!(
    "{%- for m in messages %}<|im_start|>{{ m.role }}\n",
    "{{ m.content }}<|im_end|>\n",
    "{%- endfor %}{%- if add_generation_prompt %}<|im_start|>assistant\n",
    "<think>\n\n</think>\n\n{%- endif %}",
);

static LIGHTON_ENCODER: ModelFile = ModelFile {
    id: "lightonocr-3-1b-encoder",
    file: "LightOnOCR-3-1B.mmproj-q8_0.gguf",
    bytes: 449_452_288,
    sha256: "7bbf40e6f3e91626843fdcbba67c7fe774821f3f0c537dcc8c769026a528839a",
    source: LIGHTON,
    languages: &[],
    pair: None,
    memory: None,
};

static LIGHTON_4B_ENCODER: ModelFile = ModelFile {
    id: "lightonocr-3-4b-encoder",
    file: "LightOnOCR-3-4B.mmproj-q8_0.gguf",
    bytes: 366_894_656,
    sha256: "fd5acde1a7a7439b3f9a720d3cead67378beeaabbecc57fe4b30a7f9b301b102",
    source: LIGHTON_4B,
    languages: &[],
    pair: None,
    memory: None,
};

static GLM_ENCODER: ModelFile = ModelFile {
    id: "glm-ocr-encoder",
    file: "mmproj-GLM-OCR-Q8_0.gguf",
    bytes: 484_403_648,
    sha256: "9c4b58e33e316ed142eb5dcb41abec3844d3e6e5dc361ffb782c3fa9d175141f",
    source: GLM,
    languages: &[],
    pair: None,
    memory: None,
};

static SOMA_ENCODER: ModelFile = ModelFile {
    id: "soma-1x-lite-encoder",
    file: "mmproj-Soma-1X-lite-F16.gguf",
    bytes: 668_227_104,
    sha256: "396820816a231080b34e53f85ceee02728f393c1bc5cdf627205234591004a38",
    source: SOMA,
    languages: &[],
    pair: None,
    memory: None,
};

/// The models, each with its image encoder. `id` is the model id in the catalogue.
pub static VISION_MODELS: [ModelFile; 4] = [
    ModelFile {
        id: "lightonocr-3-1b",
        file: "LightOnOCR-3-1B.Q8_0.gguf",
        bytes: 639_443_584,
        sha256: "2cf9771aaf236a1c25f389a344510c9ad4daa863e5fdd82651cf7d7834fede1c",
        source: LIGHTON,
        languages: &[],
        pair: Some(&LIGHTON_ENCODER),
        memory: Some(MemoryRequirement::new(3.0, 8, true)),
    },
    ModelFile {
        id: "lightonocr-3-4b",
        file: "LightOnOCR-3-4B.Q8_0.gguf",
        bytes: 4_482_403_264,
        sha256: "eb9f84e81a27f1449bd1fc91eb9b9f7eeeec49bd03483af0423839bc1bf5ffd4",
        source: LIGHTON_4B,
        languages: &[],
        pair: Some(&LIGHTON_4B_ENCODER),
        memory: Some(MemoryRequirement::new(6.0, 16, true)),
    },
    ModelFile {
        id: "glm-ocr",
        file: "GLM-OCR-Q8_0.gguf",
        bytes: 950_433_408,
        sha256: "45bc244a6446aff850521dc41f18bc8d7105ad5f0c2c8c28af04e7cc4f4d50b1",
        source: GLM,
        languages: &[],
        pair: Some(&GLM_ENCODER),
        memory: Some(MemoryRequirement::new(2.5, 8, true)),
    },
    ModelFile {
        id: "soma-1x-lite",
        file: "Soma-1X-lite-Q8_0.gguf",
        bytes: 2_012_011_264,
        sha256: "389ee2aa6aa08f22b701f8fe7c208d5de94e44950a0ce6c6ef95e175de8cb901",
        source: SOMA,
        languages: &[],
        pair: Some(&SOMA_ENCODER),
        memory: Some(MemoryRequirement::new(3.6, 8, true)),
    },
];

pub static VISION: ModelSet = ModelSet {
    files: &VISION_MODELS,
    companion: None,
};

/// How a model's answer reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reading {
    /// Blocks of Markdown, each after a placeholder giving its kind and its box on the page,
    /// in thousandths: `![text](80,175,920,225)`.
    Grounded,
    /// XML layout blocks in reading order: `<block label="..." box="x0 y0 x1 y1">…</block>` on a
    /// 0–1000 grid (Soma-1X Lite).
    Blocks,
    /// Markdown for the whole page.
    Plain,
}

/// How one model is asked to read a page: the fixed instruction it was trained with (they take
/// no other), how its answer reads, and the size of image it reads best.
#[derive(Debug)]
pub(super) struct Recipe {
    pub model: &'static str,
    pub prompt: &'static str,
    /// Optional fixed system prompt passed through `-sys` (CLI) or `role: system` (server).
    pub system_prompt: Option<&'static str>,
    /// Optional Jinja chat template passed through `--chat-template` on the CLI fallback.
    pub chat_template: Option<&'static str>,
    reading: Reading,
    /// The longest side of the page image sent, in pixels. The engine resizes larger images to
    /// what the model's encoder takes anyway; sending them smaller saves the time.
    max_side: u32,
    /// The most tokens the page image may take (`--image-max-tokens`): as many as a page of
    /// `max_side` makes, so the engine never makes it smaller. llama.cpp 1.2.0 caps an image at
    /// 2,116 tokens unless told otherwise, where b12110 let GLM-OCR take 4,096 and LightOnOCR-3
    /// as many as its longest side gave; with this the page is read at the size it was
    /// (docs/decisions/2026-12-17-llama-cpp-1-2-0.md).
    pub image_max_tokens: u32,
    /// The most tokens this model's answer may run to (`-n` / `max_tokens`).
    pub max_tokens: u32,
    /// Context window (`-c`): room for any system prompt, the page image's tokens and `max_tokens`.
    pub context: u32,
    quantisation: &'static str,
    /// The graphics builds it reads correctly with, in the order tried. LightOnOCR-3's image
    /// encoder reads wrongly on the Adreno through OpenCL, GLM-OCR's correctly
    /// (docs/decisions/2026-11-06-ocr-graphics-processor.md).
    graphics: &'static [Backend],
}

const RECIPES: [Recipe; 4] = [
    // LightOn's own advice: pages at about 1540 pixels on their longest side. Its encoder
    // (`lightonocr`) makes a token of 28 pixels square (patches of 14, merged two by two), and
    // its preprocessing keeps the longest side at 1540, so a page takes at most 55 × 55 tokens.
    Recipe {
        model: "lightonocr-3-1b",
        prompt: "grounding",
        system_prompt: None,
        chat_template: None,
        reading: Reading::Grounded,
        max_side: 1540,
        image_max_tokens: 55 * 55,
        max_tokens: MAX_TOKENS,
        context: CONTEXT,
        quantisation: "Q8_0",
        graphics: &[Backend::Vulkan],
    },
    // LightOnOCR-3 4B (Qwen3.5 vision, 16×16 patches with 2×2 merge = 32 px square per token):
    // at LightOn's 1540 px long edge a page takes at most 49 × 49 = 2,401 visual tokens, well
    // inside 55 × 55 = 3,025. Uses `--reasoning off` on `llama-server` to suppress Qwen3.5's
    // thinking wrapper while keeping `grounding` block coordinates intact.
    Recipe {
        model: "lightonocr-3-4b",
        prompt: "grounding",
        system_prompt: None,
        chat_template: None,
        reading: Reading::Grounded,
        max_side: 1540,
        image_max_tokens: 55 * 55,
        max_tokens: MAX_TOKENS,
        context: CONTEXT,
        quantisation: "Q8_0",
        graphics: &[Backend::Vulkan],
    },
    // GLM-OCR's encoder (`glm4v`) also makes a token of 28 pixels square; a page of 1800 pixels
    // takes up to 64 × 64 tokens, the 4,096 its preprocessing allowed in b12110.
    Recipe {
        model: "glm-ocr",
        prompt: "Text Recognition:",
        system_prompt: None,
        chat_template: None,
        reading: Reading::Plain,
        max_side: 1800,
        image_max_tokens: 64 * 64,
        max_tokens: MAX_TOKENS,
        context: CONTEXT,
        quantisation: "Q8_0",
        graphics: &[Backend::Vulkan, Backend::OpenCl],
    },
    // Soma-1X Lite (Qwen3.5-2B): 16×16 patches with 2×2 merge = 32 px square per token. At
    // Amini's recommended 1792 px long edge, a page takes at most 56 × 56 = 3,136 visual tokens;
    // the 4.9 KB system prompt takes ~1,200 tokens, so a 12,288 context leaves full room for
    // MAX_TOKENS (6,144) of <block> markup.
    Recipe {
        model: "soma-1x-lite",
        prompt: "Parse the page into layout blocks with their text.",
        system_prompt: Some(SOMA_SYSTEM_PROMPT),
        chat_template: Some(SOMA_CHAT_TEMPLATE),
        reading: Reading::Blocks,
        max_side: 1792,
        image_max_tokens: 56 * 56,
        max_tokens: MAX_TOKENS,
        context: 12_288,
        quantisation: "Q8_0",
        graphics: &[Backend::Vulkan],
    },
];

pub(super) fn recipe(model: &str) -> Option<&'static Recipe> {
    RECIPES.iter().find(|r| r.model == model)
}

/// The most a page's answer may run to. A dense newspaper page in French is about 4,000 tokens;
/// a page that reaches this is marked as cut short.
const MAX_TOKENS: u32 = 6144;
/// Room for the page image's tokens (up to 3,025 for LightOnOCR's encoder, 4,096 for GLM-OCR's:
/// `image_max_tokens`) and the answer.
const CONTEXT: u32 = 10_240;
/// The image's tokens are read in one batch: some encoders need the whole image at once, and
/// llama.cpp would otherwise lower the image's resolution to fit its default batch of 512.
pub(super) const BATCH: u32 = 4096;

const ENGINE_LABEL: &str = "offline OCR model's engine";
const START_LIMIT: Duration = SILENCE;
const ASK_LIMIT: Duration = SILENCE;

struct RunningServer {
    server: Server,
    placement: Placement,
}

pub struct Vision {
    inner: Arc<Inner>,
}

struct Inner {
    models: ModelManager,
    /// The llama.cpp programs, shared with the offline language models, which take turns with
    /// these.
    host: Arc<LlamaHost>,
    checked: Checked,
    /// Seconds a page took on this computer, per device and model, kept in the models' folder.
    speeds: Mutex<Speeds>,
    /// Warm `llama-server` holding the active OCR model and its image encoder.
    server: Mutex<Option<RunningServer>>,
    janitor: Mutex<bool>,
}

const SPEEDS_FILE: &str = "speeds.json";

impl Vision {
    pub fn new(models: ModelManager, host: Arc<LlamaHost>) -> Self {
        let speeds = Speeds::load(models.dir().join(SPEEDS_FILE));
        let inner = Arc::new(Inner {
            models,
            host,
            checked: Checked::default(),
            speeds: Mutex::new(speeds),
            server: Mutex::new(None),
            janitor: Mutex::new(false),
        });
        let releaser: std::sync::Weak<dyn Release> = Arc::downgrade(&inner) as _;
        inner.models.on_remove(releaser);
        Self { inner }
    }

    pub fn models(&self) -> &ModelManager {
        &self.inner.models
    }

    /// Whether this build of the app carries the engine.
    pub fn available(&self) -> bool {
        self.inner.host.available()
    }

    /// Seconds a page has taken on this computer, per model, on the device that model's next
    /// page goes to, from the pages it read last.
    pub fn speeds(&self) -> BTreeMap<String, f32> {
        let speeds = lock(&self.inner.speeds);
        RECIPES
            .iter()
            .filter_map(|recipe| {
                let on = speeds.on(&self.inner.placement(recipe, false));
                on.get(recipe.model).map(|s| (recipe.model.to_owned(), *s))
            })
            .collect()
    }

    /// Where each model's next page goes, without waiting for the graphics processor to be
    /// found: the processor (or Metal) until it is.
    pub fn placements(&self) -> BTreeMap<String, Placement> {
        RECIPES
            .iter()
            .map(|recipe| (recipe.model.to_owned(), self.inner.placement(recipe, false)))
            .collect()
    }
}

impl Inner {
    /// Where this model's next page goes: the first graphics build it reads correctly with that
    /// found a device, else the processor. `wait`: ask the graphics builds for their devices if
    /// they were not asked yet, rather than reading on the processor meanwhile.
    fn placement(&self, recipe: &Recipe, wait: bool) -> Placement {
        self.host.placement(recipe.graphics, wait)
    }

    /// Keeps a running average of the seconds a page takes there, weighted to the latest pages.
    fn record_speed(&self, placement: &Placement, model: &str, seconds: f32) {
        lock(&self.speeds).record(placement, model, seconds);
    }

    /// Unloads the warm OCR server once idle for [`IDLE_UNLOAD`], returning its RAM and VRAM.
    fn sweep(&self) {
        let mut slot = lock(&self.server);
        if slot
            .as_ref()
            .is_some_and(|r| r.server.last_used.elapsed() >= IDLE_UNLOAD)
        {
            drop(slot.take());
            tracing::info!("offline OCR model's engine stopped after it was left unused");
        }
    }
}

impl Release for Inner {
    /// Removing an OCR model in Settings stops the warm server first so Windows can unlink the
    /// files and memory is freed immediately.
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
    cpu::ensure("offline OCR models", "use Tesseract or a cloud model")
}

fn find(model: &str) -> Result<(&'static ModelFile, &'static Recipe), ProviderError> {
    VISION_MODELS
        .iter()
        .find(|m| m.id == model)
        .zip(recipe(model))
        .ok_or_else(|| ProviderError::Unsupported(format!("Unknown offline OCR model {model}")))
}

/// The engine's arguments for one page.
fn arguments(
    model: &std::path::Path,
    encoder: &std::path::Path,
    page: &std::path::Path,
    recipe: &Recipe,
    threads: i32,
) -> Vec<String> {
    let path = |p: &std::path::Path| p.to_string_lossy().into_owned();
    // `<__media__>` places the image, the instruction follows it, and a line break ends it as the
    // models' own chat templates do (`<|image_pad|>grounding\n<|im_end|>`): without it
    // LightOnOCR ignored `grounding` and wrote no block positions.
    let prompt = format!("<__media__>{}\n", recipe.prompt);
    let mut args = vec![
        "-m".to_owned(),
        path(model),
        "--mmproj".to_owned(),
        path(encoder),
        "--image".to_owned(),
        path(page),
        "--image-max-tokens".to_owned(),
        recipe.image_max_tokens.to_string(),
        "-p".to_owned(),
        prompt,
        "--jinja".to_owned(),
        // Greedy decoding: the same page reads the same each time, as the cache assumes.
        "--temp".to_owned(),
        "0".to_owned(),
        "-n".to_owned(),
        recipe.max_tokens.to_string(),
        "-c".to_owned(),
        recipe.context.to_string(),
        "-b".to_owned(),
        BATCH.to_string(),
        "-ub".to_owned(),
        BATCH.to_string(),
        "-t".to_owned(),
        threads.to_string(),
        // Every layer on the graphics processor where the engine has one (Metal, or the Vulkan
        // build on the device `device.rs` names); ignored by the processor-only build.
        "-ngl".to_owned(),
        "99".to_owned(),
        // The warm-up pass only helps a program that answers many requests. Without it the
        // image encoder's memory is set aside for this page when it is read, not for the
        // largest image `--image-max-tokens` allows.
        "--no-warmup".to_owned(),
    ];
    if let Some(sys) = recipe.system_prompt {
        args.push("-sys".to_owned());
        args.push(sys.to_owned());
    }
    if let Some(template) = recipe.chat_template {
        args.push("--chat-template".to_owned());
        args.push(template.to_owned());
    }
    args
}

#[async_trait]
impl Provider for Vision {
    fn id(&self) -> ProviderId {
        ProviderId::new(VISION_ID)
    }

    fn needs_key(&self) -> bool {
        false
    }

    fn check_ready(&self, model: &str, _languages: &LanguageChoice) -> Result<(), ProviderError> {
        self.inner.host.llama()?;
        ensure_cpu()?;
        let (file, _) = find(model)?;
        if self.inner.models.is_ready(file) {
            Ok(())
        } else {
            Err(ProviderError::NotInstalled(model.to_owned()))
        }
    }

    fn accepted_inputs(&self, task: Task) -> &'static [&'static str] {
        match task {
            Task::TextExtraction => &["image/png", "image/jpeg"],
            _ => &[],
        }
    }

    fn request_settings(&self, task: Task, model: &str, _tuning: &Tuning) -> Vec<RequestSetting> {
        let (Task::TextExtraction, Ok((file, recipe))) = (task, find(model)) else {
            return Vec::new();
        };
        let mut settings = vec![
            RequestSetting::new("engine", format!("llama.cpp {}", self.inner.host.version())),
            RequestSetting::new("model_file", file.file),
            RequestSetting::new("model_sha256", file.sha256),
            RequestSetting::new("quantisation", recipe.quantisation),
            RequestSetting::new("instruction", recipe.prompt),
            RequestSetting::new("temperature", 0),
            RequestSetting::new("max_output_tokens", recipe.max_tokens),
            RequestSetting::new("image_max_side", recipe.max_side),
            RequestSetting::new("image_max_tokens", recipe.image_max_tokens),
        ];
        if let Some(encoder) = file.pair {
            settings.push(RequestSetting::new("encoder_file", encoder.file));
            settings.push(RequestSetting::new("encoder_sha256", encoder.sha256));
        }
        settings
    }

    /// The fixed settings, and where the model runs on this computer: `process` reads the page
    /// there or, if that changed meanwhile, asks for it to be sent again.
    fn sent_settings(&self, request: &ProcessRequest<'_>, _batched: bool) -> Vec<RequestSetting> {
        let mut settings = self.request_settings(request.task, request.model, request.tuning);
        if let (false, Ok((_, recipe))) = (settings.is_empty(), find(request.model)) {
            let placement = self.inner.placement(recipe, true);
            settings.push(RequestSetting::new("device", placement.kind()));
            if let Some(name) = placement.device_name() {
                settings.push(RequestSetting::new("device_name", name));
            }
            if placement.encoder_only() {
                settings.push(RequestSetting::new("device_runs", "image encoder"));
            }
        }
        settings
    }

    async fn process(
        &self,
        _key: &ApiKey,
        request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        if request.task != Task::TextExtraction || !request.input.mime.starts_with("image/") {
            return Err(ProviderError::Unsupported(format!(
                "Offline OCR models read page images, not {}",
                request.input.mime
            )));
        }
        ensure_cpu()?;
        let (model, recipe) = find(request.model)?;
        // Where `sent_settings` said, just before, that this page would be read.
        let planned = self.inner.placement(recipe, true);
        host::sweep_idle(&self.inner, &self.inner.janitor, Inner::sweep);
        let inner = self.inner.clone();
        let bytes = request.input.bytes.clone();
        let mime = request.input.mime.clone();
        let stop = request.stop.clone();
        let (raw_text, truncated, version) = tokio::task::spawn_blocking(move || {
            let _turn = inner.host.turn();
            // A pause that came while waiting for the turn.
            if stop.is_stopped() {
                return Err(ProviderError::Interrupted);
            }
            // The page is being read from here: a pause lets it finish, only a stop at once
            // ends it.
            let stop = stop.in_flight();
            // A page failed on the graphics processor, or Settings changed, while this one
            // waited: sent again, its record names where it is read.
            let placement = inner.placement(recipe, true);
            if placement != planned {
                return Err(ProviderError::Transient(
                    "Offline OCR models moved to another device; the page is read again there"
                        .into(),
                ));
            }
            let llama = inner.host.program(&placement)?;
            let leases = inner.checked.leases(&inner.models, model)?;
            let (image, extension) = page_image(&bytes, &mime, recipe.max_side)?;
            let logical = std::thread::available_parallelism().map_or(2, usize::from);
            let request_fp = fingerprint(&[recipe.model.as_bytes(), &bytes]);

            // Warm `llama-server` for CPU, Metal, and Vulkan; fall back to `llama-mtmd-cli` for
            // OpenCL (Adreno, which has no server build) or server-less test fixtures.
            if !placement.encoder_only() && llama.server_command().is_some() {
                let image_mime = if extension == "png" {
                    "image/png"
                } else {
                    "image/jpeg"
                };
                let body = chat_body(recipe, &image, image_mime)?;
                let mut slot = lock(&inner.server);
                if slot
                    .as_ref()
                    .is_some_and(|r| r.server.model != model.id || r.placement != placement)
                {
                    drop(slot.take());
                }
                let started = Instant::now();
                if slot.is_none() {
                    let Some((program, mut command)) = llama.server_command() else {
                        unreachable!("checked llama.server_command().is_some() above");
                    };
                    let path = |p: &std::path::Path| p.to_string_lossy().into_owned();
                    command.args(server_arguments(
                        &path(leases[0].path()),
                        &path(leases[1].path()),
                        recipe,
                        threads(logical),
                    ));
                    command.args(placement.arguments());
                    let server = match Server::start(
                        program,
                        command,
                        model.id,
                        ENGINE_LABEL,
                        &stop,
                        START_LIMIT,
                    ) {
                        Ok(server) => server,
                        Err(err) => {
                            let _ =
                                inner
                                    .host
                                    .settle(&placement, request_fp, Err(err), Work::Page)?;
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
                        "The offline OCR model did not start".into(),
                    ));
                };
                let replied = running
                    .server
                    .post("/v1/chat/completions", &body, &stop, ASK_LIMIT);
                let parsed = replied.and_then(|reply| parse_reply(&reply, recipe.max_tokens));
                if parsed.is_err() {
                    drop(slot.take());
                }
                let elapsed = started.elapsed();
                let run_outcome = match &parsed {
                    Ok(answer) => Ok(Run {
                        text: String::new(),
                        generated: answer.generated,
                        read: None,
                        elapsed,
                    }),
                    Err(e) => Err(e.clone()),
                };
                let _ = inner
                    .host
                    .settle(&placement, request_fp, run_outcome, Work::Page)?;
                let answer = match parsed {
                    Ok(answer) => answer,
                    Err(e) => {
                        return Err(ProviderError::Other(format!(
                            "The offline OCR model failed: {e:?}"
                        )));
                    }
                };
                inner.record_speed(&placement, recipe.model, elapsed.as_secs_f32());
                tracing::info!(
                    model = recipe.model,
                    device = placement.kind(),
                    seconds = elapsed.as_secs_f32(),
                    tokens = ?answer.generated,
                    "offline OCR page read"
                );
                return Ok((
                    answer.text,
                    answer.truncated,
                    inner.host.version().to_owned(),
                ));
            }

            let page = PageFile::write(inner.host.scratch(), &image, extension)?;
            let mut args = arguments(
                leases[0].path(),
                leases[1].path(),
                page.path(),
                recipe,
                threads(logical),
            );
            args.extend(placement.arguments());
            // A failure on the graphics processor sends the page back to the engine, which
            // reads it again on the processor; whether the device is then given up depends on
            // how that goes (`device::verdict`).
            let run =
                inner
                    .host
                    .settle(&placement, request_fp, llama.run(&args, &stop), Work::Page)?;
            inner.record_speed(&placement, recipe.model, run.elapsed.as_secs_f32());
            tracing::info!(
                model = recipe.model,
                device = placement.kind(),
                seconds = run.elapsed.as_secs_f32(),
                tokens = ?run.generated,
                "offline OCR page read"
            );
            let truncated = run.generated.is_some_and(|n| n >= recipe.max_tokens);
            Ok((run.text, truncated, inner.host.version().to_owned()))
        })
        .await
        .map_err(|e| {
            ProviderError::Other(format!("The offline OCR model stopped unexpectedly: {e}"))
        })??;
        let answer = if truncated {
            without_runaway(&raw_text)
        } else {
            raw_text
        };
        let (text, regions) = match recipe.reading {
            Reading::Grounded => grounded(&answer),
            Reading::Blocks => blocks(&answer),
            Reading::Plain => (answer.trim().to_owned(), Vec::new()),
        };
        Ok(ProcessOutput {
            decisions: Vec::new(),
            text,
            segments: Vec::new(),
            detected_language: None,
            usage: Usage {
                pages: 1,
                ..Usage::default()
            },
            model_version: Some(format!(
                "{} llama.cpp {version}",
                model.file.trim_end_matches(".gguf")
            )),
            fields: Vec::new(),
            regions,
            truncated,
            cut_reason: kalamu_core::CutReason::Limit,
            warnings: Vec::new(),
            timing: None,
        })
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        Ok(VISION_MODELS
            .iter()
            .filter(|m| self.inner.models.is_ready(m))
            .map(|m| m.id.to_owned())
            .collect())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use crate::llama::Llama;
    use kalamu_core::LanguageCode;

    /// A page from the repository's samples.
    fn sample(name: &str) -> std::path::PathBuf {
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../samples")
            .join(name)
    }

    /// Results are cached under the model's id, which holds neither the files' revision nor
    /// llama.cpp's build: a new conversion of a model, or a new llama.cpp in
    /// `scripts/llama.json`, would otherwise reuse pages read by the old one. When this fails,
    /// decide whether the new one reads differently; if it may, give the model a new id (here
    /// and in the catalogue) so earlier results stay theirs, then update the values below.
    ///
    /// The engine the ids were decided for: 1.2.0, which reads a page at the size b12110 did
    /// (`image_max_tokens`) and wrote the same text in the workflow's comparison, so a page
    /// b12110 read stays the model's (docs/decisions/2026-12-17-llama-cpp-1-2-0.md). A branch
    /// that moves to a newer one lists both until the workflow has pinned it there, after its
    /// builds pass.
    #[test]
    fn a_new_engine_or_model_file_is_a_decision_about_the_model_id() {
        let pin: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/llama.json"),
            )
            .unwrap(),
        )
        .unwrap();
        let version = pin["version"].as_str().unwrap();
        assert!(["v1.2.0"].contains(&version), "{version}");
        let files: Vec<(&str, &str)> = VISION_MODELS
            .iter()
            .flat_map(|m| std::iter::once(m).chain(m.pair))
            .map(|f| (f.id, &f.sha256[..8]))
            .collect();
        assert_eq!(
            files,
            [
                ("lightonocr-3-1b", "2cf9771a"),
                ("lightonocr-3-1b-encoder", "7bbf40e6"),
                ("lightonocr-3-4b", "eb9f84e8"),
                ("lightonocr-3-4b-encoder", "fd5acde1"),
                ("glm-ocr", "45bc244a"),
                ("glm-ocr-encoder", "9c4b58e3"),
                ("soma-1x-lite", "389ee2aa"),
                ("soma-1x-lite-encoder", "39682081"),
            ]
        );
    }

    #[test]
    fn every_model_has_a_recipe_and_an_encoder() {
        for model in &VISION_MODELS {
            assert!(recipe(model.id).is_some(), "{} has no recipe", model.id);
            assert!(model.pair.is_some(), "{} has no image encoder", model.id);
        }
        assert_eq!(RECIPES.len(), VISION_MODELS.len());
    }

    #[test]
    fn a_large_page_is_sent_at_the_size_the_model_reads() {
        let page = image::DynamicImage::new_luma8(3000, 2000);
        let mut jpeg = std::io::Cursor::new(Vec::new());
        page.write_to(&mut jpeg, image::ImageFormat::Jpeg).unwrap();
        let (bytes, extension) = page_image(jpeg.get_ref(), "image/jpeg", 1540).unwrap();
        assert_eq!(extension, "png");
        let resized = image::load_from_memory(&bytes).unwrap();
        assert_eq!((resized.width(), resized.height()), (1540, 1027));
        let (same, extension) = page_image(jpeg.get_ref(), "image/jpeg", 4000).unwrap();
        assert_eq!((same.len(), extension), (jpeg.get_ref().len(), "jpg"));
    }

    #[test]
    fn the_arguments_name_the_files_and_the_fixed_settings() {
        let lighton = recipe("lightonocr-3-1b").unwrap();
        let args = arguments(
            std::path::Path::new("m.gguf"),
            std::path::Path::new("e.gguf"),
            std::path::Path::new("p.png"),
            lighton,
            4,
        );
        let pair = |flag: &str| {
            let i = args.iter().position(|a| a == flag).unwrap();
            args[i + 1].clone()
        };
        assert_eq!(pair("-m"), "m.gguf");
        assert_eq!(pair("--mmproj"), "e.gguf");
        assert_eq!(pair("--image"), "p.png");
        assert_eq!(pair("-p"), "<__media__>grounding\n");
        assert_eq!(pair("--temp"), "0");
        assert_eq!(pair("-t"), "4");
        assert_eq!(pair("--image-max-tokens"), "3025");
        assert!(args.iter().any(|a| a == "--no-warmup"));
        assert!(!args.iter().any(|a| a == "-sys" || a == "--chat-template"));

        let soma = recipe("soma-1x-lite").unwrap();
        let soma_args = arguments(
            std::path::Path::new("s.gguf"),
            std::path::Path::new("se.gguf"),
            std::path::Path::new("p.png"),
            soma,
            4,
        );
        let spair = |flag: &str| {
            let i = soma_args.iter().position(|a| a == flag).unwrap();
            soma_args[i + 1].clone()
        };
        assert_eq!(spair("--image-max-tokens"), "3136");
        assert_eq!(spair("-c"), "12288");
        assert!(spair("-sys").contains("<block label="));
        assert!(spair("--chat-template").contains("<think>\n\n</think>"));
    }

    /// The page image's tokens are read in one batch, and leave the answer its room.
    #[test]
    fn a_page_image_fits_the_batch_and_the_context() {
        for recipe in &RECIPES {
            assert!(recipe.image_max_tokens <= BATCH, "{}", recipe.model);
            let sys_tokens = recipe
                .system_prompt
                .map_or(0, |s| (s.len() as u32).div_ceil(3));
            assert!(
                recipe.image_max_tokens + sys_tokens + recipe.max_tokens <= recipe.context,
                "{}",
                recipe.model
            );
        }
    }

    #[test]
    fn the_catalogue_matches_what_the_models_can_do() {
        let catalog = kalamu_catalog::Catalog::bundled();
        for recipe in &RECIPES {
            let model = catalog
                .model(&ProviderId::new(VISION_ID), recipe.model)
                .unwrap();
            assert!(!model.accepts_prompt && !model.takes_language);
            assert_eq!(
                model.layout,
                matches!(recipe.reading, Reading::Grounded | Reading::Blocks),
                "{}",
                model.id
            );
            let vision = Vision::new(
                ModelManager::new(".".into(), &VISION),
                Arc::new(LlamaHost::none()),
            );
            for input in &model.inputs {
                assert!(
                    vision
                        .accepted_inputs(Task::TextExtraction)
                        .contains(&input.as_str())
                );
            }
        }
    }

    #[test]
    fn a_model_needs_the_engine_and_both_files() {
        let dir = tempfile::tempdir().unwrap();
        let without = Vision::new(
            ModelManager::new(dir.path().to_owned(), &VISION),
            Arc::new(LlamaHost::none()),
        );
        assert!(!without.available());
        assert!(matches!(
            without.check_ready("glm-ocr", &LanguageChoice::Auto),
            Err(ProviderError::Unsupported(_))
        ));
        let engine = Llama::at(dir.path().join("llama-mtmd-cli"));
        let with = Vision::new(
            ModelManager::new(dir.path().to_owned(), &VISION),
            Arc::new(LlamaHost::new(
                Some(engine),
                Vec::new(),
                true,
                None,
                dir.path().to_owned(),
                dir.path().join("scratch"),
            )),
        );
        let french = LanguageChoice::Explicit(vec![LanguageCode::new("fr")]);
        if cpu::missing_features().is_empty() {
            assert_eq!(
                with.check_ready("glm-ocr", &french),
                Err(ProviderError::NotInstalled("glm-ocr".into()))
            );
        }
        assert!(matches!(
            with.check_ready("nothing", &french),
            Err(ProviderError::Unsupported(_))
        ));
    }

    /// A real page through the real engine, when both are at hand: `VISION_SMOKE_DIR` names a
    /// folder holding the pinned model files, and `KALAMU_LLAMA_DIR` the engine. Run with
    /// `cargo test -p kalamu-offline vision::tests::smoke -- --ignored --nocapture`.
    #[tokio::test]
    #[ignore = "needs the engine and a model"]
    async fn smoke() {
        let dir = std::env::var("VISION_SMOKE_DIR").unwrap();
        let llama = Llama::locate(&[]).expect("KALAMU_LLAMA_DIR names the engine's folder");
        // The graphics builds too, when they are in the same folder and find a device.
        let graphics = [
            Llama::locate_vulkan(&[]).map(|p| (Backend::Vulkan, p)),
            Llama::locate_opencl(&[]).map(|p| (Backend::OpenCl, p)),
        ]
        .into_iter()
        .flatten()
        .collect();
        let host = Arc::new(LlamaHost::new(
            Some(llama),
            graphics,
            true,
            None,
            std::env::temp_dir().join("kalamu-opencl-kernels"),
            std::env::temp_dir().join("kalamu-offline-scratch"),
        ));
        host.find_graphics_processor();
        let vision = Vision::new(ModelManager::new(dir.into(), &VISION), host);
        println!("== reading on {:?}", vision.placements());
        let page = std::fs::read(sample("bulletin-page.jpg")).unwrap();
        let input = kalamu_core::PreparedInput {
            piece: kalamu_core::PieceRef::page(1),
            mime: "image/jpeg".into(),
            bytes: page,
            file_name: "bulletin-p1.jpg".into(),
        };
        for model in VISION_MODELS.iter().filter(|m| vision.models().is_ready(m)) {
            let started = std::time::Instant::now();
            let output = vision
                .process(
                    &ApiKey::new(""),
                    ProcessRequest {
                        questions: None,
                        task: Task::TextExtraction,
                        model: model.id,
                        prompt: "",
                        user_prompt: "",
                        input: &input,
                        languages: &LanguageChoice::Auto,
                        options: &kalamu_core::SetupOptions::default(),
                        tuning: &Tuning::default(),
                        analysis: None,
                        stop: &kalamu_core::StopSignal::default(),
                    },
                )
                .await
                .unwrap();
            println!(
                "== {} ({:.1} s, {} blocks)\n{}",
                model.id,
                started.elapsed().as_secs_f32(),
                output.regions.len(),
                output.text
            );
            assert!(
                output.text.to_uppercase().contains("BULLETIN"),
                "{}",
                output.text
            );
        }
    }
}
