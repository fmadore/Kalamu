//! Where a job's translations are worth reading against their originals (#679): how many passages
//! are left to look at and the page of the first, for the job's page; one found right in the
//! review, or no longer; and the report. `kalamu-cli translation` does the same through the
//! engine. No model is asked, and the translations are left as they are.

use kalamu_core::{JobId, ProjectError, SetupId, SourceId};
use kalamu_engine::TranslationChecks;
use tauri::AppHandle;

use super::{Asked, with_state, write_table};
use crate::errors::{AppError, CmdResult};

/// How a job's translations stand; none for a job that translates nothing.
#[tauri::command]
pub async fn translation_checks(
    app: AppHandle,
    job_id: JobId,
) -> CmdResult<Option<TranslationChecks>> {
    with_state(app, move |state| {
        let report = state.engine.translation_report(job_id, None, None)?;
        Ok(report.map(|report| report.checks()))
    })
    .await
}

/// Keeps that the researcher found a passage's translation right, or no longer does.
#[tauri::command]
pub async fn accept_translation_doubt(
    app: AppHandle,
    job_id: JobId,
    setup_id: SetupId,
    source_id: SourceId,
    index: u32,
    key: String,
    accepted: bool,
) -> CmdResult<()> {
    with_state(app, move |state| {
        let engine = &state.engine;
        Ok(engine.accept_translation_doubt(job_id, setup_id, source_id, index, &key, accepted)?)
    })
    .await
}

/// Writes the report on every page of the job as JSON at `path`, with the passages as a
/// workbook and as CSV beside it.
#[tauri::command]
pub async fn export_translation_report(
    app: AppHandle,
    job_id: JobId,
    path: String,
) -> CmdResult<Vec<String>> {
    with_state(app, move |state| {
        let report = state.engine.translation_report(job_id, None, None)?;
        let Some(report) = report else {
            return Ok(Vec::new());
        };
        let failed = |said: String| AppError::from(ProjectError::Export(said));
        let json = report.json().map_err(|e| failed(e.to_string()))?;
        let (path, table) = (std::path::Path::new(&path), report.table());
        write_table(path, Asked::Json(json), &table, failed, &state.exports)
    })
    .await
}
