//! The data folder, settled before Tauri resolves it ([decision](../../docs/decisions/2026-11-28-storage.md)):
//! the usual folder, or the one a move left the pointer to, and the switch of a move whose copy
//! waits. Everything decided lives in `kalamu_storage`; this gives it the paths, the databases'
//! whole copies (`kalamu_store::protect`), and asks the researcher when the moved folder is not
//! there. What happened is kept for the logs, once they start, and for Settings.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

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
}

/// What this launch settled: the usual folder, the pointer's file, and the folder in use.
pub struct AtLaunch {
    pub usual: PathBuf,
    pub pointer: PathBuf,
    pub settled: Settled,
}

static AT_LAUNCH: OnceLock<AtLaunch> = OnceLock::new();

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
    let settled = kalamu_storage::at_launch(&usual, &pointer, &SqliteCopies);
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
