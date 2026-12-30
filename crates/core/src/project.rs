//! Project workspaces: a researcher's documents, grouped in collections, with every result
//! read from each, whatever job produced it.
//!
//! A document is a research item, not a file: two files with the same bytes are not taken for
//! the same item unless the researcher says so, and a document is tied to the jobs that read
//! it by explicit links. Organising (collections, titles, links) never calls a model and never
//! touches the files or the results; a job keeps the sources it was started with, so later
//! changes to a collection leave past runs as they were.

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};
use thiserror::Error;
use ts_rs::TS;

use crate::new_files::{FolderFile, ProjectFolder};
use crate::{
    CollectionId, DocumentId, DocumentReference, Handoff, HandoffId, HandoffSummary, JobId,
    KeptAside, Memo, MemoId, ProjectId, ReuseDecision, ReuseDecisionId, SampleSpec, SetupId,
    SourceFile, SourceId, StoreError, Task, Timestamp,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Project {
    pub id: ProjectId,
    pub name: String,
    #[serde(default)]
    pub description: String,
    /// Put away: kept whole, but out of the list of projects until restored.
    #[serde(default)]
    pub archived: bool,
    /// What its documents share in their source's description (the repository, the fonds),
    /// each document's own value taking its place.
    #[serde(default)]
    pub source_defaults: SourceDescription,
    /// Kept on this computer since then (#282): its documents are read only by engines on
    /// this computer, and work that would send them elsewhere is refused. `None` when not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub kept_here: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// A part of a source's description, as an archive, a library or fieldwork records give it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum DescriptionField {
    /// The archive, library or person that holds it.
    Repository,
    /// The fonds or collection within it.
    Fonds,
    Series,
    /// The box, folder or file.
    File,
    /// The call number, shelfmark or reference code.
    Shelfmark,
    /// Who made it: its author, issuer or publisher.
    Creator,
    /// Its date as the description gives it, written as the researcher likes.
    Date,
    /// Where it can be seen online.
    Url,
    /// How to cite it.
    Citation,
    /// Its rights statement or licence.
    Rights,
    /// Interlocutor identifier or pseudonym.
    Interlocutor,
    /// Interlocutor's role, cohort or social position.
    InterlocutorRole,
    /// Fieldwork site or locality.
    Site,
    /// Setting or circumstances of the interview.
    Setting,
    /// Languages spoken during the interview.
    InterviewLanguages,
    /// Interpreter or research assistant present, if any.
    Interpreter,
    /// Consent and access conditions.
    Consent,
    /// Longitudinal interview number (e.g. #1, #2).
    InterviewNumber,
}

impl DescriptionField {
    pub const ARCHIVAL: [Self; 10] = [
        Self::Repository,
        Self::Fonds,
        Self::Series,
        Self::File,
        Self::Shelfmark,
        Self::Creator,
        Self::Date,
        Self::Url,
        Self::Citation,
        Self::Rights,
    ];

    pub const FIELDWORK: [Self; 8] = [
        Self::Interlocutor,
        Self::InterlocutorRole,
        Self::Site,
        Self::Setting,
        Self::InterviewLanguages,
        Self::Interpreter,
        Self::Consent,
        Self::InterviewNumber,
    ];

    pub const ALL: [Self; 18] = [
        Self::Repository,
        Self::Fonds,
        Self::Series,
        Self::File,
        Self::Shelfmark,
        Self::Creator,
        Self::Date,
        Self::Url,
        Self::Citation,
        Self::Rights,
        Self::Interlocutor,
        Self::InterlocutorRole,
        Self::Site,
        Self::Setting,
        Self::InterviewLanguages,
        Self::Interpreter,
        Self::Consent,
        Self::InterviewNumber,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Repository => "repository",
            Self::Fonds => "fonds",
            Self::Series => "series",
            Self::File => "file",
            Self::Shelfmark => "shelfmark",
            Self::Creator => "creator",
            Self::Date => "date",
            Self::Url => "url",
            Self::Citation => "citation",
            Self::Rights => "rights",
            Self::Interlocutor => "interlocutor",
            Self::InterlocutorRole => "interlocutor_role",
            Self::Site => "site",
            Self::Setting => "setting",
            Self::InterviewLanguages => "interview_languages",
            Self::Interpreter => "interpreter",
            Self::Consent => "consent",
            Self::InterviewNumber => "interview_number",
        }
    }
}

/// Where a part of a document's description comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum DescribedBy {
    /// The document's own description.
    Document,
    /// The project's, shared by its documents.
    Project,
}

impl DescribedBy {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Document => "document",
            Self::Project => "project",
        }
    }
}

/// What the researcher says of a source, part by part. Supplied, never read or guessed by a
/// model, and kept apart from every result, which never changes it.
pub type SourceDescription = BTreeMap<DescriptionField, String>;

/// A description with each value's spaces trimmed (line breaks kept inside), and the parts left
/// empty dropped.
pub fn cleaned(description: SourceDescription) -> SourceDescription {
    description
        .into_iter()
        .filter_map(|(field, value)| {
            let value = value
                .lines()
                .map(str::trim_end)
                .collect::<Vec<_>>()
                .join(
                    "
",
                )
                .trim()
                .to_string();
            (!value.is_empty()).then_some((field, value))
        })
        .collect()
}

/// A flat grouping of documents; a document can be in several.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Collection {
    pub id: CollectionId,
    pub project_id: ProjectId,
    pub name: String,
    pub created_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Document {
    pub id: DocumentId,
    pub project_id: ProjectId,
    /// The researcher's name for it; the file's name until changed.
    pub title: String,
    /// The original, referenced where it lies on the PC: a project never moves or copies it.
    pub source: SourceFile,
    pub created_at: Timestamp,
    /// The researcher's labels, filters beside the collections; spelled as first given.
    #[serde(default)]
    pub tags: Vec<String>,
    /// The researcher's description of its source; a part left out takes the project's.
    #[serde(default)]
    pub source_description: SourceDescription,
    /// What it is in the researcher's library, kept whole from a bibliography file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub reference: Option<DocumentReference>,
}

impl Document {
    /// Adds a tag, unless it holds one that differs only in capitals. Returns whether it changed.
    pub fn tag(&mut self, tag: &str) -> bool {
        if self.has_tag(tag) {
            return false;
        }
        self.tags.push(tag.to_string());
        self.tags.sort_by_key(|t| (t.to_lowercase(), t.clone()));
        true
    }

    /// Removes a tag, whatever its capitals. Returns whether it changed.
    pub fn untag(&mut self, tag: &str) -> bool {
        let before = self.tags.len();
        self.tags.retain(|t| !same_tag(t, tag));
        self.tags.len() != before
    }

    pub fn has_tag(&self, tag: &str) -> bool {
        self.tags.iter().any(|t| same_tag(t, tag))
    }
}

/// Two tags are one when they differ only in capitals.
pub fn same_tag(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// A tag as typed, its spaces trimmed and runs of spaces made one; `None` when nothing is left.
pub fn tag_name(typed: &str) -> Option<String> {
    let tag = crate::one_line(typed);
    (!tag.is_empty()).then_some(tag)
}

/// A document read by one source of a job: every set-up of that job over that source is a
/// result of the document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DocumentLink {
    pub document_id: DocumentId,
    pub job_id: JobId,
    pub source_id: SourceId,
    pub linked_at: Timestamp,
}

/// The result the researcher prefers for a task among a document's alternatives. Never chosen
/// by the app: a newer run does not replace it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PreferredResult {
    pub document_id: DocumentId,
    pub task: Task,
    pub job_id: JobId,
    pub setup_id: SetupId,
}

/// How much a project holds, as the list of projects says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ProjectCounts {
    pub documents: u32,
    pub collections: u32,
    /// Jobs that read at least one of its documents.
    pub jobs: u32,
}

#[derive(Debug, Error)]
pub enum ProjectError {
    #[error("Project not found")]
    NotFound,
    /// A collection, document or job of another project, or one that no longer exists.
    #[error("{0} does not belong to this project")]
    Elsewhere(String),
    #[error("A project needs a name")]
    NoName,
    #[error("A tag needs a name")]
    NoTag,
    /// A sample's seed longer than six digits.
    #[error("A seed is six digits at most")]
    Seed,
    #[error("Could not write the export: {0}")]
    Export(String),
    #[error(transparent)]
    Store(#[from] StoreError),
}

impl ProjectError {
    /// A stable id the interface translates.
    pub fn code(&self) -> &'static str {
        match self {
            Self::NotFound | Self::Store(StoreError::NotFound) => "project.not_found",
            Self::Elsewhere(_) => "project.elsewhere",
            Self::NoName => "project.no_name",
            Self::NoTag => "project.no_tag",
            Self::Seed => "project.seed",
            Self::Export(_) => "project.export",
            Self::Store(StoreError::Full) => crate::disk::FULL_CODE,
            Self::Store(_) => "job.database",
        }
    }
}

/// Persistence of projects, kept apart from the job store the engine uses: organising work
/// does not run it.
pub trait ProjectStore: Send + Sync {
    fn put_project(&self, project: &Project) -> Result<(), StoreError>;
    fn projects(&self) -> Result<Vec<Project>, StoreError>;
    fn project(&self, id: ProjectId) -> Result<Project, StoreError>;
    /// What each project holds, counted where it is kept: no document is read for it.
    fn project_counts(&self) -> Result<HashMap<ProjectId, ProjectCounts>, StoreError>;
    /// Removes the project with its collections, documents, links and preferences; the jobs
    /// and their results stay.
    fn delete_project(&self, id: ProjectId) -> Result<(), StoreError>;
    /// The texts written of each project's dictionary for a model to propose merges among its
    /// names, each by the SHA-256 of its content, oldest first: what tells whose names a job
    /// that reads one would send.
    fn dictionary_texts(&self) -> Result<Vec<(ProjectId, String)>, StoreError>;

    fn put_collection(&self, collection: &Collection) -> Result<(), StoreError>;
    fn collections(&self, project: ProjectId) -> Result<Vec<Collection>, StoreError>;
    /// Removes the collection and its memberships; its documents stay in the project.
    fn delete_collection(&self, id: CollectionId) -> Result<(), StoreError>;

    fn put_document(&self, document: &Document) -> Result<(), StoreError>;
    /// Writes documents given a decision with the memos that record it, all or none: without
    /// its record, a decision a sort gave would be taken for the researcher's own, and theirs
    /// for a sort's.
    fn put_decided(&self, documents: &[Document], records: &[Memo]) -> Result<(), StoreError>;
    fn documents(&self, project: ProjectId) -> Result<Vec<Document>, StoreError>;
    fn document(&self, id: DocumentId) -> Result<Document, StoreError>;
    /// The documents of a project whose file holds what `sha256` is the hash of.
    fn documents_holding(
        &self,
        project: ProjectId,
        sha256: &str,
    ) -> Result<Vec<Document>, StoreError>;
    /// The tags a project's documents carry, in the documents' order, each as many times as it
    /// is carried.
    fn tags(&self, project: ProjectId) -> Result<Vec<String>, StoreError>;
    /// Removes the document, its memberships, links and preferences; the jobs that read it and
    /// their results stay.
    fn delete_document(&self, id: DocumentId) -> Result<(), StoreError>;

    fn add_member(&self, collection: CollectionId, document: DocumentId) -> Result<(), StoreError>;
    fn remove_member(
        &self,
        collection: CollectionId,
        document: DocumentId,
    ) -> Result<(), StoreError>;
    /// Every `(collection, document)` pair of a project.
    fn members(&self, project: ProjectId) -> Result<Vec<(CollectionId, DocumentId)>, StoreError>;
    /// The collections one document is in.
    fn document_collections(&self, document: DocumentId) -> Result<Vec<CollectionId>, StoreError>;

    fn put_link(&self, link: &DocumentLink) -> Result<(), StoreError>;
    /// Writes what adding files or attaching jobs makes, all or none: new documents, their
    /// places in a collection, and the links of jobs' sources to documents. A folder is never
    /// left added in part, nor a job, or several, attached in part.
    fn attach_documents(
        &self,
        documents: &[Document],
        members: &[(CollectionId, DocumentId)],
        links: &[DocumentLink],
    ) -> Result<(), StoreError>;
    fn remove_link(
        &self,
        document: DocumentId,
        job: JobId,
        source: SourceId,
    ) -> Result<(), StoreError>;
    fn links(&self, project: ProjectId) -> Result<Vec<DocumentLink>, StoreError>;
    /// The links of one document, oldest first.
    fn document_links(&self, document: DocumentId) -> Result<Vec<DocumentLink>, StoreError>;
    /// The links to one source of one job, in every project, oldest first: what each export
    /// of that source names, found without reading every project's links.
    fn links_of(&self, job: JobId, source: SourceId) -> Result<Vec<DocumentLink>, StoreError>;

    /// Sets, or with `None` clears, the preferred result of a task for a document.
    fn set_preferred(
        &self,
        document: DocumentId,
        task: Task,
        choice: Option<(JobId, SetupId)>,
    ) -> Result<(), StoreError>;
    fn preferred(&self, project: ProjectId) -> Result<Vec<PreferredResult>, StoreError>;

    /// Sets, or with `None` clears, the random sample of the review queue over one scope of a
    /// project (`scope` as the projects crate keys a queue's documents).
    fn set_review_sample(
        &self,
        project: ProjectId,
        scope: &str,
        sample: Option<&SampleSpec>,
    ) -> Result<(), StoreError>;
    fn review_sample(
        &self,
        project: ProjectId,
        scope: &str,
    ) -> Result<Option<SampleSpec>, StoreError>;

    /// Keeps an item of the review queue aside with its note, replacing what was kept for the
    /// same item.
    fn put_kept_aside(&self, project: ProjectId, kept: &KeptAside) -> Result<(), StoreError>;
    /// Puts an item back among the others.
    fn remove_kept_aside(
        &self,
        project: ProjectId,
        job: JobId,
        setup: SetupId,
        source: SourceId,
        index: Option<u32>,
    ) -> Result<(), StoreError>;
    fn kept_aside(&self, project: ProjectId) -> Result<Vec<KeptAside>, StoreError>;

    /// Sets a result (a job's set-up) aside from the review queue over one scope of a project,
    /// `aside` saying when; with `None`, brings it back.
    fn set_result_aside(
        &self,
        project: ProjectId,
        scope: &str,
        result: (JobId, SetupId),
        aside: Option<Timestamp>,
    ) -> Result<(), StoreError>;
    /// The results set aside from the review queue over one scope, in the order set aside.
    fn results_set_aside(
        &self,
        project: ProjectId,
        scope: &str,
    ) -> Result<Vec<(JobId, SetupId)>, StoreError>;

    /// The folders the project looks in for what is new, or was asked not to look in, by their
    /// paths ([`crate::new_files`]).
    fn project_folders(&self, project: ProjectId) -> Result<Vec<ProjectFolder>, StoreError>;
    /// The files met in those folders and not held: left out, or read to their fingerprint.
    fn folder_files(&self, project: ProjectId) -> Result<Vec<FolderFile>, StoreError>;
    /// Writes what the researcher asked of a folder, over what was.
    fn put_project_folder(
        &self,
        project: ProjectId,
        folder: &ProjectFolder,
    ) -> Result<(), StoreError>;
    /// Writes what a look found, all or none: the folders it looked through for the first time
    /// and the files it met. What the researcher asked while it looked stands.
    fn note_in_folders(
        &self,
        project: ProjectId,
        folders: &[ProjectFolder],
        files: &[FolderFile],
    ) -> Result<(), StoreError>;

    /// Writes a reviewed selection handed on to a job with the links of the job's sources to
    /// the documents they are, all or none: the record says what the job reads, and the links
    /// are how the project knows it.
    fn put_handoff(&self, handoff: &Handoff, links: &[DocumentLink]) -> Result<(), StoreError>;
    /// The selections of a project handed on, newest first, without their documents.
    fn handoffs(&self, project: ProjectId) -> Result<Vec<HandoffSummary>, StoreError>;
    fn handoff(&self, id: HandoffId) -> Result<Handoff, StoreError>;
    /// The selection a job was made from, if it was made from one.
    fn handoff_of_job(&self, job: JobId) -> Result<Option<HandoffSummary>, StoreError>;

    /// What the researcher said of the passages a project's documents share, in the order
    /// decided.
    fn reuse_decisions(&self, project: ProjectId) -> Result<Vec<ReuseDecision>, StoreError>;
    /// Writes a decision, over the one of the same id.
    fn put_reuse_decision(&self, decision: &ReuseDecision) -> Result<(), StoreError>;
    fn delete_reuse_decision(&self, id: ReuseDecisionId) -> Result<(), StoreError>;

    /// Analytic memos belonging to a project, newest updated first.
    fn memos(&self, project: ProjectId) -> Result<Vec<Memo>, StoreError> {
        let _ = project;
        Ok(Vec::new())
    }
    /// Creates or updates a researcher analytic memo.
    fn put_memo(&self, _memo: &Memo) -> Result<(), StoreError> {
        Ok(())
    }
    /// Deletes an analytic memo by id.
    fn delete_memo(&self, _id: MemoId) -> Result<(), StoreError> {
        Ok(())
    }
}
