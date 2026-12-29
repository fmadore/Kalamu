//! The originals a project's documents name that are no longer where they say (#213): what a
//! search for them in a folder looks for. Read only; pointing the documents at the files found
//! is the store's, through `ProjectArchive::relink_originals`.

use std::path::Path;

use kalamu_core::{MissingOriginal, ProjectError, ProjectId};

use crate::{Projects, missing};

impl Projects {
    /// The files the project's documents name that are not there, each once with the titles of
    /// the documents naming it, in the documents' order: a page of a document of images on its
    /// own, the recording paired with a subtitle file too, a video from YouTube never.
    pub fn missing_originals(
        &self,
        project: ProjectId,
    ) -> Result<Vec<MissingOriginal>, ProjectError> {
        self.store.project(project).map_err(missing)?;
        let mut out: Vec<MissingOriginal> = Vec::new();
        for document in self.store.documents(project)? {
            for file in document.source.own_files() {
                if Path::new(file.path).is_file() {
                    continue;
                }
                match out.iter_mut().find(|m| m.path == file.path) {
                    Some(known) => {
                        if !known.documents.contains(&document.title) {
                            known.documents.push(document.title.clone());
                        }
                    }
                    None => out.push(MissingOriginal {
                        path: file.path.to_string(),
                        file_name: file.file_name.to_string(),
                        sha256: file.sha256.to_lowercase(),
                        size_bytes: file.size_bytes,
                        documents: vec![document.title.clone()],
                    }),
                }
            }
        }
        Ok(out)
    }
}
