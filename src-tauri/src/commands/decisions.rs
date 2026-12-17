//! A quick decision's results on its job's page: the table of answers, every number read by the
//! engine (`Engine::decision_table`, which `kalamu-cli` prints too), and the job's results
//! written again in one format into a folder chosen, as `kalamu-cli export` writes them.

use kalamu_core::{ExportFormat, JobId};
use kalamu_engine::DecisionTable;
use tauri::State;

use super::AppState;
use crate::errors::{AppError, CmdResult, id};

/// The job's answers, file by file and piece by piece, as far as it has read; no set-up for a
/// job of another task.
#[tauri::command]
pub async fn decision_table(state: State<'_, AppState>, job_id: JobId) -> CmdResult<DecisionTable> {
    let engine = state.engine.clone();
    super::off_thread(move || Ok(engine.decision_table(job_id)?)).await
}

/// The job's results written again in `format` into `folder`, from what is stored: nothing is
/// sent. The files written, by their paths.
#[tauri::command]
pub async fn export_job_to(
    state: State<'_, AppState>,
    job_id: JobId,
    format: ExportFormat,
    folder: String,
) -> CmdResult<Vec<String>> {
    let engine = state.engine.clone();
    super::off_thread(move || {
        let exported = engine.export_to(job_id, format, std::path::Path::new(&folder), None)?;
        // A file that could not be made from its results: the others are written.
        if let Some(problem) = exported.problems.first() {
            return Err(AppError::new(id::FILE, problem));
        }
        Ok(exported
            .files
            .iter()
            .map(|p| p.display().to_string())
            .collect())
    })
    .await
}
