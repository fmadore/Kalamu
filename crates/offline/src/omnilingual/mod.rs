//! Omnilingual ASR on this computer: Meta's transcription model for more than 1,600 languages, among
//! them most of those of West Africa, which no other engine here reads. Nothing leaves the computer
//! and no key is needed.
//!
//! The model is a network of attention over the sound with one score for each character and moment
//! (`network.rs`, run by RTen), so what it hears comes out as letters with their times (`decode.rs`),
//! made into words, then lines (`lines.rs`). Two things follow. It does not loop, nor write what it
//! learnt over silence, as Whisper does: what is repeated was said, and nothing is folded. And it
//! writes neither capitals nor punctuation: a line ends at a pause or where another voice begins.
//!
//! It runs in the app, on the processor, and shares with the other speech engines what
//! `transcription/` holds. A window under way cannot be stopped, so its windows are short.

mod decode;
mod lines;
mod models;
mod network;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use kalamu_core::{
    ApiKey, LanguageChoice, ProcessOutput, ProcessRequest, Provider, ProviderError, ProviderId,
    RequestSetting, Segment, SetupOptions, StopSignal, Task, Tuning, timed::join_turns,
};

use crate::EngineName;
use crate::cpu::threads;
use crate::diarize::{self, Diarizer};
use crate::models::{ModelFile, ModelManager};
use crate::onnx::RUNTIME;
use crate::transcription::audio::to_float;
use crate::transcription::window::by_talk;
use crate::transcription::{
    Loaded, SAMPLE_RATE, Slot, SpeechEngine, accepted_inputs, diarizer_ready, ensure_cpu,
    ensure_pcm, labelled, no_translation, output, readable, voice_detection,
};

use decode::{Characters, words};
use lines::{lines, running_text};
use network::Network;

pub use models::{LANGUAGES as OMNILINGUAL_LANGUAGES, OMNILINGUAL, OMNILINGUAL_MODELS};

/// Its id in the catalogue.
pub const OMNILINGUAL_ID: &str = "omnilingual";
/// Its models' folder, in the data folder.
pub const OMNILINGUAL_FOLDER: &str = "omnilingual-models";
/// The name errors give it.
const NAME: &str = "Omnilingual ASR";

/// The longest passage of talk it hears at once, a quarter more for a voice that never pauses. The
/// model takes forty seconds, but in the trials it lost whole phrases of the longer ones.
const LONGEST: usize = 20 * SAMPLE_RATE;

pub struct Omnilingual {
    inner: Arc<Inner>,
}

struct Inner {
    models: ModelManager,
    /// The model kept in memory between pieces.
    slot: Arc<Slot<Engine>>,
    diarizer: Option<Arc<Diarizer>>,
}

/// The model in memory, with the characters its scores are for.
struct Engine {
    network: Network,
    characters: Characters,
}

impl Omnilingual {
    /// The engine with its model kept in `dir`.
    pub fn new(dir: PathBuf, diarizer: Option<Arc<Diarizer>>) -> Self {
        let models = ModelManager::new(dir, &OMNILINGUAL);
        let slot = Slot::new(
            &models,
            "releasing an idle Omnilingual ASR model",
            "releasing a deleted Omnilingual ASR model",
        );
        Self {
            inner: Arc::new(Inner {
                models,
                slot,
                diarizer,
            }),
        }
    }
}

impl SpeechEngine for Omnilingual {
    fn engine(&self) -> EngineName {
        EngineName::Omnilingual
    }

    fn name(&self) -> &'static str {
        NAME
    }

    fn models(&self) -> &ModelManager {
        &self.inner.models
    }

    fn release(&self, limit: Duration) -> bool {
        self.inner.slot.release(limit)
    }
}

fn failed(e: impl std::fmt::Display) -> ProviderError {
    ProviderError::Other(format!("{NAME} failed: {e}"))
}

fn model(id: &str) -> Result<&'static ModelFile, ProviderError> {
    OMNILINGUAL
        .find(id)
        .ok_or_else(|| ProviderError::Unsupported(format!("Unknown {NAME} model {id}")))
}

impl Inner {
    /// `model` in memory: the one kept, or read from its files, whose hashes are checked.
    fn load(&self, model: &'static ModelFile) -> Result<Loaded<Engine>, ProviderError> {
        // Taken before the model kept, the order `ModelManager::remove` relies on.
        let leases = self.models.verified_leases(model)?;
        if let Some(kept) = self.slot.take().filter(|kept| kept.model.id == model.id) {
            return Ok(kept);
        }
        let [weights, characters] = leases.as_slice() else {
            return Err(failed("its characters are missing"));
        };
        let list = std::fs::read_to_string(characters.path()).map_err(failed)?;
        let characters = Characters::parse(&list).map_err(failed)?;
        let started = Instant::now();
        let logical = std::thread::available_parallelism().map_or(2, usize::from);
        let threads = usize::try_from(threads(logical)).unwrap_or(1);
        let network = Network::open(weights.path(), threads).map_err(failed)?;
        let elapsed_ms = started.elapsed().as_millis();
        tracing::info!(
            model = model.id,
            threads,
            elapsed_ms,
            "Omnilingual ASR loaded"
        );
        Ok(Loaded {
            engine: Engine {
                network,
                characters,
            },
            model,
            last_used: Instant::now(),
        })
    }

    /// The words said in `samples`, in order, with their times. Holds the turn: the model runs on
    /// most of the processor.
    fn hear(
        &self,
        model: &'static ModelFile,
        samples: &[f32],
        languages: &LanguageChoice,
        stop: &StopSignal,
        on_preview: Option<&(dyn Fn(String) + Send + Sync)>,
    ) -> Result<Vec<Segment>, ProviderError> {
        let _turn = self.slot.turn();
        if stop.is_stopped() {
            return Err(ProviderError::Interrupted);
        }
        let stop = stop.in_flight();
        let mut current = self.load(model)?;
        let mut vad = self.slot.vad(self.models.vad_path());
        let writable = current.engine.characters.writable(languages);
        let heard = by_talk(samples, LONGEST, vad.as_mut(), &stop, on_preview, |audio| {
            let Engine {
                network,
                characters,
            } = &current.engine;
            let scores = network.run(audio).map_err(failed)?;
            if scores.width != characters.len() {
                return Err(failed("its characters are not this model's"));
            }
            Ok(words(&scores, characters, &writable))
        });
        current.last_used = Instant::now();
        self.slot.put(current);
        heard
    }
}

#[async_trait]
impl Provider for Omnilingual {
    fn id(&self) -> ProviderId {
        ProviderId::new(OMNILINGUAL_ID)
    }

    fn needs_key(&self) -> bool {
        false
    }

    fn check_ready(&self, id: &str, languages: &LanguageChoice) -> Result<(), ProviderError> {
        ensure_cpu()?;
        let file = model(id)?;
        readable(NAME, &OMNILINGUAL_LANGUAGES, languages)?;
        if self.inner.models.is_ready(file) {
            Ok(())
        } else {
            Err(ProviderError::NotInstalled(id.to_owned()))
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
            RequestSetting::new("window_seconds", LONGEST / SAMPLE_RATE),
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
        ensure_pcm(&request.input.mime, NAME)?;
        ensure_cpu()?;
        let model = model(request.model)?;
        readable(NAME, &OMNILINGUAL_LANGUAGES, request.languages)?;
        no_translation(model.id, request.options.translate)?;
        diarizer_ready(self.inner.diarizer.as_ref(), request.options.diarize)?;
        self.inner.slot.start_janitor();
        let inner = self.inner.clone();
        let samples = to_float(&request.input.bytes);
        let languages = request.languages.clone();
        let options = (request.options.diarize, request.options.speakers);
        let stop = request.stop.clone();
        let (said, sample_count) = tokio::task::spawn_blocking(move || {
            let (diarize, speakers) = options;
            let heard = inner.hear(model, &samples, &languages, &stop, on_preview.as_deref())?;
            // Each word is given its voice, so that a line ends where another begins.
            let diarizer = inner.diarizer.as_ref();
            let words = labelled(diarizer, diarize, &samples, heard, speakers, &stop)?;
            Ok::<_, ProviderError>((join_turns(lines(&words)), samples.len()))
        })
        .await
        .map_err(|e| ProviderError::Other(format!("{NAME} stopped unexpectedly: {e}")))??;
        let text = running_text(&said);
        Ok(ProcessOutput {
            text,
            ..output(said, None, sample_count, models::VERSION.to_owned())
        })
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        Ok(OMNILINGUAL
            .files
            .iter()
            .filter(|file| self.inner.models.is_ready(file))
            .map(|file| file.id.to_owned())
            .collect())
    }
}

#[cfg(test)]
mod tests;
