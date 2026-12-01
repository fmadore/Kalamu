//! A project saved as one file and opened on another computer (#213): what saving would write,
//! the save itself, the open and a check without opening (#246), each off the window's thread,
//! telling the interface how far it has got. The work is the job database's
//! (`ProjectArchive`); this gives it the data folder's places.

use std::path::Path;

use kalamu_core::disk::{room_to_take_in, room_to_write};
use kalamu_core::{
    ArchivePlaces, ProjectFileCheck, ProjectFileOpened, ProjectFilePlan, ProjectFileProgress,
    ProjectFileSaved, ProjectId,
};
use tauri::{AppHandle, Emitter, State};

use super::AppState;
use crate::PROJECT_FILE_PROGRESS_EVENT;
use crate::errors::CmdResult;

/// The frozen texts' folder (the engine's, set up beside the job database), the folder the
/// originals a file carries are written to, and the one an older file is brought up to date
/// in, emptied at launch (#274).
pub(crate) fn places(data: &Path) -> ArchivePlaces {
    ArchivePlaces {
        snapshots: data.join("snapshots"),
        originals: data.join("originals"),
        working: data.join("project-file-scratch"),
        app_version: env!("CARGO_PKG_VERSION").into(),
    }
}

/// Tells the interface how far the file is written or opened.
fn tell(app: &AppHandle) -> impl Fn(ProjectFileProgress) + use<> {
    let app = app.clone();
    move |progress| {
        let _ = app.emit(PROJECT_FILE_PROGRESS_EVENT, progress);
    }
}

/// What saving the project would write, with and without its originals.
#[tauri::command]
pub async fn plan_project_file(
    state: State<'_, AppState>,
    project: ProjectId,
) -> CmdResult<ProjectFilePlan> {
    let archive = state.archive.clone();
    let places = places(&state.paths.data);
    super::off_thread(move || Ok(archive.plan_project_file(project, &places)?)).await
}

/// Saves the project to `path`, its originals in it when asked; refused before anything is
/// written when the disk there has too little room for what the plan says the file takes.
#[tauri::command]
pub async fn save_project_file(
    app: AppHandle,
    state: State<'_, AppState>,
    project: ProjectId,
    path: String,
    with_originals: bool,
) -> CmdResult<ProjectFileSaved> {
    let archive = state.archive.clone();
    let places = places(&state.paths.data);
    let tell = tell(&app);
    super::off_thread(move || {
        // A plan that cannot be made leaves the save to say why.
        if let Ok(plan) = archive.plan_project_file(project, &places) {
            let originals = if with_originals {
                plan.originals_bytes
            } else {
                0
            };
            let bytes = plan.results_bytes.saturating_add(originals);
            crate::storage::room_at(Path::new(&path), room_to_write(bytes))?;
        }
        Ok(archive.save_project_file(
            project,
            std::path::Path::new(&path),
            with_originals,
            &places,
            &tell,
        )?)
    })
    .await
}

/// Opens the file at `path` as a new project; refused before anything is written when the
/// data folder's disk would keep less than the room every job keeps once the file's contents
/// are in.
#[tauri::command]
pub async fn open_project_file(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
) -> CmdResult<ProjectFileOpened> {
    let archive = state.archive.clone();
    let places = places(&state.paths.data);
    let tell = tell(&app);
    let data = state.paths.data.clone();
    super::off_thread(move || {
        let path = Path::new(&path);
        if let Ok(meta) = std::fs::metadata(path) {
            crate::storage::room_at(&data, room_to_take_in(meta.len()))?;
        }
        Ok(archive.open_project_file(path, &places, &tell)?)
    })
    .await
}

/// Checks the file at `path` without opening it: nothing is written and no project created.
#[tauri::command]
pub async fn check_project_file(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
) -> CmdResult<ProjectFileCheck> {
    let archive = state.archive.clone();
    let places = places(&state.paths.data);
    let tell = tell(&app);
    super::off_thread(move || {
        Ok(archive.check_project_file(std::path::Path::new(&path), &places, &tell)?)
    })
    .await
}
