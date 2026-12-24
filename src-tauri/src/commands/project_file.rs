//! A project saved as one file and opened on another computer (#213): what saving would write,
//! the save itself, the open and a check without opening (#246), each off the window's thread,
//! telling the interface how far it has got. The work is the job database's
//! (`ProjectArchive`); this gives it the data folder's places.

use std::path::Path;

use kalamu_core::{
    ProjectFileCheck, ProjectFileOpened, ProjectFilePlan, ProjectFileProgress, ProjectFileSaved,
    ProjectId,
};
use tauri::{AppHandle, Emitter, State};

use super::AppState;
use crate::PROJECT_FILE_PROGRESS_EVENT;
use crate::errors::{AppError, CmdResult};
use kalamu_shell::projects::FileRefused;

/// The data folder's places for a project file, shared with the command line.
pub(crate) use kalamu_shell::projects::places;

/// A save or an open refused, as the interface says it.
fn refused(refused: FileRefused) -> AppError {
    match refused {
        FileRefused::Room(room) => room.into(),
        FileRefused::File(e) => e.into(),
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
        kalamu_shell::projects::save_project_file(
            archive.as_ref(),
            project,
            Path::new(&path),
            with_originals,
            &places,
            &tell,
        )
        .map_err(refused)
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
    let engine = state.engine.clone();
    let places = places(&state.paths.data);
    let tell = tell(&app);
    let data = state.paths.data.clone();
    let opened = super::off_thread(move || {
        kalamu_shell::projects::open_project_file(
            archive.as_ref(),
            &engine,
            Path::new(&path),
            &data,
            &places,
            &tell,
        )
        .map_err(refused)
    })
    .await?;
    // A project kept on the computer that saved it opens kept.
    crate::database::kept_changed(&app);
    Ok(opened)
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
