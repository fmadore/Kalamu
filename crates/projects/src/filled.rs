//! Descriptions filled from outside Kalamu, many documents at once (#217's references from a
//! bibliography file): what a fill would change, planned for the researcher to see first; the
//! fill written by the same rule; and taken back where it is still as written. A part the
//! document already has is never overwritten, and its title only while it is still the name
//! Kalamu gave it. Knows nothing of where the values came from.

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use kalamu_core::{
    DescriptionField, Document, DocumentId, DocumentReference, ProjectError, ProjectId,
    SourceDescription, StoreError, cleaned,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::Projects;
use crate::documents::default_title;

/// What to fill in one document: description parts, and a title for it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Fill {
    pub document: DocumentId,
    pub description: SourceDescription,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub title: Option<String>,
    /// The reference it is in the researcher's library, kept whole.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub reference: Option<DocumentReference>,
}

/// One part of a fill as it would land.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlannedPart {
    pub field: DescriptionField,
    pub value: String,
    /// The document's own value for the part: kept, the fill's not written.
    pub held: Option<String>,
    /// The project's value the document took until now, which the fill's takes over for it.
    pub shared: Option<String>,
}

impl PlannedPart {
    /// Whether the fill writes this part.
    pub fn writes(&self) -> bool {
        self.held.is_none()
    }
}

/// A document's title changed by a fill, and what it was.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TitleChange {
    pub before: String,
    pub after: String,
}

/// A document's reference kept by a fill, and the one it had.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReferenceChange {
    pub before: Option<DocumentReference>,
    pub after: DocumentReference,
}

/// What a fill would change in one document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Planned {
    pub document: DocumentId,
    /// Each part of the fill, in the description's order, kept ones included.
    pub parts: Vec<PlannedPart>,
    /// The title, when the document still carries the name Kalamu gave it.
    pub title: Option<TitleChange>,
    /// The fill's reference is not the one the document has: it takes its place.
    pub reference: bool,
    /// How many things the fill changes: the parts it writes, the title and the reference.
    pub changes: u32,
}

/// What a fill wrote in one document, to take back.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Filled {
    pub document: DocumentId,
    pub parts: SourceDescription,
    pub title: Option<TitleChange>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub reference: Option<ReferenceChange>,
}

/// The plan of `fill` against a document as it stands and its project's shared parts.
fn plan(document: &Document, defaults: &SourceDescription, fill: &Fill) -> Planned {
    let offered = cleaned(fill.description.clone());
    let parts: Vec<PlannedPart> = DescriptionField::ALL
        .iter()
        .filter_map(|field| {
            let value = offered.get(field)?;
            let held = document.source_description.get(field).cloned();
            Some(PlannedPart {
                field: *field,
                value: value.clone(),
                shared: held
                    .is_none()
                    .then(|| defaults.get(field).cloned())
                    .flatten(),
                held,
            })
        })
        .collect();
    let title = fill
        .title
        .as_deref()
        .map(kalamu_core::one_line)
        .filter(|after| {
            !after.is_empty()
                && *after != document.title
                && document.title == default_title(&document.source)
        })
        .map(|after| TitleChange {
            before: document.title.clone(),
            after,
        });
    let writes = parts.iter().filter(|p| p.writes()).count();
    let reference = fill.reference.is_some() && fill.reference != document.reference;
    let changes = u32::try_from(writes).unwrap_or(u32::MAX)
        + u32::from(title.is_some())
        + u32::from(reference);
    Planned {
        document: document.id,
        parts,
        title,
        reference,
        changes,
    }
}

impl Projects {
    /// A project's documents, in the order they were added.
    pub fn project_documents(&self, project: ProjectId) -> Result<Vec<Document>, ProjectError> {
        self.store.project(project).map_err(crate::missing)?;
        Ok(self.store.documents(project)?)
    }

    /// What these fills would change, each in the order given, nothing written.
    pub fn fill_plan(
        &self,
        project: ProjectId,
        fills: &[Fill],
    ) -> Result<Vec<Planned>, ProjectError> {
        let defaults = self
            .store
            .project(project)
            .map_err(crate::missing)?
            .source_defaults;
        fills
            .iter()
            .map(|fill| {
                Ok(plan(
                    &self.document_in(project, fill.document)?,
                    &defaults,
                    fill,
                ))
            })
            .collect()
    }

    /// Writes these fills by the plan's rule, read again from the documents as they stand now,
    /// all or none: a failure part-way writes nothing, so *Take back* is never left without
    /// the list of what was written. Returns what was written, for the documents changed.
    pub fn fill_descriptions(
        &self,
        project: ProjectId,
        fills: &[Fill],
    ) -> Result<Vec<Filled>, ProjectError> {
        let defaults = self
            .store
            .project(project)
            .map_err(crate::missing)?
            .source_defaults;
        let mut out = Vec::new();
        let mut written: Vec<Document> = Vec::new();
        // Where each document filled is among those written.
        let mut at: HashMap<DocumentId, usize> = HashMap::new();
        for fill in fills {
            // A document filled twice is filled the second time from what the first wrote.
            let mut document = match at.get(&fill.document) {
                Some(at) => written[*at].clone(),
                None => self.document_in(project, fill.document)?,
            };
            let planned = plan(&document, &defaults, fill);
            if planned.changes == 0 {
                continue;
            }
            let mut parts = SourceDescription::new();
            for part in planned.parts.into_iter().filter(PlannedPart::writes) {
                document
                    .source_description
                    .insert(part.field, part.value.clone());
                parts.insert(part.field, part.value);
            }
            if let Some(title) = &planned.title {
                document.title = title.after.clone();
            }
            let reference = fill
                .reference
                .clone()
                .filter(|_| planned.reference)
                .map(|after| ReferenceChange {
                    before: document.reference.replace(after.clone()),
                    after,
                });
            out.push(Filled {
                document: document.id,
                parts,
                title: planned.title,
                reference,
            });
            match at.entry(document.id) {
                Entry::Occupied(at) => written[*at.get()] = document,
                Entry::Vacant(new) => {
                    new.insert(written.len());
                    written.push(document);
                }
            }
        }
        if !out.is_empty() {
            // One transaction, as attaching jobs writes its documents.
            self.store.attach_documents(&written, &[], &[])?;
            self.touch(project)?;
        }
        Ok(out)
    }

    /// Takes back what fills wrote, part by part and the title, only where each is still what
    /// was written, so a change made since is kept. A document removed since is passed over.
    /// Returns how many documents changed.
    pub fn unfill_descriptions(
        &self,
        project: ProjectId,
        filled: &[Filled],
    ) -> Result<u32, ProjectError> {
        let mut changed = 0;
        for fill in filled {
            let mut document = match self.document_in(project, fill.document) {
                Ok(document) => document,
                Err(ProjectError::NotFound) | Err(ProjectError::Store(StoreError::NotFound)) => {
                    continue;
                }
                Err(e) => return Err(e),
            };
            let mut touched = false;
            for (field, value) in &fill.parts {
                if document.source_description.get(field) == Some(value) {
                    document.source_description.remove(field);
                    touched = true;
                }
            }
            if let Some(title) = &fill.title
                && document.title == title.after
            {
                document.title = title.before.clone();
                touched = true;
            }
            if let Some(reference) = &fill.reference
                && document.reference.as_ref() == Some(&reference.after)
            {
                document.reference = reference.before.clone();
                touched = true;
            }
            if touched {
                self.store.put_document(&document)?;
                changed += 1;
            }
        }
        if changed > 0 {
            self.touch(project)?;
        }
        Ok(changed)
    }

    /// Forgets a document's reference, its description left as it is: for one matched wrongly.
    /// Whether it had one.
    pub fn forget_reference(
        &self,
        project: ProjectId,
        document: DocumentId,
    ) -> Result<bool, ProjectError> {
        let mut document = self.document_in(project, document)?;
        if document.reference.take().is_none() {
            return Ok(false);
        }
        self.store.put_document(&document)?;
        self.touch(project)?;
        Ok(true)
    }
}
