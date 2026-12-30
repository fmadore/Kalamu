use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{JobId, JobStatus, PieceRef, PieceStatus, RunId, SetupId, SourceId, Timestamp};

/// What the engine reports while a job runs. Sent to the front end as Tauri events.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum ProgressEvent {
    JobStarted {
        job_id: JobId,
        pieces_total: u32,
        pieces_finished: u32,
    },
    /// A source was split into pieces; its total is now known.
    SourcePrepared {
        job_id: JobId,
        source_id: SourceId,
        pieces: u32,
    },
    PieceUpdated {
        job_id: JobId,
        setup_id: SetupId,
        source_id: SourceId,
        index: u32,
        piece: PieceRef,
        status: PieceStatus,
        error: Option<String>,
        /// The start of the text, for the live preview.
        preview: Option<String>,
    },
    /// Outputs for one source and set-up were written.
    SourceExported {
        job_id: JobId,
        setup_id: SetupId,
        source_id: SourceId,
        files: Vec<String>,
    },
    /// A source could not be prepared or exported.
    SourceFailed {
        job_id: JobId,
        source_id: SourceId,
        error: String,
    },
    CostUpdated {
        job_id: JobId,
        spent_usd: f64,
    },
    /// A set-up's pieces are with the provider's batch service (economy mode).
    BatchWaiting {
        job_id: JobId,
        setup_id: SetupId,
        /// Pieces in the batch, and how many the provider has answered so far.
        pieces: u32,
        finished: u32,
        submitted_at: Timestamp,
        /// The latest the provider promises to answer by.
        due_by: Timestamp,
        /// The job's other pieces wait for its batches: sent now, they could pass a spending
        /// limit.
        rest_waits: bool,
    },
    /// The job was paused, by the researcher or by Kalamu: nothing new starts, and the pieces
    /// in flight are finished and kept before it ends as paused. Pause asked again stops them
    /// at once.
    JobPausing {
        job_id: JobId,
    },
    /// The job's hold changed while it stayed paused (for instance, a provider answered again
    /// after a lost connection, but consent to send files to it had been withdrawn).
    JobHoldChanged {
        job_id: JobId,
    },
    JobFinished {
        job_id: JobId,
        status: JobStatus,
    },
    /// How a model runs on its server, as the server said after the model's first answer of
    /// the job's run (#375): its size in memory and the share of it in the graphics memory.
    /// Sent only by a provider that can say ([`crate::Provider::loaded`]).
    ModelLoaded {
        job_id: JobId,
        provider: crate::ProviderId,
        model: String,
        load: crate::ModelLoad,
    },
    /// A workflow's step became a job, now that what it reads is ready.
    StepStarted {
        run_id: RunId,
        step: u32,
        job_id: JobId,
    },
    /// A workflow run changed otherwise: a step approved, cancelled or unable to start.
    RunChanged {
        run_id: RunId,
    },
    /// How many answers asked outside a job are now awaited from a model (a passage corrected, a
    /// region read again, a synthesis, a brief, an answer from the passages found), whether or
    /// not the researcher still waits for them: closing Kalamu asks first, and quitting waits
    /// for those paid for.
    AnswersAwaited {
        answers: u32,
    },
}

impl ProgressEvent {
    /// The job the event is about; none for a change to a workflow run as a whole, nor for the
    /// answers asked outside a job.
    pub fn job_id(&self) -> Option<JobId> {
        Some(match self {
            Self::JobStarted { job_id, .. }
            | Self::SourcePrepared { job_id, .. }
            | Self::PieceUpdated { job_id, .. }
            | Self::SourceExported { job_id, .. }
            | Self::SourceFailed { job_id, .. }
            | Self::CostUpdated { job_id, .. }
            | Self::BatchWaiting { job_id, .. }
            | Self::JobPausing { job_id }
            | Self::JobHoldChanged { job_id }
            | Self::JobFinished { job_id, .. }
            | Self::ModelLoaded { job_id, .. }
            | Self::StepStarted { job_id, .. } => *job_id,
            Self::RunChanged { .. } | Self::AnswersAwaited { .. } => return None,
        })
    }
}
