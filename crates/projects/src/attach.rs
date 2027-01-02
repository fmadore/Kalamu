//! Tying jobs to documents: an existing job attached after review of the proposed matches, a
//! job started in the project linked at once, a link undone.

use std::collections::{HashMap, HashSet};

use kalamu_core::file_names::place_of;
use kalamu_core::{
    CollectionId, Document, DocumentId, DocumentLink, Job, JobId, ProjectError, ProjectId,
    ProjectStore, SourceFile, SourceId, StoreError, Timestamp,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::documents::made_of;
use crate::views::DocumentBrief;
use crate::{Projects, missing};

/// One source of a job about to be attached, and the documents it might be.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SourceMatch {
    pub source_id: SourceId,
    pub file_name: String,
    pub path: String,
    /// Already tied to this document of the project.
    pub linked: Option<DocumentId>,
    /// The document it is taken for unless the researcher says otherwise: the very source a
    /// document was added with, the document of the result its text was frozen from, the one a
    /// pseudonymised copy was made of, or the same file at the same place. `None`: a new
    /// document.
    pub proposed: Option<DocumentId>,
    /// Other documents with the same content, perhaps another copy of the same item: offered,
    /// never chosen for the researcher.
    pub same_content: Vec<DocumentBrief>,
}

/// What the researcher chose for one source: an existing document, or a new one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AttachChoice {
    pub source_id: SourceId,
    pub document: Option<DocumentId>,
}

/// The project's documents and links as the files of a job are looked for among them: a job of
/// thousands asks for each what is found at once here, never by going over the project again.
#[derive(Default)]
struct Held {
    /// In the order the project lists them, then those planned since.
    documents: Vec<Document>,
    /// Where each source a document was added with is among them, the first when several are.
    by_source: HashMap<SourceId, usize>,
    /// Where the documents of each content are among them, in that order.
    by_content: HashMap<String, Vec<usize>>,
    /// The document each result was first tied to.
    tied: HashMap<(JobId, SourceId), DocumentId>,
}

impl Held {
    fn new(documents: Vec<Document>, links: &[DocumentLink]) -> Self {
        let mut held = Self::default();
        held.add(documents, links);
        held
    }

    fn add(&mut self, documents: impl IntoIterator<Item = Document>, links: &[DocumentLink]) {
        for document in documents {
            let (at, source) = (self.documents.len(), &document.source);
            self.by_source.entry(source.id).or_insert(at);
            let alike = self.by_content.entry(source.sha256.clone());
            alike.or_default().push(at);
            self.documents.push(document);
        }
        for link in links {
            let result = self.tied.entry((link.job_id, link.source_id));
            result.or_insert(link.document_id);
        }
    }

    /// The documents with this content, in order.
    fn with_content(&self, sha256: &str) -> impl Iterator<Item = &Document> {
        let at = self.by_content.get(sha256).map_or(&[][..], Vec::as_slice);
        at.iter().map(|at| &self.documents[*at])
    }

    /// The document a source is: the one added with this very source, the one already tied to
    /// the result it was frozen from, the one whose text file it is a pseudonymised copy of, or
    /// the same file at the same place.
    fn proposed(&self, source: &SourceFile) -> Option<DocumentId> {
        // The same file at the same place is the one case taken for the same document without
        // asking: equal bytes elsewhere may be another copy of another item.
        let at = |sha256: &str, path: Option<&str>| {
            let place = place_of(path?);
            let mut alike = self.with_content(sha256);
            alike.find(|d| place_of(&d.source.path) == place)
        };
        let added = self.by_source.get(&source.id);
        added
            .map(|at| self.documents[*at].id)
            .or_else(|| {
                let from = source.derived_from.as_ref()?;
                self.tied.get(&(from.job_id, from.source_id)).copied()
            })
            .or_else(|| {
                let sha256 = source.origin_sha256.as_deref()?;
                // Of two files with the same content, the one at the place the copy was made from.
                at(sha256, source.origin_path.as_deref())
                    .or_else(|| self.with_content(sha256).next())
                    .map(|d| d.id)
            })
            .or_else(|| at(&source.sha256, Some(&source.path)).map(|d| d.id))
    }

    /// How each source of `job` would be attached.
    fn matches(&self, job: &Job) -> Vec<SourceMatch> {
        let of = |source: &SourceFile| {
            let proposed = self.proposed(source);
            let alike = self.with_content(&source.sha256);
            SourceMatch {
                source_id: source.id,
                file_name: source.file_name.clone(),
                path: source.path.clone(),
                linked: self.tied.get(&(job.id, source.id)).copied(),
                proposed,
                same_content: alike
                    .filter(|d| Some(d.id) != proposed)
                    .map(DocumentBrief::of)
                    .collect(),
            }
        };
        job.sources.iter().map(of).collect()
    }
}

/// What attaching writes, gathered before it is written at once: new documents, those of the
/// project given a recording, places in a collection, and the links of sources to documents.
#[derive(Default)]
struct Attachment {
    documents: Vec<Document>,
    paired: Vec<Document>,
    members: Vec<(CollectionId, DocumentId)>,
    links: Vec<DocumentLink>,
}

impl Attachment {
    fn write(mut self, store: &dyn ProjectStore) -> Result<(), StoreError> {
        self.documents.append(&mut self.paired);
        store.attach_documents(&self.documents, &self.members, &self.links)
    }
}

impl Projects {
    /// How each source of a job would be attached to the project, for the researcher to check.
    pub fn attach_plan(
        &self,
        project: ProjectId,
        job: JobId,
    ) -> Result<Vec<SourceMatch>, ProjectError> {
        self.store.project(project).map_err(missing)?;
        let job = self.jobs.job(job).map_err(missing)?;
        let links = self.store.links(project)?;
        Ok(Held::new(self.store.documents(project)?, &links).matches(&job))
    }

    /// Attaches a job's sources as the researcher chose: each to an existing document of the
    /// project, or to a new document made from the source (and put in `collection`, if given).
    /// A source left out of `choices` is not attached. Nothing is read again: the job's results
    /// become the documents' results as they stand.
    pub fn attach(
        &self,
        project: ProjectId,
        job: JobId,
        choices: &[AttachChoice],
        collection: Option<CollectionId>,
    ) -> Result<Vec<DocumentId>, ProjectError> {
        self.store.project(project).map_err(missing)?;
        if let Some(c) = collection {
            self.collection(project, c)?;
        }
        let job = self.jobs.job(job).map_err(missing)?;
        let mut plan = Attachment::default();
        let out = self.plan(project, &job, choices, collection, &mut plan)?;
        plan.write(self.store.as_ref())?;
        self.touch(project)?;
        Ok(out)
    }

    /// Links a job started from the project to its documents: each source to the document it
    /// was added as, or to a new document. Its files were chosen in the project, so they are
    /// its documents; nothing is asked. All of them are put in `collection`, if given, those the
    /// project had already too, as [`Projects::add_documents`] puts them.
    pub fn link_job(
        &self,
        project: ProjectId,
        job: JobId,
        collection: Option<CollectionId>,
    ) -> Result<Vec<DocumentId>, ProjectError> {
        self.link_jobs(project, &[job], collection)
    }

    /// Links several jobs to their documents as [`Projects::link_job`] links one, all or none:
    /// every job is checked and planned before anything is written, and what is written is
    /// written at once. A later job's source the same as an earlier one's joins the document
    /// made for it. The documents, job after job and source after source.
    pub fn link_jobs(
        &self,
        project: ProjectId,
        jobs: &[JobId],
        collection: Option<CollectionId>,
    ) -> Result<Vec<DocumentId>, ProjectError> {
        self.store.project(project).map_err(missing)?;
        if let Some(c) = collection {
            self.collection(project, c)?;
        }
        let links = self.store.links(project)?;
        let mut held = Held::new(self.store.documents(project)?, &links);
        let mut plan = Attachment::default();
        let mut out = Vec::new();
        for &id in jobs {
            let job = self.jobs.job(id).map_err(missing)?;
            let choices: Vec<AttachChoice> = held
                .matches(&job)
                .into_iter()
                .map(|m| AttachChoice {
                    source_id: m.source_id,
                    document: m.linked.or(m.proposed),
                })
                .collect();
            let (made, tied) = (plan.documents.len(), plan.links.len());
            out.extend(self.plan(project, &job, &choices, collection, &mut plan)?);
            held.add(plan.documents[made..].iter().cloned(), &plan.links[tied..]);
        }
        if let Some(c) = collection {
            plan.members = out.iter().map(|document| (c, *document)).collect();
        }
        plan.write(self.store.as_ref())?;
        self.touch(project)?;
        Ok(out)
    }

    /// Adds to `plan` what attaching `job`'s sources as chosen writes, checking every choice
    /// first; a document chosen may be one the plan already makes. The documents, in order.
    fn plan(
        &self,
        project: ProjectId,
        job: &Job,
        choices: &[AttachChoice],
        collection: Option<CollectionId>,
        plan: &mut Attachment,
    ) -> Result<Vec<DocumentId>, ProjectError> {
        let mut planned = Vec::new();
        let sources = job.sources_by_id();
        let mut known: HashSet<DocumentId> = plan.documents.iter().map(|d| d.id).collect();
        for choice in choices {
            let source = *sources
                .get(&choice.source_id)
                .ok_or_else(|| ProjectError::Elsewhere("The file".into()))?;
            if let Some(document) = choice.document
                && known.insert(document)
            {
                self.document_in(project, document)?;
            }
            planned.push((source, choice.document));
        }
        let now = Timestamp::now();
        let mut out = Vec::new();
        for (source, document) in planned {
            let id = match document {
                Some(id) => {
                    self.pair(project, id, source, plan)?;
                    id
                }
                None => {
                    let document = made_of(source, project, now);
                    let id = document.id;
                    plan.documents.push(document);
                    if let Some(c) = collection {
                        plan.members.push((c, id));
                    }
                    id
                }
            };
            plan.links.push(DocumentLink {
                document_id: id,
                job_id: job.id,
                source_id: source.id,
                linked_at: now,
            });
            out.push(id);
        }
        Ok(out)
    }

    /// Gives a document the recording that came with `source`, the same subtitle file imported
    /// again, when its own import had none: what the project has of that recording is told by its
    /// documents, for a project kept on this computer above all.
    fn pair(
        &self,
        project: ProjectId,
        id: DocumentId,
        source: &SourceFile,
        plan: &mut Attachment,
    ) -> Result<(), ProjectError> {
        let recording = source.recording();
        let scan = source.scan();
        if recording.is_none() && scan.is_none() {
            return Ok(());
        }
        let pair = |document: &mut Document| {
            let mut changed = false;
            if let Some(rec) = recording
                && let Some(imported) = document.source.imported.as_mut()
                && imported.recording.is_none()
            {
                imported.recording = Some(Box::new(rec.clone()));
                changed = true;
            }
            if let Some(sc) = scan
                && let Some(imported_ocr) = document.source.imported_ocr.as_mut()
                && imported_ocr.scan.is_none()
            {
                imported_ocr.scan = Some(Box::new(sc.clone()));
                changed = true;
            }
            changed.then_some(())
        };
        let mut planned = plan.documents.iter_mut().chain(&mut plan.paired);
        if let Some(document) = planned.find(|d| d.id == id) {
            pair(document);
            return Ok(());
        }
        let mut document = self.document_in(project, id)?;
        if pair(&mut document).is_some() {
            plan.paired.push(document);
        }
        Ok(())
    }

    /// Unties one source of a job from a document; the job and its results stay.
    pub fn detach(
        &self,
        project: ProjectId,
        document: DocumentId,
        job: JobId,
        source: SourceId,
    ) -> Result<(), ProjectError> {
        self.document_in(project, document)?;
        self.store.remove_link(document, job, source)?;
        // A preferred result of a job no longer tied to the document is no longer its own.
        let still = self
            .store
            .links(project)?
            .iter()
            .any(|l| l.document_id == document && l.job_id == job);
        if !still {
            for choice in self.store.preferred(project)? {
                if choice.document_id == document && choice.job_id == job {
                    self.store.set_preferred(document, choice.task, None)?;
                }
            }
        }
        self.touch(project)
    }
}
