//! The selections already handed on: written with the ties of the job each was made into, read
//! back, and found again for the next one to be compared with.

use kalamu_core::handoff::Earlier;
use kalamu_core::{
    CollectionId, DocumentLink, Handoff, HandoffId, HandoffReads, HandoffSummary, JobId, Outcome,
    ProjectError, ProjectId, Timestamp,
};

use crate::{Projects, missing};

impl Projects {
    /// Records a selection handed on to a job, with the job's sources tied to the documents
    /// they were made of, both or neither.
    pub fn put_handoff(&self, handoff: &Handoff) -> Result<(), ProjectError> {
        let now = Timestamp::now();
        let links: Vec<DocumentLink> = handoff
            .documents
            .iter()
            .filter_map(|d| match &d.outcome {
                Outcome::Reads { source_id, .. } => Some(DocumentLink {
                    document_id: d.document_id,
                    job_id: handoff.job_id,
                    source_id: *source_id,
                    linked_at: now,
                }),
                _ => None,
            })
            .collect();
        self.store.put_handoff(handoff, &links)?;
        self.touch(handoff.project_id)
    }

    /// The selections of a project handed on, the newest first, without their documents.
    pub fn handoffs(&self, project: ProjectId) -> Result<Vec<HandoffSummary>, ProjectError> {
        self.store.project(project).map_err(missing)?;
        Ok(self.store.handoffs(project)?)
    }

    /// One of them, whole.
    pub fn handoff(&self, id: HandoffId) -> Result<Handoff, ProjectError> {
        self.store.handoff(id).map_err(missing)
    }

    /// The selection a job was made from, if it was made from one.
    pub fn handoff_of_job(&self, job: JobId) -> Result<Option<HandoffSummary>, ProjectError> {
        Ok(self.store.handoff_of_job(job)?)
    }

    /// What the same saved pipeline was given before of these documents, from the same project or
    /// collection, reading the same thing of each: the last selection of every document kept,
    /// and those of documents named one by one since.
    pub fn handed_before(
        &self,
        project: ProjectId,
        collection: Option<CollectionId>,
        pipeline: &str,
        reads: HandoffReads,
    ) -> Result<Option<Earlier>, ProjectError> {
        let mut runs: Vec<HandoffId> = Vec::new();
        for h in self.store.handoffs(project)? {
            if h.pipeline_id == pipeline
                && h.reads == reads
                && h.collection.as_ref().map(|c| c.id) == collection
            {
                runs.push(h.id);
                if !h.named {
                    break;
                }
            }
        }
        let Some(last) = runs.pop() else {
            return Ok(None);
        };
        Ok(Some(Earlier {
            last: self.handoff(last)?,
            named: runs
                .into_iter()
                .map(|id| self.handoff(id))
                .collect::<Result<_, _>>()?,
        }))
    }
}
