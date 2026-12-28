//! Pipelines: a job's settings saved under a name.

use kalamu_core::JobId;
use kalamu_prompts::Pipeline;
use tauri::State;

use super::AppState;
use crate::errors::{AppError, CmdResult, id};

#[tauri::command]
pub fn list_pipelines(state: State<'_, AppState>) -> Vec<Pipeline> {
    crate::lock(&state.pipelines).list()
}

/// A job's set-up as a pipeline that is not saved, for New job to read other files as that job
/// read its own.
#[tauri::command]
pub async fn job_pipeline(app: tauri::AppHandle, id: JobId) -> CmdResult<Pipeline> {
    super::with_state(app, move |state| Ok(state.engine.pipeline_of(id)?)).await
}

/// Saves a pipeline under its name. A name already used is refused (`prompt.pipeline_taken`)
/// unless `replace`, which the interface passes once the researcher has agreed.
#[tauri::command]
pub async fn save_pipeline(
    app: tauri::AppHandle,
    pipeline: Pipeline,
    replace: bool,
) -> CmdResult<Pipeline> {
    super::with_state(app, move |state| {
        let mut pipelines = crate::lock(&state.pipelines);
        Ok(if replace {
            pipelines.replace(pipeline)
        } else {
            pipelines.save(pipeline)
        }?)
    })
    .await
}

#[tauri::command]
pub async fn delete_pipeline(app: tauri::AppHandle, id: String) -> CmdResult<()> {
    super::with_state(app, move |state| {
        Ok(crate::lock(&state.pipelines).delete(&id)?)
    })
    .await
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
