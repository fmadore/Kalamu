//! Where the OCR models' engine reads a page: the processor, the graphics processor through
//! Metal on a Mac (the processor build already uses it), or, on Windows and Linux, the graphics
//! processor with a second build of llama.cpp's program: through Vulkan, or through OpenCL on
//! Snapdragon's Adreno, where Vulkan reads wrongly (docs/decisions/2026-11-06-ocr-graphics-processor.md).
//!
//! Each graphics build is asked once a session which devices it finds. It is used only when it
//! starts (it needs the loader the graphics driver installs) and finds a device it is known to
//! read correctly on, for a model measured correct there, when the researcher has not turned it
//! off in Settings, and until it is shown to fail where the processor does not ([`verdict`]):
//! the session then reads on the processor. Of the devices it may read on, the one the
//! researcher chose in Settings is used, else the best ([`ranked`]). The device used is passed
//! to the program, so the one recorded in provenance is the one that read the page.

use crate::cpu::DEVICE;
use crate::llama::Device;

mod graphics;
mod rank;
mod speeds;

pub(crate) use graphics::{Graphics, Outcome, Verdict, verdict};
use rank::adreno;
pub(crate) use rank::ranked;
pub(crate) use speeds::Speeds;

/// A build of the program for a graphics processor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backend {
    /// `llama-mtmd-cli-vulkan`, Windows x64 and ARM64 and Linux x86-64: the model and its image encoder on the
    /// device.
    Vulkan,
    /// `llama-mtmd-cli-opencl`, Windows ARM64: the image encoder on Snapdragon's Adreno, the
    /// language model on the processor, which writes faster there.
    OpenCl,
}

impl Backend {
    /// The devices this build may read on, of those it lists, best first.
    fn usable(self, devices: &[Device]) -> Vec<&Device> {
        match self {
            Self::Vulkan => ranked(devices),
            Self::OpenCl => adreno(devices),
        }
    }
}

/// Where a page is read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Placement {
    /// The processor build.
    Processor,
    /// The processor build on a Mac, which runs on the graphics processor through Metal.
    Metal,
    /// The Vulkan build, on this device.
    Vulkan(Device),
    /// The OpenCL build: the image encoder on this device, the language model on the processor.
    OpenCl(Device),
}

impl Placement {
    /// Where the processor build runs: Metal on a Mac, the processor elsewhere.
    pub(crate) fn built_in() -> Self {
        if DEVICE == "metal" {
            Self::Metal
        } else {
            Self::Processor
        }
    }

    /// As provenance records it: `cpu`, `metal`, `vulkan` or `opencl`.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Processor => "cpu",
            Self::Metal => "metal",
            Self::Vulkan(_) => "vulkan",
            Self::OpenCl(_) => "opencl",
        }
    }

    /// The graphics processor's name, for Vulkan and OpenCL.
    pub fn device_name(&self) -> Option<&str> {
        match self {
            Self::Vulkan(device) | Self::OpenCl(device) => Some(&device.name),
            _ => None,
        }
    }

    /// Whether only the image encoder runs on the graphics processor.
    pub fn encoder_only(&self) -> bool {
        matches!(self, Self::OpenCl(_))
    }

    /// The build that reads there, `None` for the processor build.
    pub(crate) fn backend(&self) -> Option<Backend> {
        match self {
            Self::Vulkan(_) => Some(Backend::Vulkan),
            Self::OpenCl(_) => Some(Backend::OpenCl),
            _ => None,
        }
    }

    /// The arguments that send the model and its image encoder to this device, given after the
    /// fixed ones: `-ngl 0` keeps the language model's layers on the processor, while the image
    /// encoder follows `--device`.
    pub(crate) fn arguments(&self) -> Vec<String> {
        match self {
            Self::Vulkan(device) => vec!["--device".to_owned(), device.id.clone()],
            Self::OpenCl(device) => vec![
                "--device".to_owned(),
                device.id.clone(),
                "-ngl".to_owned(),
                "0".to_owned(),
            ],
            _ => Vec::new(),
        }
    }

    /// Speeds are kept apart for each device: `cpu`, `metal`, `vulkan:<name>`, `opencl:<name>`.
    fn speed_key(&self) -> String {
        match self {
            Self::Vulkan(device) | Self::OpenCl(device) => {
                format!("{}:{}", self.kind(), device.name)
            }
            other => other.kind().to_owned(),
        }
    }
}

/// What the tests of each part share.
#[cfg(test)]
mod testing {
    use crate::llama::Device;

    pub(super) fn device(id: &str, name: &str, memory_mib: u64) -> Device {
        Device {
            id: id.into(),
            name: name.into(),
            memory_mib,
        }
    }
}
