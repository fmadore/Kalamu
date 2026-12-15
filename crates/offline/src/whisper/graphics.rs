//! Where Whisper transcribes a piece: in the app, or in the Vulkan helper on a graphics
//! processor, which the helper is asked for once and Settings chooses among; and the processor
//! for the rest of the session once a piece fails there.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use crate::cpu::DEVICE;
use crate::host::lock;
use crate::speech_helper as helper;
use crate::speech_protocol::Devices;

/// Where a piece is transcribed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Placement {
    /// In the app: on the processor, or on a Mac's graphics processor (Metal).
    BuiltIn,
    /// The Vulkan helper, on this graphics processor.
    Vulkan(String),
}

impl Placement {
    /// As provenance records it: `cpu`, `metal` or `vulkan`.
    pub(super) fn kind(&self) -> &'static str {
        match self {
            Self::BuiltIn => DEVICE,
            Self::Vulkan(_) => "vulkan",
        }
    }
}

/// The Vulkan helper and what is known of it this session, as `device.rs` keeps for the OCR
/// models' graphics builds.
pub(super) struct Graphics {
    pub(super) program: Option<PathBuf>,
    /// Settings › Offline: use the graphics processor when there is one.
    pub(super) wanted: AtomicBool,
    /// The devices the helper may use and the one it would choose, asked once.
    pub(super) found: OnceLock<Option<Devices>>,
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
    pub(super) fn new(program: Option<PathBuf>, wanted: bool) -> Self {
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
    pub(super) fn device(&self) -> Option<&str> {
        let found = self.listed()?;
        in_use(found, lock(&self.preferred).as_deref())
    }

    /// The device to run on, without waiting: `None` while the helper is still being asked, or
    /// when it found none.
    pub(super) fn device_if_known(&self) -> Option<&str> {
        let found = self.found.get()?.as_ref()?;
        in_use(found, lock(&self.preferred).as_deref())
    }

    /// The devices the helper may use, best first; empty while it is being asked.
    pub(super) fn usable(&self) -> Vec<String> {
        match self.found.get() {
            Some(Some(found)) if !found.usable.is_empty() => found.usable.clone(),
            Some(Some(found)) => found.chosen.iter().cloned().collect(),
            _ => Vec::new(),
        }
    }

    /// Settings › Offline: the graphics processor to run on. When that changes the device, a
    /// failure on the other one no longer holds.
    pub(super) fn prefer(&self, preferred: Option<String>) {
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

    pub(super) fn placement(&self) -> Placement {
        if !self.wanted.load(Ordering::Relaxed) || self.failed.load(Ordering::Relaxed) {
            return Placement::BuiltIn;
        }
        match self.device() {
            Some(device) => Placement::Vulkan(device.to_owned()),
            None => Placement::BuiltIn,
        }
    }

    pub(super) fn give_up(&self, reason: &str) {
        if !self.failed.swap(true, Ordering::Relaxed) {
            tracing::warn!(
                reason,
                "Whisper failed on the graphics processor: it runs on the processor until Kalamu restarts"
            );
        }
    }
}
