//! What a project says for what is new in its folders to be found (#589): the files it holds,
//! the folders the researcher asked it to look in or not, and the files they left out. The
//! folders are read by `media`; which are looked in is `core`'s ([`kalamu_core::new_files`]).
//! And the job that read the project's own files of a kind last, whose set-up reads new ones
//! alike.

use std::collections::{HashMap, HashSet};

use kalamu_core::new_files::{
    FolderFile, HeldFile, NewFile, ProjectFolder, ReadLike, name_of, same_place,
};
use kalamu_core::{
    Document, DocumentId, InputKind, JobHead, JobId, JobStatus, ProjectError, ProjectId,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{Projects, missing};

/// What the researcher asks of a folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum FolderAsk {
    /// Its files were added to the project: what comes later is new, in its sub-folders too, and
    /// what was not taken is left out.
    Added,
    /// Look through it, its sub-folders with it: what it holds and the project does not is new.
    Through,
    /// Look in it again, as before it was stopped; for one never looked in, its own files.
    Look,
    /// Look in it no more.
    Stop,
}

/// The files a document is made of: its pages', or its own; for a text Kalamu made, the
/// original it was made from too.
fn files_of(document: &Document) -> Vec<HeldFile> {
    let source = &document.source;
    let held = |path: &str, file_name: &str, sha256: &str, size_bytes, modified_ms| HeldFile {
        path: path.to_string(),
        file_name: file_name.to_string(),
        sha256: sha256.to_string(),
        size_bytes,
        modified_ms,
        added_at: document.created_at,
    };
    if source.is_page_set() {
        let pages = source.pages.iter();
        return pages
            .map(|p| {
                held(
                    &p.path,
                    &p.file_name,
                    &p.sha256,
                    p.size_bytes,
                    p.modified_ms,
                )
            })
            .collect();
    }
    let mut files: Vec<HeldFile> = source
        .files()
        .into_iter()
        .map(|path| {
            held(
                path,
                &source.file_name,
                &source.sha256,
                source.size_bytes,
                source.modified_ms,
            )
        })
        .collect();
    let original = source.original_path();
    if !files.is_empty() && original != source.path {
        files.push(held(original, &name_of(original), "", 0, None));
    }
    files
}

impl Projects {
    /// The files of the project's documents. A YouTube video has none.
    pub fn held_files(&self, project: ProjectId) -> Result<Vec<HeldFile>, ProjectError> {
        self.store.project(project).map_err(missing)?;
        let documents = self.store.documents(project)?;
        Ok(documents.iter().flat_map(files_of).collect())
    }

    /// Whether the project's page says what is new as it opens: not one the researcher put away.
    pub fn says_what_is_new(&self, project: ProjectId) -> Result<bool, ProjectError> {
        Ok(!self.store.project(project).map_err(missing)?.archived)
    }

    /// What was said of the folders the project looks in.
    pub fn folders(&self, project: ProjectId) -> Result<Vec<ProjectFolder>, ProjectError> {
        Ok(self.store.project_folders(project)?)
    }

    /// The files met in those folders before and not held.
    pub fn folder_files(&self, project: ProjectId) -> Result<Vec<FolderFile>, ProjectError> {
        Ok(self.store.folder_files(project)?)
    }

    /// Keeps what a look found: the folders looked through, and the files met there.
    pub fn note_in_folders(
        &self,
        project: ProjectId,
        folders: &[ProjectFolder],
        files: &[FolderFile],
    ) -> Result<(), ProjectError> {
        Ok(self.store.note_in_folders(project, folders, files)?)
    }

    /// Keeps what the researcher asked of a folder.
    pub fn ask_of_folder(
        &self,
        project: ProjectId,
        folder: &str,
        ask: FolderAsk,
    ) -> Result<(), ProjectError> {
        self.store.project(project).map_err(missing)?;
        let known = self.store.project_folders(project)?;
        let known = known.into_iter().find(|f| same_place(&f.folder, folder));
        let mut said = known.unwrap_or_else(|| ProjectFolder {
            folder: folder.to_string(),
            deep: false,
            followed: true,
            looked_at: None,
        });
        said.followed = ask != FolderAsk::Stop;
        match ask {
            FolderAsk::Added => (said.deep, said.looked_at) = (true, None),
            FolderAsk::Through => {
                (said.deep, said.looked_at) = (true, Some(kalamu_core::Timestamp::now()));
            }
            FolderAsk::Look | FolderAsk::Stop => {}
        }
        Ok(self.store.put_project_folder(project, &said)?)
    }

    /// Leaves files out: they are not said new again, wherever they are moved.
    pub fn leave_out(&self, project: ProjectId, files: &[NewFile]) -> Result<(), ProjectError> {
        self.store.project(project).map_err(missing)?;
        let left: Vec<FolderFile> = files.iter().map(NewFile::left_out).collect();
        self.note_in_folders(project, &[], &left)
    }

    /// Leaves out the files of documents about to leave the project, removed or merged: they are
    /// still in their folder, and must not come back as new.
    pub(crate) fn leave_out_files_of(
        &self,
        project: ProjectId,
        documents: &[Document],
    ) -> Result<(), ProjectError> {
        let left = |file: HeldFile| FolderFile {
            path: file.path,
            size_bytes: file.size_bytes,
            modified_ms: file.modified_ms,
            sha256: Some(file.sha256).filter(|sha256| !sha256.is_empty()),
            left_out: true,
        };
        let files: Vec<_> = documents.iter().flat_map(files_of).map(left).collect();
        self.note_in_folders(project, &[], &files)
    }
}

/// What a job read of itself, texts frozen from an earlier result left aside.
struct Reading {
    kinds: HashSet<InputKind>,
    sample: bool,
}

impl Projects {
    /// For each of these kinds of files, the project's last job that read one: the last to read
    /// that very kind, else one read the same way (a photograph as a PDF's pages are, a video as
    /// a recording). A job that read a text frozen from a file did not read the file, one the
    /// researcher cancelled is passed over, and a sample counts only when no other job read any.
    pub fn read_like(
        &self,
        project: ProjectId,
        kinds: &[InputKind],
    ) -> Result<Vec<ReadLike>, ProjectError> {
        if kinds.is_empty() {
            return Ok(Vec::new());
        }
        let documents = self.store.documents(project)?;
        let kind_of: HashMap<DocumentId, InputKind> =
            documents.iter().map(|d| (d.id, d.source.kind)).collect();
        // The kinds of the documents each job is tied to, known without reading the job.
        let mut tied: HashMap<JobId, HashSet<InputKind>> = HashMap::new();
        for link in self.store.links(project)? {
            let kind = kind_of.get(&link.document_id);
            tied.entry(link.job_id).or_default().extend(kind);
        }
        let mut jobs = self.jobs.job_heads()?;
        jobs.retain(|job| tied.contains_key(&job.id) && job.status != JobStatus::Cancelled);
        jobs.sort_by_key(|job| std::cmp::Reverse(job.created_at));
        let mut read: HashMap<JobId, Option<Reading>> = HashMap::new();
        let mut last = |wanted: &dyn Fn(InputKind) -> bool, sample: bool| {
            let reads = |job: &&JobHead| {
                tied[&job.id].iter().any(|kind| wanted(*kind))
                    && read
                        .entry(job.id)
                        .or_insert_with(|| self.reading(job.id))
                        .as_ref()
                        .is_some_and(|r| r.sample == sample && r.kinds.iter().any(|k| wanted(*k)))
            };
            jobs.iter().find(reads).cloned()
        };
        let mut found = Vec::new();
        for &kind in kinds {
            let same = |k: InputKind| k == kind;
            let alike = |k: InputKind| read_alike(k, kind);
            let job = last(&same, false)
                .or_else(|| last(&alike, false))
                .or_else(|| last(&same, true))
                .or_else(|| last(&alike, true));
            found.extend(job.map(|job| ReadLike {
                kind,
                job_id: job.id,
                name: job.name,
                task: job.task,
            }));
        }
        Ok(found)
    }

    /// `None` for a job that cannot be read.
    fn reading(&self, job: JobId) -> Option<Reading> {
        let job = self.jobs.job(job).ok()?;
        let direct = job.sources.iter().filter(|s| s.derived_from.is_none());
        Some(Reading {
            kinds: direct.map(|s| s.kind).collect(),
            sample: job.settings.sample_pages.is_some(),
        })
    }
}

/// Whether files of these kinds are read the same way: pages, sound, or text.
fn read_alike(a: InputKind, b: InputKind) -> bool {
    use InputKind::{Audio, Image, Pdf, Video};
    a == b
        || matches!(
            (a, b),
            (Pdf, Image) | (Image, Pdf) | (Audio, Video) | (Video, Audio)
        )
}
