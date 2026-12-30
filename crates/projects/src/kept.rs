//! A project kept on this computer (#282): set and lifted by the researcher, and read by the
//! engine before it creates or starts work, through [`kalamu_core::SourceDocuments::kept_here`].
//! Setting it sends nothing and changes no result; what was read before stays as it was.

use kalamu_core::{KeptHere, Project, ProjectError, ProjectId, StoreError, Timestamp};

use crate::{Projects, missing};

impl Projects {
    /// Keeps the project on this computer from now, or lifts that. Keeping one already kept
    /// keeps the day it was first kept.
    pub fn set_kept_here(&self, id: ProjectId, kept: bool) -> Result<Project, ProjectError> {
        let mut project = self.store.project(id).map_err(missing)?;
        let now = Timestamp::now();
        project.kept_here = match (kept, project.kept_here) {
            (true, Some(since)) => Some(since),
            (true, None) => Some(now),
            (false, _) => None,
        };
        project.updated_at = now;
        self.store.put_project(&project)?;
        Ok(project)
    }

    /// The projects kept on this computer, with their documents and links: only those
    /// projects' rows are read. The dictionaries' texts of every project are read once one is
    /// kept.
    pub(crate) fn kept(&self) -> Result<KeptHere, StoreError> {
        let mut kept = KeptHere::default();
        for project in self.store.projects()? {
            if project.kept_here.is_none() {
                continue;
            }
            let documents = self.store.documents(project.id)?;
            let links = self.store.links(project.id)?;
            kept.add(&project, &documents, &links);
        }
        if !kept.is_empty() {
            kept.add_dictionaries(self.store.dictionary_texts()?);
        }
        Ok(kept)
    }
}
