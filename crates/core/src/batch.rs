//! Economy mode: pieces sent together to a provider's batch service, which answers within a day
//! at about half the price. A batch outlives the app: its record is written before it is sent
//! and updated as it moves on, so a job closed mid-batch collects the results when resumed.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{AnalysisSchema, JobId, ProcessOutput, ProviderError, ProviderId, SetupId, SourceId};
use crate::{RequestSetting, Task, Timestamp};

/// Where a provider tells of each file it uploads for a batch, as soon as the provider has
/// given its id and before anything else is uploaded or made: the engine writes it into the
/// batch's record ([`BatchRecord::uploaded`]), so a file is deleted later whatever happens
/// next (a refusal, a failed deletion, the app closed). An error is the record that could not
/// be written: the provider then uploads nothing more and returns it.
pub trait UploadLog: Send + Sync {
    fn uploaded(&self, file: &str) -> Result<(), ProviderError>;
}

/// An [`UploadLog`] that keeps the ids in memory: for a batch sent in one step, and for tests.
#[derive(Debug, Default)]
pub struct UploadList(std::sync::Mutex<Vec<String>>);

impl UploadList {
    /// The files told of, in the order they were uploaded.
    pub fn files(&self) -> Vec<String> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }
}

impl UploadLog for UploadList {
    fn uploaded(&self, file: &str) -> Result<(), ProviderError> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(file.to_string());
        Ok(())
    }
}

/// How long providers promise to take, at most; the interface shows the time it ends.
pub const BATCH_WINDOW_MS: i64 = 24 * 60 * 60 * 1000;

/// One piece inside a batch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BatchItem {
    /// The id the provider returns the answer under, unique within the batch.
    pub id: String,
    pub source_id: SourceId,
    pub index: u32,
    /// The settings its request carried, recorded when it was sent: the app may be updated
    /// before the answers are collected.
    #[serde(default)]
    pub request: Vec<RequestSetting>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum BatchPhase {
    /// Recorded, about to be sent. A batch still here after a restart was never accepted (or
    /// its id was lost with the app): its pieces are sent again.
    Sending,
    /// Accepted by the provider, which is working on it.
    Waiting,
    /// Answers stored; nothing more to do.
    Collected,
    /// Cancelled, expired or refused as a whole; its unanswered pieces go back in the queue.
    Abandoned,
}

impl BatchPhase {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Sending => "sending",
            Self::Waiting => "waiting",
            Self::Collected => "collected",
            Self::Abandoned => "abandoned",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "sending" => Self::Sending,
            "waiting" => Self::Waiting,
            "collected" => Self::Collected,
            "abandoned" => Self::Abandoned,
            _ => return None,
        })
    }
}

/// A batch as the store keeps it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BatchRecord {
    /// Kalamu's own id, given before sending.
    pub id: String,
    pub job_id: JobId,
    pub setup_id: SetupId,
    pub provider: ProviderId,
    /// The provider's id, once it has accepted the batch.
    pub remote_id: Option<String>,
    pub phase: BatchPhase,
    pub items: Vec<BatchItem>,
    pub submitted_at: Timestamp,
    pub updated_at: Timestamp,
    /// What the batch left in the provider's storage, to delete: set when the batch is collected
    /// or given up on, and written with that change, so a restart in between finishes the
    /// deleting. `None` while the batch waits, for one never accepted that uploaded nothing
    /// ([`BatchRecord::uploaded`]), and for batches recorded before Kalamu deleted anything.
    #[serde(default)]
    pub cleanup: Option<BatchCleanup>,
    /// Files uploaded to the provider for this batch before it was made from them (a provider
    /// that takes a large batch's requests as a file), by the provider's ids: recorded before
    /// the batch is made, so a batch never made, refused or stopped in between still has them
    /// deleted, and deleted with what the ended batch names otherwise.
    #[serde(default)]
    pub uploaded: Vec<String>,
    /// Of [`BatchRecord::uploaded`], the file holding the batch's requests, which the batch is
    /// made from ([`crate::Batching::submit_uploaded_batch`]); the others are files the
    /// requests name (a transcription's recordings). `None` until that file is uploaded: a
    /// batch tried again after a rate limit is made from it without uploading anything again.
    #[serde(default)]
    pub requests_file: Option<String>,
    /// What the batch was estimated to cost when it was sent, counted against the ceilings
    /// until its answers come back, after a restart too. `None` when it could not be
    /// estimated, and for a batch sent before Kalamu recorded it.
    #[serde(default)]
    pub estimate_usd: Option<f64>,
}

impl BatchRecord {
    /// A fresh id for a batch about to be recorded.
    pub fn new_id() -> String {
        uuid::Uuid::new_v4().to_string()
    }

    /// Something is still to delete at the provider: the batch has ended, collected or given
    /// up on, and its files are neither all deleted nor left after too many failures. Never
    /// true of a batch still sending or waiting, whose files are still needed.
    pub fn cleanup_pending(&self) -> bool {
        self.has_ended() && self.cleanup.as_ref().is_some_and(BatchCleanup::pending)
    }

    /// Collected or given up on: nothing more is asked of it, but to delete what it left.
    pub fn has_ended(&self) -> bool {
        matches!(self.phase, BatchPhase::Collected | BatchPhase::Abandoned)
    }

    /// The provider holds something of this batch: requests it is answering, files uploaded for
    /// one not made yet, or what an ended one left to delete. Its record outlives its job then,
    /// so that a batch whose job is deleted is stopped rather than billed unread, and its files
    /// deleted.
    pub fn at_provider(&self) -> bool {
        match self.phase {
            BatchPhase::Sending => !self.uploaded.is_empty(),
            BatchPhase::Waiting => true,
            BatchPhase::Collected | BatchPhase::Abandoned => self.cleanup_pending(),
        }
    }
}

/// The deleting of what an ended batch left in the provider's storage (the requests it uploaded,
/// the answers and the errors), by the ids the provider gave for that batch: never by listing
/// the account's storage, so only what Kalamu's own batches made is ever deleted.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BatchCleanup {
    /// The files still to delete, by the provider's ids; `None` until the provider has named
    /// them, which it does once the batch can no longer change (a cancelled batch may still be
    /// writing its answers for a few minutes).
    pub files: Option<Vec<String>>,
    /// Rounds that failed, the provider unreachable or refusing; after
    /// [`BatchCleanup::MAX_FAILURES`] the files are left.
    pub failures: u32,
    /// Given up on: what `files` still names (or, if `None`, whatever the batch left) stays in
    /// the provider's storage, until the provider's own retention ends.
    pub given_up: bool,
}

impl BatchCleanup {
    /// Rounds that may fail, one at each collection or launch, before the files are left.
    pub const MAX_FAILURES: u32 = 5;

    pub fn pending(&self) -> bool {
        !self.given_up && self.files.as_ref().is_none_or(|files| !files.is_empty())
    }
}

/// How much one batch may carry, in pieces and in bytes of prepared input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatchLimits {
    pub max_items: usize,
    pub max_bytes: usize,
}

impl Default for BatchLimits {
    fn default() -> Self {
        Self {
            max_items: 1_000,
            max_bytes: 100 * 1024 * 1024,
        }
    }
}

/// What the provider needs to read a batch's answers, which come back without their requests.
#[derive(Debug, Clone, Copy)]
pub struct BatchContext<'a> {
    pub task: Task,
    pub model: &'a str,
    pub analysis: Option<&'a AnalysisSchema>,
    /// Whether speakers were asked for, so a recording that came back with none says so.
    pub speakers: bool,
}

/// Where a batch stands at the provider.
#[derive(Debug)]
pub enum BatchProgress {
    /// Still working; `finished` of `total` answered so far, where the provider says.
    Working { finished: u32, total: u32 },
    /// Every answer is in, each under its item id; an item missing from the list was not
    /// answered and goes back in the queue.
    Ended(Vec<(String, Result<ProcessOutput, ProviderError>)>),
    /// Expired, cancelled or failed as a whole, with the provider's reason.
    Abandoned(String),
}
