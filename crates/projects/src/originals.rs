//! The originals a project's documents name that are no longer where they say (#213): what a
//! search for them in a folder looks for. Read only; pointing the documents at the files found
//! is the store's, through `ProjectArchive::relink_originals`.

use std::path::Path;

use kalamu_core::{MissingOriginal, ProjectError, ProjectId};

use crate::{Projects, missing};

impl Projects {
    /// The files the project's documents name that are not there, each once with the titles of
    /// the documents naming it, in the documents' order: a page of a document of images on its
    /// own, a video from YouTube never.
    pub fn missing_originals(
        &self,
        project: ProjectId,
    ) -> Result<Vec<MissingOriginal>, ProjectError> {
        self.store.project(project).map_err(missing)?;
        let mut out: Vec<MissingOriginal> = Vec::new();
        for document in self.store.documents(project)? {
            let source = &document.source;
            let files: Vec<(&str, &str, &str, u64)> = if source.is_page_set() {
                source
                    .pages
                    .iter()
                    .map(|p| {
                        (
                            p.path.as_str(),
                            p.file_name.as_str(),
                            p.sha256.as_str(),
                            p.size_bytes,
                        )
                    })
                    .collect()
            } else {
                source
                    .files()
                    .into_iter()
                    .map(|path| {
                        (
                            path,
                            source.file_name.as_str(),
                            source.sha256.as_str(),
                            source.size_bytes,
                        )
                    })
                    .collect()
            };
            for (path, file_name, sha256, size_bytes) in files {
                if Path::new(path).is_file() {
                    continue;
                }
                match out.iter_mut().find(|m| m.path == path) {
                    Some(known) => {
                        if !known.documents.contains(&document.title) {
                            known.documents.push(document.title.clone());
                        }
                    }
                    None => out.push(MissingOriginal {
                        path: path.to_string(),
                        file_name: file_name.to_string(),
                        sha256: sha256.to_lowercase(),
                        size_bytes,
                        documents: vec![document.title.clone()],
                    }),
                }
            }
        }
        Ok(out)
    }
}
