//! A whole project read for its REFI-QDA export ([`ProjectQdaInput`]): each document with its
//! description, collections and tags, the analysis its Case × Theme column chose, or else the
//! result its text is read from, and the project's memos. The engine writes the exchange from
//! it; nothing here reads a result's content or calls a model.

use std::collections::{BTreeMap, HashMap};

use kalamu_core::qda::{ProjectQdaDoc, ProjectQdaInput};
use kalamu_core::{DocumentId, ProjectError, ProjectId};

use crate::{Projects, TextOf};

impl Projects {
    /// The project `project` as its whole-project export reads it, `labels` the dictionary's
    /// preferred labels keyed by `(field, spelling)`, written as the codes. Documents in the
    /// project's order.
    pub fn qda_input(
        &self,
        project: ProjectId,
        labels: BTreeMap<(String, String), String>,
    ) -> Result<ProjectQdaInput, ProjectError> {
        let view = self.view(project)?;
        // The analysis each document's column chose, spellings as the analysis wrote them.
        let matrix = self.theme_matrix(project, &BTreeMap::new())?;
        let collection_names: HashMap<_, _> = view
            .collections
            .iter()
            .map(|c| (c.collection.id, c.collection.name.clone()))
            .collect();
        let ids: Vec<DocumentId> = view.documents.iter().map(|d| d.document.id).collect();
        let texts: HashMap<_, _> = self
            .document_texts(project, &ids)?
            .into_iter()
            .map(|t| (t.document, t.text))
            .collect();
        let analyses: HashMap<_, _> = matrix
            .documents
            .into_iter()
            .filter_map(|d| match (d.job_id, d.setup_id, d.source_id) {
                (Some(job), Some(setup), Some(source)) => Some((d.id, (job, setup, source))),
                _ => None,
            })
            .collect();

        let documents = view
            .documents
            .into_iter()
            .map(|row| {
                let doc = row.document;
                let fallback_text_source = match texts.get(&doc.id) {
                    Some(TextOf::Result {
                        job_id,
                        setup_id,
                        source_id,
                    }) => Some((*job_id, *setup_id, *source_id)),
                    _ => None,
                };
                ProjectQdaDoc {
                    analysis: analyses.get(&doc.id).copied(),
                    fallback_text_source,
                    collections: row
                        .collections
                        .iter()
                        .filter_map(|id| collection_names.get(id).cloned())
                        .collect(),
                    title: doc.title,
                    metadata: doc.source_description,
                    tags: doc.tags,
                }
            })
            .collect();
        Ok(ProjectQdaInput {
            name: view.project.name,
            documents,
            memos: self.memos(project, None)?,
            labels,
        })
    }
}
