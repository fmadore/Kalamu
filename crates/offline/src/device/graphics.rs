//! A graphics build and what is known of it this session, and the rule for giving its device up.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use super::rank::in_use;
use super::{Backend, Placement};
use crate::host::lock;
use crate::llama::{Device, Llama};

/// How a run ended, as far as the device is concerned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Outcome {
    /// It answered.
    Answered,
    /// The job was paused or cancelled: it says nothing either way.
    Stopped,
    /// It wrote nothing for the watchdog's limit and was ended.
    Hung,
    /// It could not start, or ended with an error.
    Failed,
}

/// What a run tells of a graphics build.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Verdict {
    /// Nothing new.
    Unchanged,
    /// A request failed there: it runs again on the processor, as does everything else until
    /// that run tells whether the device or the request was the cause.
    Suspect,
    /// The device was the cause: the rest of the session runs on the processor.
    GiveUp,
    /// The request was the cause: the device is used again.
    Keep,
}

/// The rule for giving a graphics processor up. The fallback exists because Vulkan crashed, ran
/// out of memory or failed on some drivers, which the processor build does not; but a request
/// can fail by itself (a schema llama.cpp cannot turn into a grammar, an image its decoder
/// refuses, a command line past Windows' limit), and giving the device up for that sent every
/// later page to the processor for nothing, where the same request then failed again. So:
///
/// - a run on the graphics processor that answers, or is stopped, changes nothing;
/// - one that hangs is the device's fault, as a driver that stopped answering is: given up at
///   once (the processor has never been seen to hang on a page);
/// - one that fails makes the device a suspect: the request runs again on the processor
///   (`retry_of_suspect` then holds for it). If it answers there, the device was the cause and
///   is given up, as before; if it fails or hangs there too, the request was, and the device
///   is used again. A stop there leaves the suspicion for the next try.
pub(crate) fn verdict(on_graphics: bool, retry_of_suspect: bool, outcome: Outcome) -> Verdict {
    match (on_graphics, outcome) {
        (_, Outcome::Stopped) => Verdict::Unchanged,
        (true, Outcome::Answered) => Verdict::Unchanged,
        (true, Outcome::Hung) => Verdict::GiveUp,
        (true, Outcome::Failed) => Verdict::Suspect,
        (false, _) if !retry_of_suspect => Verdict::Unchanged,
        (false, Outcome::Answered) => Verdict::GiveUp,
        (false, Outcome::Hung | Outcome::Failed) => Verdict::Keep,
    }
}

/// A graphics build and what is known of it this session.
pub(crate) struct Graphics {
    backend: Backend,
    program: Llama,
    /// Settings › Offline: use the graphics processor when there is one.
    wanted: AtomicBool,
    /// The devices it may read on, best first, asked once; empty when it finds none or does not
    /// start.
    found: OnceLock<Vec<Device>>,
    /// Settings › Offline: the graphics processor the researcher chose, by name; `None` for
    /// Kalamu's own choice. Used when it is among `found`.
    preferred: Mutex<Option<String>>,
    /// A page failed on it: the rest of the session reads on the processor.
    failed: AtomicBool,
    /// A request that failed on it, by its fingerprint, with why, while it runs again on the
    /// processor to tell whose fault it was ([`verdict`]). Meanwhile everything runs there.
    suspect: Mutex<Option<(u64, String)>>,
}

impl Graphics {
    pub(crate) fn new(
        backend: Backend,
        program: Llama,
        wanted: bool,
        preferred: Option<String>,
    ) -> Self {
        Self {
            backend,
            program,
            wanted: AtomicBool::new(wanted),
            found: OnceLock::new(),
            preferred: Mutex::new(preferred),
            failed: AtomicBool::new(false),
            suspect: Mutex::new(None),
        }
    }

    pub(crate) fn backend(&self) -> Backend {
        self.backend
    }

    pub(crate) fn program(&self) -> &Llama {
        &self.program
    }

    pub(crate) fn set_wanted(&self, wanted: bool) {
        self.wanted.store(wanted, Ordering::Relaxed);
    }

    /// Settings › Offline: the graphics processor to read on, by name, `None` for Kalamu's own
    /// choice. When that changes the device used, what was known of the other one goes with
    /// it: a failure there, or a suspicion, says nothing of this one.
    pub(crate) fn prefer(&self, preferred: Option<String>) {
        let mut current = lock(&self.preferred);
        let before = self
            .found
            .get()
            .and_then(|found| in_use(found, current.as_deref()).cloned());
        *current = preferred;
        let after = self
            .found
            .get()
            .and_then(|found| in_use(found, current.as_deref()).cloned());
        drop(current);
        if before != after {
            let given_up = self.failed.swap(false, Ordering::Relaxed);
            let suspected = lock(&self.suspect).take().is_some();
            tracing::info!(
                backend = ?self.backend,
                device = ?after.as_ref().map(|d| &d.name),
                given_up,
                suspected,
                "the graphics processor chosen in Settings is used from the next run"
            );
        }
    }

    /// Applies what a run told of this build: `request` is the run's fingerprint, `reason` why
    /// it failed, when it did.
    pub(crate) fn apply(&self, verdict: Verdict, request: u64, reason: &str) {
        match verdict {
            Verdict::Unchanged => {}
            Verdict::Suspect => {
                tracing::warn!(
                    reason,
                    backend = ?self.backend,
                    "a request failed on the graphics processor: it runs again on the processor, which tells whether the device or the request was the cause"
                );
                *lock(&self.suspect) = Some((request, reason.to_owned()));
            }
            Verdict::GiveUp => {
                let first = lock(&self.suspect)
                    .take()
                    .map_or_else(|| reason.to_owned(), |(_, first)| first);
                self.give_up(&first);
            }
            Verdict::Keep => {
                if lock(&self.suspect).take().is_some() {
                    tracing::info!(
                        backend = ?self.backend,
                        "the request failed on the processor too: the graphics processor is used again"
                    );
                }
            }
        }
    }

    /// The fingerprint of the request this build is suspected for, if any.
    pub(crate) fn suspected(&self) -> Option<u64> {
        lock(&self.suspect).as_ref().map(|(request, _)| *request)
    }

    /// After a run showed the graphics processor to be the cause.
    pub(crate) fn give_up(&self, reason: &str) {
        if !self.failed.swap(true, Ordering::Relaxed) {
            tracing::warn!(
                reason,
                backend = ?self.backend,
                "the graphics processor failed where the processor did not: the offline models run on the processor until Kalamu restarts"
            );
        }
    }

    /// The devices this build may read on, best first, asked the first time and then
    /// remembered; callers wait while they are asked (at most `LIST_DEVICES_LIMIT`).
    pub(crate) fn devices(&self) -> &[Device] {
        self.found.get_or_init(|| match self.program.devices() {
            Ok(devices) => {
                let usable: Vec<Device> = self
                    .backend
                    .usable(&devices)
                    .into_iter()
                    .cloned()
                    .collect();
                let preferred = lock(&self.preferred).clone();
                let chosen = in_use(&usable, preferred.as_deref())
                    .map(|d| d.name.clone());
                tracing::info!(
                    backend = ?self.backend,
                    ?devices,
                    usable = ?usable.iter().map(|d| &d.name).collect::<Vec<_>>(),
                    ?preferred,
                    ?chosen,
                    "graphics processors for the OCR models"
                );
                usable
            }
            Err(error) => {
                tracing::info!(backend = ?self.backend, %error, "no graphics processor for the OCR models");
                Vec::new()
            }
        })
    }

    /// As if the build had listed `devices`, for tests.
    #[cfg(test)]
    pub(crate) fn listed(&self, devices: &[Device]) {
        let usable = self.backend.usable(devices).into_iter().cloned().collect();
        assert!(
            self.found.set(usable).is_ok(),
            "the devices were already listed"
        );
    }

    /// The devices it may read on, without waiting: `None` while they are still being asked.
    pub(crate) fn devices_if_known(&self) -> Option<&[Device]> {
        self.found.get().map(Vec::as_slice)
    }

    /// The device to read on, of `usable`: the one preferred when it is there, else the best.
    fn used_of<'a>(&self, usable: &'a [Device]) -> Option<&'a Device> {
        in_use(usable, lock(&self.preferred).as_deref())
    }

    /// The graphics processor to read on, asking for the devices the first time ([`Self::devices`]).
    pub(crate) fn device(&self) -> Option<&Device> {
        self.used_of(self.devices())
    }

    /// The device to read on, without waiting: `None` while the devices are still being asked.
    pub(crate) fn device_if_known(&self) -> Option<Option<&Device>> {
        self.devices_if_known().map(|usable| self.used_of(usable))
    }

    /// Whether `placement` is on the device this build reads on now: a run that began there
    /// before Settings chose another tells nothing of the one chosen.
    pub(crate) fn reads_on(&self, placement: &Placement) -> bool {
        match placement {
            Placement::Vulkan(device) | Placement::OpenCl(device) => {
                self.device_if_known().flatten() == Some(device)
            }
            _ => false,
        }
    }

    /// Whether this build may be used right now: wanted in Settings, not given up and not under
    /// suspicion. Checked before spawning `--list-devices` when GPU use is off.
    pub(crate) fn enabled(&self) -> bool {
        self.wanted.load(Ordering::Relaxed)
            && !self.failed.load(Ordering::Relaxed)
            && self.suspected().is_none()
    }

    /// Where the next page goes: the graphics processor when it is wanted, found, has not
    /// failed and is not suspected; `None` for the processor build.
    pub(crate) fn placement(&self, device: Option<&Device>) -> Option<Placement> {
        let usable = self.enabled();
        device.filter(|_| usable).map(|d| match self.backend {
            Backend::Vulkan => Placement::Vulkan(d.clone()),
            Backend::OpenCl => Placement::OpenCl(d.clone()),
        })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::device::testing::device;

    #[test]
    fn opencl_keeps_the_language_model_on_the_processor() {
        let gpu = Graphics::new(
            Backend::OpenCl,
            Llama::at(PathBuf::from("nowhere")),
            true,
            None,
        );
        let adreno = device("GPUOpenCL", "Qualcomm(R) Adreno(TM) X1-85 GPU", 7990);
        let placement = gpu.placement(Some(&adreno)).unwrap();
        assert_eq!(placement.kind(), "opencl");
        assert!(placement.encoder_only());
        assert_eq!(placement.backend(), Some(Backend::OpenCl));
        assert_eq!(
            placement.arguments(),
            ["--device", "GPUOpenCL", "-ngl", "0"]
        );
        assert_eq!(
            placement.speed_key(),
            "opencl:Qualcomm(R) Adreno(TM) X1-85 GPU"
        );
    }

    #[test]
    fn the_graphics_processor_is_used_only_when_wanted_and_working() {
        let gpu = Graphics::new(
            Backend::Vulkan,
            Llama::at(PathBuf::from("nowhere")),
            true,
            None,
        );
        let found = device("Vulkan0", "NVIDIA GeForce RTX 3060", 12288);
        let on_gpu = gpu.placement(Some(&found)).unwrap();
        assert_eq!(on_gpu.kind(), "vulkan");
        assert_eq!(on_gpu.device_name(), Some("NVIDIA GeForce RTX 3060"));
        assert_eq!(on_gpu.arguments(), ["--device", "Vulkan0"]);
        assert_eq!(gpu.placement(None), None);
        gpu.set_wanted(false);
        assert_eq!(gpu.placement(Some(&found)), None);
        gpu.set_wanted(true);
        gpu.give_up("out of memory");
        assert_eq!(gpu.placement(Some(&found)), None);
    }

    #[test]
    fn the_device_is_given_up_only_when_the_processor_does_better() {
        use Outcome::*;
        // On the graphics processor.
        assert_eq!(verdict(true, false, Answered), Verdict::Unchanged);
        assert_eq!(verdict(true, false, Stopped), Verdict::Unchanged);
        assert_eq!(verdict(true, false, Failed), Verdict::Suspect);
        assert_eq!(verdict(true, false, Hung), Verdict::GiveUp);
        // The same request again on the processor.
        assert_eq!(verdict(false, true, Answered), Verdict::GiveUp);
        assert_eq!(verdict(false, true, Failed), Verdict::Keep);
        assert_eq!(verdict(false, true, Hung), Verdict::Keep);
        assert_eq!(verdict(false, true, Stopped), Verdict::Unchanged);
        // Another request on the processor says nothing of the device.
        for outcome in [Answered, Failed, Hung, Stopped] {
            assert_eq!(verdict(false, false, outcome), Verdict::Unchanged);
        }
    }

    #[test]
    fn a_suspect_device_waits_for_the_processor_s_answer() {
        let gpu = Graphics::new(
            Backend::Vulkan,
            Llama::at(PathBuf::from("nowhere")),
            true,
            None,
        );
        let found = device("Vulkan0", "NVIDIA GeForce RTX 3060", 12288);
        // A request the processor fails too: the device comes back.
        gpu.apply(Verdict::Suspect, 7, "failed to parse grammar");
        assert_eq!(gpu.suspected(), Some(7));
        assert_eq!(gpu.placement(Some(&found)), None);
        gpu.apply(Verdict::Keep, 7, "failed to parse grammar");
        assert_eq!(gpu.suspected(), None);
        assert!(gpu.placement(Some(&found)).is_some());
        // One the processor answers: given up for the session.
        gpu.apply(Verdict::Suspect, 8, "out of device memory");
        gpu.apply(Verdict::GiveUp, 8, "");
        assert_eq!(gpu.suspected(), None);
        assert_eq!(gpu.placement(Some(&found)), None);
    }

    #[test]
    fn a_program_that_does_not_start_finds_no_device() {
        let gpu = Graphics::new(
            Backend::Vulkan,
            Llama::at(PathBuf::from("no-such-program")),
            true,
            None,
        );
        assert_eq!(gpu.device_if_known(), None);
        assert_eq!(gpu.device(), None);
        assert_eq!(gpu.device_if_known(), Some(None));
        assert_eq!(gpu.devices_if_known(), Some(&[][..]));
    }

    /// A build whose devices are already known, as if it had listed `devices`.
    fn listed(devices: &[Device], preferred: Option<&str>) -> Graphics {
        let gpu = Graphics::new(
            Backend::Vulkan,
            Llama::at(PathBuf::from("nowhere")),
            true,
            preferred.map(str::to_owned),
        );
        gpu.listed(devices);
        gpu
    }

    #[test]
    fn a_change_of_device_forgets_the_other_one_s_failure() {
        let devices = [
            device("Vulkan0", "AMD Radeon RX 6600", 8176),
            device("Vulkan1", "NVIDIA GeForce RTX 4070", 12282),
        ];
        let gpu = listed(&devices, Some("AMD Radeon RX 6600"));
        let on = |gpu: &Graphics| {
            gpu.placement(gpu.device())
                .and_then(|p| p.device_name().map(str::to_owned))
        };
        assert_eq!(on(&gpu).as_deref(), Some("AMD Radeon RX 6600"));
        gpu.give_up("out of device memory");
        assert_eq!(on(&gpu), None);
        // The same device again, under another spelling: still given up.
        gpu.prefer(Some("amd radeon rx 6600".into()));
        assert_eq!(on(&gpu), None);
        // One unknown falls back to the NVIDIA card, a device of its own.
        gpu.prefer(Some("NVIDIA GeForce RTX 2080".into()));
        assert_eq!(on(&gpu).as_deref(), Some("NVIDIA GeForce RTX 4070"));
        // A suspicion goes too.
        gpu.apply(Verdict::Suspect, 7, "failed to allocate buffer");
        assert_eq!(on(&gpu), None);
        gpu.prefer(Some("AMD Radeon RX 6600".into()));
        assert_eq!(gpu.suspected(), None);
        assert_eq!(on(&gpu).as_deref(), Some("AMD Radeon RX 6600"));
        gpu.prefer(None);
        assert_eq!(on(&gpu).as_deref(), Some("NVIDIA GeForce RTX 4070"));
        let names: Vec<&str> = gpu.devices().iter().map(|d| d.name.as_str()).collect();
        assert_eq!(names, ["NVIDIA GeForce RTX 4070", "AMD Radeon RX 6600"]);
    }

    #[test]
    fn a_preference_for_another_device_leaves_the_opencl_build_as_it_is() {
        let gpu = Graphics::new(
            Backend::OpenCl,
            Llama::at(PathBuf::from("nowhere")),
            true,
            None,
        );
        gpu.listed(&[device(
            "GPUOpenCL",
            "Qualcomm(R) Adreno(TM) X1-85 GPU",
            7990,
        )]);
        gpu.give_up("out of device memory");
        gpu.prefer(Some("NVIDIA GeForce RTX 4070".into()));
        assert_eq!(gpu.placement(gpu.device()), None);
        assert_eq!(gpu.device().unwrap().id, "GPUOpenCL");
    }
}
