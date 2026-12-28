//! The comparison table (#675): a project's documents side by side, one row each, whatever its
//! analyses answered of them in columns, and each answer one step from its review and from the
//! passages that show it. The literature review matrix of a screened collection, and the same
//! for interviews or newspaper articles.
//!
//! It brings together what is already stored and asks no model anything. A document is always
//! there, read or not: one that no analysis read, one still waiting, one that failed, one read
//! several times with no reading chosen, a field with no answer and a field that version of the
//! prompt never asked are told apart ([`MatrixState`], [`MatrixCell`]), so that an empty cell is
//! never taken for a finding. Two readings are never mixed: the one preferred stands, or the
//! only one, or the newest of those read alike; between others the researcher chooses
//! ([`readings`]).
//!
//! An *analysis* is what one prompt asked, in every version of it ([`analyses`]). What the table
//! is filtered and ordered by, and the page of it a screen shows, are here for both shells
//! ([`filter`]), as are the two files it writes ([`export`]).

use kalamu_core::{
    Anchor, DocumentId, Field, FieldAnswer, HandoffCollection, JobId, Project, ProviderId, SetupId,
    SourceFile, SourceId, TagDecision, Timestamp,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

mod analyses;
mod ask;
mod export;
mod filter;
mod readings;
mod standing;

pub use ask::{MatrixAnswer, MatrixAsk, MatrixColumns, MatrixDecision, MatrixFilter, MatrixOrder};

/// What there is to say of a document's reading by an analysis. One of the first five is always
/// said, and the others of a document read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum MatrixState {
    /// A reading stands: its answers are in the cells.
    Read,
    /// Read several times, and no reading is chosen.
    ToChoose,
    /// Given to a job that has not read it yet.
    Waiting,
    /// Given to a job that could not read it.
    Failed,
    /// No analysis of the kind was given it.
    NotRead,
    /// Read from a text that lacks pages, or not to its end: what is missing is said beside it.
    Incomplete,
    /// The text or the file it was read from is no longer the document's.
    Changed,
    /// Read under an earlier version of the prompt than the newest.
    EarlierVersion,
    /// The researcher has not marked it as reviewed.
    ToReview,
    Reviewed,
}

impl MatrixState {
    /// A stable word for a table's cell.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::ToChoose => "to_choose",
            Self::Waiting => "waiting",
            Self::Failed => "failed",
            Self::NotRead => "not_read",
            Self::Incomplete => "incomplete",
            Self::Changed => "changed",
            Self::EarlierVersion => "earlier_version",
            Self::ToReview => "to_review",
            Self::Reviewed => "reviewed",
        }
    }

    pub const ALL: [Self; 10] = [
        Self::Read,
        Self::ToChoose,
        Self::Waiting,
        Self::Failed,
        Self::NotRead,
        Self::Incomplete,
        Self::Changed,
        Self::EarlierVersion,
        Self::ToReview,
        Self::Reviewed,
    ];
}

/// How many documents of the selection each thing is said of, whatever the filter. `read`,
/// `to_choose`, `waiting`, `failed` and `not_read` make up `documents`; the others count those
/// read again, `incomplete` and `changed` for an analysis shown alone.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MatrixCounts {
    pub documents: u32,
    pub read: u32,
    pub to_choose: u32,
    pub waiting: u32,
    pub failed: u32,
    pub not_read: u32,
    pub incomplete: u32,
    pub changed: u32,
    pub earlier_version: u32,
    pub to_review: u32,
    pub reviewed: u32,
}

impl MatrixCounts {
    pub(crate) fn of(&mut self, state: MatrixState) -> &mut u32 {
        match state {
            MatrixState::Read => &mut self.read,
            MatrixState::ToChoose => &mut self.to_choose,
            MatrixState::Waiting => &mut self.waiting,
            MatrixState::Failed => &mut self.failed,
            MatrixState::NotRead => &mut self.not_read,
            MatrixState::Incomplete => &mut self.incomplete,
            MatrixState::Changed => &mut self.changed,
            MatrixState::EarlierVersion => &mut self.earlier_version,
            MatrixState::ToReview => &mut self.to_review,
            MatrixState::Reviewed => &mut self.reviewed,
        }
    }
}

/// What one prompt asked of the documents, in every version of it: a group of columns. A prompt
/// asked with a question of the researcher's is one analysis per question.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct MatrixAnalysis {
    /// The same from one opening to the next, whatever job read it last.
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub preset_id: Option<String>,
    /// The prompt's name, as the newest job that asked it froze it.
    pub name: String,
    /// That job: what a pipeline is saved from, where none asks it yet.
    pub job_id: JobId,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub question: Option<String>,
    /// The newest first. Answers read under two versions are never taken for one another.
    pub versions: Vec<MatrixVersion>,
    /// The ways it read these documents, a model under a version, the newest first.
    pub kinds: Vec<MatrixKind>,
    pub columns: Vec<MatrixColumn>,
    pub counts: MatrixCounts,
    /// The documents selected that it has not read, could not read, or read in a text or a file
    /// that is no longer theirs: what reading them now would complete. One set aside, compared
    /// with the others, is not to be read, and never among them.
    pub lacking: Vec<DocumentId>,
    /// Those that stand read under an earlier version of the prompt, their text the same.
    pub outdated: Vec<DocumentId>,
    /// The saved pipeline that asks this prompt, to read them with: the shell's to say.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub pipeline_id: Option<String>,
    pub shown: bool,
}

/// A version of a prompt: its instructions, its request, its fields and its languages of answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct MatrixVersion {
    /// The start of its fingerprint ([`kalamu_core::PromptSnapshot::short_fingerprint`]).
    pub fingerprint: String,
    pub first_asked: Timestamp,
    /// How many of the documents selected stand read under it.
    pub documents: u32,
}

/// A way a document was read: a model, under a version of the prompt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct MatrixKind {
    pub id: String,
    pub version: String,
    pub provider: ProviderId,
    pub model: String,
    /// How many of the documents selected it read, whether that reading stands or not.
    pub documents: u32,
    /// The researcher said that it stands where a document was read several times.
    pub stands: bool,
}

/// A field of an analysis, as its newest version that asks it words it.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct MatrixColumn {
    /// The analysis's id and the field's key, a full stop between them.
    pub id: String,
    pub field: Field,
    pub shown: bool,
    /// Another version words it otherwise, or offers other choices.
    pub differs: bool,
    /// How many of the documents selected have an answer in it.
    pub answered: u32,
    /// The choices it offers, or its entries' fields offer, each with how many of the documents
    /// selected answered it.
    pub values: Vec<MatrixValue>,
}

/// A choice, for the documents that answered it to be shown alone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct MatrixValue {
    /// The column's id, followed by a full stop and the entries' field's key for one of theirs.
    pub of: String,
    pub value: String,
    pub documents: u32,
}

/// A document and what each analysis shown made of it.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct MatrixRow {
    pub document_id: DocumentId,
    pub title: String,
    pub file_name: String,
    /// The family names of its authors, or of its editors, from its reference; else its creator
    /// as its description gives it.
    pub authors: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub year: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub citation_key: Option<String>,
    pub tags: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub decision: Option<TagDecision>,
    /// How many notes the researcher keeps on it. Private to the project: neither the notes nor
    /// their number is in a file the table writes.
    pub notes: u32,
    /// One for each analysis shown, in their order.
    pub readings: Vec<MatrixReading>,
    /// The authors' names written whole, for a file and for a given name looked for.
    #[serde(skip)]
    #[ts(skip)]
    authors_whole: String,
}

/// Where a reading is: what opens its review.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct MatrixSource {
    pub job_id: JobId,
    pub setup_id: SetupId,
    pub source_id: SourceId,
    pub job_name: String,
    pub made_at: Timestamp,
    pub provider: ProviderId,
    pub model: String,
    /// The version of the prompt it was read under ([`MatrixVersion::fingerprint`]).
    pub version: String,
    /// The researcher marked it as reviewed.
    pub reviewed: bool,
    /// The researcher prefers it to the document's other analyses.
    pub preferred: bool,
}

/// What an analysis made of a document.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct MatrixReading {
    /// What there is to say of it, the state it is in first.
    pub states: Vec<MatrixState>,
    /// The reading that stands, or the one waited for, or that failed.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub of: Option<MatrixSource>,
    /// When its answers were given.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub read_at: Option<Timestamp>,
    /// The document's other readings by the analysis, the newest first: those to choose from
    /// when none stands.
    pub others: Vec<MatrixSource>,
    /// The pages or parts the text it read lacks, numbered from 1.
    pub missing: Vec<u32>,
    /// The parts of a text read in several that could not be read, numbered from 1.
    pub parts_failed: Vec<u32>,
    /// The passages its answers rest on that the text no longer holds as they were read.
    pub changed_passages: Vec<Anchor>,
    /// One for each column shown of the analysis, in their order; none when nothing stands.
    pub cells: Vec<MatrixCell>,
    #[serde(skip)]
    #[ts(skip)]
    pub(crate) behind: Option<Behind>,
}

/// What a reading's cells were made from, for the files and for what the shells alone can tell.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Behind {
    pub(crate) source: SourceFile,
    /// The answers as the researcher left them.
    pub(crate) left: Vec<FieldAnswer>,
    /// The model's own, where the researcher corrected any; empty otherwise.
    pub(crate) model: Vec<FieldAnswer>,
}

/// What a reading says in a column.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum MatrixCell {
    /// The version of the prompt it was read under has no such field.
    NotAsked,
    /// Asked, and left without an answer: that the text does not say it is not known.
    NoAnswer,
    /// The answer, as the researcher left it.
    Answer {
        answer: FieldAnswer,
        /// The researcher changed what the model had answered.
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        #[ts(optional, as = "Option<bool>")]
        corrected: bool,
    },
}

/// How the documents of the collection, or carrying the tag, are decided.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct MatrixDecisions {
    pub all: u32,
    pub kept: u32,
    pub set_aside: u32,
    pub undecided: u32,
}

/// The comparison table, read once from the stores: every document selected, whatever is asked
/// to be shown of them. What only the engine can tell is said next ([`Self::readings_mut`]),
/// then the table is filtered ([`Self::shown`]) and shown or written.
#[derive(Debug, Clone)]
pub struct AnswerMatrix {
    pub project: Project,
    pub collection: Option<HandoffCollection>,
    /// Which documents were taken, when the ask did not say.
    pub decision: MatrixDecision,
    pub decisions: MatrixDecisions,
    /// Every analysis given a document of the collection, shown or not: the one that read the
    /// most of those selected first.
    pub analyses: Vec<MatrixAnalysis>,
    /// How many documents are selected.
    pub selected: u32,
    /// How many of them each thing is said of by any of the analyses shown: what asking for that
    /// state alone would keep.
    pub states: MatrixCounts,
    /// Those documents, until a filter keeps some of them.
    pub rows: Vec<MatrixRow>,
}

/// A page of the table, for a screen.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct MatrixPage {
    pub decision: MatrixDecision,
    pub decisions: MatrixDecisions,
    pub analyses: Vec<MatrixAnalysis>,
    /// How many documents are selected.
    pub selected: u32,
    /// How many of them each thing is said of by any of the analyses shown.
    pub states: MatrixCounts,
    /// How many of them the filter keeps.
    pub kept: u32,
    /// Those of the page asked for, in order.
    pub rows: Vec<MatrixRow>,
}

impl AnswerMatrix {
    /// The analyses shown, as each row's readings are ordered.
    pub fn analyses_shown(&self) -> impl Iterator<Item = &MatrixAnalysis> {
        self.analyses.iter().filter(|a| a.shown)
    }

    /// Every reading that stands, for what the stores do not tell: whether what it was read
    /// from has changed since ([`MatrixReading::changed`]).
    pub fn readings_mut(&mut self) -> impl Iterator<Item = &mut MatrixReading> {
        self.rows
            .iter_mut()
            .flat_map(|row| &mut row.readings)
            .filter(|reading| reading.behind.is_some())
    }
}

impl MatrixReading {
    pub fn is(&self, state: MatrixState) -> bool {
        self.states.contains(&state)
    }

    fn say(&mut self, state: MatrixState) {
        if !self.is(state) {
            self.states.push(state);
        }
    }

    /// The text or file it was read from, for one that stands.
    pub fn source(&self) -> Option<&SourceFile> {
        self.behind.as_ref().map(|b| &b.source)
    }

    /// The answers of a reading that stands, as the researcher left them.
    pub fn answers(&self) -> &[FieldAnswer] {
        self.behind.as_ref().map_or(&[], |b| b.left.as_slice())
    }

    /// Says that what it was read from is no longer the document's, with the passages of its
    /// answers that the text now says otherwise.
    pub fn changed(&mut self, passages: Vec<Anchor>) {
        self.say(MatrixState::Changed);
        self.changed_passages = passages;
    }
}
