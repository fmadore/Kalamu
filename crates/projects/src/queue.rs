//! Which results the review queue reads (#85): the documents in scope, and for each, the result
//! the researcher preferred for its task or, where none is preferred, every result they have
//! not set aside. A document read by several set-ups stays one document; its alternatives are
//! listed, so the researcher sees what the queue reads and can narrow it. What is set aside is
//! kept with the project for each scope, as the sample is, so the same results are read after
//! a restart and the sample, drawn from what the queue reads, comes back the same.

use std::collections::HashSet;

use kalamu_core::{
    CollectionId, DocumentId, JobId, KeptAside, Memberships, ProjectError, ProjectId, ReviewScope,
    ReviewTarget, SampleSpec, SetupId, SourceId, Task, TiedResults, Timestamp,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{Projects, missing};

/// The documents a queue covers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum QueueSelection {
    Project,
    Collection { id: CollectionId },
    Documents { ids: Vec<DocumentId> },
}

impl QueueSelection {
    /// The key a scope's sample is kept under: `project`, `collection:<id>`, or for documents
    /// chosen, `documents:` and the SHA-256 of their sorted ids, so choosing the same documents
    /// again finds the same sample.
    pub fn key(&self) -> String {
        match self {
            Self::Project => "project".into(),
            Self::Collection { id } => format!("collection:{id}"),
            Self::Documents { ids } => {
                let mut ids: Vec<String> = ids.iter().map(ToString::to_string).collect();
                ids.sort();
                ids.dedup();
                let digest = kalamu_core::fingerprint::sha256_hex(ids.join(",").as_bytes());
                format!("documents:{digest}")
            }
        }
    }
}

/// An item of the review queue, as the researcher keeps it aside or puts it back: a piece of a
/// result, or with no index the result as a whole.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct QueueItemKey {
    pub job_id: JobId,
    pub setup_id: SetupId,
    pub source_id: SourceId,
    pub index: Option<u32>,
}

/// A result, named by its job and set-up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ResultKey {
    pub job_id: JobId,
    pub setup_id: SetupId,
}

/// A set-up of a job that reads documents with no preferred result for its task: the queue
/// reads it unless the researcher sets it aside (`included` false).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ResultChoice {
    pub key: ResultKey,
    pub job_name: String,
    pub task: Task,
    pub setup_label: String,
    pub model: String,
    /// Documents in scope it read that have no preferred result.
    pub documents: u32,
    pub included: bool,
}

/// What the queue reads, with the choices that shaped it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct QueuePlan {
    pub scope: ReviewScope,
    /// Results that stand for documents without a preferred one, newest job first.
    pub choices: Vec<ResultChoice>,
    /// Documents and tasks read through the researcher's preferred result.
    pub preferred: u32,
}

impl Projects {
    /// The results a review queue over `selection` reads: for each document and task, the
    /// preferred result where the researcher chose one (never set aside), else every result not
    /// set aside from this scope.
    pub fn queue_plan(
        &self,
        project: ProjectId,
        selection: &QueueSelection,
    ) -> Result<QueuePlan, ProjectError> {
        self.store.project(project).map_err(missing)?;
        let all = self.store.documents(project)?;
        let documents: Vec<_> = match selection {
            QueueSelection::Project => all,
            QueueSelection::Collection { id } => {
                self.collection(project, *id)?;
                let members = Memberships::new(&self.store.members(project)?);
                all.into_iter()
                    .filter(|d| members.holds(*id, d.id))
                    .collect()
            }
            QueueSelection::Documents { ids } => {
                let held: HashSet<DocumentId> = all.iter().map(|d| d.id).collect();
                if let Some(stray) = ids.iter().find(|id| !held.contains(id)) {
                    self.document_in(project, *stray)?;
                }
                let ids: HashSet<&DocumentId> = ids.iter().collect();
                all.into_iter().filter(|d| ids.contains(&d.id)).collect()
            }
        };
        let in_scope: HashSet<DocumentId> = documents.iter().map(|d| d.id).collect();
        let tied = TiedResults::read(
            &self.store.links(project)?,
            &self.store.preferred(project)?,
            |d| in_scope.contains(&d),
            |id| self.jobs.job(id),
        )?;
        let excluded: HashSet<ResultKey> = self
            .store
            .results_set_aside(project, &selection.key())?
            .into_iter()
            .map(|(job_id, setup_id)| ResultKey { job_id, setup_id })
            .collect();

        let mut targets = Vec::new();
        let mut choices: Vec<ResultChoice> = Vec::new();
        let mut through_preferred: HashSet<(DocumentId, Task)> = HashSet::new();
        for document in &documents {
            for task in tied.tasks(document.id) {
                // Quick decisions have no text to correct or mark reviewed; their files are sorted
                // and checked in the job's own *Sort and decide* view.
                if task == Task::QuickDecision {
                    continue;
                }
                // The preferred result, while its job and set-up still exist.
                if let Some(chosen) = tied.preferred(document.id, task) {
                    through_preferred.insert((document.id, task));
                    targets.push(ReviewTarget {
                        document_id: document.id,
                        document: document.title.clone(),
                        job_id: chosen.job_id,
                        source_id: chosen.source_id,
                        setup_id: chosen.setup_id,
                        preferred: true,
                    });
                    continue;
                }
                let mut alternatives: Vec<_> = tied
                    .of(document.id, task)
                    .filter_map(|r| Some((r, tied.job(r.job_id)?)))
                    .collect();
                alternatives.sort_by_key(|(_, job)| std::cmp::Reverse(job.created_at));
                for (result, job) in alternatives {
                    let Some(setup) = job.setup(result.setup_id) else {
                        continue;
                    };
                    let key = ResultKey {
                        job_id: job.id,
                        setup_id: setup.id,
                    };
                    let included = !excluded.contains(&key);
                    match choices.iter_mut().find(|c| c.key == key) {
                        Some(choice) => choice.documents += 1,
                        None => choices.push(ResultChoice {
                            key,
                            job_name: job.name.clone(),
                            task: job.task,
                            setup_label: setup.label.clone(),
                            model: setup.model.clone(),
                            documents: 1,
                            included,
                        }),
                    }
                    if included {
                        targets.push(ReviewTarget {
                            document_id: document.id,
                            document: document.title.clone(),
                            job_id: job.id,
                            source_id: result.source_id,
                            setup_id: setup.id,
                            preferred: false,
                        });
                    }
                }
            }
        }
        choices.sort_by_key(|c| {
            let job = tied.job(c.key.job_id);
            let created = job.map(|j| j.created_at);
            let order = job.and_then(|j| j.setups.iter().position(|s| s.id == c.key.setup_id));
            (std::cmp::Reverse(created), order)
        });
        Ok(QueuePlan {
            scope: ReviewScope {
                documents: documents.len() as u32,
                targets,
                sample: self.store.review_sample(project, &selection.key())?,
                kept: self.store.kept_aside(project)?,
            },
            choices,
            preferred: through_preferred.len() as u32,
        })
    }
}

impl Projects {
    /// Draws a new random sample of the pages the queue over `selection` does not flag: `size`
    /// pages, with `seed` (six digits at most, as typed from a manifest or an article) or a new
    /// one. It is kept with the project until drawn again or removed, so the same pages come
    /// back after a restart.
    pub fn draw_sample(
        &self,
        project: ProjectId,
        selection: &QueueSelection,
        size: u32,
        seed: Option<u32>,
    ) -> Result<SampleSpec, ProjectError> {
        self.check_selection(project, selection)?;
        if seed.is_some_and(|s| s > kalamu_core::MAX_SEED) {
            return Err(ProjectError::Seed);
        }
        let sample = SampleSpec::new(size, seed, Timestamp::now());
        self.store
            .set_review_sample(project, &selection.key(), Some(&sample))?;
        Ok(sample)
    }

    /// Removes the sample of the queue over `selection`.
    pub fn clear_sample(
        &self,
        project: ProjectId,
        selection: &QueueSelection,
    ) -> Result<(), ProjectError> {
        self.check_selection(project, selection)?;
        Ok(self
            .store
            .set_review_sample(project, &selection.key(), None)?)
    }

    /// Sets a result aside from the queue over `selection`, or with `aside` false brings it back.
    /// Kept with the project for that scope; a preferred result is read whatever is set aside.
    pub fn set_result_aside(
        &self,
        project: ProjectId,
        selection: &QueueSelection,
        result: ResultKey,
        aside: bool,
    ) -> Result<(), ProjectError> {
        self.check_selection(project, selection)?;
        if aside {
            self.jobs.job(result.job_id).map_err(missing)?;
        }
        self.store.set_result_aside(
            project,
            &selection.key(),
            (result.job_id, result.setup_id),
            aside.then(Timestamp::now),
        )?;
        Ok(())
    }

    /// Keeps an item of the queue aside with a note, for the answer it holds (`revision`); with
    /// `None`, puts it back among the others. The answers are not touched.
    pub fn keep_aside(
        &self,
        project: ProjectId,
        item: &QueueItemKey,
        revision: Option<String>,
        note: Option<&str>,
    ) -> Result<(), ProjectError> {
        self.store.project(project).map_err(missing)?;
        match note {
            Some(note) => self.store.put_kept_aside(
                project,
                &KeptAside {
                    job_id: item.job_id,
                    setup_id: item.setup_id,
                    source_id: item.source_id,
                    index: item.index,
                    revision,
                    note: note.trim().to_string(),
                    kept_at: Timestamp::now(),
                },
            )?,
            None => self.store.remove_kept_aside(
                project,
                item.job_id,
                item.setup_id,
                item.source_id,
                item.index,
            )?,
        }
        Ok(())
    }

    /// The project exists, and so do the collection or documents chosen.
    fn check_selection(
        &self,
        project: ProjectId,
        selection: &QueueSelection,
    ) -> Result<(), ProjectError> {
        self.store.project(project).map_err(missing)?;
        match selection {
            QueueSelection::Project => {}
            QueueSelection::Collection { id } => {
                self.collection(project, *id)?;
            }
            QueueSelection::Documents { ids } => {
                for id in ids {
                    self.document_in(project, *id)?;
                }
            }
        }
        Ok(())
    }
}
