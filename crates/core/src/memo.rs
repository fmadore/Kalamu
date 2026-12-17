//! Researcher analytic memos and fieldnotes: attached to a document (an interview),
//! a reconciled theme, or a verified quotation. Kept in the human layer and exported in
//! Markdown and REFI-QDA (`<Notes>`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{Anchor, DocumentId, JobId, MemoId, ProjectId, SetupId, SourceId, Timestamp};

/// What an analytic memo belongs to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum MemoTarget {
    /// Attached to one document (e.g. fieldwork setting notes, post-interview impression).
    Document { document_id: DocumentId },
    /// Attached to a theme label across the project.
    Theme { theme: String },
    /// Attached to a specific verified quotation in a result.
    Quotation {
        job_id: JobId,
        setup_id: SetupId,
        source_id: SourceId,
        anchor: Anchor,
    },
    /// Attached to a job whose files are the project's documents: how a quick decision's files
    /// were kept and set aside, written by Kalamu when the researcher applies it, so a methods
    /// section can say how the sort was made.
    Job { job_id: JobId },
}

/// One researcher memo or fieldnote, never altered or read by a model unless chosen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Memo {
    pub id: MemoId,
    pub project_id: ProjectId,
    pub target: MemoTarget,
    pub title: String,
    pub body: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
