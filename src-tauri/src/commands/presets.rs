//! Prompt presets.

use kalamu_core::Task;
use kalamu_prompts::Preset;
use tauri::State;

use super::AppState;
use crate::errors::{AppError, CmdResult, id};

#[tauri::command]
pub fn list_presets(state: State<'_, AppState>, task: Option<Task>) -> Vec<Preset> {
    state.engine.with_prompts(|p| p.list(task))
}

#[tauri::command]
pub async fn save_preset(app: tauri::AppHandle, preset: Preset) -> CmdResult<Preset> {
    super::with_state(app, move |state| {
        Ok(state.engine.with_prompts(|p| p.save(preset))?)
    })
    .await
}

/// Deletes a user preset, or resets an edited default.
#[tauri::command]
pub async fn delete_preset(app: tauri::AppHandle, id: String) -> CmdResult<()> {
    super::with_state(app, move |state| {
        Ok(state.engine.with_prompts(|p| p.delete(&id))?)
    })
    .await
}

#[tauri::command]
pub async fn duplicate_preset(
    app: tauri::AppHandle,
    id: String,
    name: String,
) -> CmdResult<Preset> {
    super::with_state(app, move |state| {
        Ok(state.engine.with_prompts(|p| p.duplicate(&id, &name))?)
    })
    .await
}

#[tauri::command]
pub async fn export_presets(
    state: State<'_, AppState>,
    ids: Vec<String>,
    path: String,
) -> CmdResult<()> {
    let engine = state.engine.clone();
    super::off_thread(move || {
        let json = engine.with_prompts(|p| p.export(&ids))?;
        super::write_text(path.into(), json)
    })
    .await
}

#[tauri::command]
pub async fn import_presets(state: State<'_, AppState>, path: String) -> CmdResult<Vec<Preset>> {
    let engine = state.engine.clone();
    super::off_thread(move || {
        let json = std::fs::read_to_string(&path).map_err(|e| AppError::new(id::FILE, e))?;
        Ok(engine.with_prompts(|p| p.import(&json))?)
    })
    .await
}
