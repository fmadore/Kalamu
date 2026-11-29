//! What Settings is told of the data folder and of a move, as the shell sends it. Kept here,
//! where their TypeScript bindings are written by this crate's tests, rather than in the shell.

use serde::Serialize;
use ts_rs::TS;

use crate::{Measured, Plan, Refusal};

/// What Settings shows of the data folder.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct StorageReport {
    /// The data folder, as File Explorer or Finder shows it.
    pub folder: String,
    pub measured: Measured,
    /// What its disk has free, when the system says.
    #[ts(type = "number | null")]
    pub free: Option<u64>,
    /// The folder the data was moved from, still there for the researcher to remove.
    pub previous: Option<String>,
    /// The new folder of a move whose copy waits for the restart.
    pub waiting: Option<String>,
    /// A copy under way.
    pub copying: bool,
    /// The last move that could not be finished at a launch, by its folder.
    pub failed: Option<String>,
    /// Moved at this launch, from this folder.
    pub moved_from: Option<String>,
    /// The moved folder was not there at this launch, and the usual one is used instead.
    pub missing: Option<String>,
    /// Whether the data folder may be moved: not in the Mac App Store's build, whose container
    /// the sandbox keeps.
    pub can_move: bool,
}

/// A destination checked: the move it would make, or why it is refused.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct MoveCheck {
    pub plan: Option<Plan>,
    pub refusal: Option<Refusal>,
}

impl From<Result<Plan, Refusal>> for MoveCheck {
    fn from(checked: Result<Plan, Refusal>) -> Self {
        match checked {
            Ok(plan) => Self {
                plan: Some(plan),
                refusal: None,
            },
            Err(refusal) => Self {
                plan: None,
                refusal: Some(refusal),
            },
        }
    }
}

/// How far a move's copy has gone, sent as it goes.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(tag = "stage", rename_all = "snake_case")]
#[ts(export)]
pub enum MoveProgress {
    Copying {
        #[ts(type = "number")]
        bytes: u64,
        #[ts(type = "number")]
        total: u64,
        #[ts(type = "number")]
        files: u64,
        #[ts(type = "number")]
        total_files: u64,
    },
    /// Copied and checked: the move is made at the restart.
    Done {
        to: String,
    },
    Stopped,
    /// The copy failed and was removed; the data folder is as it was.
    Failed {
        reason: String,
        disk_full: bool,
    },
}
