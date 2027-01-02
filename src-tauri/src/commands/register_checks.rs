//! Pre-export register checks (#678): saved named check sets, preview, opt-in attachment, local
//! evaluation, finding dispositions (acknowledge with note, defer, reopen) and exceptions export.
//! Shares the check-set library (`kalamu_shell::register_checks`) and engine logic with
//! `kalamu-cli checks`. No model or network call is ever made.

use std::path::Path;

use kalamu_core::records::checks::{exceptions_json, exceptions_table};
use kalamu_core::{
    CheckPreview, FindingDecisionKind, JobId, ProjectError, RegisterCheckReport, RegisterCheckSet,
    SetupId,
};
use kalamu_prompts::PromptError;
use kalamu_shell::register_checks::{self as shared, RegisterChecksError};
use tauri::{AppHandle, State};

use super::{AppState, Asked, with_state, write_table};
use crate::errors::{AppError, CmdResult, id};

#[tauri::command]
pub async fn list_register_check_sets(
    state: State<'_, AppState>,
) -> CmdResult<Vec<RegisterCheckSet>> {
    let sets = state.register_checks.clone();
    super::off_thread(move || Ok(crate::lock(&sets).list())).await
}

#[tauri::command]
pub async fn save_register_check_set(
    state: State<'_, AppState>,
    check_set: RegisterCheckSet,
) -> CmdResult<RegisterCheckSet> {
    let sets = state.register_checks.clone();
    super::off_thread(move || Ok(crate::lock(&sets).save(check_set)?)).await
}

#[tauri::command]
pub async fn duplicate_register_check_set(
    state: State<'_, AppState>,
    id: String,
    name: String,
) -> CmdResult<RegisterCheckSet> {
    let sets = state.register_checks.clone();
    super::off_thread(move || Ok(crate::lock(&sets).duplicate(&id, &name)?)).await
}

#[tauri::command]
pub async fn delete_register_check_set(state: State<'_, AppState>, id: String) -> CmdResult<()> {
    let sets = state.register_checks.clone();
    super::off_thread(move || Ok(crate::lock(&sets).delete(&id)?)).await
}

#[tauri::command]
pub async fn export_register_check_sets(
    state: State<'_, AppState>,
    ids: Vec<String>,
    path: String,
) -> CmdResult<()> {
    let sets = state.register_checks.clone();
    super::off_thread(move || {
        shared::export(&crate::lock(&sets), &ids, Path::new(&path)).map_err(app_error)
    })
    .await
}

#[tauri::command]
pub async fn import_register_check_sets(
    state: State<'_, AppState>,
    path: String,
) -> CmdResult<Vec<RegisterCheckSet>> {
    let sets = state.register_checks.clone();
    super::off_thread(move || {
        shared::import(&mut crate::lock(&sets), Path::new(&path)).map_err(app_error)
    })
    .await
}

#[tauri::command]
pub async fn preview_register_checks(
    app: AppHandle,
    job_id: JobId,
    setup_id: Option<SetupId>,
    check_set: RegisterCheckSet,
) -> CmdResult<CheckPreview> {
    with_state(app, move |state| {
        Ok(state
            .engine
            .preview_register_checks(job_id, setup_id, &check_set)?)
    })
    .await
}

#[tauri::command]
pub async fn attach_register_checks(
    app: AppHandle,
    job_id: JobId,
    setup_id: Option<SetupId>,
    check_set: RegisterCheckSet,
) -> CmdResult<RegisterCheckReport> {
    with_state(app, move |state| {
        Ok(state
            .engine
            .attach_register_checks(job_id, setup_id, check_set)?)
    })
    .await
}

#[tauri::command]
pub async fn detach_register_checks(
    app: AppHandle,
    job_id: JobId,
    setup_id: Option<SetupId>,
) -> CmdResult<()> {
    with_state(app, move |state| {
        Ok(state.engine.detach_register_checks(job_id, setup_id)?)
    })
    .await
}

#[tauri::command]
pub async fn register_check_report(
    app: AppHandle,
    job_id: JobId,
    setup_id: Option<SetupId>,
) -> CmdResult<Option<RegisterCheckReport>> {
    with_state(app, move |state| {
        Ok(state.engine.register_check_report(job_id, setup_id)?)
    })
    .await
}

#[tauri::command]
pub async fn decide_register_finding(
    app: AppHandle,
    job_id: JobId,
    setup_id: SetupId,
    finding_key: String,
    decision: FindingDecisionKind,
    note: String,
) -> CmdResult<RegisterCheckReport> {
    with_state(app, move |state| {
        Ok(state
            .engine
            .decide_register_finding(job_id, setup_id, &finding_key, decision, &note)?)
    })
    .await
}

#[tauri::command]
pub async fn reopen_register_finding(
    app: AppHandle,
    job_id: JobId,
    setup_id: SetupId,
    finding_key: String,
) -> CmdResult<RegisterCheckReport> {
    with_state(app, move |state| {
        Ok(state
            .engine
            .reopen_register_finding(job_id, setup_id, &finding_key)?)
    })
    .await
}

#[tauri::command]
pub async fn export_register_exceptions(
    app: AppHandle,
    job_id: JobId,
    setup_id: Option<SetupId>,
    path: String,
) -> CmdResult<Vec<String>> {
    with_state(app, move |state| {
        let report = state.engine.register_check_report(job_id, setup_id)?;
        let Some(report) = report else {
            return Ok(Vec::new());
        };
        let failed = |said: String| AppError::from(ProjectError::Export(said));
        let json = exceptions_json(&report).map_err(|e| failed(e.to_string()))?;
        let table = exceptions_table(&report);
        write_table(
            Path::new(&path),
            Asked::Json(json),
            &table,
            failed,
            &state.exports,
        )
    })
    .await
}

fn app_error(e: RegisterChecksError) -> AppError {
    match e {
        RegisterChecksError::Library(e) => e.into(),
        RegisterChecksError::File(_, e) => AppError::new(id::FILE, e),
        RegisterChecksError::NotFound(asked) => PromptError::NotFound(asked).into(),
    }
}
