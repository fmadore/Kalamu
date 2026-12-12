//! The data folder, settled before Tauri resolves it ([decision](../../docs/decisions/2026-11-28-storage.md)):
//! the usual folder, or the one a move left the pointer to, and the switch of a move whose copy
//! waits. Everything decided lives in `kalamu_storage`; this gives it the paths, the databases'
//! whole copies (`kalamu_store::protect`), and asks the researcher when the moved folder is not
//! there. What happened is kept for the logs, once they start, and for Settings.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock, PoisonError};

use kalamu_storage::{Settled, Switch};
use tauri::utils::config::AppDirectoriesOverride;

use crate::platform;

/// The databases copied whole by SQLite, and checked, as the job database's copies are.
pub struct SqliteCopies;

impl kalamu_storage::Databases for SqliteCopies {
    fn copy(&self, from: &Path, to: &Path) -> Result<(), String> {
        kalamu_store::protect::copy_database(from, to).map_err(|e| e.to_string())
    }

    fn check(&self, path: &Path) -> Result<(), String> {
        kalamu_store::protect::check_database(path).map_err(|e| e.to_string())
    }

    /// The job database keeps paths of files in the data folder (originals opened from a
    /// project file, frozen texts, a library's pages); the search index and the vectors keep
    /// none.
    fn relocate(&self, name: &str, path: &Path, from: &Path, to: &Path) -> Result<(), String> {
        if name != "jobs.sqlite" {
            return Ok(());
        }
        kalamu_store::relocate::relocate_paths(path, from, to)
            .map(|changed| {
                tracing::info!(
                    changed,
                    "paths in the job database pointed at the new folder"
                );
            })
            .map_err(|e| e.to_string())
    }
}

/// What this launch settled: the usual folder, the pointer's file, and the folder in use.
pub struct AtLaunch {
    pub usual: PathBuf,
    pub pointer: PathBuf,
    pub settled: Settled,
}

static AT_LAUNCH: OnceLock<AtLaunch> = OnceLock::new();

/// The lock this Kalamu holds on the folder it uses, with that folder.
static HELD: Mutex<Option<(PathBuf, std::fs::File)>> = Mutex::new(None);

/// How often, and how long apart, the lock is tried before a copy waiting is switched.
const LOCK_TRIES: u32 = 40;
const LOCK_WAIT: std::time::Duration = std::time::Duration::from_millis(250);

/// Takes the system's lock on `folder`'s lock file and keeps it, letting go of one held on
/// another folder; false when another process holds it, or it cannot be made.
fn hold(folder: &Path) -> bool {
    let mut held = HELD.lock().unwrap_or_else(PoisonError::into_inner);
    if held.as_ref().is_some_and(|(f, _)| f == folder) {
        return true;
    }
    let Some(file) = kalamu_storage::lock::hold(folder) else {
        return false;
    };
    // The old one let go, so the folder left behind can be removed while this Kalamu runs.
    *held = Some((folder.to_path_buf(), file));
    true
}

/// What this launch settled, once [`settle`] has run (not in the test build).
pub fn at_launch() -> Option<&'static AtLaunch> {
    AT_LAUNCH.get()
}

/// The folders Tauri is given, with the data folder settled: before the window exists, since
/// WebView2 puts its data there, and before anything opens a file in it.
pub fn settle(folders: AppDirectoriesOverride) -> AppDirectoriesOverride {
    let Some(usual) = platform::data_of(&folders) else {
        return folders;
    };
    let pointer = kalamu_storage::pointer::beside(&usual);
    // A copy waiting is switched only while no other Kalamu holds the folder: the one that
    // asked for the restart may take a moment to end, so the lock is tried for a few seconds.
    let settled = kalamu_storage::at_launch(&usual, &pointer, &SqliteCopies, &mut |folder| {
        (0..LOCK_TRIES).any(|i| {
            if i > 0 {
                std::thread::sleep(LOCK_WAIT);
            }
            hold(folder)
        })
    });
    // Held for as long as this Kalamu runs, in the folder it uses; a second launch, which the
    // single-instance plugin ends a moment later, finds it held.
    hold(&settled.folder);
    // `kalamu-cli` is not ended by that plugin: while it uses the folder, the app does not open
    // it, so the two never run the same jobs on one database (#345).
    if kalamu_storage::lock::held_by_command_line(&settled.folder) {
        crate::start_failure::tell(
            &crate::start_failure::StartError::new(
                crate::start_failure::Cause::CommandLine,
                settled.folder.display(),
            ),
            None,
        );
        std::process::exit(1);
    }
    if let Switch::Missing { folder } = &settled.switch
        && !crate::start_failure::ask_missing_folder(folder, &usual)
    {
        // Nothing opened, nothing changed: the researcher connects the disk and opens again.
        std::process::exit(0);
    }
    let folders = platform::with_data(folders, &settled.folder);
    let _ = AT_LAUNCH.set(AtLaunch {
        usual,
        pointer,
        settled,
    });
    folders
}

/// Logs what settling did, once logging has started.
pub fn log_launch() {
    let Some(at) = at_launch() else { return };
    match &at.settled.switch {
        Switch::None => {}
        Switch::Moved { from, to } => tracing::info!(
            from = %from.display(),
            to = %to.display(),
            "the data folder was moved"
        ),
        Switch::Failed { to, reason } => tracing::warn!(
            to = %to.display(),
            %reason,
            "the data folder could not be moved; the old one stays in use"
        ),
        Switch::Missing { folder } => tracing::warn!(
            folder = %folder.display(),
            "the moved data folder cannot be found; the usual one is used for this launch"
        ),
    }
}

/// The free space on the disk that holds `path`, as the system says it.
pub fn free_space(path: &Path) -> std::io::Result<u64> {
    fs4::available_space(path)
}

/// Refuses work that needs `needed` bytes on the disk that holds `path` when that disk has
/// less free (#288). A file or folder not made yet is on the disk of the nearest folder above it
/// that exists; a disk that cannot say lets the work go, and a full disk is then told by the
/// write itself.
pub fn room_at(path: &Path, needed: u64) -> Result<(), kalamu_core::disk::TooLittleRoom> {
    let Some(there) = path
        .ancestors()
        .find(|p| !p.as_os_str().is_empty() && p.is_dir())
    else {
        return Ok(());
    };
    match free_space(there) {
        Ok(free) => kalamu_core::disk::room(free, needed).inspect_err(|_| {
            tracing::warn!(folder = %there.display(), free, needed, "too little room for the work asked");
        }),
        Err(_) => Ok(()),
    }
}
