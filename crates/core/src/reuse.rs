//! What the researcher says of a passage two documents of a project share (#672): that one was
//! reused in the other, that both carry a formula, that they are alike by chance. Kalamu finds
//! the passage and shows what differs; it never says which text came first nor who wrote it.
//! The decision keeps both wordings as they stood when it was made, so that it is never taken
//! for one made on a text read or corrected otherwise since.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{
    DocumentId, JobId, PieceRef, ProjectId, ReuseDecisionId, SetupId, SourceId, Task, Timestamp,
};

/// What a passage two documents share is, to the researcher. One with no decision was not looked
/// at yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ReuseVerdict {
    /// One was likely taken from the other, or both from another text.
    LikelyReuse,
    /// A newspaper's name, a notice, a prayer: words that stand wherever there is one.
    Boilerplate,
    /// Alike by chance, or by what they are about.
    Unrelated,
    /// Looked at, and not settled.
    Undecided,
}

impl ReuseVerdict {
    /// As the command line and an exported table say it.
    pub fn as_words(self) -> &'static str {
        match self {
            Self::LikelyReuse => "likely reuse",
            Self::Boilerplate => "boilerplate",
            Self::Unrelated => "unrelated",
            Self::Undecided => "undecided",
        }
    }
}

/// A shared passage as it stood in one of the two documents when it was decided on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReusedText {
    pub document_id: DocumentId,
    /// The result it was read in.
    pub job_id: JobId,
    pub setup_id: SetupId,
    pub source_id: SourceId,
    /// The page or part it began on, and the one it ended on.
    pub index: u32,
    pub piece: PieceRef,
    pub last_index: u32,
    pub last_piece: PieceRef,
    /// Where it began in the text of the first and ended in that of the last, in characters.
    pub start: u32,
    pub end: u32,
    /// Its words.
    pub text: String,
}

/// A researcher's decision on a passage two documents share.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReuseDecision {
    pub id: ReuseDecisionId,
    pub project_id: ProjectId,
    pub verdict: ReuseVerdict,
    /// What the researcher wrote with it; empty for nothing.
    pub note: String,
    /// The text it was made on: a task's (a translation), or none for the documents' own words.
    pub task: Option<Task>,
    /// The passage in the document it was looked for from, and in the other.
    pub own: ReusedText,
    pub other: ReusedText,
    /// How many of its words were the same in both, and how many a letter or two apart.
    pub shared: u32,
    pub near: u32,
    pub decided_at: Timestamp,
}
