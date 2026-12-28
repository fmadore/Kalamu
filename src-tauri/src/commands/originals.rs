//! A project's originals found again (#213): the files its documents name that are not where
//! they say, looked for by their fingerprints in a folder the researcher chose, off the window's
//! thread and stoppable, then, once the researcher confirms, its documents and their jobs pointed
//! at the files found. What is missing is `kalamu_projects`'; the folder is read by
//! `kalamu_media` (never written); pointing is the job database's (`ProjectArchive`).

use kalamu_core::{FoundOriginal, OriginalsSearch, ProjectId};
use tauri::{AppHandle, State};

use super::AppState;
use super::looking::{UnderWay, telling};
use crate::ORIGINALS_PROGRESS_EVENT;
use crate::errors::{AppError, CmdResult, id};
use kalamu_shell::projects::NotLookedFor;

static SEARCHING: UnderWay = UnderWay::none();

/// Looks through `folder` and its sub-folders for the project's missing originals, by their
/// fingerprints; its progress arrives as [`ORIGINALS_PROGRESS_EVENT`]. Nothing is changed:
/// what is found is only shown until [`relink_originals`] is asked. The folder is kept for later
/// launches where a sandbox requires it: the documents may soon name files in it.
#[tauri::command]
pub async fn find_originals(
    app: AppHandle,
    state: State<'_, AppState>,
    project: ProjectId,
    folder: String,
) -> CmdResult<OriginalsSearch> {
    let projects = state.projects.clone();
    let grants = state.grants.clone();
    let mut tell = telling(app, ORIGINALS_PROGRESS_EVENT);
    SEARCHING
        .run(move |stop| {
            grants.keep([&folder]);
            kalamu_shell::projects::find_originals(&projects, project, &folder, stop, &mut tell)
                .map_err(|e| match e {
                    NotLookedFor::Project(e) => e.into(),
                    NotLookedFor::Folder(e) => AppError::new(id::FILE, e),
                })
        })
        .await
}

/// Stops the search under way, if any: what it found so far is shown.
#[tauri::command]
pub async fn stop_finding_originals() -> CmdResult<()> {
    SEARCHING.stop();
    Ok(())
}

/// Points the project's documents, and the jobs that read them, at the files found; returns
/// how many documents now name a file found. Each is checked again by the job database: a path
/// the project names with that fingerprint, still missing, and a file found that is there.
#[tauri::command]
pub async fn relink_originals(
    state: State<'_, AppState>,
    project: ProjectId,
    found: Vec<FoundOriginal>,
) -> CmdResult<u32> {
    let archive = state.archive.clone();
    super::off_thread(move || Ok(archive.relink_originals(project, &found)?)).await
}
