//! Project workspaces: a researcher's documents, grouped in collections, with every result read
//! from each, whatever job produced it.
//!
//! This crate holds the rules; the store keeps the rows ([`ProjectStore`]) and the jobs stay in
//! the job store, read here, never changed. Organising never calls a model and never touches a
//! file or a result: adding a document references the file where it lies, a collection is a
//! set of links, and a job is tied to a document by an explicit link that a researcher can
//! review. A job keeps the sources it was started with, so a later change to a collection does
//! not rewrite a past run or start new work.

use std::sync::Arc;

use kalamu_core::{
    Collection, CollectionId, JobStore, Project, ProjectError, ProjectId, ProjectStore, StoreError,
    Timestamp,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

mod answered;
mod attach;
mod decided;
mod described;
mod documents;
mod filled;
mod gathered;
mod handed;
mod kept;
mod manifest;
mod matrix;
mod memos;
mod new_files;
mod originals;
mod profiled;
mod qda;
mod queue;
mod resulted;
mod sorted;
mod tabled;
mod texts;
mod themes;
mod timeline;
mod titles;
mod views;

pub use answered::{ChoiceAnswers, DocumentAnswer};
pub use attach::{AttachChoice, SourceMatch};
pub use decided::{
    Decide, Decided, DecisionWords, TagChange, decision_of, decision_tags, decision_tags_of,
};
pub use described::{Described, TagRenamed, described};
pub use filled::{Fill, Filled, Planned, PlannedPart, TitleChange};
pub use gathered::Decision;
pub use handed::{Answered, DecisionsSaid, QuestionAsked, ReadIn, Reviewed, SelectionManifest};
pub use kalamu_core::{DescribedBy, TagDecision, TextOf};
pub use manifest::{ManifestRow, ReviewManifest, SetAsideRow};
pub use matrix::{
    AnswerMatrix, MatrixAnalysis, MatrixAnswer, MatrixAsk, MatrixCell, MatrixColumn, MatrixColumns,
    MatrixCounts, MatrixDecision, MatrixDecisions, MatrixFilter, MatrixKind, MatrixOrder,
    MatrixPage, MatrixReading, MatrixRow, MatrixSource, MatrixState, MatrixValue, MatrixVersion,
};
pub use memos::memos_markdown;
pub use new_files::FolderAsk;
pub use profiled::ProfiledOf;
pub use queue::{QueueItemKey, QueuePlan, QueueSelection, ResultChoice, ResultKey};
pub use resulted::AnswerField;
pub use sorted::{FilePlaced, RecordedQuestion, SortApplied, SortRecord};
pub use tabled::{Analysed, AnalysedDocument};
pub use texts::{DocumentText, SelectionComparison};
pub use themes::{
    ThemeCell, ThemeMatrix, ThemeMatrixDocument, ThemeOrigin, ThemeQuotation, ThemeRow,
    theme_matrix_table, theme_quotations_table,
};
pub use timeline::{
    MAX_GROUPS, Timeline, TimelineBar, TimelineDocument, TimelineGroup, TimelineSeries,
};
pub use titles::file_title;
pub use views::{
    CollectionView, DocumentBrief, DocumentDetail, DocumentResult, DocumentRow, ProjectOutline,
    ProjectView, TagView, TaskBrief,
};

/// A project as the list of projects shows it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProjectSummary {
    pub project: Project,
    pub documents: u32,
    pub collections: u32,
    /// Jobs that read at least one of its documents.
    pub jobs: u32,
}

#[derive(Clone)]
pub struct Projects {
    pub(crate) store: Arc<dyn ProjectStore>,
    pub(crate) jobs: Arc<dyn JobStore>,
}

/// A store's "not found" as the project's own.
pub(crate) fn missing(e: StoreError) -> ProjectError {
    match e {
        StoreError::NotFound => ProjectError::NotFound,
        other => ProjectError::Store(other),
    }
}

/// A name with its spaces trimmed, refused when nothing is left.
fn named(name: &str) -> Result<String, ProjectError> {
    let name = name.trim();
    if name.is_empty() {
        Err(ProjectError::NoName)
    } else {
        Ok(name.to_string())
    }
}

impl Projects {
    /// `store` and `jobs` are usually the same database.
    pub fn new(store: Arc<dyn ProjectStore>, jobs: Arc<dyn JobStore>) -> Self {
        Self { store, jobs }
    }

    pub fn list(&self) -> Result<Vec<ProjectSummary>, ProjectError> {
        let held = self.store.project_counts()?;
        let projects = self.store.projects()?.into_iter();
        Ok(projects
            .map(|project| {
                let counts = held.get(&project.id).copied().unwrap_or_default();
                ProjectSummary {
                    documents: counts.documents,
                    collections: counts.collections,
                    jobs: counts.jobs,
                    project,
                }
            })
            .collect())
    }

    pub fn create(&self, name: &str, description: &str) -> Result<Project, ProjectError> {
        let now = Timestamp::now();
        let project = Project {
            id: ProjectId::new(),
            name: named(name)?,
            description: description.trim().to_string(),
            archived: false,
            source_defaults: Default::default(),
            kept_here: None,
            created_at: now,
            updated_at: now,
        };
        self.store.put_project(&project)?;
        Ok(project)
    }

    /// Renames and describes a project.
    pub fn update(
        &self,
        id: ProjectId,
        name: &str,
        description: &str,
    ) -> Result<Project, ProjectError> {
        let mut project = self.store.project(id).map_err(missing)?;
        project.name = named(name)?;
        project.description = description.trim().to_string();
        project.updated_at = Timestamp::now();
        self.store.put_project(&project)?;
        Ok(project)
    }

    /// Puts a project away, or brings it back; nothing in it changes.
    pub fn set_archived(&self, id: ProjectId, archived: bool) -> Result<Project, ProjectError> {
        let mut project = self.store.project(id).map_err(missing)?;
        project.archived = archived;
        project.updated_at = Timestamp::now();
        self.store.put_project(&project)?;
        Ok(project)
    }

    /// Deletes the project and how it organised its documents; the jobs, their results and the
    /// files stay.
    pub fn delete(&self, id: ProjectId) -> Result<(), ProjectError> {
        self.store.delete_project(id).map_err(missing)
    }

    pub fn create_collection(
        &self,
        project: ProjectId,
        name: &str,
    ) -> Result<Collection, ProjectError> {
        self.store.project(project).map_err(missing)?;
        let collection = Collection {
            id: CollectionId::new(),
            project_id: project,
            name: named(name)?,
            created_at: Timestamp::now(),
        };
        self.store.put_collection(&collection)?;
        self.touch(project)?;
        Ok(collection)
    }

    pub fn rename_collection(
        &self,
        project: ProjectId,
        id: CollectionId,
        name: &str,
    ) -> Result<(), ProjectError> {
        let mut collection = self.collection(project, id)?;
        collection.name = named(name)?;
        self.store.put_collection(&collection)?;
        self.touch(project)
    }

    /// Deletes a collection; its documents stay in the project.
    pub fn delete_collection(
        &self,
        project: ProjectId,
        id: CollectionId,
    ) -> Result<(), ProjectError> {
        self.collection(project, id)?;
        self.store.delete_collection(id)?;
        self.touch(project)
    }

    /// One of the project's collections.
    pub(crate) fn collection(
        &self,
        project: ProjectId,
        id: CollectionId,
    ) -> Result<Collection, ProjectError> {
        self.store
            .collections(project)?
            .into_iter()
            .find(|c| c.id == id)
            .ok_or_else(|| ProjectError::Elsewhere("The collection".into()))
    }

    /// Marks the project as just changed, so the list shows it first.
    pub(crate) fn touch(&self, id: ProjectId) -> Result<(), ProjectError> {
        let mut project = self.store.project(id).map_err(missing)?;
        project.updated_at = Timestamp::now();
        self.store.put_project(&project)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
