//! A full disk, for a job: asked before it starts, and met while it runs. Either way the job is
//! paused with a hold that says so ([`JobHold::DiskFull`]), never failed: what was finished is
//! kept, and Start goes on once the researcher has freed space.
//!
//! Before it starts, the disk of Kalamu's data folder (the job database, frozen texts, copies
//! for listening) must keep [`ROOM_TO_WORK`] free, and each disk the job writes its files to
//! [`ROOM_FOR_RESULTS`]. While it runs, a write that fails for want of space is told by the
//! error's kind ([`EngineError::is_disk_full`]); the run stops as on any engine error, its calls
//! in flight finished and kept first, and the job ends paused.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use kalamu_core::disk::{ROOM_FOR_RESULTS, ROOM_TO_WORK};
use kalamu_core::{Job, JobHold, OutputDestination};

use crate::{Engine, EngineError};

impl Engine {
    /// The hold to pause `job` with before it starts, when a disk it writes to has too little
    /// room; `None` when every one has enough, or when the app asks nothing.
    pub(crate) fn short_of_room(&self, job: &Job) -> Option<JobHold> {
        let free_space = self.config.free_space?;
        let mut asked: Vec<(PathBuf, u64, bool)> =
            vec![(self.config.snapshots.clone(), ROOM_TO_WORK, true)];
        asked.extend(
            results_folders(job)
                .into_iter()
                .map(|folder| (folder, ROOM_FOR_RESULTS, false)),
        );
        for (folder, room, data) in asked {
            let Some(there) = existing(&folder) else {
                continue;
            };
            // A disk that cannot say is not held against the job: the write will tell.
            let Ok(free) = free_space(there) else {
                continue;
            };
            if free < room {
                tracing::warn!(folder = %folder.display(), free, room, "too little room to start");
                return Some(JobHold::DiskFull {
                    // The data folder is the app's to name: the interface says which.
                    folder: (!data).then(|| folder.display().to_string()),
                    free_bytes: Some(free),
                });
            }
        }
        None
    }
}

/// The hold of a job whose write failed for want of space: the folder it was written into, when
/// the failure names one (a result file); none for the job database, in the data folder.
pub(crate) fn full_hold(error: &EngineError) -> JobHold {
    JobHold::DiskFull {
        folder: error.full_folder(),
        free_bytes: None,
    }
}

/// The folders `job` writes its files into: the one chosen, or each source's own.
fn results_folders(job: &Job) -> BTreeSet<PathBuf> {
    match &job.output.destination {
        OutputDestination::Folder(folder) => BTreeSet::from([PathBuf::from(folder)]),
        OutputDestination::BesideSources => job
            .sources
            .iter()
            .filter_map(|s| Path::new(&s.path).parent().map(Path::to_path_buf))
            .filter(|p| !p.as_os_str().is_empty())
            .collect(),
    }
}

/// `path`, or the nearest folder above it that exists: a folder not made yet is on the disk of
/// the one that will hold it.
fn existing(path: &Path) -> Option<&Path> {
    path.ancestors()
        .find(|p| !p.as_os_str().is_empty() && p.exists())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_not_made_yet_is_asked_about_on_the_disk_of_the_one_above() {
        let dir = tempfile::tempdir().unwrap_or_else(|_| panic!("tempdir"));
        let later = dir.path().join("snapshots").join("deeper");
        assert_eq!(existing(&later), Some(dir.path()));
    }
}
