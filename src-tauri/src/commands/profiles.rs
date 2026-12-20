//! Export profiles: the columns of a descriptions export saved for reuse, and shared as
//! templates.

use kalamu_core::{ExportProfile, ProfileColumn, ProfileError, ProfileStarter};
use tauri::State;

use super::AppState;
use crate::errors::{AppError, CmdResult, id};
use crate::headless::profiles::{self as shared, NotShared};

#[tauri::command]
pub fn list_export_profiles(state: State<'_, AppState>) -> Vec<ExportProfile> {
    crate::lock(&state.profiles).list()
}

#[tauri::command]
pub async fn save_export_profile(
    app: tauri::AppHandle,
    profile: ExportProfile,
) -> CmdResult<ExportProfile> {
    super::with_state(app, move |state| {
        Ok(crate::lock(&state.profiles).save(profile)?)
    })
    .await
}

#[tauri::command]
pub async fn duplicate_export_profile(
    app: tauri::AppHandle,
    id: String,
    name: String,
) -> CmdResult<ExportProfile> {
    super::with_state(app, move |state| {
        Ok(crate::lock(&state.profiles).duplicate(&id, &name)?)
    })
    .await
}

#[tauri::command]
pub async fn delete_export_profile(app: tauri::AppHandle, id: String) -> CmdResult<()> {
    super::with_state(app, move |state| {
        Ok(crate::lock(&state.profiles).delete(&id)?)
    })
    .await
}

/// What keeps the profile from being saved, if anything: checked as it is edited.
#[tauri::command]
pub fn check_export_profile(profile: ExportProfile) -> Option<ProfileError> {
    profile.tidied().check().err()
}

/// The fields a project's analyses answered, for a column to take an answer from.
#[tauri::command]
pub async fn project_answer_fields(
    state: State<'_, AppState>,
    project: kalamu_core::ProjectId,
) -> CmdResult<Vec<kalamu_projects::AnswerField>> {
    let projects = state.projects.clone();
    super::off_thread(move || Ok(projects.answer_fields(project)?)).await
}

/// The columns a new profile starts with.
#[tauri::command]
pub fn profile_starter(starter: ProfileStarter) -> Vec<ProfileColumn> {
    starter.columns()
}

/// Writes the profile as a template another Kalamu imports, its fixed texts only if asked.
#[tauri::command]
pub async fn share_export_profile(
    state: State<'_, AppState>,
    id: String,
    fixed_texts: bool,
    path: String,
) -> CmdResult<()> {
    let profiles = state.profiles.clone();
    super::off_thread(move || {
        let library = crate::lock(&profiles);
        shared::share(&library, &id, fixed_texts, std::path::Path::new(&path))
            .map(|_| ())
            .map_err(|e| match e {
                NotShared::Library(e) => e.into(),
                NotShared::File(e) => crate::errors::file_error(e),
            })
    })
    .await
}

#[tauri::command]
pub async fn import_export_profile(
    state: State<'_, AppState>,
    path: String,
) -> CmdResult<ExportProfile> {
    let profiles = state.profiles.clone();
    super::off_thread(move || {
        let mut library = crate::lock(&profiles);
        shared::import(&mut library, std::path::Path::new(&path)).map_err(|e| match e {
            NotShared::Library(e) => e.into(),
            NotShared::File(e) => AppError::new(id::FILE, e),
        })
    })
    .await
}
