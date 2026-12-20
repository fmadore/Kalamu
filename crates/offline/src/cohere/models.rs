//! Cohere Transcribe 2's model files, pinned, and the languages it reads.

use crate::hardware::MemoryRequirement;
use crate::models::{ModelFile, ModelSet, VAD};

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
        memory: Some(MemoryRequirement::new(1.5, 8, false)),
    },
    ModelFile {
        id: "cohere-transcribe-2",
        file: "cohere-transcribe-2.0-Q4_K_M.gguf",
        source: FULL_REPO,
        bytes: 1_404_711_296,
        sha256: "27ce7f9d9a69bf00353e8d69a17a4a79f070fad993a3e836ab76514589da8890",
        languages: &[],
        pair: None,
        memory: Some(MemoryRequirement::new(4.5, 8, false)),
    },
];

/// Cohere Transcribe 2's models, paired with Silero VAD so silent passages are skipped even when
/// Whisper has never been downloaded.
pub static COHERE: ModelSet = ModelSet {
    files: &COHERE_MODELS,
    companion: Some(&VAD),
};
