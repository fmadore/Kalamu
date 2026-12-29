//! The engines inside Kalamu by name, for both shells and the interface, whose texts are keyed by
//! it: a variant added here fails the interface's type check until each language describes it.

use kalamu_core::Task;
use serde::Serialize;
use ts_rs::TS;

/// One engine inside Kalamu, whose files are downloaded apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum EngineName {
    Whisper,
    Cohere,
    Gigaam,
    Omnilingual,
    /// Who speaks when, for every speech engine.
    Diarisation,
    Tesseract,
    /// The OCR vision models.
    Ocr,
    /// The language models.
    Language,
    /// The decision models for quick decisions.
    Decision,
    /// The search by meaning's models.
    Embedding,
}

impl EngineName {
    /// As `kalamu-cli offline` writes it, and as it is serialised.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Whisper => "whisper",
            Self::Cohere => "cohere",
            Self::Gigaam => "gigaam",
            Self::Omnilingual => "omnilingual",
            Self::Diarisation => "diarisation",
            Self::Tesseract => "tesseract",
            Self::Ocr => "ocr",
            Self::Language => "language",
            Self::Decision => "decision",
            Self::Embedding => "embedding",
        }
    }

    /// The task its models are listed under; none for those that run no job of their own.
    pub const fn task(self) -> Option<Task> {
        match self {
            Self::Whisper | Self::Cohere | Self::Gigaam | Self::Omnilingual => {
                Some(Task::AudioTranscription)
            }
            Self::Tesseract | Self::Ocr => Some(Task::TextExtraction),
            Self::Language => Some(Task::Analysis),
            Self::Decision => Some(Task::QuickDecision),
            Self::Diarisation | Self::Embedding => None,
        }
    }
}

impl std::fmt::Display for EngineName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}
