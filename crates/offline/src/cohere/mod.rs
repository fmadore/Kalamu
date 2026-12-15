//! Cohere Transcribe 2 on this computer, through `helpers/transcribe-helper` (`transcribe-cpp`):
//! nothing leaves the computer and no key is needed.
//!
//! `transcribe-cpp` statically links its own ggml, which shares 632 global symbol names with
//! whisper.cpp's ggml, so inference always runs in the separate `transcribe-helper` process over
//! the shared length-prefixed stdin/stdout protocol (`speech_protocol.rs`, `speech_helper.rs`).
//! It runs on the processor on every system and shares Whisper's CPU instruction-set gate
//! (`cpu.rs`), silence-cut two-minute windows (`whisper/audio.rs`), Silero voice-activity
//! detection (`whisper/speech.rs`, essential because Cohere Nano hallucinates over pure silence),
//! and post-processing (`whisper/text.rs`).

use std::path::PathBuf;
use std::sync::{Arc, Mutex, TryLockError, Weak};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use kalamu_core::{
    ApiKey, LanguageChoice, PCM_16K_MONO, ProcessOutput, ProcessRequest, Provider, ProviderError,
    ProviderId, RequestSetting, Segment, SetupOptions, StopSignal, Task, Tuning, Usage,
};

use crate::cpu::threads;
use crate::diarize::{self, Diarizer};
use crate::host::{self, IDLE_UNLOAD, lock};
use crate::models::{ModelFile, ModelLease, ModelManager, ModelSet, Release, VAD};
use crate::speech_helper::{COHERE_TIMEOUTS, Failure, Worker};
use crate::speech_protocol::Decode;
use crate::whisper::SAMPLE_RATE;
use crate::whisper::audio::{WINDOW, to_float, windows};
use crate::whisper::speech::{Speech, Vad};
use crate::whisper::text::{sentences, strip_replacement, without_loops};
use crate::whisper::{ensure_cpu, voice_detection};

pub const COHERE_ID: &str = "cohere-transcribe";

/// The helper's file name, beside the app's executable (Tauri's sidecar layout).
const HELPER: &str = "transcribe-helper";
/// Provenance runtime label, matching the pinned `transcribe-cpp` version in `helpers/transcribe-helper`.
const RUNTIME: &str = "transcribe-cpp-0.6.0";

/// Pinned Hugging Face commits from `handy-computer` (Apache 2.0 GGUF conversions of Cohere
/// Transcribe 2, as verified in Live Translation's `whisper/models.rs`).
const NANO_REPO: &str = "https://huggingface.co/handy-computer/cohere-transcribe-2.0-nano-gguf/resolve/e964315c3683c5c767418452ccce0819f455ac11";
const FULL_REPO: &str = "https://huggingface.co/handy-computer/cohere-transcribe-2.0-gguf/resolve/c5ee570b152bafdede71a08da15a10526d889209";

/// The fourteen languages Cohere Transcribe 2 supports, matching `crates/catalog/catalog.json`.
pub const COHERE_LANGUAGES: [&str; 14] = [
    "en", "fr", "de", "it", "es", "pt", "el", "nl", "pl", "zh", "ja", "ko", "vi", "ar",
];

/// Cohere Transcribe 2 weights: Nano (Q8_0, 528 MB, default) and 2B (Q4_K_M, 1.4 GB).
pub const COHERE_MODELS: [ModelFile; 2] = [
    ModelFile {
        id: "cohere-transcribe-2-nano",
        file: "cohere-transcribe-2.0-nano-Q8_0.gguf",
        source: NANO_REPO,
        bytes: 527_797_280,
        sha256: "2afb16bce03e75f2c25aefc3dbc0eaba8734a98a6ddb3bba50147d6b6fcbcd89",
        languages: &[],
        pair: None,
    },
    ModelFile {
        id: "cohere-transcribe-2",
        file: "cohere-transcribe-2.0-Q4_K_M.gguf",
        source: FULL_REPO,
        bytes: 1_404_711_296,
        sha256: "27ce7f9d9a69bf00353e8d69a17a4a79f070fad993a3e836ab76514589da8890",
        languages: &[],
        pair: None,
    },
];

/// Cohere Transcribe 2's models, paired with Silero VAD so silent passages are skipped even when
/// Whisper has never been downloaded.
pub static COHERE: ModelSet = ModelSet {
    files: &COHERE_MODELS,
    companion: Some(&VAD),
};

pub struct CohereTranscribe {
    inner: Arc<Inner>,
}

struct Inner {
    models: ModelManager,
    helper: Option<PathBuf>,
    loaded: Mutex<Option<Loaded>>,
    /// The voice-activity model, loaded with the first piece after it was downloaded.
    vad: Mutex<Option<Vad>>,
    /// One transcription at a time: ggml's workers busy-wait across cores, so two passes side by
    /// side contend rather than finish sooner.
    turn: Mutex<()>,
    janitor: Mutex<bool>,
    diarizer: Option<Arc<Diarizer>>,
}

struct Loaded {
    worker: Worker,
    model: &'static ModelFile,
    last_used: Instant,
}

impl CohereTranscribe {
    pub fn new(models: ModelManager, helper: Option<PathBuf>) -> Self {
        Self::with_diarizer(models, helper, None)
    }

    pub fn with_diarizer(
        models: ModelManager,
        helper: Option<PathBuf>,
        diarizer: Option<Arc<Diarizer>>,
    ) -> Self {
        let provider = Self {
            inner: Arc::new(Inner {
                models,
                helper,
                loaded: Mutex::new(None),
                vad: Mutex::new(None),
                turn: Mutex::new(()),
                janitor: Mutex::new(false),
                diarizer,
            }),
        };
        let releaser: Weak<dyn Release> = Arc::downgrade(&provider.inner) as _;
        provider.inner.models.on_remove(releaser);
        provider
    }

    /// The `transcribe-helper` program among `dirs`, when this copy of the app carries it.
    pub fn locate_helper(dirs: &[PathBuf]) -> Option<PathBuf> {
        let name = format!("{HELPER}{}", std::env::consts::EXE_SUFFIX);
        dirs.iter().map(|dir| dir.join(&name)).find(|p| p.is_file())
    }

    pub fn models(&self) -> &ModelManager {
        &self.inner.models
    }

    /// Whether this copy of Kalamu carries `transcribe-helper`.
    pub fn available(&self) -> bool {
        self.inner.helper.is_some()
    }

    /// Starts, once, the task that stops a helper left unused for [`IDLE_UNLOAD`].
    fn start_janitor(&self) {
        host::sweep_idle(&self.inner, &self.inner.janitor, |inner| {
            let Ok(_turn) = inner.turn.try_lock() else {
                return;
            };
            let mut loaded = lock(&inner.loaded);
            if loaded
                .as_ref()
                .is_some_and(|l| l.last_used.elapsed() > IDLE_UNLOAD)
            {
                tracing::info!("releasing the idle Cohere Transcribe helper");
                *loaded = None;
            }
        });
    }

    /// Releases the helper and the voice-activity model, waiting at most `limit` for an active
    /// transcription to finish its turn.
    pub fn release(&self, limit: Duration) -> bool {
        let deadline = Instant::now() + limit;
        let _turn = loop {
            match self.inner.turn.try_lock() {
                Ok(turn) => break turn,
                Err(TryLockError::Poisoned(e)) => break e.into_inner(),
                Err(TryLockError::WouldBlock) if Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(50));
                }
                Err(TryLockError::WouldBlock) => return false,
            }
        };
        *lock(&self.inner.loaded) = None;
        *lock(&self.inner.vad) = None;
        true
    }
}

impl Release for Inner {
    fn release(&self, id: &'static str) {
        let mut loaded = lock(&self.loaded);
        if loaded.as_ref().is_some_and(|l| l.model.id == id) {
            tracing::info!("releasing the deleted Cohere Transcribe model");
            *loaded = None;
        }
    }
}

impl Inner {
    fn load<'a>(
        &self,
        loaded: &'a mut Option<Loaded>,
        lease: &ModelLease,
    ) -> Result<&'a mut Loaded, ProviderError> {
        let program = self.helper.as_deref().ok_or_else(|| {
            ProviderError::Unsupported(
                "This copy of Kalamu was built without the Cohere Transcribe engine".into(),
            )
        })?;
        let model = lease.model;
        let current = loaded.as_ref().is_some_and(|l| l.model.id == model.id);
        if !current {
            *loaded = None;
            let worker = Worker::start_with_timeouts(program, lease, COHERE_TIMEOUTS).map_err(
                |failure| match failure {
                    Failure::Stopped => ProviderError::Interrupted,
                    Failure::Failed(reason) => cohere_error(reason),
                },
            )?;
            tracing::info!(model = model.id, "Cohere Transcribe loaded");
            *loaded = Some(Loaded {
                worker,
                model,
                last_used: Instant::now(),
            });
        }
        loaded
            .as_mut()
            .ok_or_else(|| ProviderError::Other("Cohere Transcribe has no model loaded".into()))
    }

    fn vad(&self) -> Option<std::sync::MutexGuard<'_, Option<Vad>>> {
        let path = self.models.vad_path()?;
        let mut guard = lock(&self.vad);
        if guard.is_none() {
            *guard = Vad::load(&path);
        }
        guard.is_some().then_some(guard)
    }
}

/// The language to ask Cohere Transcribe 2 for: the researcher's single choice when it is among
/// the fourteen supported languages, otherwise `None`.
fn language(choice: &LanguageChoice) -> Option<String> {
    match choice.codes() {
        [one] if COHERE_LANGUAGES.contains(&one.as_str()) => Some(one.as_str().to_owned()),
        _ => None,
    }
}

fn cohere_error(e: impl std::fmt::Display) -> ProviderError {
    ProviderError::Other(format!("Cohere Transcribe failed: {e}"))
}

fn transcribe(
    worker: &mut Worker,
    samples: &[f32],
    language: Option<&str>,
    mut vad: Option<&mut Vad>,
    stop: &StopSignal,
    on_preview: Option<&(dyn Fn(String) + Send + Sync)>,
) -> Result<Vec<Segment>, Failure> {
    let threads = threads(std::thread::available_parallelism().map_or(2, usize::from));
    let mut segments = Vec::new();
    let spans = windows(samples);
    let total = spans.len();
    for (window_index, (start, end)) in spans.into_iter().enumerate() {
        if stop.is_stopped() {
            return Err(Failure::Stopped);
        }
        let window = &samples[start..end];
        let speech = match vad.as_deref_mut().map(|vad| vad.speech(window)) {
            Some(Some(ranges)) => match Speech::join(window, &ranges) {
                Some(speech) => speech,
                // No speech in this window: skip it so Cohere Nano does not hallucinate over
                // pure silence.
                None => continue,
            },
            _ => Speech::whole(window),
        };
        let mut audio = speech.samples.clone();
        audio.resize(audio.len().max(SAMPLE_RATE), 0.0);
        let decode = Decode {
            language: language.map(str::to_owned),
            translate: false,
            threads,
            prompt: Vec::new(),
        };
        let offset_ms = (start * 1000 / SAMPLE_RATE) as u64;
        for line in worker.decode(&decode, &audio, stop)? {
            let cleaned = strip_replacement(&line.text);
            let text = cleaned.trim();
            if text.is_empty() {
                continue;
            }
            segments.push(Segment {
                start_ms: offset_ms + speech.original_ms(line.start_cs),
                end_ms: offset_ms + speech.original_ms(line.end_cs),
                speaker: None,
                text: text.to_owned(),
            });
        }
        if let Some(report) = on_preview
            && total > 1
        {
            let tail = segments.last().map(|s| s.text.as_str()).unwrap_or_default();
            let note = if tail.is_empty() {
                format!("[{}/{total}]", window_index + 1)
            } else {
                format!("[{}/{total}] {tail}", window_index + 1)
            };
            report(note);
        }
    }
    Ok(without_loops(segments))
}

#[async_trait]
impl Provider for CohereTranscribe {
    fn id(&self) -> ProviderId {
        ProviderId::new(COHERE_ID)
    }

    fn needs_key(&self) -> bool {
        false
    }

    fn check_ready(&self, model: &str, _languages: &LanguageChoice) -> Result<(), ProviderError> {
        ensure_cpu()?;
        if !self.available() {
            return Err(ProviderError::Unsupported(
                "This copy of Kalamu was built without the Cohere Transcribe engine".into(),
            ));
        }
        let file = COHERE.find(model).ok_or_else(|| {
            ProviderError::Unsupported(format!("Unknown Cohere Transcribe model {model}"))
        })?;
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
        if options.diarize {
            match &self.inner.diarizer {
                Some(diarizer) => diarizer.check_ready()?,
                None => {
                    return Err(ProviderError::Unsupported(
                        "Offline speaker labelling is not configured".into(),
                    ));
                }
            }
        }
        Ok(())
    }

    fn accepted_inputs(&self, task: Task) -> &'static [&'static str] {
        match task {
            Task::AudioTranscription => &[PCM_16K_MONO],
            _ => &[],
        }
    }

    fn request_settings(&self, task: Task, _model: &str, _tuning: &Tuning) -> Vec<RequestSetting> {
        if task != Task::AudioTranscription {
            return Vec::new();
        }
        vec![
            RequestSetting::new("window_seconds", WINDOW / SAMPLE_RATE),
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
        if request.input.mime != PCM_16K_MONO {
            return Err(ProviderError::Unsupported(format!(
                "Cohere Transcribe reads 16 kHz audio, not {}",
                request.input.mime
            )));
        }
        ensure_cpu()?;
        if !self.available() {
            return Err(ProviderError::Unsupported(
                "This copy of Kalamu was built without the Cohere Transcribe engine".into(),
            ));
        }
        let model = COHERE.find(request.model).ok_or_else(|| {
            ProviderError::Unsupported(format!("Unknown Cohere Transcribe model {}", request.model))
        })?;
        if request.options.translate {
            return Err(ProviderError::Unsupported(format!(
                "{} does not translate into English",
                model.id
            )));
        }
        if request.options.diarize {
            match &self.inner.diarizer {
                Some(diarizer) => diarizer.check_ready()?,
                None => {
                    return Err(ProviderError::Unsupported(
                        "Offline speaker labelling is not configured".into(),
                    ));
                }
            }
        }
        self.start_janitor();
        let inner = self.inner.clone();
        let samples = to_float(&request.input.bytes);
        let diarize = request.options.diarize;
        let expected_speakers = request.options.speakers;
        let lang = language(request.languages);
        let stop = request.stop.clone();
        let (segments, sample_count) = tokio::task::spawn_blocking(move || {
            let segments = {
                let _turn = lock(&inner.turn);
                if stop.is_stopped() {
                    return Err(ProviderError::Interrupted);
                }
                let stop = stop.in_flight();
                let lease = inner.models.lease(model)?;
                let mut loaded = lock(&inner.loaded);
                let current = inner.load(&mut loaded, &lease)?;
                let mut vad_guard = inner.vad();
                let vad = vad_guard.as_mut().and_then(|g| g.as_mut());
                let result = transcribe(
                    &mut current.worker,
                    &samples,
                    lang.as_deref(),
                    vad,
                    &stop,
                    on_preview.as_deref(),
                )
                .map_err(|failure| match failure {
                    Failure::Stopped => ProviderError::Interrupted,
                    Failure::Failed(reason) => cohere_error(reason),
                });
                current.last_used = Instant::now();
                // A helper that failed or was stopped mid-window is of no further use.
                if result.is_err() {
                    *loaded = None;
                }
                result?
            };
            let segments = if diarize && let Some(diarizer) = &inner.diarizer {
                let stop = stop.in_flight();
                diarizer.label_segments(&samples, segments, expected_speakers, &stop)?
            } else {
                segments
            };
            Ok((segments, samples.len()))
        })
        .await
        .map_err(|e| {
            ProviderError::Other(format!("Cohere Transcribe stopped unexpectedly: {e}"))
        })??;

        let text = sentences(&segments);
        Ok(ProcessOutput {
            text,
            segments,
            detected_language: None,
            usage: Usage {
                audio_seconds: sample_count as f64 / SAMPLE_RATE as f64,
                ..Usage::default()
            },
            model_version: Some(model.file.trim_end_matches(".gguf").to_owned()),
            fields: Vec::new(),
            regions: Vec::new(),
            truncated: false,
            cut_reason: kalamu_core::CutReason::Limit,
            timing: None,
        })
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        Ok(COHERE_MODELS
            .iter()
            .filter(|m| self.inner.models.is_installed(m))
            .map(|m| m.id.to_owned())
            .collect())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use kalamu_core::{LanguageCode, PieceRef, PreparedInput, SetupOptions, Tuning};

    use super::*;

    fn provider(dir: &std::path::Path, helper: Option<PathBuf>) -> CohereTranscribe {
        CohereTranscribe::new(ModelManager::new(dir.to_owned(), &COHERE), helper)
    }

    #[test]
    fn model_set_pins_valid_hashes_and_silero_vad() {
        assert_eq!(COHERE.companion.map(|m| m.id), Some("silero-vad"));
        assert_eq!(COHERE_MODELS.len(), 2);
        for model in &COHERE_MODELS {
            assert_eq!(model.sha256.len(), 64, "{}", model.id);
            assert!(
                model.sha256.chars().all(|c| c.is_ascii_hexdigit()),
                "{}",
                model.id
            );
            assert!(model.bytes > 100_000_000, "{}", model.id);
        }
    }

    #[test]
    fn the_catalogue_matches_what_cohere_can_do() {
        let catalog = kalamu_catalog::Catalog::bundled();
        let offered: Vec<_> = catalog
            .models
            .iter()
            .filter(|m| m.provider.as_str() == COHERE_ID)
            .collect();
        assert_eq!(offered.len(), COHERE_MODELS.len());
        for model in offered {
            assert!(
                COHERE.find(&model.id).is_some(),
                "{} cannot be downloaded",
                model.id
            );
            assert_eq!(model.inputs, [PCM_16K_MONO]);
            assert!(!model.vocabulary, "{} takes no vocabulary", model.id);
            assert!(!model.translates, "{} does not translate", model.id);
            assert!(model.speakers, "{} labels speakers offline", model.id);
            let kalamu_catalog::LanguageSupport::List(codes) = &model.languages else {
                panic!("{} must list its languages", model.id);
            };
            let listed: Vec<&str> = codes.iter().map(|c| c.as_str()).collect();
            assert_eq!(listed, COHERE_LANGUAGES, "{}", model.id);
        }
        assert!(
            catalog
                .provider(&ProviderId::new(COHERE_ID))
                .is_some_and(|p| p.local)
        );
    }

    #[test]
    fn language_accepts_the_fourteen_supported_codes_only() {
        for code in COHERE_LANGUAGES {
            let choice = LanguageChoice::Explicit(vec![LanguageCode::new(code)]);
            assert_eq!(language(&choice).as_deref(), Some(code));
        }
        assert_eq!(language(&LanguageChoice::Auto), None);
        assert_eq!(
            language(&LanguageChoice::Explicit(vec![LanguageCode::new("wo")])),
            None
        );
        assert_eq!(
            language(&LanguageChoice::Explicit(vec![
                LanguageCode::new("fr"),
                LanguageCode::new("en")
            ])),
            None
        );
    }

    #[test]
    fn check_ready_requires_helper_known_model_and_installed_file() {
        let dir = tempfile::tempdir().unwrap();
        let no_helper = provider(dir.path(), None);
        assert!(!no_helper.available());
        assert!(matches!(
            no_helper.check_ready("cohere-transcribe-2-nano", &LanguageChoice::Auto),
            Err(ProviderError::Unsupported(_))
        ));

        let with_helper = provider(dir.path(), Some(PathBuf::from("transcribe-helper")));
        assert!(with_helper.available());
        assert!(matches!(
            with_helper.check_ready("not-a-model", &LanguageChoice::Auto),
            Err(ProviderError::Unsupported(_))
        ));
        assert!(matches!(
            with_helper.check_ready("cohere-transcribe-2-nano", &LanguageChoice::Auto),
            Err(ProviderError::NotInstalled(_))
        ));

        // Diarisation readiness is checked only when `options.diarize` is set.
        let diarizer_dir = tempfile::tempdir().unwrap();
        let diarizer = Arc::new(Diarizer::new(ModelManager::new(
            diarizer_dir.path().to_owned(),
            &crate::DIARISATION,
        )));
        let with_diarizer = CohereTranscribe::with_diarizer(
            ModelManager::new(dir.path().to_owned(), &COHERE),
            Some(PathBuf::from("transcribe-helper")),
            Some(diarizer),
        );
        // Install a dummy Nano weight of the pinned size so model readiness passes and only
        // speaker diarisation is missing.
        let nano = &COHERE_MODELS[0];
        let nano_file = std::fs::File::create(dir.path().join(nano.file)).unwrap();
        nano_file.set_len(nano.bytes).unwrap();
        assert!(
            with_diarizer
                .check_ready_with_options(nano.id, &LanguageChoice::Auto, &SetupOptions::default(),)
                .is_ok()
        );
        let diarize_opts = SetupOptions {
            diarize: true,
            ..SetupOptions::default()
        };
        assert_eq!(
            with_diarizer.check_ready_with_options(nano.id, &LanguageChoice::Auto, &diarize_opts,),
            Err(ProviderError::NotInstalled(crate::DIARISER_ID.to_owned()))
        );
    }

    #[tokio::test]
    async fn process_refuses_translation_and_wrong_mime() {
        let dir = tempfile::tempdir().unwrap();
        let p = provider(dir.path(), Some(PathBuf::from("transcribe-helper")));
        let key = ApiKey::new("");
        let tuning = Tuning::default();
        let stop = StopSignal::default();
        let options = SetupOptions {
            translate: true,
            ..SetupOptions::default()
        };
        let pcm_input = PreparedInput {
            piece: PieceRef::Whole,
            mime: PCM_16K_MONO.into(),
            bytes: vec![0; 32],
            file_name: "a.pcm".into(),
        };
        let req = ProcessRequest {
            task: Task::AudioTranscription,
            model: "cohere-transcribe-2-nano",
            input: &pcm_input,
            prompt: "",
            user_prompt: "",
            languages: &LanguageChoice::Auto,
            tuning: &tuning,
            options: &options,
            analysis: None,
            stop: &stop,
        };
        assert!(matches!(
            p.process(&key, req).await,
            Err(ProviderError::Unsupported(msg)) if msg.contains("translate")
        ));

        let bad_input = PreparedInput {
            piece: PieceRef::Whole,
            mime: "audio/mpeg".into(),
            bytes: vec![0; 32],
            file_name: "a.mp3".into(),
        };
        let default_options = SetupOptions::default();
        let req_bad_mime = ProcessRequest {
            task: Task::AudioTranscription,
            model: "cohere-transcribe-2-nano",
            input: &bad_input,
            prompt: "",
            user_prompt: "",
            languages: &LanguageChoice::Auto,
            tuning: &tuning,
            options: &default_options,
            analysis: None,
            stop: &stop,
        };
        assert!(matches!(
            p.process(&key, req_bad_mime).await,
            Err(ProviderError::Unsupported(_))
        ));
    }

    #[test]
    fn release_waits_for_the_turn_and_no_longer() {
        let dir = tempfile::tempdir().unwrap();
        let p = provider(dir.path(), None);
        assert!(p.release(Duration::ZERO));
        let _turn = lock(&p.inner.turn);
        assert!(!p.release(Duration::from_millis(20)));
    }

    /// Real transcription of the English sample interview through the compiled `transcribe-helper`
    /// binary, Silero VAD, and the pinned Cohere Transcribe 2 Nano model. Run with:
    /// `COHERE_SMOKE_MODEL=<path> COHERE_SMOKE_VAD=<path> COHERE_SMOKE_HELPER=<path> cargo test -p kalamu-offline cohere::tests::smoke -- --ignored --nocapture --exact`
    #[tokio::test]
    #[ignore = "needs COHERE_SMOKE_MODEL, COHERE_SMOKE_VAD, and COHERE_SMOKE_HELPER"]
    async fn smoke() {
        let model_src = PathBuf::from(std::env::var_os("COHERE_SMOKE_MODEL").unwrap());
        let vad_src = PathBuf::from(std::env::var_os("COHERE_SMOKE_VAD").unwrap());
        let helper_raw = PathBuf::from(std::env::var_os("COHERE_SMOKE_HELPER").unwrap());
        let helper = if helper_raw.is_file() {
            helper_raw
        } else {
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .join(&helper_raw)
        };
        assert!(helper.is_file(), "helper missing at {}", helper.display());

        let dir = tempfile::tempdir().unwrap();
        std::fs::hard_link(&model_src, dir.path().join(COHERE_MODELS[0].file))
            .or_else(|_| {
                std::fs::copy(&model_src, dir.path().join(COHERE_MODELS[0].file)).map(|_| ())
            })
            .unwrap();
        std::fs::hard_link(&vad_src, dir.path().join(VAD.file))
            .or_else(|_| std::fs::copy(&vad_src, dir.path().join(VAD.file)).map(|_| ()))
            .unwrap();

        let wav = std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples/interview.wav"),
        )
        .unwrap();
        let pcm = wav
            .windows(4)
            .position(|w| w == b"data")
            .map_or(&wav[..], |at| &wav[at + 8..]);
        let length_ms = (pcm.len() / 2 * 1000 / SAMPLE_RATE) as u64;

        let p = provider(dir.path(), Some(helper));
        let input = PreparedInput {
            piece: PieceRef::Whole,
            mime: PCM_16K_MONO.into(),
            bytes: pcm.to_vec(),
            file_name: "interview.wav".into(),
        };
        let languages = LanguageChoice::Explicit(vec![LanguageCode::new("en")]);
        let options = SetupOptions::default();
        let tuning = Tuning::default();
        let stop = StopSignal::default();
        let started = Instant::now();
        let out = p
            .process(
                &ApiKey::new(""),
                ProcessRequest {
                    task: Task::AudioTranscription,
                    model: "cohere-transcribe-2-nano",
                    prompt: "",
                    user_prompt: "",
                    input: &input,
                    languages: &languages,
                    tuning: &tuning,
                    options: &options,
                    analysis: None,
                    stop: &stop,
                },
            )
            .await
            .unwrap();
        println!(
            "Cohere Nano + VAD in {:.2?}: {} ({} segments)",
            started.elapsed(),
            out.text,
            out.segments.len()
        );
        assert!(!out.text.trim().is_empty());
        assert!(!out.segments.is_empty());
        for pair in out.segments.windows(2) {
            assert!(pair[0].start_ms <= pair[1].start_ms, "{pair:?}");
        }
        for line in &out.segments {
            assert!(
                line.start_ms <= line.end_ms && line.end_ms <= length_ms + 1_000,
                "{line:?}"
            );
        }
    }
}
