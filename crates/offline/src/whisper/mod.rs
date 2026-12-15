//! Whisper on this PC, through whisper.cpp: nothing leaves the computer and no key is needed.
//!
//! Model loading, CPU gate and decoding settings follow Live Translation's `whisper` module.
//! What differs is the shape of the work: a whole recording piece at once rather than a live
//! stream, so accuracy is preferred over latency (beam search), and the piece is transcribed
//! in windows of about two minutes, cut at the quietest moment nearby. The job's stop signal is
//! checked between windows and, through whisper.cpp's abort callback, inside them: whisper.cpp
//! asks it after each pass of the encoder (thirty seconds of audio) and each decoding step, so
//! a stop at once (a cancel, *Stop now*, quitting) takes effect within one encoder pass rather
//! than one window. A pause lets the piece in flight finish and keeps it.
//!
//! Where the voice-activity model is downloaded, only each window's speech is decoded
//! (`speech.rs`). Each window's language, unless the researcher chose one, is detected on its
//! loudest thirty seconds of speech. Lines are kept to subtitle length, cut between words at the
//! times whisper.cpp gives each token; the text joins them into sentences. The names and words
//! the researcher listed are Whisper's prompt (`text.rs`), and a model that can translate writes
//! English when asked. Lines invented over silence, loops, the prompt read back and subtitle
//! credits are cut.
//!
//! Where it runs: on a Mac, the graphics processor through Metal, in the app; on Windows and
//! Linux, the graphics processor through Vulkan, in a helper program (`helper.rs`), when it is shipped,
//! finds a usable device and Settings allows it; otherwise the processor. A piece that fails on
//! the graphics processor is transcribed again on the processor, which the rest of the session
//! keeps to.

pub(crate) mod audio;
// Shared word for word with the Vulkan helper (`helpers/whisper-vulkan`); some of it (the
// helper's half of the messages) is only used there.
#[allow(dead_code, reason = "the helper's half of the shared file")]
mod engine;
mod language;
pub(crate) mod speech;
pub(crate) mod text;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock, TryLockError, Weak};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use kalamu_core::{
    ApiKey, LanguageChoice, LanguageCode, PCM_16K_MONO, ProcessOutput, ProcessRequest, Provider,
    ProviderError, ProviderId, RequestSetting, Segment, SetupOptions, StopSignal, Task, Tuning,
    Usage,
};
use whisper_rs::{FullParams, WhisperContext, WhisperContextParameters, WhisperState};

use crate::cpu::{self, DEVICE, threads};
use crate::diarize::{self, Diarizer};
use crate::host::{self, IDLE_UNLOAD, lock};
use crate::models::{self, ModelFile, ModelLease, ModelManager, Release};
use crate::speech_helper as helper;
use crate::speech_protocol::Devices;
use audio::{WINDOW, loudest_stretch, to_float, windows};
use engine::{BEAM_SIZE, MAX_LINE_CHARS, RawSegment};
use speech::{Speech, Vad};
use text::{Prompt, initial_prompt, is_silence, sentences, strip_replacement, without_loops};

pub const PROVIDER_ID: &str = "whisper";

pub(crate) const SAMPLE_RATE: usize = 16_000;
/// How much of a window its language is detected on: what Whisper's encoder reads at once.
const DETECT: usize = 30 * SAMPLE_RATE;
/// The helper's file name, beside the app's executable (Tauri's sidecar layout).
const HELPER: &str = "whisper-vulkan";

pub struct Whisper {
    inner: Arc<Inner>,
}

struct Inner {
    models: ModelManager,
    loaded: Mutex<Option<Loaded>>,
    /// The voice-activity model, loaded with the first piece after it was downloaded.
    vad: Mutex<Option<Vad>>,
    /// One transcription at a time: ggml's workers busy-wait, so two passes side by side take
    /// longer than taking turns, and the interface needs a core.
    turn: Mutex<()>,
    janitor: Mutex<bool>,
    graphics: Graphics,
    diarizer: Option<Arc<Diarizer>>,
}

/// Where a piece is transcribed.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Placement {
    /// In the app: on the processor, or on a Mac's graphics processor (Metal).
    BuiltIn,
    /// The Vulkan helper, on this graphics processor.
    Vulkan(String),
}

impl Placement {
    /// As provenance records it: `cpu`, `metal` or `vulkan`.
    fn kind(&self) -> &'static str {
        match self {
            Self::BuiltIn => DEVICE,
            Self::Vulkan(_) => "vulkan",
        }
    }
}

/// The Vulkan helper and what is known of it this session, as `device.rs` keeps for the OCR
/// models' graphics builds.
struct Graphics {
    program: Option<PathBuf>,
    /// Settings › Offline: use the graphics processor when there is one.
    wanted: AtomicBool,
    /// The devices the helper may use and the one it would choose, asked once.
    found: OnceLock<Option<Devices>>,
    /// Settings › Offline: the graphics processor the researcher chose, by name; `None` for
    /// Kalamu's own choice. Used when the helper may use it.
    preferred: Mutex<Option<String>>,
    /// A piece failed there: the rest of the session runs on the processor.
    failed: AtomicBool,
}

/// The device to run on, of those the helper listed: the one preferred when the helper may use
/// it (names compared without regard to case), else the helper's own choice.
fn in_use<'a>(found: &'a Devices, preferred: Option<&str>) -> Option<&'a str> {
    preferred
        .and_then(|name| {
            found
                .usable
                .iter()
                .find(|usable| usable.eq_ignore_ascii_case(name.trim()))
        })
        .or(found.chosen.as_ref())
        .map(String::as_str)
}

impl Graphics {
    fn new(program: Option<PathBuf>, wanted: bool) -> Self {
        Self {
            program,
            wanted: AtomicBool::new(wanted),
            found: OnceLock::new(),
            preferred: Mutex::new(None),
            failed: AtomicBool::new(false),
        }
    }

    /// What the helper listed, asked the first time (at most half a minute).
    fn listed(&self) -> Option<&Devices> {
        let program = self.program.as_ref()?;
        self.found
            .get_or_init(|| helper::find_device(program))
            .as_ref()
    }

    /// The device to run on, asking the helper the first time.
    fn device(&self) -> Option<&str> {
        let found = self.listed()?;
        in_use(found, lock(&self.preferred).as_deref())
    }

    /// The device to run on, without waiting: `None` while the helper is still being asked, or
    /// when it found none.
    fn device_if_known(&self) -> Option<&str> {
        let found = self.found.get()?.as_ref()?;
        in_use(found, lock(&self.preferred).as_deref())
    }

    /// The devices the helper may use, best first; empty while it is being asked.
    fn usable(&self) -> Vec<String> {
        match self.found.get() {
            Some(Some(found)) if !found.usable.is_empty() => found.usable.clone(),
            Some(Some(found)) => found.chosen.iter().cloned().collect(),
            _ => Vec::new(),
        }
    }

    /// Settings › Offline: the graphics processor to run on. When that changes the device, a
    /// failure on the other one no longer holds.
    fn prefer(&self, preferred: Option<String>) {
        let mut current = lock(&self.preferred);
        let found = self.found.get().and_then(Option::as_ref);
        let before = found.and_then(|f| in_use(f, current.as_deref()));
        let after = found.and_then(|f| in_use(f, preferred.as_deref()));
        *current = preferred;
        drop(current);
        if before != after {
            let given_up = self.failed.swap(false, Ordering::Relaxed);
            tracing::info!(
                device = ?after,
                given_up,
                "the graphics processor chosen in Settings is used for Whisper from the next piece"
            );
        }
    }

    fn placement(&self) -> Placement {
        let usable = self.wanted.load(Ordering::Relaxed) && !self.failed.load(Ordering::Relaxed);
        match self.device() {
            Some(device) if usable => Placement::Vulkan(device.to_owned()),
            _ => Placement::BuiltIn,
        }
    }

    fn give_up(&self, reason: &str) {
        if !self.failed.swap(true, Ordering::Relaxed) {
            tracing::warn!(
                reason,
                "Whisper failed on the graphics processor: it runs on the processor until Kalamu restarts"
            );
        }
    }
}

/// A loaded model, where it was loaded.
enum Runtime {
    InProcess(Arc<WhisperContext>),
    Helper(Box<helper::Worker>),
    /// Stands for a loaded model in tests, which have none.
    #[cfg(test)]
    Stand,
}

/// The model kept in memory between pieces. It holds no lease on its file: the file is leased
/// only while a piece is transcribed, so Settings shows a model idle after a job as installed,
/// not in use, and may delete it, which drops what was loaded from it ([`Release`]).
struct Loaded {
    runtime: Runtime,
    placement: Placement,
    model: &'static ModelFile,
    last_used: Instant,
}

impl Whisper {
    /// Whisper in the app only.
    pub fn new(models: ModelManager) -> Self {
        Self::with_helper(models, None, false)
    }

    /// With the Vulkan `helper` program (Windows, Linux), used when `use_graphics` (Settings) and it
    /// finds a graphics processor.
    pub fn with_helper(models: ModelManager, helper: Option<PathBuf>, use_graphics: bool) -> Self {
        Self::with_helper_and_diarizer(models, helper, use_graphics, None)
    }

    /// With the Vulkan `helper` program and an optional shared offline [`Diarizer`].
    pub fn with_helper_and_diarizer(
        models: ModelManager,
        helper: Option<PathBuf>,
        use_graphics: bool,
        diarizer: Option<Arc<Diarizer>>,
    ) -> Self {
        let whisper = Self {
            inner: Arc::new(Inner {
                models,
                loaded: Mutex::new(None),
                vad: Mutex::new(None),
                turn: Mutex::new(()),
                janitor: Mutex::new(false),
                graphics: Graphics::new(helper, use_graphics),
                diarizer,
            }),
        };
        let releaser: Weak<dyn Release> = Arc::downgrade(&whisper.inner) as _;
        whisper.inner.models.on_remove(releaser);
        whisper
    }

    /// The Vulkan helper among `dirs` (the app's own folder), when this copy of the app has it.
    pub fn locate_helper(dirs: &[PathBuf]) -> Option<PathBuf> {
        let name = format!("{HELPER}{}", std::env::consts::EXE_SUFFIX);
        dirs.iter().map(|dir| dir.join(&name)).find(|p| p.is_file())
    }

    pub fn models(&self) -> &ModelManager {
        &self.inner.models
    }

    /// Asks the helper for its graphics processor now, so the first piece need not wait. Takes
    /// up to half a minute when a driver hangs: run it off the interface's thread.
    pub fn find_graphics_processor(&self) {
        self.inner.graphics.device();
    }

    /// Settings › Offline: run on the graphics processor when there is one.
    pub fn use_graphics_processor(&self, wanted: bool) {
        self.inner.graphics.wanted.store(wanted, Ordering::Relaxed);
    }

    /// Settings › Offline: the graphics processor to run on, by name, `None` for Kalamu's own
    /// choice; one the helper cannot use leaves its own choice. A model loaded on another
    /// device is loaded again on this one with the next piece.
    pub fn prefer_graphics_processor(&self, preferred: Option<String>) {
        self.inner.graphics.prefer(preferred);
    }

    /// The graphics processor the helper would run on (the one chosen in Settings when it can,
    /// else its own choice), whether or not it is used; `None` when there is none, no helper,
    /// or it is still being asked.
    pub fn graphics_processor(&self) -> Option<String> {
        self.inner.graphics.device_if_known().map(str::to_owned)
    }

    /// The graphics processors the helper may run on, by name, best first, for Settings to
    /// offer; empty when there is none, no helper, or it is still being asked.
    pub fn graphics_processors(&self) -> Vec<String> {
        self.inner.graphics.usable()
    }

    /// Where the next piece goes: `cpu`, `metal` or `vulkan`.
    pub fn device(&self) -> &'static str {
        match self.inner.graphics.found.get() {
            Some(_) => self.inner.graphics.placement().kind(),
            None => DEVICE,
        }
    }

    /// Starts, once, the task that releases a model left unused.
    fn start_janitor(&self) {
        host::sweep_idle(&self.inner, &self.inner.janitor, |inner| {
            // Never while a transcription holds the turn.
            let Ok(_turn) = inner.turn.try_lock() else {
                return;
            };
            let mut loaded = lock(&inner.loaded);
            if loaded
                .as_ref()
                .is_some_and(|l| l.last_used.elapsed() > IDLE_UNLOAD)
            {
                tracing::info!("releasing the idle Whisper model");
                *loaded = None;
            }
        });
    }

    /// Releases the loaded model and the voice-activity model, waiting at most `limit` for a
    /// transcription that still holds the turn; whether they were released. Called as the app
    /// exits: on a Mac the model's Metal buffers must be freed before the process's own
    /// clean-up frees ggml's Metal device, which aborts the app (a crash report, "quit
    /// unexpectedly") when buffers are still there, as they are for three minutes after a
    /// transcription ([`IDLE_UNLOAD`]).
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
    /// A model deleted in Settings while it sat loaded after a job: what was loaded from it goes.
    fn release(&self, id: &'static str) {
        let mut loaded = lock(&self.loaded);
        if loaded.as_ref().is_some_and(|l| l.model.id == id) {
            tracing::info!("releasing the deleted Whisper model");
            *loaded = None;
        }
    }
}

impl Inner {
    /// `model` loaded at `placement`, loading it (and releasing another) when needed. `lease`
    /// is the piece's own lease on the file, taken before: a model deleted since it was loaded
    /// is refused, as it is installed no longer, rather than used from memory.
    fn load<'a>(
        &self,
        loaded: &'a mut Option<Loaded>,
        lease: &ModelLease,
        placement: &Placement,
    ) -> Result<&'a mut Loaded, ProviderError> {
        let model = lease.model;
        let current = loaded
            .as_ref()
            .is_some_and(|l| l.model.id == model.id && l.placement == *placement);
        if !current {
            // Release the previous model before loading the next: two large ones may not fit.
            *loaded = None;
            let runtime = match (placement, &self.graphics.program) {
                (Placement::Vulkan(device), Some(program)) => {
                    match helper::Worker::start(program, lease, Some(device)) {
                        Ok(worker) => {
                            tracing::info!(device = %worker.device, "Whisper loaded on the graphics processor");
                            Runtime::Helper(Box::new(worker))
                        }
                        Err(failure) => return Err(self.helper_failed(&failure, placement)),
                    }
                }
                _ => Runtime::InProcess(in_process(lease)?),
            };
            *loaded = Some(Loaded {
                runtime,
                placement: placement.clone(),
                model,
                last_used: Instant::now(),
            });
        }
        loaded
            .as_mut()
            .ok_or_else(|| ProviderError::Other("Whisper has no model loaded".into()))
    }

    /// The helper failed on `placement`: the rest of the session runs on the processor, and the
    /// piece is sent again, there. A failure on a device Settings has since left tells nothing
    /// of the one chosen: the piece is sent again, to it.
    fn helper_failed(&self, failure: &helper::Failure, placement: &Placement) -> ProviderError {
        match failure {
            helper::Failure::Stopped => ProviderError::Interrupted,
            helper::Failure::Failed(reason) => {
                let still_there = match placement {
                    Placement::Vulkan(name) => {
                        self.graphics.device_if_known() == Some(name.as_str())
                    }
                    Placement::BuiltIn => true,
                };
                if still_there {
                    self.graphics.give_up(reason);
                }
                ProviderError::Transient(format!(
                    "Whisper failed on the graphics processor ({reason}); the piece is transcribed again on the processor"
                ))
            }
        }
    }

    /// The voice-activity model, loading it once it is downloaded.
    fn vad(&self) -> std::sync::MutexGuard<'_, Option<Vad>> {
        let mut vad = lock(&self.vad);
        if vad.is_none()
            && let Some(path) = self.models.vad_path()
        {
            *vad = Vad::load(&path);
        }
        vad
    }
}

/// The leased model in this process, on a Mac's graphics processor through Metal.
fn in_process(lease: &ModelLease) -> Result<Arc<WhisperContext>, ProviderError> {
    let bytes = lease.read_verified()?;
    let metal = DEVICE == "metal";
    let mut params = WhisperContextParameters::default();
    params.use_gpu(metal);
    // Attention in one pass, as whisper.cpp's own tools do on a graphics processor.
    params.flash_attn(metal);
    WhisperContext::new_from_buffer_with_params(&bytes, params)
        .map(Arc::new)
        .map_err(|e| ProviderError::Other(format!("Could not load the model: {e}")))
}

pub(crate) fn ensure_cpu() -> Result<(), ProviderError> {
    let missing = cpu::missing_features();
    if missing.is_empty() {
        Ok(())
    } else {
        Err(ProviderError::Unsupported(format!(
            "This processor lacks {}, which offline transcription needs; use a cloud model",
            missing.join(", ")
        )))
    }
}

/// The language to decode in: the user's single choice when Whisper knows it, otherwise
/// detection, again for every window, as mixed recordings need.
fn language(choice: &LanguageChoice) -> Option<String> {
    match choice.codes() {
        [one] if whisper_rs::get_lang_id(one.as_str()).is_some() => Some(one.as_str().to_owned()),
        _ => None,
    }
}

fn whisper_error(e: impl std::fmt::Display) -> ProviderError {
    ProviderError::Other(format!("Whisper failed: {e}"))
}

/// What provenance records of the voice-activity model: whether only the speech was decoded,
/// and with which model.
pub(crate) fn voice_detection(on: bool) -> Vec<RequestSetting> {
    let mut settings = vec![RequestSetting::new("vad", on)];
    if on {
        settings.push(RequestSetting::new(
            "vad_model",
            models::VAD.file.trim_end_matches(".bin"),
        ));
    }
    settings
}

/// whisper.cpp's abort callback, without `unsafe`, which this workspace forbids. whisper-rs
/// 0.16's `set_abort_callback_safe` gives its trampoline a pointer to a `Box<dyn FnMut() ->
/// bool>` but reads it as the closure's own type: correct only when that type is the boxed one,
/// as here, never for a bare closure. It also never frees the box: a few bytes, and one
/// `StopSignal` handle, per window.
fn stop_when(params: &mut FullParams<'_, '_>, stop: &StopSignal) {
    let stop = stop.clone();
    let callback: Box<dyn FnMut() -> bool> = Box::new(move || stop.is_stopped());
    params.set_abort_callback_safe::<_, Box<dyn FnMut() -> bool>>(Some(callback));
}

/// Where the windows of one piece are decoded.
enum Runner<'a> {
    InProcess {
        context: &'a WhisperContext,
        state: WhisperState,
    },
    Helper(&'a mut helper::Worker),
}

impl Runner<'_> {
    fn text_context(&self) -> i32 {
        match self {
            Self::InProcess { context, .. } => context.n_text_ctx(),
            Self::Helper(worker) => worker.text_context,
        }
    }

    fn tokenize(&mut self, text: &str) -> Option<Vec<i32>> {
        match self {
            // Every token stands for at least one byte, so the text's length is room enough:
            // whisper-rs mishandles whisper.cpp's "needs more room" answer.
            Self::InProcess { context, .. } => context.tokenize(text, text.len() + 1).ok(),
            Self::Helper(worker) => worker.tokenize(text),
        }
    }

    fn detect(
        &mut self,
        samples: &[f32],
        threads: usize,
        stop: &StopSignal,
    ) -> Result<Option<i32>, helper::Failure> {
        match self {
            Self::InProcess { state, .. } => engine::detect_language(state, samples, threads)
                .map_err(|e| helper::Failure::Failed(e.to_string())),
            Self::Helper(worker) => {
                worker.detect(samples, i32::try_from(threads).unwrap_or(1), stop)
            }
        }
    }

    fn decode(
        &mut self,
        decode: &engine::Decode,
        samples: &[f32],
        stop: &StopSignal,
    ) -> Result<Vec<RawSegment>, helper::Failure> {
        match self {
            Self::InProcess { state, .. } => {
                let mut params = engine::params(decode);
                stop_when(&mut params, stop);
                match state.full(params, samples) {
                    Ok(()) => Ok(engine::segments(state)),
                    Err(_) if stop.is_stopped() => Err(helper::Failure::Stopped),
                    Err(error) => Err(helper::Failure::Failed(error.to_string())),
                }
            }
            Self::Helper(worker) => worker.decode(decode, samples, stop),
        }
    }
}

struct Transcript {
    segments: Vec<Segment>,
    detected: Option<String>,
}

/// What a transcription asks beside the audio.
#[derive(Debug, Default)]
struct Job {
    /// The language chosen; detected window by window when `None`.
    language: Option<String>,
    /// The names and words to spell.
    terms: Vec<String>,
    /// Write English rather than the language spoken.
    translate: bool,
}

/// Transcribe `samples` with `runner`, decoding only the speech when `vad` is given. The caller
/// turns a failure into the error the engine needs: a helper's sends the piece to the processor.
fn transcribe(
    runner: &mut Runner<'_>,
    samples: &[f32],
    job: &Job,
    mut vad: Option<&mut Vad>,
    stop: &StopSignal,
    on_preview: Option<&(dyn Fn(String) + Send + Sync)>,
) -> Result<Transcript, helper::Failure> {
    let threads = usize::try_from(threads(
        std::thread::available_parallelism().map_or(2, usize::from),
    ))
    .unwrap_or(1);
    let budget = usize::try_from(runner.text_context() / 2 - 1).unwrap_or(0);
    let prompt = Prompt::fit(&job.terms, budget, |text| runner.tokenize(text));
    if initial_prompt(&job.terms).is_some_and(|offered| offered != prompt.text) {
        tracing::warn!(
            kept = prompt.len(),
            "Whisper's prompt holds only the first names and words; provenance lists all those offered"
        );
    }
    let mut segments = Vec::new();
    // How long each language detected was spoken, to name the recording's.
    let mut heard: Vec<(&'static str, usize)> = Vec::new();
    let mut languages = language::Languages::new(job.language.as_deref());
    let spans = windows(samples);
    let total = spans.len();
    for (window_index, (start, end)) in spans.into_iter().enumerate() {
        if stop.is_stopped() {
            return Err(helper::Failure::Stopped);
        }
        let window = &samples[start..end];
        let speech = match vad.as_deref_mut().map(|vad| vad.speech(window)) {
            Some(Some(ranges)) => match Speech::join(window, &ranges) {
                Some(speech) => speech,
                // No speech in this window: nothing to decode.
                None => continue,
            },
            _ => Speech::whole(window),
        };
        let speech_ms = (speech.samples.len() * 1000 / SAMPLE_RATE) as u64;
        // Whisper needs at least a second of audio; padding affects inference, not timestamps.
        let mut audio = speech.samples.clone();
        audio.resize(audio.len().max(SAMPLE_RATE), 0.0);
        let asked = languages.for_window(speech_ms);
        let detected = match asked {
            Some(_) => None,
            None => {
                let (from, to) = loudest_stretch(&audio, DETECT);
                let mut stretch = audio[from..to].to_vec();
                stretch.resize(stretch.len().max(SAMPLE_RATE), 0.0);
                runner
                    .detect(&stretch, threads, stop)?
                    .and_then(whisper_rs::get_lang_str)
            }
        };
        // Detection is a pass of its own, which whisper.cpp cannot stop midway.
        if stop.is_stopped() {
            return Err(helper::Failure::Stopped);
        }
        if let Some(lang) = detected {
            match heard.iter_mut().find(|(l, _)| *l == lang) {
                Some((_, length)) => *length += speech.samples.len(),
                None => heard.push((lang, speech.samples.len())),
            }
        }
        let decode = engine::Decode {
            language: asked.map(str::to_owned).or(detected.map(str::to_owned)),
            translate: job.translate,
            threads: i32::try_from(threads).unwrap_or(1),
            prompt: prompt.tokens.clone(),
        };
        let offset_ms = (start * 1000 / SAMPLE_RATE) as u64;
        let before = segments.len();
        for line in runner.decode(&decode, &audio, stop)? {
            let cleaned = strip_replacement(&line.text);
            let text = cleaned.trim();
            if text.is_empty() || is_silence(&line) || prompt.is_echo(text) {
                continue;
            }
            segments.push(Segment {
                start_ms: offset_ms + speech.original_ms(line.start_cs),
                end_ms: offset_ms + speech.original_ms(line.end_cs),
                speaker: None,
                text: text.to_owned(),
            });
        }
        languages.observe(speech_ms, asked, segments.len() > before, detected);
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
    let detected = heard
        .iter()
        .max_by_key(|(_, length)| *length)
        .map(|(lang, _)| (*lang).to_owned());
    Ok(Transcript {
        segments: without_loops(segments),
        detected,
    })
}

#[async_trait]
impl Provider for Whisper {
    fn id(&self) -> ProviderId {
        ProviderId::new(PROVIDER_ID)
    }

    fn needs_key(&self) -> bool {
        false
    }

    fn check_ready(&self, model: &str, _languages: &LanguageChoice) -> Result<(), ProviderError> {
        ensure_cpu()?;
        let file = models::find(model)
            .ok_or_else(|| ProviderError::Unsupported(format!("Unknown Whisper model {model}")))?;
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
            RequestSetting::new("beam_size", BEAM_SIZE),
            RequestSetting::new("no_context", true),
            RequestSetting::new("window_seconds", WINDOW / SAMPLE_RATE),
            RequestSetting::new("language_detection", "loudest_30_seconds_of_each_window"),
            RequestSetting::new("max_line_chars", MAX_LINE_CHARS),
            RequestSetting::new("split_on_word", true),
            RequestSetting::new("repetition_guard", true),
        ]
    }

    /// The fixed settings, and what is decided on this PC, so a pipeline's record leaves it out
    /// and each result's provenance says it: whether only the speech is decoded (when the
    /// voice-activity model is downloaded), and on which device.
    fn sent_settings(&self, request: &ProcessRequest<'_>, _batched: bool) -> Vec<RequestSetting> {
        let mut settings = self.request_settings(request.task, request.model, request.tuning);
        if request.task == Task::AudioTranscription {
            settings.extend(voice_detection(self.inner.models.vad_path().is_some()));
            let placement = self.inner.graphics.placement();
            settings.push(RequestSetting::new("device", placement.kind()));
            if let Placement::Vulkan(name) = &placement {
                settings.push(RequestSetting::new("device_name", name.as_str()));
            }
            if request.options.translate {
                settings.push(RequestSetting::new("translate", true));
            }
            if let Some(prompt) = initial_prompt(&request.options.vocabulary_terms()) {
                settings.push(RequestSetting::new("initial_prompt", prompt));
            }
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
                "Whisper reads 16 kHz audio, not {}",
                request.input.mime
            )));
        }
        ensure_cpu()?;
        let model = models::find(request.model).ok_or_else(|| {
            ProviderError::Unsupported(format!("Unknown Whisper model {}", request.model))
        })?;
        if request.options.translate && !models::translates(model.id) {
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
        // Where `sent_settings` said, just before: the record must name the device that ran.
        let planned = self.inner.graphics.placement();
        let inner = self.inner.clone();
        let samples = to_float(&request.input.bytes);
        let diarize = request.options.diarize;
        let expected_speakers = request.options.speakers;
        let job = Job {
            language: language(request.languages),
            terms: request.options.vocabulary_terms(),
            translate: request.options.translate,
        };
        let stop = request.stop.clone();
        let transcript = tokio::task::spawn_blocking(move || {
            let transcript = {
                let _turn = lock(&inner.turn);
                // A pause that came while waiting for the turn.
                if stop.is_stopped() {
                    return Err(ProviderError::Interrupted);
                }
                // Transcribed from here: a pause lets the piece finish, only a stop at once ends
                // it between windows.
                let stop = stop.in_flight();
                let placement = inner.graphics.placement();
                if placement != planned {
                    return Err(ProviderError::Transient(
                        "Whisper moved to another device; the piece is transcribed again there"
                            .into(),
                    ));
                }
                // Leased for this piece only, before the loaded model is locked (the order
                // `ModelManager::remove` relies on).
                let lease = inner.models.lease(model)?;
                let mut loaded = lock(&inner.loaded);
                let current = inner.load(&mut loaded, &lease, &placement)?;
                let mut vad = inner.vad();
                let result = match &mut current.runtime {
                    Runtime::InProcess(context) => {
                        let mut runner = Runner::InProcess {
                            context: context.as_ref(),
                            state: context.create_state().map_err(whisper_error)?,
                        };
                        transcribe(
                            &mut runner,
                            &samples,
                            &job,
                            vad.as_mut(),
                            &stop,
                            on_preview.as_deref(),
                        )
                        .map_err(|failure| match failure {
                            helper::Failure::Stopped => ProviderError::Interrupted,
                            helper::Failure::Failed(reason) => whisper_error(reason),
                        })
                    }
                    Runtime::Helper(worker) => {
                        let mut runner = Runner::Helper(worker);
                        transcribe(
                            &mut runner,
                            &samples,
                            &job,
                            vad.as_mut(),
                            &stop,
                            on_preview.as_deref(),
                        )
                        .map_err(|failure| inner.helper_failed(&failure, &placement))
                    }
                    #[cfg(test)]
                    Runtime::Stand => Err(ProviderError::Other("no model in tests".into())),
                };
                current.last_used = Instant::now();
                // A helper that failed or was stopped mid-window is of no further use.
                if result.is_err() && matches!(current.runtime, Runtime::Helper(_)) {
                    *loaded = None;
                }
                result?
            };
            let transcript = if diarize && let Some(diarizer) = &inner.diarizer {
                let stop = stop.in_flight();
                let segments = diarizer.label_segments(
                    &samples,
                    transcript.segments,
                    expected_speakers,
                    &stop,
                )?;
                Transcript {
                    segments,
                    detected: transcript.detected,
                }
            } else {
                transcript
            };
            Ok((transcript, samples.len()))
        })
        .await
        .map_err(|e| ProviderError::Other(format!("Whisper stopped unexpectedly: {e}")))?;
        let (transcript, sample_count) = transcript?;
        let text = sentences(&transcript.segments);
        Ok(ProcessOutput {
            text,
            segments: transcript.segments,
            detected_language: transcript.detected.map(LanguageCode::new),
            usage: Usage {
                audio_seconds: sample_count as f64 / SAMPLE_RATE as f64,
                ..Usage::default()
            },
            model_version: Some(model.file.trim_end_matches(".bin").to_owned()),
            fields: Vec::new(),
            regions: Vec::new(),
            truncated: false,
            cut_reason: kalamu_core::CutReason::Limit,
            timing: None,
        })
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        Ok(models::MODELS
            .iter()
            .filter(|m| self.inner.models.is_installed(m))
            .map(|m| m.id.to_owned())
            .collect())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// Released as the app exits, but never from under a transcription: past the limit the
    /// model is left to it.
    #[test]
    fn release_waits_for_the_turn_and_no_longer() {
        let dir = tempfile::tempdir().unwrap();
        let whisper = Whisper::new(ModelManager::new(dir.path().to_owned(), &models::WHISPER));
        assert!(whisper.release(Duration::ZERO));

        let turn = lock(&whisper.inner.turn);
        let started = Instant::now();
        assert!(!whisper.release(Duration::from_millis(200)));
        assert!(started.elapsed() >= Duration::from_millis(200));
        drop(turn);
        assert!(whisper.release(Duration::ZERO));
    }

    /// A model kept in memory after a job is not in use (#388): Settings shows it installed and
    /// may delete it, which drops what was loaded from it. Only a piece being transcribed
    /// leases the file.
    #[test]
    fn a_model_kept_loaded_after_a_job_is_not_in_use_and_can_be_deleted() {
        let dir = tempfile::tempdir().unwrap();
        let base = models::find("whisper-base").unwrap();
        std::fs::File::create(dir.path().join(base.file))
            .unwrap()
            .set_len(base.bytes)
            .unwrap();
        let manager = ModelManager::new(dir.path().to_owned(), &models::WHISPER);
        let whisper = Whisper::new(manager.clone());
        let in_use = || manager.list().iter().any(|m| m.id == base.id && m.in_use);

        // A piece being transcribed holds its lease; the model then stays loaded without it.
        let lease = manager.lease(base).unwrap();
        *lock(&whisper.inner.loaded) = Some(Loaded {
            runtime: Runtime::Stand,
            placement: Placement::BuiltIn,
            model: base,
            last_used: Instant::now(),
        });
        assert!(in_use());
        assert!(matches!(
            manager.remove(base.id),
            Err(crate::OfflineError::InUse)
        ));
        drop(lease);

        assert!(!in_use());
        manager.remove(base.id).unwrap();
        assert!(lock(&whisper.inner.loaded).is_none());
        assert!(!manager.is_installed(base));
    }

    #[test]
    fn only_a_single_known_language_is_forced() {
        let one = LanguageChoice::Explicit(vec![LanguageCode::new("fr")]);
        assert_eq!(language(&one).as_deref(), Some("fr"));
        let unknown = LanguageChoice::Explicit(vec![LanguageCode::new("mos")]);
        assert_eq!(language(&unknown), None);
        let mixed =
            LanguageChoice::Explicit(vec![LanguageCode::new("fr"), LanguageCode::new("en")]);
        assert_eq!(language(&mixed), None);
        assert_eq!(language(&LanguageChoice::Auto), None);
    }

    /// The catalogue offers the languages Whisper knows, and every model the code can fetch.
    #[test]
    fn the_catalogue_matches_what_whisper_can_do() {
        let catalog = kalamu_catalog::Catalog::bundled();
        let offered: Vec<_> = catalog
            .models
            .iter()
            .filter(|m| m.provider.as_str() == PROVIDER_ID)
            .collect();
        assert_eq!(offered.len(), models::MODELS.len());
        for model in offered {
            assert!(
                models::find(&model.id).is_some(),
                "{} cannot be downloaded",
                model.id
            );
            assert_eq!(model.inputs, [PCM_16K_MONO]);
            assert!(model.vocabulary, "{} takes names to spell", model.id);
            // Turbo was trained without translation; the others translate into English.
            assert_eq!(model.translates, models::translates(&model.id));
            let kalamu_catalog::LanguageSupport::List(codes) = &model.languages else {
                panic!("{} must list its languages", model.id);
            };
            for code in codes {
                assert!(
                    whisper_rs::get_lang_id(code.as_str()).is_some(),
                    "Whisper does not know {}",
                    code.as_str()
                );
            }
        }
        assert!(
            catalog
                .provider(&ProviderId::new(PROVIDER_ID))
                .is_some_and(|p| p.local)
        );
    }

    /// Provenance says whether the silences were skipped, which depends on the voice-activity
    /// model being downloaded.
    #[test]
    fn the_settings_sent_say_whether_voice_detection_was_on() {
        let dir = tempfile::tempdir().unwrap();
        let whisper = Whisper::new(ModelManager::new(
            dir.path().to_path_buf(),
            &models::WHISPER,
        ));
        let input = kalamu_core::PreparedInput {
            piece: kalamu_core::PieceRef::Whole,
            mime: PCM_16K_MONO.into(),
            bytes: Vec::new(),
            file_name: "interview.wav".into(),
        };
        let (languages, options, stop) = (
            LanguageChoice::Auto,
            kalamu_core::SetupOptions::default(),
            StopSignal::default(),
        );
        let sent = |whisper: &Whisper| {
            whisper.sent_settings(
                &ProcessRequest {
                    task: Task::AudioTranscription,
                    model: "whisper-large-v3-turbo",
                    prompt: "",
                    user_prompt: "",
                    input: &input,
                    languages: &languages,
                    options: &options,
                    tuning: &Tuning::default(),
                    analysis: None,
                    stop: &stop,
                },
                false,
            )
        };
        let off = sent(&whisper);
        assert!(off.contains(&RequestSetting::new("beam_size", BEAM_SIZE)));
        assert!(off.contains(&RequestSetting::new("device", DEVICE)));
        assert!(
            !off.iter()
                .any(|s| s.name == "translate" || s.name == "initial_prompt")
        );
        assert!(off.contains(&RequestSetting::new("vad", false)));
        assert!(!off.iter().any(|s| s.name == "vad_model"));

        let vad = dir.path().join(models::VAD.file);
        std::fs::write(&vad, vec![0u8; models::VAD.bytes as usize]).unwrap();
        let on = sent(&whisper);
        assert!(on.contains(&RequestSetting::new("vad", true)));
        assert!(on.contains(&RequestSetting::new("vad_model", "ggml-silero-v5.1.2")));
        // A pipeline's record, the same on every PC, leaves it out.
        let fixed = whisper.request_settings(
            Task::AudioTranscription,
            "whisper-large-v3-turbo",
            &Tuning::default(),
        );
        assert!(!fixed.iter().any(|s| s.name.starts_with("vad")));
    }

    /// The device follows the helper's answer, Settings and a failure, in what provenance says.
    #[test]
    fn the_device_recorded_is_where_the_piece_goes() {
        let dir = tempfile::tempdir().unwrap();
        let models = || ModelManager::new(dir.path().to_path_buf(), &models::WHISPER);
        // No helper, or one that cannot start: in the app.
        assert_eq!(
            Whisper::new(models()).inner.graphics.placement(),
            Placement::BuiltIn
        );
        let missing = Whisper::with_helper(models(), Some(dir.path().join("nowhere")), true);
        assert_eq!(missing.inner.graphics.placement(), Placement::BuiltIn);
        assert_eq!(missing.graphics_processor(), None);
        // A helper that found a graphics card.
        let whisper = Whisper::with_helper(models(), Some(dir.path().join("helper")), true);
        let card = "NVIDIA GeForce RTX 4060".to_owned();
        whisper
            .inner
            .graphics
            .found
            .set(Some(Devices {
                devices: vec![card.clone()],
                chosen: Some(card.clone()),
                usable: vec![card.clone()],
            }))
            .unwrap();
        assert_eq!(
            whisper.inner.graphics.placement(),
            Placement::Vulkan(card.clone())
        );
        assert_eq!(whisper.device(), "vulkan");
        assert_eq!(whisper.graphics_processor().as_deref(), Some(card.as_str()));
        whisper.use_graphics_processor(false);
        assert_eq!(whisper.inner.graphics.placement(), Placement::BuiltIn);
        whisper.use_graphics_processor(true);
        whisper.inner.graphics.give_up("out of memory");
        assert_eq!(whisper.inner.graphics.placement(), Placement::BuiltIn);
        assert_eq!(whisper.device(), DEVICE);
    }

    /// Without the helper (a Mac, where Whisper runs in the app through Metal): a choice saved
    /// elsewhere changes nothing and nothing is offered.
    #[test]
    fn without_the_helper_a_saved_choice_changes_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let whisper = Whisper::with_helper(
            ModelManager::new(dir.path().to_path_buf(), &models::WHISPER),
            None,
            true,
        );
        whisper.prefer_graphics_processor(Some("NVIDIA GeForce RTX 4070".into()));
        whisper.find_graphics_processor();
        assert_eq!(whisper.inner.graphics.placement(), Placement::BuiltIn);
        assert!(whisper.graphics_processors().is_empty());
        assert_eq!(whisper.graphics_processor(), None);
        assert_eq!(whisper.device(), DEVICE);
    }

    /// The device chosen in Settings, when the helper may use it; a failure on another device
    /// no longer holds once it is chosen.
    #[test]
    fn the_device_chosen_in_settings_is_where_the_piece_goes() {
        let dir = tempfile::tempdir().unwrap();
        let models = ModelManager::new(dir.path().to_path_buf(), &models::WHISPER);
        let whisper = Whisper::with_helper(models, Some(dir.path().join("helper")), true);
        assert!(whisper.graphics_processors().is_empty());
        let radeon = "AMD Radeon RX 6600".to_owned();
        let nvidia = "NVIDIA GeForce RTX 4070".to_owned();
        whisper.prefer_graphics_processor(Some(radeon.clone()));
        whisper
            .inner
            .graphics
            .found
            .set(Some(Devices {
                devices: vec![radeon.clone(), nvidia.clone(), "llvmpipe".into()],
                chosen: Some(nvidia.clone()),
                usable: vec![nvidia.clone(), radeon.clone()],
            }))
            .unwrap();
        let placement = || whisper.inner.graphics.placement();
        assert_eq!(placement(), Placement::Vulkan(radeon.clone()));
        assert_eq!(
            whisper.graphics_processor().as_deref(),
            Some(radeon.as_str())
        );
        assert_eq!(
            whisper.graphics_processors(),
            [nvidia.clone(), radeon.clone()]
        );
        // One the helper cannot use: its own choice.
        whisper.prefer_graphics_processor(Some("llvmpipe".into()));
        assert_eq!(placement(), Placement::Vulkan(nvidia.clone()));
        whisper.prefer_graphics_processor(Some("amd radeon rx 6600".into()));
        assert_eq!(placement(), Placement::Vulkan(radeon.clone()));
        // A failure there, then the same device again: still on the processor.
        whisper.inner.graphics.give_up("out of device memory");
        assert_eq!(placement(), Placement::BuiltIn);
        whisper.prefer_graphics_processor(Some(radeon.clone()));
        assert_eq!(placement(), Placement::BuiltIn);
        // Another device: the failure was the Radeon's.
        whisper.prefer_graphics_processor(None);
        assert_eq!(placement(), Placement::Vulkan(nvidia.clone()));
        // A helper that does not list the usable ones offers its own choice.
        let older = Whisper::with_helper(
            ModelManager::new(dir.path().to_path_buf(), &models::WHISPER),
            Some(dir.path().join("helper")),
            true,
        );
        older
            .inner
            .graphics
            .found
            .set(Some(Devices {
                devices: vec![radeon.clone(), nvidia.clone()],
                chosen: Some(nvidia.clone()),
                usable: Vec::new(),
            }))
            .unwrap();
        older.prefer_graphics_processor(Some(radeon.clone()));
        assert_eq!(older.graphics_processors(), std::slice::from_ref(&nvidia));
        assert_eq!(older.inner.graphics.placement(), Placement::Vulkan(nvidia));
    }

    /// The recording `WHISPER_SMOKE_AUDIO` names (16 kHz mono 16-bit, raw or WAV), or the
    /// English sample interview.
    fn smoke_audio() -> Vec<f32> {
        let path = std::env::var_os("WHISPER_SMOKE_AUDIO")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples/interview.wav")
            });
        let bytes = std::fs::read(path).unwrap();
        let pcm = bytes
            .windows(4)
            .position(|w| w == b"data")
            .map_or(&bytes[..], |at| &bytes[at + 8..]);
        to_float(pcm)
    }

    fn smoke_job() -> Job {
        Job {
            terms: std::env::var("WHISPER_SMOKE_NAMES")
                .map(|names| names.split(',').map(str::to_owned).collect())
                .unwrap_or_default(),
            translate: std::env::var("WHISPER_SMOKE_TRANSLATE").is_ok(),
            ..Job::default()
        }
    }

    fn check(transcript: &Transcript, samples: &[f32]) {
        println!("{:?} {:#?}", transcript.detected, transcript.segments);
        assert!(!transcript.segments.is_empty());
        let length_ms = (samples.len() * 1000 / SAMPLE_RATE) as u64;
        for pair in transcript.segments.windows(2) {
            assert!(pair[0].start_ms <= pair[1].start_ms, "{pair:?}");
        }
        for line in &transcript.segments {
            assert!(
                line.start_ms <= line.end_ms && line.end_ms <= length_ms + 1_000,
                "{line:?}"
            );
        }
    }

    /// A real transcription with a downloaded model, with speech detection when
    /// `WHISPER_SMOKE_VAD` names the voice-activity model; then the same recording stopped a
    /// moment in, which must end inside its one window (whisper.cpp's abort callback). Run with
    /// `WHISPER_SMOKE_MODEL=<path to ggml-*.bin> cargo test -p kalamu-offline smoke -- --ignored
    /// --nocapture`; CI does, with the pinned Base model.
    #[test]
    #[ignore = "needs a model file"]
    fn smoke() {
        let bytes = std::fs::read(std::env::var("WHISPER_SMOKE_MODEL").unwrap()).unwrap();
        let mut params = WhisperContextParameters::default();
        params
            .use_gpu(DEVICE == "metal")
            .flash_attn(DEVICE == "metal");
        let context = WhisperContext::new_from_buffer_with_params(&bytes, params).unwrap();
        let mut vad = std::env::var("WHISPER_SMOKE_VAD")
            .ok()
            .and_then(|path| Vad::load(&path));
        let samples = smoke_audio();
        let started = Instant::now();
        let mut runner = Runner::InProcess {
            context: &context,
            state: context.create_state().unwrap(),
        };
        let transcript = transcribe(
            &mut runner,
            &samples,
            &smoke_job(),
            vad.as_mut(),
            &StopSignal::default(),
            None,
        )
        .map_err(|f| format!("{f:?}"))
        .unwrap();
        println!(
            "{DEVICE}, speech detection {}: {:.2?}",
            vad.is_some(),
            started.elapsed()
        );
        check(&transcript, &samples);

        // Stopped within the window: the abort callback ends whisper.cpp's pass.
        let stop = StopSignal::default();
        let stopper = stop.clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(300));
            stopper.stop();
        });
        let started = Instant::now();
        let mut runner = Runner::InProcess {
            context: &context,
            state: context.create_state().unwrap(),
        };
        let stopped = transcribe(&mut runner, &samples, &smoke_job(), None, &stop, None);
        assert!(
            matches!(stopped, Err(helper::Failure::Stopped)),
            "not stopped"
        );
        println!("stopped after {:.2?}", started.elapsed());
    }

    /// The same through the Vulkan helper `WHISPER_VULKAN_HELPER` names (`cargo build -p
    /// whisper-vulkan`), with `WHISPER_SMOKE_MODEL` the pinned Base model. A software renderer
    /// is accepted only with `WHISPER_VULKAN_ALLOW_SOFTWARE=1`, so a machine without a graphics
    /// processor can run it on Mesa's lavapipe.
    #[test]
    #[ignore = "needs the Vulkan helper and a model file"]
    fn vulkan_smoke() {
        let helper = PathBuf::from(std::env::var_os("WHISPER_VULKAN_HELPER").unwrap());
        assert!(
            helper::find_device(&helper).is_some(),
            "the helper found no device"
        );
        let dir = tempfile::tempdir().unwrap();
        let model = models::find("whisper-base").unwrap();
        std::fs::copy(
            std::env::var("WHISPER_SMOKE_MODEL").unwrap(),
            dir.path().join(model.file),
        )
        .unwrap();
        let manager = ModelManager::new(dir.path().to_path_buf(), &models::WHISPER);
        let lease = manager.lease(model).unwrap();
        let mut worker = helper::Worker::start(&helper, &lease, None)
            .map_err(|f| format!("{f:?}"))
            .unwrap();
        println!("device: {}", worker.device);
        let samples = smoke_audio();
        let transcript = transcribe(
            &mut Runner::Helper(&mut worker),
            &samples,
            &smoke_job(),
            None,
            &StopSignal::default(),
            None,
        )
        .map_err(|f| format!("{f:?}"))
        .unwrap();
        check(&transcript, &samples);
    }

    #[tokio::test]
    async fn turbo_refuses_translation_in_the_provider() {
        let dir = tempfile::tempdir().unwrap();
        let whisper = Whisper::new(ModelManager::new(
            dir.path().to_path_buf(),
            &models::WHISPER,
        ));
        let input = kalamu_core::PreparedInput {
            piece: kalamu_core::PieceRef::Whole,
            mime: PCM_16K_MONO.into(),
            bytes: Vec::new(),
            file_name: "clip.wav".into(),
        };
        let options = kalamu_core::SetupOptions {
            translate: true,
            ..Default::default()
        };
        let stop = StopSignal::default();
        let request = ProcessRequest {
            task: Task::AudioTranscription,
            model: "whisper-large-v3-turbo",
            prompt: "",
            user_prompt: "",
            input: &input,
            languages: &LanguageChoice::Auto,
            options: &options,
            analysis: None,
            tuning: &Tuning::default(),
            stop: &stop,
        };
        let refused = whisper.process(&ApiKey::new(""), request).await;
        assert!(
            matches!(refused, Err(ProviderError::Unsupported(ref msg)) if msg.contains("whisper-large-v3-turbo")),
            "expected Unsupported for turbo translation, got {refused:?}"
        );
    }
}
