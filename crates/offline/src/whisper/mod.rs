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
//! (`transcription/vad.rs`). Each window's language, unless the researcher chose one, is
//! detected on its loudest thirty seconds of speech. Lines are kept to subtitle length, cut
//! between words at the times whisper.cpp gives each token; the text joins them into sentences.
//! The names and words the researcher listed are Whisper's prompt (`prompt.rs`), and a model
//! that can translate writes English when asked. Lines invented over silence, loops, the prompt read back and subtitle
//! credits are cut.
//!
//! Where it runs: on a Mac, the graphics processor through Metal, in the app; on Windows and
//! Linux, the graphics processor through Vulkan, in a helper program (`speech_helper.rs`), when
//! it is shipped, finds a usable device and Settings allows it; otherwise the processor. A piece that fails on
//! the graphics processor is transcribed again on the processor, which the rest of the session
//! keeps to.
//!
//! What Whisper shares with Cohere Transcribe (windows, voice-activity detection, the text
//! cleaned, the loaded model's slot) lives in `transcription/`. Here: where a piece runs
//! (`graphics.rs`), how its windows are decoded (`transcribe.rs`), and the provider
//! (`provider.rs`).

// Shared word for word with the Vulkan helper (`helpers/whisper-vulkan`); some of it (the
// helper's half of the messages) is only used there.
#[allow(dead_code, reason = "the helper's half of the shared file")]
mod engine;
mod graphics;
mod language;
mod prompt;
mod provider;
mod transcribe;

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use kalamu_core::{LanguageChoice, ProviderError};
use whisper_rs::{WhisperContext, WhisperContextParameters};

use crate::cpu::DEVICE;
use crate::diarize::Diarizer;
use crate::models::{ModelLease, ModelManager};
use crate::speech_helper as helper;
use crate::transcription::{Loaded, Slot};
use graphics::{Graphics, Placement};

// `diarize/` reads the sample rate, and its tests the samples as floats, by these paths.
pub(crate) use crate::transcription::SAMPLE_RATE;
#[cfg(test)]
pub(crate) use crate::transcription::audio;

pub const PROVIDER_ID: &str = "whisper";

/// The helper's file name, beside the app's executable (Tauri's sidecar layout).
const HELPER: &str = "whisper-vulkan";

pub struct Whisper {
    inner: Arc<Inner>,
}

struct Inner {
    models: ModelManager,
    slot: Arc<Slot<Held>>,
    graphics: Graphics,
    diarizer: Option<Arc<Diarizer>>,
}

/// A loaded model, where it was loaded.
enum Runtime {
    InProcess(Arc<WhisperContext>),
    Helper(Box<helper::Worker>),
    /// Stands for a loaded model in tests, which have none.
    #[cfg(test)]
    Stand,
}

/// What the slot keeps loaded: the model's runtime, and the placement it was loaded for.
struct Held {
    runtime: Runtime,
    placement: Placement,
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
        let slot = Slot::new(
            &models,
            "releasing the idle Whisper model",
            "releasing the deleted Whisper model",
        );
        Self {
            inner: Arc::new(Inner {
                models,
                slot,
                graphics: Graphics::new(helper, use_graphics),
                diarizer,
            }),
        }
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
        self.inner.slot.start_janitor();
    }

    /// Releases the loaded model and the voice-activity model, waiting at most `limit` for a
    /// transcription that still holds the turn; whether they were released. Called as the app
    /// exits: on a Mac the model's Metal buffers must be freed before the process's own
    /// clean-up frees ggml's Metal device, which aborts the app (a crash report, "quit
    /// unexpectedly") when buffers are still there, as they are for three minutes after a
    /// transcription ([`IDLE_UNLOAD`](crate::host::IDLE_UNLOAD)).
    pub fn release(&self, limit: Duration) -> bool {
        self.inner.slot.release(limit)
    }
}

impl Inner {
    /// `model` loaded at `placement`, loading it (and releasing another) when needed. `lease`
    /// is the piece's own lease on the file, taken before: a model deleted since it was loaded
    /// is refused, as it is installed no longer, rather than used from memory.
    fn load<'a>(
        &self,
        loaded: &'a mut Option<Loaded<Held>>,
        lease: &ModelLease,
        placement: &Placement,
    ) -> Result<&'a mut Loaded<Held>, ProviderError> {
        let model = lease.model;
        let current = loaded
            .as_ref()
            .is_some_and(|l| l.model.id == model.id && l.engine.placement == *placement);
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
                engine: Held {
                    runtime,
                    placement: placement.clone(),
                },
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

#[cfg(test)]
mod tests;
