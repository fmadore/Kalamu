//! Offline OCR vision models on this computer: text extraction from page images with
//! vision-language models (LightOnOCR-3 1B and 4B, GLM-OCR, Soma-1X Lite, and three trained for one
//! material: German handwriting, printed Arabic, Urdu), for the print and handwriting Tesseract
//! reads badly (degraded type, old newspapers in columns, mixed layouts,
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
//! blocks do; Soma-1X Lite returns `<block>` regions; the others return the text alone. Language
//! models can also write text that is not on the page; the catalogue's descriptions say so.

mod answer;
mod command;
mod models;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use kalamu_core::page_blocks::{blocks, without_runaway};
use kalamu_core::{
    ApiKey, LanguageChoice, ProcessOutput, ProcessRequest, Provider, ProviderError, ProviderId,
    RequestSetting, Task, Tuning, Usage,
};

use crate::cpu::{self, threads};
use crate::device::{Placement, Speeds};
use crate::host::{LlamaHost, Work, fingerprint, lock};
use crate::llama::{PageFile, PageSize, SILENCE, page_image_at};
use crate::llama_server::{
    Server, Wanted, Warm, off_the_runtime, same_device, take_turn, version_of,
};
use crate::models::{ModelFile, ModelManager};

use answer::{grounded, lines, plain};
use command::{chat_body, parse_reply, server_arguments};
use models::{RECIPES, Reading, Recipe, recipe};
pub use models::{VISION, VISION_MODELS};

pub const VISION_ID: &str = "local-ocr";

/// The image's tokens are read in one batch: some encoders need the whole image at once, and
/// llama.cpp would otherwise lower the image's resolution to fit its default batch of 512.
pub(super) const BATCH: u32 = 4096;

const ENGINE_LABEL: &str = "offline OCR model's engine";
const START_LIMIT: Duration = SILENCE;

pub struct Vision {
    inner: Arc<Inner>,
}

struct Inner {
    models: ModelManager,
    /// The llama.cpp programs, shared with the offline language models, which take turns with
    /// these.
    host: Arc<LlamaHost>,
    /// Seconds a page took on this computer, per device and model, kept in the models' folder.
    speeds: Mutex<Speeds>,
    /// Warm `llama-server` holding the active OCR model and its image encoder.
    warm: Warm,
}

const SPEEDS_FILE: &str = "speeds.json";

impl Vision {
    pub fn new(models: ModelManager, host: Arc<LlamaHost>) -> Self {
        let speeds = Speeds::load(models.dir().join(SPEEDS_FILE));
        let inner = Arc::new(Inner {
            warm: Warm::new(&host, &models, ENGINE_LABEL),
            models,
            host,
            speeds: Mutex::new(speeds),
        });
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
    let prompt = match recipe.prompt {
        "" => "<__media__>".to_owned(),
        prompt => format!("<__media__>{prompt}\n"),
    };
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
    if let Some(repeats) = recipe.repeats {
        args.push("--repeat-penalty".to_owned());
        args.push(repeats.penalty.to_string());
        args.push("--repeat-last-n".to_owned());
        args.push(repeats.window.to_string());
    }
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
        ];
        match recipe.size {
            PageSize::Longest(side) => settings.push(RequestSetting::new("image_max_side", side)),
            PageSize::Page(pixels) => settings.push(RequestSetting::new("image_pixels", pixels)),
            PageSize::Between(least, most) => {
                settings.push(RequestSetting::new("image_least_pixels", least));
                settings.push(RequestSetting::new("image_most_pixels", most));
            }
        }
        settings.push(RequestSetting::new(
            "image_max_tokens",
            recipe.image_max_tokens,
        ));
        if let Some(repeats) = recipe.repeats {
            settings.push(RequestSetting::new("repeat_penalty", repeats.penalty));
            settings.push(RequestSetting::new("repeat_last_n", repeats.window));
        }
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
        self.inner.warm.keep_swept();
        let inner = self.inner.clone();
        let bytes = request.input.bytes.clone();
        let mime = request.input.mime.clone();
        let stop = request.stop.clone();
        let (raw_text, truncated, version) = off_the_runtime("The offline OCR model", move || {
            // Before the turn, so the page is ready when the one before it ends and the model
            // does not wait while it is made smaller: a second for a newspaper page.
            let (image, extension) = page_image_at(&bytes, &mime, recipe.size)?;
            // Where `sent_settings` said, just before, that this page would be read. Asked here,
            // off the runtime's workers: it may wait for the graphics builds to list their
            // devices.
            let planned = inner.placement(recipe, true);
            let (turn, stop) = take_turn(&inner.host, &stop)?;
            let placement = inner.placement(recipe, true);
            same_device(
                &planned,
                &placement,
                "Offline OCR models moved to another device; the page is read again there",
            )?;
            let llama = inner.host.program(&placement)?;
            let leases = inner.models.verified_leases(model)?;
            let logical = std::thread::available_parallelism().map_or(2, usize::from);
            let request_fp = fingerprint(&[recipe.model.as_bytes(), &bytes]);

            // Warm `llama-server` for CPU, Metal, and Vulkan; fall back to `llama-mtmd-cli` for
            // OpenCL (Adreno, which has no server build) or server-less test fixtures.
            if let Some((program, mut command)) =
                llama.server_command().filter(|_| !placement.encoder_only())
            {
                let image_mime = if extension == "png" {
                    "image/png"
                } else {
                    "image/jpeg"
                };
                let body = chat_body(recipe, &image, image_mime)?;
                let started = Instant::now();
                let asked = inner.warm.with(
                    &turn,
                    Wanted::of(model, &leases, placement.clone()),
                    || {
                        let path = |p: &std::path::Path| p.to_string_lossy().into_owned();
                        command.args(server_arguments(
                            &path(leases[0].path()),
                            &path(leases[1].path()),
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
                        parse_reply(&reply, recipe.max_tokens)
                    },
                );
                let elapsed = started.elapsed();
                // A failure on the graphics processor sends the page back to the engine, which
                // reads it again on the processor; any other comes back in the engine's own
                // words, as a researcher reads them.
                let answer = inner
                    .host
                    .settle(&placement, request_fp, asked, Work::Page)?;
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
        .await?;
        let answer = if truncated {
            without_runaway(&raw_text)
        } else {
            raw_text
        };
        let (text, regions) = match recipe.reading {
            Reading::Grounded => grounded(&answer),
            Reading::Blocks => blocks(&answer),
            Reading::Plain => (plain(&answer), Vec::new()),
            Reading::Lines => (lines(&answer), Vec::new()),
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
            model_version: Some(version_of(model, &version)),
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
mod tests;
