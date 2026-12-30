//! Documents in a project: added without copies, grouped, tagged, renamed, merged and removed.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use kalamu_core::{
    CollectionId, Document, DocumentId, DocumentLink, JobId, Memberships, Memo, MemoTarget,
    ProjectError, ProjectId, SetupId, SourceFile, Task, Timestamp, same_tag, tag_name,
};

use crate::{Projects, missing, named};

/// The document's name before the researcher gives one: the file's, or a video's title.
pub(crate) fn default_title(source: &SourceFile) -> String {
    if let Some(title) = source.title.as_deref().filter(|t| !t.trim().is_empty()) {
        return title.trim().to_string();
    }
    // A document of pages is named, not a file with an extension.
    if source.names_itself() {
        return source.file_name.clone();
    }
    Path::new(&source.file_name)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| source.file_name.clone())
}

/// What a file is known by: its place and its content.
fn place_and_content(source: &SourceFile) -> (&str, &str) {
    (&source.path, &source.sha256)
}

/// The same file at the same place: the one case taken for the same document without asking.
/// Equal bytes elsewhere may be another copy of another item, and are only pointed out.
pub(crate) fn same_file(a: &SourceFile, b: &SourceFile) -> bool {
    place_and_content(a) == place_and_content(b)
}

/// A new document of `project` made of a file, not written yet: of all its pages, whichever of
/// them the job it comes from read.
pub(crate) fn made_of(source: &SourceFile, project: ProjectId, now: Timestamp) -> Document {
    let mut source = source.clone();
    source.chosen_pages = Vec::new();
    Document {
        id: DocumentId::new(),
        project_id: project,
        title: default_title(&source),
        source,
        created_at: now,
        tags: Vec::new(),
        source_description: Default::default(),
        reference: None,
    }
}

/// A file no longer where it was added (a YouTube video has no file); for a document of
/// pages, any of its files. A folder there is not the file: new work handed it would read all it
/// holds.
pub(crate) fn is_missing(source: &SourceFile) -> bool {
    source.files().iter().any(|f| !Path::new(f).is_file())
}

impl Projects {
    /// Adds files to a project, each as a document, and to `collection` if given. A file the
    /// project already holds, at the same place with the same content, is not added twice: its
    /// document is returned (and put in the collection). All are written at once or none is.
    /// Returns the documents in the order of `sources`.
    pub fn add_documents(
        &self,
        project: ProjectId,
        sources: Vec<SourceFile>,
        collection: Option<CollectionId>,
    ) -> Result<Vec<DocumentId>, ProjectError> {
        self.store.project(project).map_err(missing)?;
        if let Some(c) = collection {
            self.collection(project, c)?;
        }
        let held = self.store.documents(project)?;
        // The first document of each file, those this call makes included.
        let mut known: HashMap<(&str, &str), DocumentId> = HashMap::new();
        for document in &held {
            known
                .entry(place_and_content(&document.source))
                .or_insert(document.id);
        }
        let now = Timestamp::now();
        let mut made = Vec::new();
        let mut out = Vec::with_capacity(sources.len());
        for source in &sources {
            let id = *known.entry(place_and_content(source)).or_insert_with(|| {
                let document = made_of(source, project, now);
                let id = document.id;
                made.push(document);
                id
            });
            out.push(id);
        }
        let members: Vec<_> = collection
            .map(|c| out.iter().map(|id| (c, *id)).collect())
            .unwrap_or_default();
        self.store.attach_documents(&made, &members, &[])?;
        self.touch(project)?;
        Ok(out)
    }

    /// One of the project's documents.
    pub(crate) fn document_in(
        &self,
        project: ProjectId,
        id: DocumentId,
    ) -> Result<Document, ProjectError> {
        let document = self.store.document(id).map_err(missing)?;
        if document.project_id != project {
            return Err(ProjectError::Elsewhere("The document".into()));
        }
        Ok(document)
    }

    /// The jobs that read the project's documents: every one's, or those of the documents in
    /// `collection`, with `tag`, or both.
    pub fn links_in(
        &self,
        project: ProjectId,
        collection: Option<CollectionId>,
        tag: Option<&str>,
    ) -> Result<Vec<DocumentLink>, ProjectError> {
        self.store.project(project).map_err(missing)?;
        let mut links = self.store.links(project)?;
        if collection.is_none() && tag.is_none() {
            return Ok(links);
        }
        let members = Memberships::new(&self.store.members(project)?);
        if let Some(collection) = collection {
            self.collection(project, collection)?;
        }
        let mut documents = self.store.documents(project)?;
        documents.retain(|d| {
            collection.is_none_or(|c| members.holds(c, d.id)) && tag.is_none_or(|t| d.has_tag(t))
        });
        let kept: HashSet<DocumentId> = documents.into_iter().map(|d| d.id).collect();
        links.retain(|link| kept.contains(&link.document_id));
        Ok(links)
    }

    pub fn rename_document(
        &self,
        project: ProjectId,
        id: DocumentId,
        title: &str,
    ) -> Result<(), ProjectError> {
        let mut document = self.document_in(project, id)?;
        document.title = named(title)?;
        self.store.put_document(&document)?;
        self.touch(project)
    }

    /// Removes documents from the project, with their memberships and links; the files, the
    /// jobs that read them and their results stay. Their files are left out of what is new in
    /// the project's folders.
    pub fn delete_documents(
        &self,
        project: ProjectId,
        ids: &[DocumentId],
    ) -> Result<(), ProjectError> {
        let documents = ids.iter().map(|id| self.document_in(project, *id));
        let documents = documents.collect::<Result<Vec<_>, _>>()?;
        self.leave_out_files_of(project, &documents)?;
        for id in ids {
            self.store.delete_document(*id)?;
        }
        self.touch(project)
    }

    pub fn add_to_collection(
        &self,
        project: ProjectId,
        collection: CollectionId,
        ids: &[DocumentId],
    ) -> Result<(), ProjectError> {
        self.collection(project, collection)?;
        for id in ids {
            self.document_in(project, *id)?;
        }
        for id in ids {
            self.store.add_member(collection, *id)?;
        }
        self.touch(project)
    }

    /// Takes documents out of a collection; they stay in the project.
    pub fn remove_from_collection(
        &self,
        project: ProjectId,
        collection: CollectionId,
        ids: &[DocumentId],
    ) -> Result<(), ProjectError> {
        self.collection(project, collection)?;
        for id in ids {
            self.store.remove_member(collection, *id)?;
        }
        self.touch(project)
    }

    /// Tags documents. A tag that differs only in capitals from one the project already uses
    /// takes that spelling, so one label is never split in two.
    pub fn tag_documents(
        &self,
        project: ProjectId,
        ids: &[DocumentId],
        tag: &str,
    ) -> Result<(), ProjectError> {
        let tag = tag_name(tag).ok_or(ProjectError::NoTag)?;
        let mut carried = self.store.tags(project)?.into_iter();
        let spelled = carried.find(|t| same_tag(t, &tag)).unwrap_or(tag);
        let mut chosen = Vec::new();
        for id in ids {
            chosen.push(self.document_in(project, *id)?);
        }
        for mut document in chosen {
            if document.tag(&spelled) {
                self.store.put_document(&document)?;
            }
        }
        self.touch(project)
    }

    /// Takes a tag off documents, whatever its capitals; they stay where they are.
    pub fn untag_documents(
        &self,
        project: ProjectId,
        ids: &[DocumentId],
        tag: &str,
    ) -> Result<(), ProjectError> {
        let mut chosen = Vec::new();
        for id in ids {
            chosen.push(self.document_in(project, *id)?);
        }
        for mut document in chosen {
            if document.untag(tag) {
                self.store.put_document(&document)?;
            }
        }
        self.touch(project)
    }

    /// Makes two documents one, when the researcher decides they are the same item: `from`'s
    /// links, collections, tags, memos and what was said of the passages it shares with others
    /// move to `into`, which keeps its own title, preferred results, description (taking `from`'s
    /// for each part it leaves empty) and bibliography reference (taking `from`'s when it has
    /// none), and `from` is removed, last, so a merge stopped part-way is finished by asking
    /// again. Nothing is read again, and `from`'s file is not new in its folder.
    pub fn merge_documents(
        &self,
        project: ProjectId,
        from: DocumentId,
        into: DocumentId,
    ) -> Result<(), ProjectError> {
        if from == into {
            return Ok(());
        }
        let merged = self.document_in(project, from)?;
        let mut kept = self.document_in(project, into)?;
        self.leave_out_files_of(project, std::slice::from_ref(&merged))?;
        let mut changed = false;
        for tag in &merged.tags {
            changed |= kept.tag(tag);
        }
        for (field, value) in &merged.source_description {
            let described = kept
                .source_description
                .get(field)
                .is_some_and(|v| !v.trim().is_empty());
            if !described && !value.trim().is_empty() {
                kept.source_description.insert(*field, value.clone());
                changed = true;
            }
        }
        if kept.reference.is_none() && merged.reference.is_some() {
            kept.reference = merged.reference;
            changed = true;
        }
        if changed {
            self.store.put_document(&kept)?;
        }
        for link in self.store.document_links(from)? {
            self.store.put_link(&DocumentLink {
                document_id: into,
                ..link
            })?;
        }
        for collection in self.store.document_collections(from)? {
            self.store.add_member(collection, into)?;
        }
        let preferred = self.store.preferred(project)?;
        for choice in preferred.iter().filter(|p| p.document_id == from) {
            let taken = preferred
                .iter()
                .any(|p| p.document_id == into && p.task == choice.task);
            if !taken {
                self.store.set_preferred(
                    into,
                    choice.task,
                    Some((choice.job_id, choice.setup_id)),
                )?;
            }
        }
        for memo in self.store.memos(project)? {
            if memo.target == (MemoTarget::Document { document_id: from }) {
                self.store.put_memo(&Memo {
                    target: MemoTarget::Document { document_id: into },
                    ..memo
                })?;
            }
        }
        for mut decision in self.store.reuse_decisions(project)? {
            let sides = [
                &mut decision.own.document_id,
                &mut decision.other.document_id,
            ];
            let between = sides.iter().all(|id| **id == from || **id == into);
            // What the two shared is one document's own text now: it goes with `from`.
            if between || sides.iter().all(|id| **id != from) {
                continue;
            }
            for id in sides {
                if *id == from {
                    *id = into;
                }
            }
            self.store.put_reuse_decision(&decision)?;
        }
        self.store.delete_document(from)?;
        self.touch(project)
    }

    /// Chooses, or with `None` clears, the result the researcher prefers for a task: one of the
    /// document's own, from a job of that task.
    pub fn set_preferred(
        &self,
        project: ProjectId,
        document: DocumentId,
        task: Task,
        choice: Option<(JobId, SetupId)>,
    ) -> Result<(), ProjectError> {
        self.document_in(project, document)?;
        if let Some((job_id, setup_id)) = choice {
            let linked = self
                .store
                .document_links(document)?
                .iter()
                .any(|l| l.job_id == job_id);
            let job = self.jobs.job(job_id).map_err(missing)?;
            if !linked || job.task != task || !job.setups.iter().any(|s| s.id == setup_id) {
                return Err(ProjectError::Elsewhere("The result".into()));
            }
        }
        self.store.set_preferred(document, task, choice)?;
        Ok(())
    }
}
