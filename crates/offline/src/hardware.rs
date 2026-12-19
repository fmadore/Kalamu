//! Hardware detection and traffic-light usability estimates (green / yellow / red) for offline
//! models on this computer.
//!
//! System RAM is read once via `sysinfo` (`apple-app-store` safe, no unsafe code here); on
//! Apple Silicon macOS, Metal shares that unified memory with the CPU; on Windows and Linux,
//! Vulkan device memory comes from `llama.cpp`'s `--list-devices` probe (`LlamaHost`).
//!
//! Estimates are intentionally conservative and transparent: a researcher with an 8 GB or 16 GB
//! laptop should know *before* downloading 15–38 GB whether a model will run smoothly (`good`),
//! run slowly or tightly (`tight`), or likely exhaust memory (`unlikely`).

use std::sync::OnceLock;

use serde::Serialize;
use sysinfo::{MemoryRefreshKind, RefreshKind, System};
use ts_rs::TS;

/// Bytes in one GiB (`1024^3`).
const GIB: f64 = 1024.0 * 1024.0 * 1024.0;
/// Share of total system memory a model may use comfortably without squeezing the OS and other
/// apps (also matches Apple Silicon's ~75% Metal wired-memory budget).
const COMFORTABLE_RAM_SHARE: f64 = 0.75;
/// Share of total system memory above which a model will likely swap heavily or fail out of
/// memory.
const HARD_RAM_SHARE: f64 = 0.90;
/// Share of dedicated GPU memory a model should fit within to keep all layers on the GPU
/// alongside the driver's own allocations.
const COMFORTABLE_VRAM_SHARE: f64 = 0.90;

/// Detected memory and graphics hardware on this computer, for offline model usability estimates.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct HardwareProfile {
    /// Total physical system RAM in bytes (`0` when unreadable).
    #[ts(type = "number")]
    pub system_memory_bytes: u64,
    /// Active graphics processor name, if any (`"Apple Silicon (Metal)"` on macOS, or the
    /// Vulkan device name on Windows/Linux).
    pub graphics_name: Option<String>,
    /// Graphics memory in bytes (`Some(system_memory_bytes)` on Apple Silicon unified memory,
    /// dedicated VRAM on Windows/Linux when reported, `None` when CPU-only or unreported).
    #[ts(type = "number | null")]
    pub graphics_memory_bytes: Option<u64>,
    /// True on Apple Silicon macOS, where Metal shares system RAM with the processor.
    pub unified_memory: bool,
    /// True when GPU acceleration is active for offline models (always true on Apple Silicon
    /// Metal; reflects Settings › *Graphics processor* and a usable Vulkan device on Windows/Linux).
    pub graphics_active: bool,
}

impl HardwareProfile {
    /// Detects this computer's hardware, combining total physical RAM with the active graphics
    /// device reported by `LlamaHost` (on Windows/Linux) or Metal unified memory (on macOS).
    pub fn detect(graphics: Option<(String, u64)>, graphics_active: bool) -> Self {
        let system_memory_bytes = total_system_memory_bytes();
        if cfg!(target_os = "macos") {
            return Self {
                system_memory_bytes,
                graphics_name: Some("Apple Silicon (Metal)".to_owned()),
                graphics_memory_bytes: (system_memory_bytes > 0).then_some(system_memory_bytes),
                unified_memory: true,
                graphics_active: true,
            };
        }
        let (graphics_name, graphics_memory_bytes) = match graphics {
            Some((name, mib)) => (
                Some(name),
                (mib > 0).then_some(mib.saturating_mul(1024 * 1024)),
            ),
            None => (None, None),
        };
        let has_graphics = graphics_name.is_some();
        Self {
            system_memory_bytes,
            graphics_name,
            graphics_memory_bytes,
            unified_memory: false,
            graphics_active: graphics_active && has_graphics,
        }
    }
}

/// Total physical system RAM in bytes, read once per process.
pub fn total_system_memory_bytes() -> u64 {
    static TOTAL: OnceLock<u64> = OnceLock::new();
    *TOTAL.get_or_init(|| {
        System::new_with_specifics(
            RefreshKind::nothing().with_memory(MemoryRefreshKind::nothing().with_ram()),
        )
        .map(|sys| sys.total_memory())
        .unwrap_or(0)
    })
}

/// Traffic-light usability tier for an offline model on this computer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum UsabilityLevel {
    /// Green: fits comfortably in memory with GPU acceleration (or runs well on CPU for small
    /// CPU-only models).
    Good,
    /// Yellow: fits in system memory, but will run slowly (CPU-only or partial GPU offload) or
    /// tightly on RAM.
    Tight,
    /// Red: exceeds this computer's physical memory — likely to swap heavily or fail out of
    /// memory.
    Unlikely,
}

/// Why a model received its usability tier, rendered in plain language by the interface and CLI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum UsabilityReason {
    /// Fits comfortably in Apple Silicon unified memory (Metal).
    FitsUnifiedMemory,
    /// Fits comfortably in dedicated graphics memory and system memory.
    FitsGraphicsMemory,
    /// Fits comfortably on the processor (for CPU-only models).
    FitsProcessor,
    /// Fits in system memory, but exceeds graphics memory (runs partly on the processor, slower).
    PartialGraphicsOffload,
    /// Fits in system memory, but no graphics processor is active (runs on the processor, slower).
    ProcessorOnly,
    /// Fits in system memory with little headroom left for the system and other apps.
    TightMemory,
    /// Exceeds this computer's physical memory.
    NotEnoughMemory,
    /// System memory could not be detected.
    UnknownHardware,
}

/// Usability verdict for one offline model on the current computer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct ModelUsability {
    pub level: UsabilityLevel,
    pub reason: UsabilityReason,
    /// Recommended system memory in GB for comfortable use (for example 8, 16, 32, 64).
    pub recommended_memory_gb: u32,
}

/// Memory footprint and acceleration profile of one offline model.
#[derive(Debug, Clone, Copy)]
pub struct MemoryRequirement {
    /// Measured or estimated working memory in GiB (weights + KV cache + runtime overhead).
    pub working_memory_gib: f64,
    /// Recommended machine memory in GB (matches the RAM tier shown in Settings and the guide).
    pub recommended_memory_gb: u32,
    /// Whether the model materially relies on a GPU for comfortable speed (true for `local-llm`,
    /// `local-ocr`, Whisper and decision models; false for small CPU-only models like Cohere
    /// Transcribe 2, diarisation, and EmbeddingGemma 2).
    pub benefits_from_gpu: bool,
}

/// Estimates how well a model with `req` will run on `hw`.
pub fn estimate_usability(hw: &HardwareProfile, req: MemoryRequirement) -> ModelUsability {
    if hw.system_memory_bytes == 0 {
        return ModelUsability {
            level: UsabilityLevel::Tight,
            reason: UsabilityReason::UnknownHardware,
            recommended_memory_gb: req.recommended_memory_gb,
        };
    }
    let sys_gib = hw.system_memory_bytes as f64 / GIB;
    let comfortable_ram = sys_gib * COMFORTABLE_RAM_SHARE;
    let hard_ram = sys_gib * HARD_RAM_SHARE;

    // 1. Does it fit in physical system memory at all?
    if req.working_memory_gib > hard_ram {
        return ModelUsability {
            level: UsabilityLevel::Unlikely,
            reason: UsabilityReason::NotEnoughMemory,
            recommended_memory_gb: req.recommended_memory_gb,
        };
    }

    // 2. CPU-only models (Cohere Transcribe 2, diarisation, EmbeddingGemma 2): RAM alone decides.
    if !req.benefits_from_gpu {
        let (level, reason) = if req.working_memory_gib <= comfortable_ram {
            (UsabilityLevel::Good, UsabilityReason::FitsProcessor)
        } else {
            (UsabilityLevel::Tight, UsabilityReason::TightMemory)
        };
        return ModelUsability {
            level,
            reason,
            recommended_memory_gb: req.recommended_memory_gb,
        };
    }

    // 3. Apple Silicon unified memory (Metal): GPU shares system RAM.
    if hw.unified_memory && hw.graphics_active {
        let (level, reason) = if req.working_memory_gib <= comfortable_ram {
            (UsabilityLevel::Good, UsabilityReason::FitsUnifiedMemory)
        } else {
            (UsabilityLevel::Tight, UsabilityReason::TightMemory)
        };
        return ModelUsability {
            level,
            reason,
            recommended_memory_gb: req.recommended_memory_gb,
        };
    }

    // 4. Discrete / Vulkan graphics processor on Windows or Linux.
    if hw.graphics_active {
        if let Some(vram_bytes) = hw.graphics_memory_bytes {
            let vram_gib = vram_bytes as f64 / GIB;
            if req.working_memory_gib <= vram_gib * COMFORTABLE_VRAM_SHARE {
                let (level, reason) = if req.working_memory_gib <= comfortable_ram {
                    (UsabilityLevel::Good, UsabilityReason::FitsGraphicsMemory)
                } else {
                    (UsabilityLevel::Tight, UsabilityReason::TightMemory)
                };
                return ModelUsability {
                    level,
                    reason,
                    recommended_memory_gb: req.recommended_memory_gb,
                };
            }
            // Fits in system RAM, exceeds dedicated VRAM: llama.cpp `--fit on` offloads part
            // of the model to CPU RAM.
            return ModelUsability {
                level: UsabilityLevel::Tight,
                reason: UsabilityReason::PartialGraphicsOffload,
                recommended_memory_gb: req.recommended_memory_gb,
            };
        }
        // GPU active but driver did not report VRAM: judge by system RAM.
        let (level, reason) = if req.working_memory_gib <= comfortable_ram {
            (UsabilityLevel::Good, UsabilityReason::FitsGraphicsMemory)
        } else {
            (UsabilityLevel::Tight, UsabilityReason::TightMemory)
        };
        return ModelUsability {
            level,
            reason,
            recommended_memory_gb: req.recommended_memory_gb,
        };
    }

    // 5. No usable graphics processor (or GPU disabled in Settings): runs on the CPU.
    let reason = if req.working_memory_gib <= comfortable_ram {
        UsabilityReason::ProcessorOnly
    } else {
        UsabilityReason::TightMemory
    };
    ModelUsability {
        level: UsabilityLevel::Tight,
        reason,
        recommended_memory_gb: req.recommended_memory_gb,
    }
}

/// Known memory requirements for Kalamu's built-in offline models, calibrated from real runs
/// (`llama-server` v1.2.0 peak RSS on Apple Silicon at `-c 32768`, plus download sizes).
pub fn model_requirement(id: &str) -> Option<MemoryRequirement> {
    Some(match id {
        // Offline language models (`local-llm`): measured peak RSS at -c 32768 on btsam2.
        "gemma-4-e2b" => MemoryRequirement {
            working_memory_gib: 5.0,
            recommended_memory_gb: 8,
            benefits_from_gpu: true,
        },
        "gemma-4-e4b" => MemoryRequirement {
            working_memory_gib: 7.0,
            recommended_memory_gb: 8,
            benefits_from_gpu: true,
        },
        "gemma-4-12b" => MemoryRequirement {
            working_memory_gib: 9.5,
            recommended_memory_gb: 16,
            benefits_from_gpu: true,
        },
        "gemma-4-26b" => MemoryRequirement {
            working_memory_gib: 17.5,
            recommended_memory_gb: 32,
            benefits_from_gpu: true,
        },
        "gemma-4-31b" => MemoryRequirement {
            // Peak RSS measured at 23.76 GiB on Apple Silicon at -c 32768: tight on 32 GB
            // (24 GiB comfortable Metal budget), comfortable on 48–64 GB.
            working_memory_gib: 24.5,
            recommended_memory_gb: 32,
            benefits_from_gpu: true,
        },
        "qwen-4-35b-a3b" => MemoryRequirement {
            working_memory_gib: 38.0,
            recommended_memory_gb: 64,
            benefits_from_gpu: true,
        },
        // Offline OCR vision models (`local-ocr`): measured peak RSS on warm llama-server.
        "lightonocr-3-1b" => MemoryRequirement {
            working_memory_gib: 3.0,
            recommended_memory_gb: 8,
            benefits_from_gpu: true,
        },
        "lightonocr-3-4b" => MemoryRequirement {
            working_memory_gib: 6.0,
            recommended_memory_gb: 16,
            benefits_from_gpu: true,
        },
        "glm-ocr" => MemoryRequirement {
            working_memory_gib: 2.5,
            recommended_memory_gb: 8,
            benefits_from_gpu: true,
        },
        "soma-1x-lite" => MemoryRequirement {
            working_memory_gib: 3.6,
            recommended_memory_gb: 8,
            benefits_from_gpu: true,
        },
        // Offline decision models (`d1-2b`, `d1-omni-2b`).
        "d1-2b" | "d1-omni-2b" => MemoryRequirement {
            working_memory_gib: 3.0,
            recommended_memory_gb: 8,
            benefits_from_gpu: true,
        },
        // Offline speech models (Whisper & Cohere Transcribe 2).
        "whisper-large-v3" => MemoryRequirement {
            working_memory_gib: 2.5,
            recommended_memory_gb: 8,
            benefits_from_gpu: true,
        },
        "whisper-large-v3-turbo" => MemoryRequirement {
            working_memory_gib: 1.8,
            recommended_memory_gb: 8,
            benefits_from_gpu: true,
        },
        "whisper-small" => MemoryRequirement {
            working_memory_gib: 0.8,
            recommended_memory_gb: 4,
            benefits_from_gpu: false,
        },
        "whisper-base" => MemoryRequirement {
            working_memory_gib: 0.4,
            recommended_memory_gb: 4,
            benefits_from_gpu: false,
        },
        "cohere-transcribe-2" => MemoryRequirement {
            working_memory_gib: 4.5,
            recommended_memory_gb: 8,
            benefits_from_gpu: false,
        },
        "cohere-transcribe-2-nano" => MemoryRequirement {
            working_memory_gib: 1.5,
            recommended_memory_gb: 8,
            benefits_from_gpu: false,
        },
        // Offline embeddings & speaker diarisation.
        "embeddinggemma-2" => MemoryRequirement {
            working_memory_gib: 1.0,
            recommended_memory_gb: 8,
            benefits_from_gpu: false,
        },
        "embeddinggemma-2-media" => MemoryRequirement {
            working_memory_gib: 1.8,
            recommended_memory_gb: 8,
            benefits_from_gpu: false,
        },
        "diarisation" => MemoryRequirement {
            working_memory_gib: 0.5,
            recommended_memory_gb: 4,
            benefits_from_gpu: false,
        },
        _ => return None,
    })
}

/// Estimates usability for a known offline model id on `hw`.
pub fn estimate_model(hw: &HardwareProfile, id: &str) -> Option<ModelUsability> {
    model_requirement(id).map(|req| estimate_usability(hw, req))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    const ONE_GIB: u64 = 1024 * 1024 * 1024;

    fn mac(ram_gb: u64) -> HardwareProfile {
        HardwareProfile {
            system_memory_bytes: ram_gb * ONE_GIB,
            graphics_name: Some("Apple Silicon (Metal)".into()),
            graphics_memory_bytes: Some(ram_gb * ONE_GIB),
            unified_memory: true,
            graphics_active: true,
        }
    }

    fn pc_gpu(ram_gb: u64, vram_gb: u64) -> HardwareProfile {
        HardwareProfile {
            system_memory_bytes: ram_gb * ONE_GIB,
            graphics_name: Some("NVIDIA GeForce RTX".into()),
            graphics_memory_bytes: Some(vram_gb * ONE_GIB),
            unified_memory: false,
            graphics_active: true,
        }
    }

    fn pc_cpu(ram_gb: u64) -> HardwareProfile {
        HardwareProfile {
            system_memory_bytes: ram_gb * ONE_GIB,
            graphics_name: None,
            graphics_memory_bytes: None,
            unified_memory: false,
            graphics_active: false,
        }
    }

    #[test]
    fn apple_silicon_tiers_match_unified_memory() {
        let m8 = mac(8);
        assert_eq!(
            estimate_model(&m8, "gemma-4-e2b").unwrap().level,
            UsabilityLevel::Good
        );
        assert_eq!(
            estimate_model(&m8, "gemma-4-e4b").unwrap().level,
            UsabilityLevel::Tight
        );
        assert_eq!(
            estimate_model(&m8, "gemma-4-12b").unwrap().level,
            UsabilityLevel::Unlikely
        );

        let m16 = mac(16);
        assert_eq!(
            estimate_model(&m16, "lightonocr-3-4b").unwrap().level,
            UsabilityLevel::Good
        );
        assert_eq!(
            estimate_model(&m16, "gemma-4-12b").unwrap().level,
            UsabilityLevel::Good
        );
        assert_eq!(
            estimate_model(&m16, "gemma-4-26b").unwrap().level,
            UsabilityLevel::Unlikely
        );
        assert_eq!(
            estimate_model(&m16, "gemma-4-31b").unwrap().level,
            UsabilityLevel::Unlikely
        );

        let m32 = mac(32);
        assert_eq!(
            estimate_model(&m32, "gemma-4-26b").unwrap().level,
            UsabilityLevel::Good
        );
        assert_eq!(
            estimate_model(&m32, "gemma-4-31b").unwrap().level,
            UsabilityLevel::Tight
        );
        assert_eq!(
            estimate_model(&m32, "qwen-4-35b-a3b").unwrap().level,
            UsabilityLevel::Unlikely
        );

        let m64 = mac(64);
        assert_eq!(
            estimate_model(&m64, "gemma-4-31b").unwrap().level,
            UsabilityLevel::Good
        );
        assert_eq!(
            estimate_model(&m64, "qwen-4-35b-a3b").unwrap().level,
            UsabilityLevel::Good
        );
        assert_eq!(
            estimate_model(&m64, "qwen-4-35b-a3b").unwrap().reason,
            UsabilityReason::FitsUnifiedMemory
        );
    }

    #[test]
    fn windows_or_linux_gpu_distinguishes_full_and_partial_offload() {
        let rtx_8 = pc_gpu(32, 8);
        assert_eq!(
            estimate_model(&rtx_8, "gemma-4-e4b").unwrap(),
            ModelUsability {
                level: UsabilityLevel::Good,
                reason: UsabilityReason::FitsGraphicsMemory,
                recommended_memory_gb: 8,
            }
        );
        assert_eq!(
            estimate_model(&rtx_8, "gemma-4-12b").unwrap(),
            ModelUsability {
                level: UsabilityLevel::Tight,
                reason: UsabilityReason::PartialGraphicsOffload,
                recommended_memory_gb: 16,
            }
        );
        assert_eq!(
            estimate_model(&rtx_8, "qwen-4-35b-a3b").unwrap().level,
            UsabilityLevel::Unlikely
        );

        let rtx_12 = pc_gpu(32, 12);
        assert_eq!(
            estimate_model(&rtx_12, "gemma-4-12b").unwrap().level,
            UsabilityLevel::Good
        );
        assert_eq!(
            estimate_model(&rtx_12, "gemma-4-26b").unwrap().reason,
            UsabilityReason::PartialGraphicsOffload
        );
    }

    #[test]
    fn cpu_only_machine_warns_slow_on_gpu_models_but_green_on_cpu_models() {
        let cpu16 = pc_cpu(16);
        assert_eq!(
            estimate_model(&cpu16, "gemma-4-e4b").unwrap(),
            ModelUsability {
                level: UsabilityLevel::Tight,
                reason: UsabilityReason::ProcessorOnly,
                recommended_memory_gb: 8,
            }
        );
        assert_eq!(
            estimate_model(&cpu16, "gemma-4-26b").unwrap().level,
            UsabilityLevel::Unlikely
        );
        assert_eq!(
            estimate_model(&cpu16, "cohere-transcribe-2-nano").unwrap(),
            ModelUsability {
                level: UsabilityLevel::Good,
                reason: UsabilityReason::FitsProcessor,
                recommended_memory_gb: 8,
            }
        );
    }

    #[test]
    fn unknown_memory_falls_back_to_tight() {
        let unknown = HardwareProfile {
            system_memory_bytes: 0,
            graphics_name: None,
            graphics_memory_bytes: None,
            unified_memory: false,
            graphics_active: false,
        };
        let fit = estimate_model(&unknown, "gemma-4-e2b").unwrap();
        assert_eq!(fit.level, UsabilityLevel::Tight);
        assert_eq!(fit.reason, UsabilityReason::UnknownHardware);
    }

    #[test]
    fn system_memory_detection_reads_nonzero_ram() {
        assert!(total_system_memory_bytes() > 0);
    }
}
