//! The families transcribe.cpp runs here: their model files, pinned, and their languages.

use crate::EngineName;
use crate::hardware::MemoryRequirement;
use crate::models::{ModelFile, ModelSet, VAD};
use crate::transcription::SAMPLE_RATE;
use crate::transcription::audio::WINDOW;

/// Models of one maker that `transcribe-helper` runs, offered as a provider of their own.
pub struct Family {
    /// The provider's id in the catalogue.
    pub id: &'static str,
    /// The name errors give it.
    pub name: &'static str,
    pub engine: EngineName,
    /// Its models' folder, in the data folder.
    pub folder: &'static str,
    pub set: &'static ModelSet,
    /// The languages it reads, as `crates/catalog/catalog.json` lists them.
    pub languages: &'static [&'static str],
    /// The samples it is given at once, a quarter more at most.
    pub window: usize,
}

pub const COHERE_ID: &str = "cohere-transcribe";
pub const GIGAAM_ID: &str = "gigaam";

pub static COHERE_FAMILY: Family = Family {
    id: COHERE_ID,
    name: "Cohere Transcribe 2",
    engine: EngineName::Cohere,
    folder: "cohere-models",
    set: &COHERE,
    languages: &COHERE_LANGUAGES,
    window: WINDOW,
};

pub static GIGAAM_FAMILY: Family = Family {
    id: GIGAAM_ID,
    name: "GigaAM Multilingual",
    engine: EngineName::Gigaam,
    folder: "gigaam-models",
    set: &GIGAAM,
    languages: &GIGAAM_LANGUAGES,
    // Trained on 25 seconds at most: given two minutes, which transcribe.cpp cuts by the clock, it
    // left out a fifth of the words of a recording in Kazakh.
    window: 20 * SAMPLE_RATE,
};

/// Every family, in the order Settings lists them: one added here is offered by both shells.
pub static FAMILIES: [&Family; 2] = [&COHERE_FAMILY, &GIGAAM_FAMILY];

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

/// Pinned `handy-computer` conversion (MIT) of Sber's GigaAM Multilingual v2.
const GIGAAM_REPO: &str = "https://huggingface.co/handy-computer/gigaam-multilingual-v2-e2e-rnnt-gguf/resolve/900498822f139362454a97a487a9e9778ca57b01";

/// The twenty-one languages GigaAM Multilingual v2 was trained on.
pub const GIGAAM_LANGUAGES: [&str; 21] = [
    "ru", "en", "kk", "ky", "uz", "tg", "tk", "az", "tt", "ba", "hy", "ka", "be", "fr", "es", "de",
    "it", "nl", "pl", "pt", "ro",
];

pub const GIGAAM_MODELS: [ModelFile; 1] = [ModelFile {
    id: "gigaam-multilingual-v2",
    file: "gigaam-multilingual-v2-e2e-rnnt-Q8_0.gguf",
    source: GIGAAM_REPO,
    bytes: 827_548_800,
    sha256: "7918692c4479aef98a73df426df7d0487919676880f5ce667d8c484413cfaf03",
    languages: &[],
    pair: None,
    memory: Some(MemoryRequirement::new(2.0, 8, false)),
}];

pub static GIGAAM: ModelSet = ModelSet {
    files: &GIGAAM_MODELS,
    companion: Some(&VAD),
};
