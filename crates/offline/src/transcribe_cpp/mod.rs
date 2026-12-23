//! The speech models transcribe.cpp runs on this computer, through `helpers/transcribe-helper`:
//! Cohere Transcribe 2, and GigaAM Multilingual for Central Asia and the Caucasus. Nothing leaves
//! the computer and no key is needed. Each is a [`Family`], a provider of its own with its
//! models, its languages and its helper process; everything else is the same.
//!
//! `transcribe-cpp` statically links its own ggml, which shares 632 global symbol names with
//! whisper.cpp's ggml, so inference always runs in the separate `transcribe-helper` process over
//! the shared length-prefixed stdin/stdout protocol (`speech_protocol.rs`, `speech_helper.rs`).
//! It runs on the processor on every system and shares with Whisper what `transcription/` holds:
//! the CPU instruction-set gate, silence-cut windows (`audio.rs`), Silero
//! voice-activity detection (`vad.rs`, essential because Cohere Nano hallucinates over pure
//! silence), post-processing (`text.rs`) and the slot that keeps one model loaded (`slot.rs`).
//! The families, their model files and their languages are in `models.rs`.

mod models;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use kalamu_core::{
    ApiKey, LanguageChoice, LanguageCode, ProcessOutput, ProcessRequest, Provider, ProviderError,
    ProviderId, RequestSetting, Segment, SetupOptions, StopSignal, Task, Tuning,
};

use crate::cpu::threads;
use crate::diarize::{self, Diarizer};
use crate::models::{ModelFile, ModelLease, ModelManager};
use crate::speech_helper::{Failure, TRANSCRIBE_TIMEOUTS, Worker};
use crate::speech_protocol::Decode;
use crate::transcription::audio::{to_float, windows};
use crate::transcription::text::without_loops;
use crate::transcription::vad::Vad;
use crate::transcription::window::{padded, preview, push_lines, speech_in};
use crate::transcription::{
    Loaded, SAMPLE_RATE, Slot, accepted_inputs, diarizer_ready, ensure_cpu, ensure_pcm,
    label_speakers, output, voice_detection,
};

pub use models::{
    COHERE, COHERE_FAMILY, COHERE_ID, FAMILIES, Family, GIGAAM, GIGAAM_FAMILY, GIGAAM_ID,
};

/// The helper's file name, beside the app's executable (Tauri's sidecar layout).
const HELPER: &str = "transcribe-helper";
/// Provenance runtime label, matching the pinned `transcribe-cpp` version in `helpers/transcribe-helper`.
const RUNTIME: &str = "transcribe-cpp-0.6.0";

/// One family of models run by transcribe.cpp, as a provider.
pub struct TranscribeCpp {
    inner: Arc<Inner>,
}

struct Inner {
    family: &'static Family,
    models: ModelManager,
    helper: Option<PathBuf>,
    /// The helper kept running with its model between pieces.
    slot: Arc<Slot<Worker>>,
    diarizer: Option<Arc<Diarizer>>,
}

impl TranscribeCpp {
    /// `family` with its models kept in `dir`, run by `helper` when this copy of the app
    /// carries it.
    pub fn new(
        family: &'static Family,
        dir: PathBuf,
        helper: Option<PathBuf>,
        diarizer: Option<Arc<Diarizer>>,
    ) -> Self {
        let models = ModelManager::new(dir, family.set);
        let slot = Slot::new(
            &models,
            "releasing an idle transcribe-helper",
            "releasing a deleted transcribe-helper model",
        );
        Self {
            inner: Arc::new(Inner {
                family,
                models,
                helper,
                slot,
                diarizer,
            }),
        }
    }

    /// The `transcribe-helper` program among `dirs`, when this copy of the app carries it.
    pub fn locate_helper(dirs: &[PathBuf]) -> Option<PathBuf> {
        let name = format!("{HELPER}{}", std::env::consts::EXE_SUFFIX);
        dirs.iter().map(|dir| dir.join(&name)).find(|p| p.is_file())
    }

    /// The family it runs.
    pub fn family(&self) -> &'static Family {
        self.inner.family
    }

    pub fn models(&self) -> &ModelManager {
        &self.inner.models
    }

    /// Whether this copy of Kalamu carries `transcribe-helper`.
    pub fn available(&self) -> bool {
        self.inner.helper.is_some()
    }

    /// Starts, once, the task that stops a helper left unused for
    /// [`IDLE_UNLOAD`](crate::host::IDLE_UNLOAD).
    fn start_janitor(&self) {
        self.inner.slot.start_janitor();
    }

    /// Releases the helper and the voice-activity model, waiting at most `limit` for an active
    /// transcription to finish its turn.
    pub fn release(&self, limit: Duration) -> bool {
        self.inner.slot.release(limit)
    }
}

impl Inner {
    fn no_engine(&self) -> ProviderError {
        ProviderError::Unsupported(format!(
            "This copy of Kalamu was built without the {} engine",
            self.family.name
        ))
    }

    fn failed(&self, e: impl std::fmt::Display) -> ProviderError {
        ProviderError::Other(format!("{} failed: {e}", self.family.name))
    }

    fn load(
        &self,
        existing: Option<Loaded<Worker>>,
        lease: &ModelLease,
        stop: &StopSignal,
    ) -> Result<Loaded<Worker>, ProviderError> {
        let program = self.helper.as_deref().ok_or_else(|| self.no_engine())?;
        let model = lease.model;
        if let Some(loaded) = existing {
            if loaded.model.id == model.id {
                return Ok(loaded);
            }
            drop(loaded);
        }
        let worker =
            Worker::start_with_timeouts(program, lease, TRANSCRIBE_TIMEOUTS, None, Some(stop))
                .map_err(|failure| match failure {
                    Failure::Stopped => ProviderError::Interrupted,
                    Failure::Failed(reason) => self.failed(reason),
                })?;
        tracing::info!(model = model.id, "transcribe-helper model loaded");
        Ok(Loaded {
            engine: worker,
            model,
            last_used: Instant::now(),
        })
    }
}

impl Family {
    fn model(&self, id: &str) -> Result<&'static ModelFile, ProviderError> {
        self.set
            .find(id)
            .ok_or_else(|| ProviderError::Unsupported(format!("Unknown {} model {id}", self.name)))
    }

    fn reads(&self, code: &LanguageCode) -> bool {
        self.languages.contains(&code.as_str())
    }

    /// The language to ask for: the researcher's single choice when it is one the family reads,
    /// otherwise `None`, which leaves it to the model.
    fn language(&self, choice: &LanguageChoice) -> Option<String> {
        match choice.codes() {
            [one] if self.reads(one) => Some(one.as_str().to_owned()),
            _ => None,
        }
    }

    /// Refuses languages none of which the family reads, before a job starts: left to itself a
    /// model would write one of its own for a recording in another. No choice, or several with
    /// one it reads among them, is left to the model.
    fn readable(&self, choice: &LanguageChoice) -> Result<(), ProviderError> {
        let codes = choice.codes();
        if codes.is_empty() || codes.iter().any(|code| self.reads(code)) {
            return Ok(());
        }
        let asked: Vec<&str> = codes.iter().map(|code| code.as_str()).collect();
        Err(ProviderError::Unsupported(format!(
            "{} does not read {}; choose Whisper or a cloud model",
            self.name,
            asked.join(", ")
        )))
    }
}

/// These models write the language spoken, never English from another.
fn no_translation(model: &str, translate: bool) -> Result<(), ProviderError> {
    if translate {
        Err(ProviderError::Unsupported(format!(
            "{model} does not translate into English"
        )))
    } else {
        Ok(())
    }
}

fn transcribe(
    worker: &mut Worker,
    samples: &[f32],
    window: usize,
    language: Option<&str>,
    mut vad: Option<&mut Vad>,
    stop: &StopSignal,
    on_preview: Option<&(dyn Fn(String) + Send + Sync)>,
) -> Result<Vec<Segment>, Failure> {
    let threads = threads(std::thread::available_parallelism().map_or(2, usize::from));
    let mut segments = Vec::new();
    let spans = windows(samples, window);
    let total = spans.len();
    for (window_index, (start, end)) in spans.into_iter().enumerate() {
        if stop.is_stopped() {
            return Err(Failure::Stopped);
        }
        // No speech in this window: skip it so Cohere Nano does not hallucinate over pure
        // silence.
        let Some(speech) = speech_in(&samples[start..end], vad.as_deref_mut()) else {
            continue;
        };
        let audio = padded(&speech);
        let decode = Decode {
            language: language.map(str::to_owned),
            translate: false,
            threads,
            prompt: Vec::new(),
        };
        let lines = worker.decode(&decode, &audio, stop)?;
        push_lines(&mut segments, lines, start, &speech, |_, _| true);
        preview(on_preview, window_index, total, &segments);
    }
    Ok(without_loops(segments))
}

#[async_trait]
impl Provider for TranscribeCpp {
    fn id(&self) -> ProviderId {
        ProviderId::new(self.inner.family.id)
    }

    fn needs_key(&self) -> bool {
        false
    }

    fn check_ready(&self, model: &str, languages: &LanguageChoice) -> Result<(), ProviderError> {
        ensure_cpu()?;
        if !self.available() {
            return Err(self.inner.no_engine());
        }
        let family = self.inner.family;
        let file = family.model(model)?;
        family.readable(languages)?;
        if self.inner.models.is_installed(file) {
            Ok(())
        } else {
            Err(ProviderError::NotInstalled(model.to_owned()))
        }
    }

    fn check_ready_with_options(
        &self,
        model: &str,
        languages: &LanguageChoice,
        options: &SetupOptions,
    ) -> Result<(), ProviderError> {
        self.check_ready(model, languages)?;
        no_translation(model, options.translate)?;
        diarizer_ready(self.inner.diarizer.as_ref(), options.diarize)
    }

    fn accepted_inputs(&self, task: Task) -> &'static [&'static str] {
        accepted_inputs(task)
    }

    fn request_settings(&self, task: Task, _model: &str, _tuning: &Tuning) -> Vec<RequestSetting> {
        if task != Task::AudioTranscription {
            return Vec::new();
        }
        vec![
            RequestSetting::new("window_seconds", self.inner.family.window / SAMPLE_RATE),
            RequestSetting::new("repetition_guard", true),
            RequestSetting::new("helper", HELPER),
            RequestSetting::new("runtime", RUNTIME),
        ]
    }

    fn sent_settings(&self, request: &ProcessRequest<'_>, _batched: bool) -> Vec<RequestSetting> {
        let mut settings = self.request_settings(request.task, request.model, request.tuning);
        if request.task == Task::AudioTranscription {
            settings.extend(voice_detection(self.inner.models.vad_path().is_some()));
            settings.push(RequestSetting::new("device", "cpu"));
            if request.options.diarize {
                settings.extend(diarize::provenance_settings(request.options.speakers));
            }
        }
        settings
    }

    async fn process(
        &self,
        key: &ApiKey,
        request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        self.process_with_progress(key, request, None).await
    }

    async fn process_with_progress(
        &self,
        _key: &ApiKey,
        request: ProcessRequest<'_>,
        on_preview: Option<Arc<dyn Fn(String) + Send + Sync>>,
    ) -> Result<ProcessOutput, ProviderError> {
        let family = self.inner.family;
        ensure_pcm(&request.input.mime, family.name)?;
        ensure_cpu()?;
        if !self.available() {
            return Err(self.inner.no_engine());
        }
        let model = family.model(request.model)?;
        family.readable(request.languages)?;
        no_translation(model.id, request.options.translate)?;
        diarizer_ready(self.inner.diarizer.as_ref(), request.options.diarize)?;
        self.start_janitor();
        let inner = self.inner.clone();
        let samples = to_float(&request.input.bytes);
        let diarize = request.options.diarize;
        let expected_speakers = request.options.speakers;
        let lang = family.language(request.languages);
        let stop = request.stop.clone();
        let (segments, sample_count) = tokio::task::spawn_blocking(move || {
            let segments = {
                let _turn = inner.slot.turn();
                if stop.is_stopped() {
                    return Err(ProviderError::Interrupted);
                }
                let stop = stop.in_flight();
                let lease = inner.models.lease(model)?;
                let mut current = inner.load(inner.slot.take(), &lease, &stop)?;
                let mut vad = inner.slot.vad(inner.models.vad_path());
                let result = transcribe(
                    &mut current.engine,
                    &samples,
                    inner.family.window,
                    lang.as_deref(),
                    vad.as_mut(),
                    &stop,
                    on_preview.as_deref(),
                )
                .map_err(|failure| match failure {
                    Failure::Stopped => ProviderError::Interrupted,
                    Failure::Failed(reason) => inner.failed(reason),
                });
                current.last_used = Instant::now();
                // A helper that failed or was stopped mid-window is of no further use.
                if result.is_ok() {
                    inner.slot.put(current);
                }
                result?
            };
            let segments = label_speakers(
                inner.diarizer.as_ref(),
                diarize,
                &samples,
                segments,
                expected_speakers,
                &stop,
            )?;
            Ok((segments, samples.len()))
        })
        .await
        .map_err(|e| {
            ProviderError::Other(format!("{} stopped unexpectedly: {e}", family.name))
        })??;

        Ok(output(
            segments,
            None,
            sample_count,
            model.file.trim_end_matches(".gguf").to_owned(),
        ))
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        Ok(self
            .inner
            .family
            .set
            .files
            .iter()
            .filter(|m| self.inner.models.is_installed(m))
            .map(|m| m.id.to_owned())
            .collect())
    }
}

#[cfg(test)]
mod tests;
