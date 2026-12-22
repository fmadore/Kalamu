//! The llama.cpp programs the offline engines built on it share: the OCR models (`vision/`)
//! and the language models (`llm/`), and the embedding model of the search by meaning
//! (`embed/`). One host for all, so they take turns: each run takes
//! every core the app can spare, or the graphics processor, and two at once would only slow
//! both and could exhaust the graphics processor's memory. The graphics builds are asked once a
//! session which device they find, and a run that fails there where it does not on the
//! processor sends both engines back to the processor until Kalamu restarts (`device.rs`,
//! [`LlamaHost::settle`]).

use std::hash::{DefaultHasher, Hasher};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, Weak};
use std::time::Duration;

use kalamu_core::ProviderError;

use crate::device::{self, Backend, Graphics, Outcome, Placement, Verdict};
use crate::hardware::{self, HardwareProfile};
use crate::llama::{self, Llama, RunError};

pub(crate) fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// How long a loaded model or language data may sit unused before it is released, to give its
/// memory back.
pub(crate) const IDLE_UNLOAD: Duration = Duration::from_secs(180);

/// Starts, once (`started` remembers it), the task that runs `sweep` on `inner` every thirty
/// seconds to release what was left unused, until `inner` is dropped. Each sweep runs on a
/// blocking thread: releasing a model stops a helper and waits for it, or frees a graphics
/// context, which must not hold up the runtime's workers serving other jobs and the interface.
pub(crate) fn sweep_idle<I: Send + Sync + 'static>(
    inner: &Arc<I>,
    started: &Mutex<bool>,
    sweep: impl Fn(&I) + Send + Sync + 'static,
) {
    sweep_every(inner, started, Duration::from_secs(30), sweep);
}

fn sweep_every<I: Send + Sync + 'static>(
    inner: &Arc<I>,
    started: &Mutex<bool>,
    period: Duration,
    sweep: impl Fn(&I) + Send + Sync + 'static,
) {
    let mut started = lock(started);
    if *started {
        return;
    }
    *started = true;
    let inner = Arc::downgrade(inner);
    let sweep = Arc::new(sweep);
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(period).await;
            let Some(inner) = inner.upgrade() else {
                return;
            };
            let sweep = Arc::clone(&sweep);
            // Waited for, so two sweeps never overlap; a panic in one ends only that sweep.
            if let Err(error) = tokio::task::spawn_blocking(move || sweep(&inner)).await {
                tracing::warn!(%error, "releasing unused offline models failed");
            }
        }
    });
}

/// The bundled llama.cpp programs and what is known of them this session.
pub struct LlamaHost {
    /// The processor build (Metal on a Mac), `None` when this copy of the app has none.
    llama: Option<Llama>,
    /// The builds that read on the graphics processor (Vulkan on Windows and Linux, and OpenCL
    /// on Windows ARM64), those shipped.
    graphics: Vec<Graphics>,
    /// The engine's build, asked once.
    version: OnceLock<String>,
    /// One run at a time, whichever engine asks.
    turn: Mutex<()>,
    /// Where a run's files (the page image, a text and its instructions) are written while it
    /// runs: a folder of the app's own, emptied when the host is made, so a crash or a kill
    /// leaves nothing of the researcher's material behind for long. Empty for the system's
    /// temporary folder.
    scratch: PathBuf,
    /// The features' warm servers, each of which may hold a model loaded between requests:
    /// asked, before one starts, to end when their models would not fit beside the new one
    /// ([`Self::make_room`]). Held weakly, so a feature dropped is forgotten.
    residents: Mutex<Vec<Weak<dyn Resident>>>,
    /// In tests, the memory the loaded models may take together, in place of this computer's.
    #[cfg(test)]
    budget: Mutex<Option<f64>>,
}

/// Something that keeps a model loaded between requests (a feature's warm `llama-server`).
pub(crate) trait Resident: Send + Sync {
    /// `None` when nothing is loaded; else the working memory of what is, in GiB, when its
    /// model states it.
    fn loaded(&self) -> Option<Option<f64>>;
    /// Ends what is loaded, to give its memory back.
    fn end(&self);
}

/// What a run was, for the message after it failed on the graphics processor.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Work {
    Page,
    Request,
}

impl Work {
    fn again_on_processor(self, reason: &str) -> String {
        match self {
            Self::Page => format!(
                "The graphics processor could not read this page ({reason}); it is read again on the processor"
            ),
            Self::Request => format!(
                "The graphics processor could not run this request ({reason}); it runs again on the processor"
            ),
        }
    }
}

/// A run's fingerprint, from what it reads (the model, the page, the text, the schema): the
/// same request sent again has the same one, so its run on the processor can be told apart
/// from any other. Kept in memory for the session only.
pub(crate) fn fingerprint(parts: &[&[u8]]) -> u64 {
    let mut hasher = DefaultHasher::new();
    for part in parts {
        hasher.write_usize(part.len());
        hasher.write(part);
    }
    hasher.finish()
}

impl LlamaHost {
    /// `llama` is the processor build; `graphics` its builds for the graphics processor, used
    /// when `use_graphics` (Settings) and they find one: the one named `preferred` (Settings)
    /// when they may use it, else the best they find. The OpenCL build keeps the kernels it
    /// compiles for this device in `kernels`, so later runs skip compiling them. Runs write
    /// their files in `scratch`, a folder of the app's own, emptied here of what runs left when
    /// the app last ended without deleting them: made once, at start-up.
    pub fn new(
        llama: Option<Llama>,
        graphics: Vec<(Backend, Llama)>,
        use_graphics: bool,
        preferred: Option<String>,
        kernels: PathBuf,
        scratch: PathBuf,
    ) -> Self {
        llama::sweep_scratch(&scratch);
        let graphics = graphics
            .into_iter()
            .map(|(backend, program)| {
                let program = match backend {
                    Backend::OpenCl => {
                        program.with_env("GGML_OPENCL_KERNEL_CACHE_DIR", kernels.clone())
                    }
                    Backend::Vulkan => program,
                };
                Graphics::new(backend, program, use_graphics, preferred.clone())
            })
            .collect();
        Self {
            llama,
            graphics,
            version: OnceLock::new(),
            turn: Mutex::new(()),
            scratch,
            residents: Mutex::default(),
            #[cfg(test)]
            budget: Mutex::new(None),
        }
    }

    /// A host with no programs, for a copy of the app built without them and for tests.
    pub fn none() -> Self {
        Self::new(
            None,
            Vec::new(),
            false,
            None,
            PathBuf::new(),
            PathBuf::new(),
        )
    }

    /// Where a run writes its files.
    pub(crate) fn scratch(&self) -> &Path {
        &self.scratch
    }

    /// Whether this copy of the app carries the multimodal program the OCR models run in.
    pub fn available(&self) -> bool {
        self.llama.is_some()
    }

    /// Whether it also carries llama.cpp's server (`llama-server`), used by offline language,
    /// decision and embedding models.
    pub fn serves(&self) -> bool {
        self.llama.as_ref().is_some_and(Llama::serves)
    }

    /// Whether it also carries the server the offline decision model runs in.
    pub fn decides(&self) -> bool {
        self.serves()
    }

    /// Detected system RAM and active graphics processor, for offline model usability estimates
    /// (green / yellow / red). Does not block waiting for a graphics probe.
    pub fn hardware(&self) -> HardwareProfile {
        let found = self.graphics.iter().find_map(|graphics| {
            graphics
                .device_if_known()
                .flatten()
                .map(|device| ((device.name.clone(), device.memory_mib), graphics.enabled()))
        });
        match found {
            Some((device, enabled)) => HardwareProfile::detect(Some(device), enabled),
            None => HardwareProfile::detect(None, false),
        }
    }

    /// The graphics processor a graphics build would read on (the one chosen in Settings when
    /// it can, else the best it found), whether or not it is used; `None` when there is none,
    /// no graphics build, or it is still being asked.
    pub fn graphics_processor(&self) -> Option<String> {
        self.graphics
            .iter()
            .find_map(|graphics| graphics.device_if_known().flatten())
            .map(|device| device.name.clone())
    }

    /// The graphics processors the graphics builds may read on, by name, best first and each
    /// once, for Settings to offer; empty when there is none or they are still being asked.
    pub fn graphics_processors(&self) -> Vec<String> {
        let mut names: Vec<String> = Vec::new();
        for device in self
            .graphics
            .iter()
            .filter_map(Graphics::devices_if_known)
            .flatten()
        {
            if !names.iter().any(|n| n.eq_ignore_ascii_case(&device.name)) {
                names.push(device.name.clone());
            }
        }
        names
    }

    /// Asks the graphics builds for their devices now, so the first run need not wait for
    /// them. Takes up to half a minute each when a driver hangs: run it off the interface's
    /// thread.
    pub fn find_graphics_processor(&self) {
        for graphics in &self.graphics {
            graphics.device();
        }
    }

    /// Settings › Offline: run on the graphics processor when there is one.
    pub fn use_graphics_processor(&self, wanted: bool) {
        for graphics in &self.graphics {
            graphics.set_wanted(wanted);
        }
    }

    /// Settings › Offline: the graphics processor to run on, by name, `None` for Kalamu's own
    /// choice. A build that cannot use it keeps its own; a run already under way finishes where
    /// it started, and one waiting for its turn is sent again, to the new device.
    pub fn prefer_graphics_processor(&self, preferred: Option<String>) {
        for graphics in &self.graphics {
            graphics.prefer(preferred.clone());
        }
    }

    /// llama.cpp's build as its programs report it (`1.2.0 (build 13368, commit 7b923e6)`), or
    /// `unknown`; asked once, for provenance and the diagnostics file.
    pub fn version(&self) -> &str {
        self.version.get_or_init(|| {
            self.llama
                .as_ref()
                .and_then(Llama::version)
                .unwrap_or_else(|| "unknown".to_owned())
        })
    }

    /// Where a model's next run goes: the first of the graphics builds it runs correctly with
    /// (`backends`) that found a device, else the processor. `wait`: ask the graphics builds
    /// for their devices if they were not asked yet, rather than running on the processor
    /// meanwhile.
    pub(crate) fn placement(&self, backends: &[Backend], wait: bool) -> Placement {
        self.graphics
            .iter()
            .filter(|graphics| backends.contains(&graphics.backend()) && graphics.enabled())
            .find_map(|graphics| {
                let device = if wait {
                    graphics.device()
                } else {
                    graphics.device_if_known().flatten()
                };
                graphics.placement(device)
            })
            .unwrap_or_else(Placement::built_in)
    }

    /// Like [`Self::placement`], restricted to graphics builds that also carry `llama-server`
    /// (e.g. `llama-server-vulkan`). Falls back to the processor build when only the CLI tools
    /// exist on the graphics build.
    pub(crate) fn server_placement(&self, backends: &[Backend], wait: bool) -> Placement {
        self.graphics
            .iter()
            .filter(|graphics| {
                backends.contains(&graphics.backend())
                    && graphics.enabled()
                    && graphics.program().serves()
            })
            .find_map(|graphics| {
                let device = if wait {
                    graphics.device()
                } else {
                    graphics.device_if_known().flatten()
                };
                graphics.placement(device)
            })
            .unwrap_or_else(Placement::built_in)
    }

    pub(crate) fn graphics(&self, placement: &Placement) -> Option<&Graphics> {
        let backend = placement.backend()?;
        self.graphics.iter().find(|g| g.backend() == backend)
    }

    /// The program that runs there.
    pub(crate) fn program(&self, placement: &Placement) -> Result<&Llama, ProviderError> {
        match self.graphics(placement) {
            Some(graphics) => Ok(graphics.program()),
            None => self.llama(),
        }
    }

    pub(crate) fn llama(&self) -> Result<&Llama, ProviderError> {
        self.llama.as_ref().ok_or_else(|| {
            ProviderError::Unsupported(
                "This copy of Kalamu has no engine for offline vision and language models".into(),
            )
        })
    }

    /// Held for the length of one run.
    pub(crate) fn turn(&self) -> MutexGuard<'_, ()> {
        lock(&self.turn)
    }

    /// Counts `resident` among what may hold a model loaded.
    pub(crate) fn resident(&self, resident: Weak<dyn Resident>) {
        let mut residents = lock(&self.residents);
        residents.retain(|r| r.strong_count() > 0);
        residents.push(resident);
    }

    /// Called under the turn before `asking` starts a server whose model takes `needs` GiB: the
    /// other features' servers are ended, unless every model loaded states its memory and they
    /// fit together with the new one in what this computer can comfortably give
    /// ([`hardware::resident_budget_gib`]). The turn serialises requests only: without this, a
    /// workflow that reads pages and then analyses them would hold an OCR model and a language
    /// model for [`IDLE_UNLOAD`] each, twelve gigabytes and more together. The speech engines'
    /// models (`transcription/slot.rs`) are not asked: they are loaded in the app or its helpers
    /// under a turn of their own, held for a whole recording.
    pub(crate) fn make_room(&self, asking: &dyn Resident, needs: Option<f64>) {
        let asking = std::ptr::from_ref(asking).cast::<()>();
        let others: Vec<(Arc<dyn Resident>, Option<f64>)> = lock(&self.residents)
            .iter()
            .filter_map(Weak::upgrade)
            .filter(|r| Arc::as_ptr(r).cast::<()>() != asking)
            .filter_map(|r| r.loaded().map(|memory| (r, memory)))
            .collect();
        if others.is_empty() {
            return;
        }
        let together = needs.and_then(|needs| {
            others
                .iter()
                .try_fold(needs, |sum, (_, memory)| Some(sum + (*memory)?))
        });
        let fits = matches!(
            (together, self.resident_budget()),
            (Some(together), Some(budget)) if together <= budget
        );
        if !fits {
            for (resident, _) in others {
                resident.end();
            }
        }
    }

    fn resident_budget(&self) -> Option<f64> {
        #[cfg(test)]
        if let Some(budget) = *lock(&self.budget) {
            return Some(budget);
        }
        hardware::resident_budget_gib(&self.hardware())
    }

    /// In tests: the loaded models may take `gib` together, whatever this computer has.
    #[cfg(test)]
    pub(crate) fn set_resident_budget(&self, gib: f64) {
        *lock(&self.budget) = Some(gib);
    }

    /// What a run that went to `placement` gives, once what it tells of the graphics builds is
    /// applied ([`device::verdict`]): a failure on the graphics processor comes back as
    /// transient, so the engine sends the request again and it runs on the processor; a run
    /// there of a request the device is suspected for settles whose fault it was. Called while
    /// the turn is held, so no other run comes between.
    pub(crate) fn settle<T>(
        &self,
        placement: &Placement,
        request: u64,
        ran: Result<T, RunError>,
        work: Work,
    ) -> Result<T, ProviderError> {
        let outcome = match &ran {
            Ok(_) => Outcome::Answered,
            Err(RunError::Stopped) => Outcome::Stopped,
            Err(RunError::Hung(_)) => Outcome::Hung,
            Err(RunError::Failed(_) | RunError::OutOfMemory(_)) => Outcome::Failed,
            // Not the device's doing, nor the request's.
            Err(RunError::Missing(_)) => return ran.map_err(Into::into),
        };
        let reason = match &ran {
            // The engine's own line: the advice to the researcher reads oddly inside
            // [`Work::again_on_processor`]'s message.
            Err(RunError::OutOfMemory(line)) => format!("out of memory: {line}"),
            Err(e) => match ProviderError::from(e.clone()) {
                ProviderError::Other(reason) => reason,
                other => other.to_string(),
            },
            Ok(_) => String::new(),
        };
        match self.graphics(placement) {
            Some(graphics) => {
                let verdict = device::verdict(true, false, outcome);
                // A run on a device Settings has since left: sent again, to the one chosen,
                // which it says nothing of.
                if graphics.reads_on(placement) {
                    graphics.apply(verdict, request, &reason);
                }
                if matches!(verdict, Verdict::Suspect | Verdict::GiveUp) {
                    return Err(ProviderError::Transient(work.again_on_processor(&reason)));
                }
            }
            None => {
                for graphics in &self.graphics {
                    let retry = graphics.suspected() == Some(request);
                    graphics.apply(device::verdict(false, retry, outcome), request, &reason);
                }
            }
        }
        ran.map_err(Into::into)
    }
}

#[cfg(test)]
mod tests;
