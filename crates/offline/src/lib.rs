//! Offline engines: Whisper, Cohere Transcribe 2, GigaAM Multilingual and Omnilingual ASR for
//! transcription, Tesseract and small OCR vision models for text extraction, small language models
//! for analyses, tables of contents and corrections, and an embedding model for the search by
//! meaning ([`LocalEmbedder`], behind core's `Embedder`). They implement the same
//! [`kalamu_core::Provider`] trait as the cloud providers, so the engine treats them alike; they
//! need no key, and their models and language data are downloaded from the app. The OCR and language
//! models run in llama.cpp's programs, which they share ([`LlamaHost`]), and so does the decision
//! model for quick decisions, in llama.cpp's server, through the language models' provider
//! ([`LocalLlm::with_decisions`]).

mod cpu;
mod decide;
mod device;
mod diagnostics;
mod diarize;
mod download;
mod embed;
mod engine_name;
mod hardware;
mod host;
mod llama;
mod llama_server;
mod llm;
mod models;
mod omnilingual;
mod onnx;
mod speech_helper;
// Shared word for word with `helpers/whisper-vulkan` and `helpers/transcribe-helper`.
#[allow(dead_code, reason = "the helpers' half of the shared file")]
// The messages the speech engines and their helper programs exchange, a crate of its own so
// the helpers use it without this crate.
use kalamu_speech_protocol as speech_protocol;
mod tessdata;
mod tesseract;
mod transcribe_cpp;
// What the speech engines share.
mod transcription;
mod vision;
mod whisper;

use kalamu_core::ProviderError;
use thiserror::Error;

pub use cpu::missing_features;
pub use decide::{
    DECISION, DECISION_MODELS, LICENCE_NAME as DECISION_LICENCE,
    LICENCE_URL as DECISION_LICENCE_URL, has_non_free_licence as decision_has_non_free_licence,
};
pub use device::{Backend, Placement};
pub use diarize::{DIARISATION, DIARISATION_MODELS, DIARISER_ID, Diarizer};
pub use embed::{
    DIMENSIONS as EMBEDDING_DIMENSIONS, EMBEDDING, EMBEDDING_ID, EMBEDDING_MEDIA_ID,
    EMBEDDING_MODELS, LocalEmbedder, MAX_CHARS as EMBEDDING_MAX_CHARS,
};
pub use engine_name::EngineName;
pub use hardware::{
    HardwareProfile, MemoryRequirement, ModelUsability, UsabilityLevel, UsabilityReason,
    estimate_model, estimate_usability, model_requirement, total_system_memory_bytes,
};
pub use host::LlamaHost;
pub use llama::{Device, Llama};
pub use llm::{
    CHARS_PER_WORD as LLM_CHARS_PER_WORD, LICENCE_NAME as LLM_LICENCE,
    LICENCE_URL as LLM_LICENCE_URL, LLM, LLM_ID, LLM_MODELS, LocalLlm, MAX_CHARS as LLM_MAX_CHARS,
    has_non_free_licence as llm_has_non_free_licence,
};
pub use models::{MODELS, ModelFile, ModelManager, ModelSet, ModelStatus, VAD, WHISPER, find};
pub use omnilingual::{
    OMNILINGUAL, OMNILINGUAL_FOLDER, OMNILINGUAL_ID, OMNILINGUAL_LANGUAGES, OMNILINGUAL_MODELS,
    Omnilingual,
};
pub use tessdata::{TESSDATA, for_language as tessdata_for_language};
pub use tesseract::{MODEL as TESSERACT_MODEL, TESSERACT_ID, Tesseract};
pub use transcribe_cpp::{
    COHERE, COHERE_FAMILY, COHERE_ID, FAMILIES, Family, GIGAAM, GIGAAM_FAMILY, GIGAAM_ID,
    TranscribeCpp,
};
pub use transcription::SpeechEngine;
pub use vision::{VISION, VISION_ID, VISION_MODELS, Vision};
pub use whisper::{PROVIDER_ID, Whisper};

#[derive(Debug, Error)]
pub enum OfflineError {
    #[error("Unknown offline model: {0}")]
    UnknownModel(String),
    #[error("The {0} model has not been downloaded")]
    NotInstalled(String),
    #[error("Another model download is in progress")]
    Busy,
    #[error("The model is being used by a job")]
    InUse,
    #[error("The download was cancelled")]
    Cancelled,
    #[error("The download stopped responding")]
    Stalled,
    #[error("The model could not be downloaded: {0}")]
    Download(String),
    #[error("The model file is damaged; remove it and download it again")]
    Integrity,
    #[error("Could not read or write the model file: {0}")]
    Io(String),
    /// Too little free space on the models' drive for what is still to download.
    #[error(
        "Not enough free space on the drive that holds the models: {} needed, {} available",
        gigabytes(*needed),
        gigabytes(*available)
    )]
    NoSpace { needed: u64, available: u64 },
}

/// Bytes as gigabytes with one decimal, as the systems' own file managers count them (10^9).
fn gigabytes(bytes: u64) -> String {
    let tenths = bytes / 100_000_000;
    format!("{}.{} GB", tenths / 10, tenths % 10)
}

impl OfflineError {
    /// A stable id the interface translates.
    pub fn code(&self) -> &'static str {
        match self {
            Self::UnknownModel(_) => "offline.unknown_model",
            Self::NotInstalled(_) => "provider.not_installed",
            Self::Busy => "offline.busy",
            Self::InUse => "offline.in_use",
            Self::Cancelled => "offline.cancelled",
            Self::Stalled | Self::Download(_) => "offline.download",
            Self::Integrity => "offline.integrity",
            Self::Io(_) => "offline.io",
            Self::NoSpace { .. } => "offline.no_space",
        }
    }

    /// The technical part the interface shows after its sentence: what the network or the
    /// disk said, or the sizes. None where the sentence says it all (another download running,
    /// a model in use, a cancel), so the English message is never repeated after it.
    pub fn detail(&self) -> Option<String> {
        match self {
            Self::Download(detail) | Self::Io(detail) => Some(detail.clone()),
            Self::NoSpace { needed, available } => Some(format!(
                "{} needed, {} available",
                gigabytes(*needed),
                gigabytes(*available)
            )),
            Self::UnknownModel(_)
            | Self::NotInstalled(_)
            | Self::Busy
            | Self::InUse
            | Self::Cancelled
            | Self::Stalled
            | Self::Integrity => None,
        }
    }
}

impl From<OfflineError> for ProviderError {
    fn from(e: OfflineError) -> Self {
        match e {
            OfflineError::NotInstalled(model) => Self::NotInstalled(model),
            other => Self::Other(other.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn free_space_is_said_in_gigabytes() {
        let error = OfflineError::NoSpace {
            needed: 6_408_000_000,
            available: 950_000_000,
        };
        assert_eq!(
            error.to_string(),
            "Not enough free space on the drive that holds the models: 6.4 GB needed, 0.9 GB available"
        );
        assert_eq!(
            error.detail().as_deref(),
            Some("6.4 GB needed, 0.9 GB available")
        );
        // The sentence says it all: no English repeated after it (#388).
        assert_eq!(OfflineError::Busy.detail(), None);
        assert_eq!(
            OfflineError::Download("HTTP 503".into())
                .detail()
                .as_deref(),
            Some("HTTP 503")
        );
    }
}
