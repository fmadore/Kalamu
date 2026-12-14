//! Pipelines: a job's settings saved under a name.

use kalamu_prompts::Pipeline;
use tauri::State;

use super::AppState;
use crate::errors::{AppError, CmdResult, id};

#[tauri::command]
pub fn list_pipelines(state: State<'_, AppState>) -> Vec<Pipeline> {
    crate::lock(&state.pipelines).list()
}

#[tauri::command]
pub fn save_pipeline(state: State<'_, AppState>, pipeline: Pipeline) -> CmdResult<Pipeline> {
    Ok(crate::lock(&state.pipelines).save(pipeline)?)
}

#[tauri::command]
pub fn delete_pipeline(state: State<'_, AppState>, id: String) -> CmdResult<()> {
    Ok(crate::lock(&state.pipelines).delete(&id)?)
}

/// Writes the pipeline's record twice, side by side: the JSON file another Kalamu imports
/// at `path`, and the same as Markdown for a methods section, whose path it returns.
#[tauri::command]
pub async fn export_pipeline(
    state: State<'_, AppState>,
    id: String,
    path: String,
) -> CmdResult<String> {
    let pipelines = state.pipelines.clone();
    let engine = state.engine.clone();
    super::off_thread(move || {
        let pipeline = crate::lock(&pipelines).get(&id)?;
        let file = engine.pipeline_file(pipeline)?;
        super::write_record(
            std::path::Path::new(&path),
            file.to_json()?,
            file.to_markdown(),
        )
    })
    .await
}

/// Adds a shared pipeline and the presets it brings.
#[tauri::command]
pub async fn import_pipeline(state: State<'_, AppState>, path: String) -> CmdResult<Pipeline> {
    let pipelines = state.pipelines.clone();
    let engine = state.engine.clone();
    super::off_thread(move || {
        let json = std::fs::read_to_string(&path).map_err(|e| AppError::new(id::FILE, e))?;
        let mut pipelines = crate::lock(&pipelines);
        Ok(engine.with_prompts(|prompts| pipelines.import(&json, prompts))?)
    })
    .await
}
