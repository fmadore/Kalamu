//! Project search (#86): every passage of a project's documents that holds some words, found
//! in the text as the researcher corrected it, each opening its review where it stands.
//!
//! The text searched is the review's: a correction in place of the model's text, the speakers
//! named, an analysis's corrected answers. It is kept in a [`SearchIndex`] that is only ever
//! derived from the job store: before each search the passages of the results searched are
//! checked against what they were made from, and those that changed are made again, so a
//! correction, a new preference or a deleted job shows at once, and an index lost or damaged
//! is made again whole. Nothing here calls a model or changes a result.

use std::sync::Arc;

use kalamu_core::{
    CollectionId, Document, DocumentId, EmbeddingSpace, JobId, JobStore, Memberships, PieceRef,
    ProjectId, ProjectStore, SearchIndex, SetupId, SourceId, SpaceSize, StoreError, Task,
    VectorIndex,
};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use ts_rs::TS;

mod concordance;
mod fold;
mod listing;
pub mod meaning;
mod passages;
mod query;
mod quotations;
mod reuse;
mod terms;
mod texts;
mod words;

pub use concordance::{
    Companion, Concordance, ConcordanceLine, ConcordanceRequest, LineOrder, MAX_LINES, TermBar,
    TermChart, TermCount, TermDocument,
};
pub use fold::{MIN_QUERY, folded, searchable};
pub use meaning::{
    FoundPassage, MapPoint, MapView, MeaningCoverage, MeaningDocument, MeaningFound,
    MeaningMediaHit, MeaningPassage, MeaningRequest, MeaningView, Neighbour, PendingChunk,
    Preparation, PreparationCounts,
};

pub use quotations::{
    CheckedQuotation, NoteRef, PageCheck, QuotationReport, QuotedPassage, Stretch, Verdict,
};
pub use reuse::{
    DecidedReuse, LEAST, MAX_REUSED, ReadDocument, ReuseKind, ReuseMark, ReusePlace, ReuseReport,
    ReuseRequest, ReuseSaid, ReuseSource, ReuseStretch, ReusedPassage, USUAL_LEAST,
    decisions_table, reuse_pages,
};
pub use texts::{NamedDocument, TextCoverage, TextScope};

/// The most matches listed; all are counted.
pub const MAX_LISTED: usize = 1000;

/// Which results of each document are searched.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ResultPolicy {
    /// The preferred result of each task where the researcher chose one, every result where
    /// they did not.
    #[default]
    Preferred,
    /// Every result, preferred or not.
    All,
}

/// How the words of a query are found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum MatchMode {
    /// The words as one literal phrase, or one of several.
    #[default]
    Phrase,
    /// Every word, or words between quotes, anywhere in the same piece's text or the same
    /// answer.
    AllWords,
    /// Every word within a few words of the others, in the same page or answer.
    Near,
}

/// Which pieces are searched by whether the researcher has reviewed them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ReviewFilter {
    #[default]
    Any,
    Reviewed,
    NotReviewed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SearchRequest {
    /// The words looked for, read as `mode` says; `OR` or `OU` in capitals between two words
    /// or phrases makes them alternatives, either of which will do.
    pub query: String,
    pub mode: MatchMode,
    /// In [`MatchMode::Near`], how many words may stand between the first word found and the
    /// last.
    pub near: u32,
    pub collection: Option<CollectionId>,
    pub tag: Option<String>,
    pub task: Option<Task>,
    pub review: ReviewFilter,
    pub results: ResultPolicy,
    /// Also search what models wrote about the documents: analyses' answers and reasons, and
    /// tables of contents' entries. Off, only the text read from them is searched.
    pub generated: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SearchView {
    /// Documents with matches, in title order.
    pub documents: Vec<DocumentHits>,
    /// Every match found.
    pub matches: u32,
    /// Every document with a match, listed or not: `documents` holds only those whose matches
    /// come among the first [`MAX_LISTED`].
    pub documents_matched: u32,
    /// The matches listed, at most [`MAX_LISTED`].
    pub listed: u32,
    /// What was looked for: the phrase, or each word or quoted phrase, alternatives included.
    pub terms: Vec<String>,
    /// Words too short to look for, left out of the query.
    pub ignored: Vec<String>,
    pub coverage: Coverage,
}

/// What was searched, so that finding nothing is not read as absence.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Coverage {
    /// Documents in the collection or tag searched, or the whole project.
    pub documents: u32,
    /// Documents with some text searched.
    pub searched: u32,
    /// Documents with nothing read yet of the kinds searched.
    pub unread: u32,
    /// Pieces of the results searched that are not read: still to do, or failed.
    pub pieces_unread: u32,
    /// Documents where a task has several results and none is preferred, all searched.
    pub without_preference: u32,
    /// Pieces searched.
    pub pieces: u32,
}

/// One document's matches, result by result: two readings of it stay two results of one
/// document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DocumentHits {
    pub document_id: DocumentId,
    pub title: String,
    pub results: Vec<ResultHits>,
}

/// The matches in one result: a set-up of a job over the document's source.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ResultHits {
    pub job_id: JobId,
    pub job_name: String,
    pub setup_id: SetupId,
    pub setup_label: String,
    pub source_id: SourceId,
    /// The file's name in its job: all that tells apart two files one set-up read in one job,
    /// once their documents are merged.
    pub file_name: String,
    pub task: Task,
    /// The researcher's preferred result of its task for this document.
    pub preferred: bool,
    /// What a model wrote about the document (an analysis, a table of contents), not text read
    /// from it.
    pub generated: bool,
    /// An analysis of text corrected since it was read: the app fills it in from the engine.
    pub stale: bool,
    pub hits: Vec<Hit>,
}

/// One place the words stand.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Hit {
    /// The piece it is in, from 0, as the review numbers them.
    pub index: u32,
    pub piece: PieceRef,
    /// The words the review searches for when it opens on this match: the phrase, or the word
    /// found (for words near each other, the first of them).
    pub term: String,
    /// Which match of `term` it is in its piece's text, from 0, as the review's search counts
    /// them.
    pub nth: u32,
    /// For an answer, its field: key and label.
    pub field: Option<FieldRef>,
    /// For a field of a table of contents' entry, the entry's title.
    pub entry: Option<String>,
    /// And the entry's place in the table, from 1.
    pub entry_number: Option<u32>,
    /// Found in the model's reason for the answer.
    pub reason: bool,
    pub before: String,
    pub words: String,
    pub after: String,
    /// The words looked for within `words`, which for words near each other holds those
    /// between them too.
    pub marks: Vec<Mark>,
    /// In a recording, when its line begins, in milliseconds; none where the text was
    /// corrected into other words.
    #[ts(type = "number | null")]
    pub at_ms: Option<u64>,
    pub reviewed: bool,
    pub corrected: bool,
    /// In a name the researcher listed by hand (or renamed), not one the model wrote.
    pub by_hand: bool,
}

/// Where words looked for stand within a match's words: `[start, end)`, in characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Mark {
    pub start: u32,
    pub end: u32,
}

/// How far the text of a project's results is prepared for searching, sent as it goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SearchProgress {
    pub project_id: ProjectId,
    /// Pieces prepared so far, of `total` that needed it.
    pub done: u32,
    pub total: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FieldRef {
    pub key: String,
    pub label: String,
}

#[derive(Debug, Error)]
pub enum SearchError {
    #[error("Project not found")]
    NotFound,
    #[error("Search needs a word of two letters at least")]
    TooShort,
    /// A concordance asked for nothing but stars or punctuation.
    #[error("A concordance needs a word")]
    NoWord,
    /// A date to search from or to that is none.
    #[error("“{0}” is not a date that can be read")]
    Date(String),
    /// The document asked about was read more than once, and no reading is preferred.
    #[error("This document was read more than once: choose its preferred reading first")]
    Undecided,
    #[error("This document has no text yet")]
    NoText,
    /// The words chosen no longer stand in the document's text.
    #[error("This passage is not in the document's text as it is now")]
    PassageGone,
    /// Fewer words were asked about than two passages must share.
    #[error("This passage has {words} words, and {least} at least are looked for")]
    PassageShort { words: u32, least: u32 },
    /// A newer search began before this one ended.
    #[error("Search stopped")]
    Stopped,
    /// The app was started without a vector index: never in the app itself.
    #[error("The search by meaning is not available")]
    NoVectors,
    /// A question's vector of another length than the model's.
    #[error("The question was embedded by another model")]
    WrongLength,
    #[error(transparent)]
    Store(#[from] StoreError),
    /// The job database, as opposed to the search's own index, could not be read.
    #[error("The job database could not be read: {0}")]
    Jobs(StoreError),
}

impl SearchError {
    /// A stable id the interface translates.
    pub fn code(&self) -> &'static str {
        match self {
            Self::NotFound => "project.not_found",
            Self::TooShort => "search.too_short",
            Self::NoWord => "search.no_word",
            Self::Date(_) => "search.date",
            Self::Undecided => "reuse.undecided",
            Self::NoText => "reuse.no_text",
            Self::PassageGone => "reuse.passage_gone",
            Self::PassageShort { .. } => "reuse.passage_short",
            Self::Stopped => "search.stopped",
            Self::NoVectors | Self::WrongLength => "meaning.unavailable",
            Self::Store(StoreError::Full) => kalamu_core::disk::FULL_CODE,
            Self::Store(_) => "search.index",
            Self::Jobs(_) => "job.database",
        }
    }
}

pub struct Search {
    pub(crate) projects: Arc<dyn ProjectStore>,
    pub(crate) jobs: Arc<dyn JobStore>,
    pub(crate) index: Arc<dyn SearchIndex>,
    /// The search by meaning's vectors, a file of their own; none where it is not offered.
    pub(crate) vectors: Option<Arc<dyn VectorIndex>>,
    pub(crate) memory: meaning::Memory,
}

impl Search {
    /// The project and job stores are usually one database; the index is a file of its own.
    pub fn new(
        projects: Arc<dyn ProjectStore>,
        jobs: Arc<dyn JobStore>,
        index: Arc<dyn SearchIndex>,
    ) -> Self {
        Self {
            projects,
            jobs,
            index,
            vectors: None,
            memory: meaning::Memory::default(),
        }
    }

    /// With the search by meaning, its vectors kept in `vectors`.
    pub fn with_vectors(mut self, vectors: Arc<dyn VectorIndex>) -> Self {
        self.vectors = Some(vectors);
        self
    }

    /// Forgets the passages and chunks of a deleted job.
    pub fn forget_job(&self, job: JobId) -> Result<(), SearchError> {
        if let Some(vectors) = &self.vectors {
            vectors.forget_job(job)?;
        }
        Ok(self.index.forget_job(job)?)
    }

    /// Forgets the vectors made of a picture or a recording itself whose document is no longer
    /// in the store: deleted, merged into another, or gone with its project. No job holds them,
    /// so none takes them with it. How many documents' were forgotten.
    pub fn forget_deleted_documents(&self) -> Result<u32, SearchError> {
        let Some(vectors) = &self.vectors else {
            return Ok(0);
        };
        let mut forgotten = 0;
        for document in vectors.media_documents()? {
            if matches!(self.projects.document(document), Err(StoreError::NotFound)) {
                vectors.remove_media_document(document)?;
                forgotten += 1;
            }
        }
        Ok(forgotten)
    }

    /// The documents of `project`, for media preparation and space management (#475).
    pub fn project_documents(
        &self,
        project: ProjectId,
    ) -> Result<Vec<kalamu_core::Document>, SearchError> {
        self.projects.documents(project).map_err(SearchError::Jobs)
    }

    /// The models whose vectors the index holds for the project's documents, with their size.
    pub fn meaning_spaces(&self, project: ProjectId) -> Result<Vec<SpaceSize>, SearchError> {
        let jobs = self.project_jobs(project)?;
        Ok(self.vector_index()?.spaces(&jobs)?)
    }

    /// Removes the vectors `space`'s model made of the project's documents.
    pub fn remove_meaning_space(
        &self,
        project: ProjectId,
        space: &EmbeddingSpace,
    ) -> Result<(), SearchError> {
        let jobs = self.project_jobs(project)?;
        Ok(self.vector_index()?.remove_space(space, &jobs)?)
    }

    /// Forgets the passages of every job no longer in the store, and the vectors of every
    /// document no longer there: those deleted while the index could not be told. How many jobs'
    /// were forgotten.
    pub fn prune(&self) -> Result<u32, SearchError> {
        let mut forgotten = 0;
        for job in self.index.indexed_jobs()? {
            if matches!(self.jobs.job(job), Err(StoreError::NotFound)) {
                self.index.forget_job(job)?;
                forgotten += 1;
            }
        }
        if let Some(vectors) = &self.vectors {
            for job in vectors.indexed_jobs()? {
                if matches!(self.jobs.job(job), Err(StoreError::NotFound)) {
                    vectors.forget_job(job)?;
                }
            }
        }
        self.forget_deleted_documents()?;
        Ok(forgotten)
    }

    /// Empties the index; the next search makes again what it needs from the store.
    pub fn rebuild(&self) -> Result<(), SearchError> {
        Ok(self.index.clear()?)
    }

    /// The project, or [`SearchError::NotFound`].
    pub(crate) fn check_project(&self, project: ProjectId) -> Result<(), SearchError> {
        match self.projects.project(project) {
            Ok(_) => Ok(()),
            Err(StoreError::NotFound) => Err(SearchError::NotFound),
            Err(e) => Err(e.into()),
        }
    }

    /// The project's documents that are looked through: every one, or those in `collection`,
    /// with `tag`, or both.
    pub(crate) fn documents_in(
        &self,
        project: ProjectId,
        collection: Option<CollectionId>,
        tag: Option<&str>,
    ) -> Result<Vec<Document>, SearchError> {
        let mut documents = self.projects.documents(project)?;
        if let Some(collection) = collection {
            let members = Memberships::new(&self.projects.members(project)?);
            documents.retain(|d| members.holds(collection, d.id));
        }
        if let Some(tag) = tag {
            documents.retain(|d| d.has_tag(tag));
        }
        Ok(documents)
    }
}

#[cfg(test)]
mod tests;
