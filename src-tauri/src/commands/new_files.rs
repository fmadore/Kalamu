//! What is new in a project's folders (#589), for its page: counted in the background as it
//! opens, listed when asked, left out, and each folder looked in or not. `kalamu_shell::new_files`
//! does it, as for `kalamu-cli projects new-files`; the interface adds the files as it adds any.

use kalamu_core::{NewCount, NewFile, NewFiles, ProjectId};
use kalamu_projects::FolderAsk;
use kalamu_shell::new_files::Looker;
use tauri::{AppHandle, State};

use super::AppState;
use super::looking::{UnderWay, telling};
use crate::NEW_FILES_PROGRESS_EVENT;
use crate::errors::CmdResult;

static LOOKING: UnderWay = UnderWay::none();

pub(super) fn looker(state: &AppState) -> Looker {
    Looker {
        projects: state.projects.clone(),
        exports: state.exports.clone(),
        data: state.paths.data.clone(),
    }
}

/// How many files came into each of the project's folders since the last look; `None` when a
/// newer look stopped this one before its end.
#[tauri::command]
pub async fn count_new_files(
    state: State<'_, AppState>,
    project: ProjectId,
) -> CmdResult<Option<Vec<NewCount>>> {
    let looker = looker(&state);
    LOOKING
        .run(move |stop| Ok(looker.count(project, stop)?))
        .await
}

/// The files that came into the project's folders since the last look, with those left out when
/// asked; its progress arrives as [`NEW_FILES_PROGRESS_EVENT`]. Nothing is added.
#[tauri::command]
pub async fn find_new_files(
    app: AppHandle,
    state: State<'_, AppState>,
    project: ProjectId,
    left_out: bool,
) -> CmdResult<NewFiles> {
    let looker = looker(&state);
    let mut tell = telling(app, NEW_FILES_PROGRESS_EVENT);
    LOOKING
        .run(move |stop| Ok(looker.find(project, left_out, stop, &mut tell)?))
        .await
}

/// Stops the look under way, if any: what it found so far is shown.
#[tauri::command]
pub async fn stop_looking_for_new_files() -> CmdResult<()> {
    LOOKING.stop();
    Ok(())
}

/// Leaves files out of the project: they are not said new again.
#[tauri::command]
pub async fn leave_new_files_out(
    app: AppHandle,
    project: ProjectId,
    files: Vec<NewFile>,
) -> CmdResult<()> {
    super::with_state(app, move |state| {
        Ok(state.projects.leave_out(project, &files)?)
    })
    .await
}

/// Has the project look in a folder from now on, or no more. One just chosen is kept for later
/// launches where a sandbox requires it, or the next would find it out of reach.
#[tauri::command]
pub async fn ask_of_project_folder(
    app: AppHandle,
    project: ProjectId,
    folder: String,
    ask: FolderAsk,
) -> CmdResult<()> {
    super::with_state(app, move |state| {
        if ask != FolderAsk::Stop {
            state.grants.keep([&folder]);
        }
        Ok(state.projects.ask_of_folder(project, &folder, ask)?)
    })
    .await
}
