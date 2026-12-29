//! What is new in a project's folders (#589), found and kept as both shells do: `core` says which
//! folders are looked in, `media` reads each, `kalamu_projects` says what the project holds and
//! keeps what was met, and the engine and the list of exports know the files Kalamu wrote itself.
//! Everything stays on this computer. What a look costs is a folder's listing: as a project
//! opens it is done in the background, stopped when the researcher goes elsewhere, and a folder
//! that is away (a network share, a drive unplugged) is passed over.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use kalamu_core::new_files::{
    HeldFile, Known, Look, LookIn, NewCount, NewFile, NewFiles, NewInFolder, NotLookedIn,
    ProjectFolder, ProjectFolders, folders_of, is_inside, name_of, same_place,
};
use kalamu_core::{LookProgress, ProjectError, ProjectId, StopSignal, Timestamp};
use kalamu_media::{Bounds, Looking, look_in};
use kalamu_projects::{FolderAsk, Projects};

use crate::exports::ExportLedger;

/// What every look needs, whatever the project.
#[derive(Clone)]
pub struct Looker {
    pub projects: Projects,
    /// The files exports wrote.
    pub exports: Arc<ExportLedger>,
    /// Kalamu's data folder: neither it nor the originals it keeps are looked in.
    pub data: PathBuf,
}

impl Looker {
    /// How many files came into each of the project's folders since the last look: what its page
    /// says as it opens. An archived project is not looked in; `None` when stopped before the
    /// end.
    pub fn count(
        &self,
        project: ProjectId,
        stop: &StopSignal,
    ) -> Result<Option<Vec<NewCount>>, ProjectError> {
        if !self.projects.says_what_is_new(project)? {
            return Ok(Some(Vec::new()));
        }
        let found = self.look(project, false, stop, &mut |_| {})?;
        Ok((!found.stopped).then(|| found.counts()))
    }

    /// Has the project look from now on in the folders among `given`, the files and folders the
    /// researcher added to it: what comes later into one is new, in its sub-folders too.
    pub fn added_from(&self, project: ProjectId, given: &[String]) -> Result<(), ProjectError> {
        for folder in given.iter().filter(|path| Path::new(path).is_dir()) {
            self.projects
                .ask_of_folder(project, folder, FolderAsk::Added)?;
        }
        Ok(())
    }

    /// The files that came into the project's folders since the last look, with those left out
    /// when `left_out` is asked, and the jobs whose set-ups read such files; `tell` hears how far
    /// the look has got. Nothing is added to the project.
    pub fn find(
        &self,
        project: ProjectId,
        left_out: bool,
        stop: &StopSignal,
        tell: &mut dyn FnMut(LookProgress),
    ) -> Result<NewFiles, ProjectError> {
        let mut found = self.look(project, left_out, stop, tell)?;
        let mut kinds = Vec::new();
        for file in found
            .folders
            .iter()
            .flat_map(|f| f.new.iter().chain(&f.left_out))
        {
            if !kinds.contains(&file.kind) {
                kinds.push(file.kind);
            }
        }
        found.like = self.projects.read_like(project, &kinds)?;
        Ok(found)
    }

    /// Whether `folder` is one the project looks in or was asked not to, or is inside one looked
    /// through with its sub-folders: asked to look in any other no more, it would change nothing.
    pub fn knows(&self, project: ProjectId, folder: &str) -> Result<bool, ProjectError> {
        let folders = self.folders(project, &self.projects.held_files(project)?)?;
        let looked_in =
            |l: &LookIn| same_place(&l.folder, folder) || (l.deep && is_inside(folder, &l.folder));
        let stopped = |f: &ProjectFolder| same_place(&f.folder, folder);
        Ok(folders.looks.iter().any(looked_in) || folders.stopped.iter().any(stopped))
    }

    /// The folders to look in for a project that holds `held`. An original copied into Kalamu's
    /// own folder came from no folder of the researcher's.
    fn folders(
        &self,
        project: ProjectId,
        held: &[HeldFile],
    ) -> Result<ProjectFolders, ProjectError> {
        let data = self.data.display().to_string();
        let elsewhere = |path: &str| !is_inside(path, &data);
        let placed = held.iter().filter(|h| elsewhere(&h.path));
        let placed: Vec<HeldFile> = placed.cloned().collect();
        let mut folders = folders_of(&placed, &self.projects.folders(project)?);
        folders.looks.retain(|look| elsewhere(&look.folder));
        Ok(folders)
    }

    fn look(
        &self,
        project: ProjectId,
        left_out: bool,
        stop: &StopSignal,
        tell: &mut dyn FnMut(LookProgress),
    ) -> Result<NewFiles, ProjectError> {
        let held = self.projects.held_files(project)?;
        let folders = self.folders(project, &held)?;
        let ours = |path: &Path, beside: &HashSet<&str>| {
            kalamu_engine::is_a_result(path, beside) || self.exports.wrote(path)
        };
        let looking = Looking {
            folders: &folders,
            known: &Known::of(&held, self.projects.folder_files(project)?),
            asked: left_out,
            ours: &ours,
            data: &self.data,
            bounds: Bounds::default(),
            stop,
        };
        let mut found = NewFiles::default();
        let (mut looked_through, mut met) = (Vec::new(), Vec::new());
        let mut before = LookProgress::default();
        for look in &folders.looks {
            if stop.is_stopped() {
                found.stopped = true;
                break;
            }
            let mut so_far = before;
            let looked = look_in(look, &looking, &mut |p| {
                so_far.looked_at = before.looked_at.saturating_add(p.looked_at);
                so_far.hashed = before.hashed.saturating_add(p.hashed);
                tell(so_far);
            });
            before = so_far;
            let mut told = NewInFolder {
                folder: look.folder.clone(),
                name: name_of(&look.folder),
                deep: look.deep,
                ..NewInFolder::default()
            };
            match looked {
                Ok(looked) if looked.not_the_projects => found.not_looked_in.push(NotLookedIn {
                    folder: told.folder,
                    name: told.name,
                    stopped: false,
                }),
                Ok(looked) => {
                    if look.look != Look::Again && !looked.stopped {
                        looked_through.push(ProjectFolder {
                            folder: look.folder.clone(),
                            deep: look.deep,
                            followed: true,
                            looked_at: Some(Timestamp::now()),
                        });
                    }
                    met.extend(looked.noted);
                    told.new = looked.new;
                    told.left_out = looked.left_out;
                    told.cut_short = looked.cut_short;
                    found.stopped = looked.stopped;
                    found.folders.push(told);
                }
                // It is not there, or may not be read: said where the folders are listed.
                Err(_) => {
                    told.away = true;
                    found.folders.push(told);
                }
            }
        }
        self.projects
            .note_in_folders(project, &looked_through, &met)?;
        found
            .not_looked_in
            .extend(folders.stopped.iter().map(|f| NotLookedIn {
                folder: f.folder.clone(),
                name: name_of(&f.folder),
                stopped: true,
            }));
        let count = |of: fn(&NewInFolder) -> &Vec<NewFile>| -> usize {
            found.folders.iter().map(|f| of(f).len()).sum()
        };
        tracing::info!(
            folders = found.folders.len(),
            files = before.looked_at,
            read = before.hashed,
            new = count(|f| &f.new),
            left_out = count(|f| &f.left_out),
            stopped = found.stopped,
            "looked for what is new in a project's folders"
        );
        Ok(found)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;
