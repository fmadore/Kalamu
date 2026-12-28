//! A project's documents, or those of one of its collections, with what was read and decided of
//! them, read once from the stores as they stand: what a reviewed selection ([`crate::handed`])
//! and the comparison table ([`crate::matrix`]) are both worked out from.

use std::collections::{HashMap, HashSet};

use kalamu_core::{
    CollectionId, DecidedBy, Document, DocumentId, DocumentLink, HandoffCollection, InputKind,
    JobId, Memberships, Memo, MemoId, Pick, Project, ProjectError, ProjectId, Setup, SetupId,
    StoreError, TEXT_TASKS, TagDecision, TextOf, TiedResult, TiedResults,
};

use crate::answered::{LoadedJob, LoadedJobs};
use crate::sorted::given_by;
use crate::views::{Loaded, Wanted};
use crate::{DecisionWords, Projects, decision_of, missing};

/// A decision and whose it is; nobody's for two that contradict each other.
pub type Decision = (TagDecision, Option<DecidedBy>);

pub(crate) struct Gathered {
    pub(crate) project: Project,
    pub(crate) collection: Option<HandoffCollection>,
    /// In the project's order.
    pub(crate) documents: Vec<Document>,
    /// Every tie of the project's documents, those of the collection or not.
    pub(crate) links: Vec<DocumentLink>,
    /// The results of the documents taken.
    pub(crate) tied: TiedResults,
    pub(crate) jobs: LoadedJobs,
    /// What quick decisions applied at a threshold recorded, the oldest first.
    pub(crate) records: Vec<Memo>,
}

impl Projects {
    /// The documents of `project`, or of `collection` alone. With `answers`, the pieces of the
    /// analyses that asked a choice are read too.
    pub(crate) fn gathered(
        &self,
        project: ProjectId,
        collection: Option<CollectionId>,
        answers: bool,
    ) -> Result<Gathered, ProjectError> {
        let named = self.store.project(project).map_err(missing)?;
        let collection = collection
            .map(|id| self.collection(project, id))
            .transpose()?
            .map(|c| HandoffCollection {
                id: c.id,
                name: c.name,
            });
        let mut documents = self.store.documents(project)?;
        if let Some(chosen) = &collection {
            let members = Memberships::new(&self.store.members(project)?);
            documents.retain(|d| members.holds(chosen.id, d.id));
        }
        let links = self.store.links(project)?;
        let preferred = self.store.preferred(project)?;
        let Loaded { jobs } = Loaded::read(self, &links, Wanted::Project { answers })?;
        let here: HashSet<DocumentId> = documents.iter().map(|d| d.id).collect();
        let tied = TiedResults::read(
            &links,
            &preferred,
            |d| here.contains(&d),
            |id| {
                jobs.get(&id)
                    .map(|read| read.job.clone())
                    .ok_or(StoreError::NotFound)
            },
        )?;
        Ok(Gathered {
            project: named,
            collection,
            documents,
            links,
            tied,
            jobs,
            records: self.sort_records(project)?,
        })
    }
}

impl Gathered {
    /// The decision each document carries and whose it is, and the memos of the quick decisions
    /// that gave some of them.
    pub(crate) fn decisions(
        &self,
        words: &DecisionWords,
    ) -> (HashMap<DocumentId, Decision>, HashSet<MemoId>) {
        let given = given_by(&self.records);
        let mut named = HashSet::new();
        let decided = self
            .documents
            .iter()
            .filter_map(|document| {
                let decision = decision_of(&document.tags, words)?;
                let by = match (decision, given.get(&document.id)) {
                    (TagDecision::Both, _) => None,
                    (now, Some((memo_id, Some(then)))) if now == *then => {
                        named.insert(*memo_id);
                        Some(DecidedBy::Sort { memo_id: *memo_id })
                    }
                    _ => Some(DecidedBy::Hand),
                };
                Some((document.id, (decision, by)))
            })
            .collect();
        (decided, named)
    }

    /// The jobs that read the project's documents, the newest first.
    pub(crate) fn newest_first(&self) -> Vec<&LoadedJob> {
        let mut jobs: Vec<&LoadedJob> = self.jobs.values().collect();
        jobs.sort_by_key(|read| std::cmp::Reverse((read.job.created_at, read.job.id)));
        jobs
    }

    pub(crate) fn setup(&self, job: JobId, setup: SetupId) -> Option<&Setup> {
        self.jobs
            .get(&job)?
            .job
            .setups
            .iter()
            .find(|s| s.id == setup)
    }

    /// Whether a result holds anything read.
    pub(crate) fn read(&self, result: &TiedResult) -> bool {
        self.jobs.get(&result.job_id).is_some_and(|read| {
            read.counts
                .get(&(result.setup_id, result.source_id))
                .is_some_and(|c| c.finished > 0)
        })
    }

    /// What a document's words are read in now, whatever reads them.
    pub(crate) fn text_now(&self, document: &Document) -> TextOf {
        match self
            .tied
            .text_of(document.id, &TEXT_TASKS, |r| self.read(r))
        {
            Pick::One(r) => TextOf::Result {
                job_id: r.job_id,
                setup_id: r.setup_id,
                source_id: r.source_id,
            },
            Pick::Several => TextOf::Undecided,
            Pick::Nothing if document.source.kind == InputKind::Text => {
                TextOf::Own(Box::new(document.source.clone()))
            }
            Pick::Nothing => TextOf::Nothing,
        }
    }
}
