//! A model downloaded by Ollama on this computer, asked from Kalamu (#374): how far the download
//! has come, as Ollama's streamed answer to `POST /api/pull` says it, and how it ended. The
//! download is Ollama's, from ollama.com; Kalamu only asks for it and shows its progress
//! ([decision](../../../docs/decisions/2026-11-26-a-server-of-the-researchers-own.md)).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Where a download is, in Ollama's statuses: `pulling manifest`, then `pulling <digest>` for
/// each file of the model, then `verifying sha256 digest`, `writing manifest`, `removing any
/// unused layers` and `success` (docs.ollama.com/api/pull).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum PullStage {
    /// Ollama asks ollama.com which files make the model.
    Starting,
    /// The model's files come down.
    Downloading,
    /// Ollama checks what came down.
    Checking,
    /// Ollama writes the model's list of files and removes what is no longer used.
    Finishing,
    /// The model is on this computer.
    Done,
}

impl PullStage {
    /// The stage an Ollama status names; `None` for a status this version does not know, which
    /// leaves the stage as it was.
    pub fn of(status: &str) -> Option<Self> {
        let status = status.trim();
        match status {
            "pulling manifest" => Some(Self::Starting),
            "verifying sha256 digest" => Some(Self::Checking),
            "writing manifest" | "removing any unused layers" | "removing unused layers" => {
                Some(Self::Finishing)
            }
            "success" => Some(Self::Done),
            _ if status.starts_with("pulling ") || status.starts_with("downloading ") => {
                Some(Self::Downloading)
            }
            _ => None,
        }
    }
}

/// How far a download has come, the bytes summed over the model's files as Ollama says them:
/// a file Ollama has not yet named counts for nothing, so `total` may grow while the model
/// comes down.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PullProgress {
    /// The model asked for, as the researcher chose it (`gemma3:4b`).
    pub model: String,
    pub stage: PullStage,
    /// The bytes of the files named so far.
    #[ts(type = "number")]
    pub total: u64,
    /// The bytes of them on this computer, those Ollama kept from an earlier download included.
    #[ts(type = "number")]
    pub completed: u64,
}

/// How a download ended, short of a failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum PullEnd {
    /// Ollama said `success`: the model is on this computer.
    Done,
    /// Stopped by the researcher: the connection was closed. Ollama keeps what came down, and
    /// a download of the same model asked again goes on from there.
    Stopped,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ollama_s_statuses_are_read_as_stages() {
        assert_eq!(PullStage::of("pulling manifest"), Some(PullStage::Starting));
        assert_eq!(
            PullStage::of("pulling aeda25e63ebd"),
            Some(PullStage::Downloading)
        );
        assert_eq!(
            PullStage::of("verifying sha256 digest"),
            Some(PullStage::Checking)
        );
        assert_eq!(
            PullStage::of("writing manifest"),
            Some(PullStage::Finishing)
        );
        assert_eq!(
            PullStage::of("removing any unused layers"),
            Some(PullStage::Finishing)
        );
        assert_eq!(PullStage::of("success"), Some(PullStage::Done));
        assert_eq!(PullStage::of("something new"), None);
    }
}
