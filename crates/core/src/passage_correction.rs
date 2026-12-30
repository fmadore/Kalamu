//! Correcting a passage the researcher selected in the review, with a model, without a job over
//! the whole document: the passage is sent with a little of the text around it, marked as
//! context the model must not change, through the correction task's request (its presets, its
//! one field); the answer is checked and offered as a proposal, written into the researcher's
//! corrections only when they accept it. The model's own output is never changed.

use serde::{Deserialize, Serialize};
use thiserror::Error;
use ts_rs::TS;

pub use crate::proposal::ProposalStatus;
use crate::proposal::{Lifecycle, Proposal};
use crate::{
    JobId, PromptSnapshot, ProviderId, RequestSetting, SetupId, SourceId, Timestamp, WrittenBy,
};

/// The fewest letters or figures a passage may hold: less is not worth a call.
pub const MIN_CHARS: usize = 3;
/// The most characters a passage may hold, about a page and a half of print: the corrected
/// passage must come back whole in one answer, which a long passage risks; a longer stretch is
/// corrected by a job, page by page, with its retries.
pub const MAX_CHARS: usize = 4_000;
/// The characters of context sent on each side of the passage, at most.
pub const CONTEXT_CHARS: usize = 300;

/// What the researcher asks: a passage of one piece's text as the review shows it, the context
/// around it, and the model and prompt to correct it with.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PassageAsk {
    /// Chosen by the interface, so that the request can be cancelled while it waits.
    pub id: String,
    pub job_id: JobId,
    /// The set-up whose text was selected; its correction layer takes the accepted passage.
    pub setup_id: SetupId,
    pub source_id: SourceId,
    pub index: u32,
    /// Up to [`CONTEXT_CHARS`] characters before the passage, in the same piece.
    pub before: String,
    pub passage: String,
    /// Up to [`CONTEXT_CHARS`] characters after it, in the same piece.
    pub after: String,
    /// Where the passage starts in the piece's text, in UTF-16 code units as the interface
    /// counts them: which of several identical stretches was meant.
    pub at: u32,
    pub provider: ProviderId,
    pub model: String,
    /// A correction preset; the default one when none is given.
    pub preset_id: Option<String>,
}

/// What was done to the model's answer before it was offered, for the researcher to know.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ProposalNote {
    /// The model gave back some of the context too; it was taken out.
    ContextRemoved,
    /// The model wrapped the passage in words of its own; they were taken out.
    CommentaryRemoved,
    /// The answer is much longer or shorter than the passage.
    LengthChanged,
    /// The model changed nothing.
    Unchanged,
}

/// A passage asked about, as the store keeps it: the request, the prompt as sent, the answer,
/// what it cost and what the researcher decided. Recorded before the call and after it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PassageProposal {
    pub ask: PassageAsk,
    pub status: ProposalStatus,
    /// The correction preset's prompt as sent, the passage's request included.
    pub prompt: PromptSnapshot,
    /// What the request carried besides the prompt.
    #[serde(default)]
    pub request: Vec<RequestSetting>,
    /// The key of the stored answer, the same for the same passage, context, model and prompt.
    pub cache_key: String,
    /// What wrote the answer, and when; none before it, and for a request made before Kalamu kept
    /// it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub written_by: Option<WrittenBy>,
    /// The corrected passage, once checked; its spaces at either end are the passage's own.
    pub answer: Option<String>,
    #[serde(default)]
    pub notes: Vec<ProposalNote>,
    /// What this request cost; none when the answer came from the cache or has no price.
    pub cost_usd: Option<f64>,
    /// The answer was one already stored: asking cost nothing.
    #[serde(default)]
    pub cached: bool,
    pub error: Option<String>,
    /// The text written into the correction: the answer, or the researcher's edit of it.
    pub accepted: Option<String>,
    pub asked_at: Timestamp,
    pub answered_at: Option<Timestamp>,
    pub decided_at: Option<Timestamp>,
}

impl Proposal for PassageProposal {
    fn status(&self) -> ProposalStatus {
        self.status
    }

    fn lifecycle(&mut self) -> Lifecycle<'_> {
        Lifecycle {
            status: &mut self.status,
            request: &mut self.request,
            cache_key: &mut self.cache_key,
            written_by: &mut self.written_by,
            cost_usd: &mut self.cost_usd,
            cached: &mut self.cached,
            error: &mut self.error,
            accepted: &mut self.accepted,
            answered_at: &mut self.answered_at,
            decided_at: &mut self.decided_at,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PassageError {
    #[error("Select at least {MIN_CHARS} letters or figures")]
    TooShort,
    #[error("The passage is {0} characters long; at most {MAX_CHARS} are sent at once")]
    TooLong(usize),
    #[error("The context around the passage is longer than {CONTEXT_CHARS} characters")]
    ContextTooLong,
    /// The text under the selection is no longer as it was.
    #[error("The text under the selection has changed")]
    Changed,
    #[error("The model's answer was empty")]
    Empty,
    #[error(
        "The model's answer is {answer} characters long, the passage {passage}: too different to \
         be a correction"
    )]
    TooDifferent { passage: usize, answer: usize },
    /// The proposal is not waiting for a decision (decided already, failed or cancelled).
    #[error("This proposal is no longer waiting for a decision")]
    NotWaiting,
}

impl PassageError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::TooShort => "passage.too_short",
            Self::TooLong(_) => "passage.too_long",
            Self::ContextTooLong => "passage.context",
            Self::Changed => "passage.changed",
            Self::Empty => "passage.empty",
            Self::TooDifferent { .. } => "passage.too_different",
            Self::NotWaiting => "passage.not_waiting",
        }
    }
}
