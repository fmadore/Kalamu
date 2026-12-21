//! Analytic memos and fieldnotes attached to documents, themes or quotations.

use std::path::PathBuf;

use kalamu_core::{Memo, MemoId, MemoTarget, ProjectId};
use tauri::State;

use super::AppState;
use crate::errors::CmdResult;

/// Lists a project's analytic memos, optionally filtered to one target.
#[tauri::command]
pub async fn list_memos(
    app: tauri::AppHandle,
    project: ProjectId,
    target: Option<MemoTarget>,
) -> CmdResult<Vec<Memo>> {
    super::with_state(app, move |state| {
        Ok(state.projects.memos(project, target.as_ref())?)
    })
    .await
}

/// Creates or updates a researcher analytic memo.
#[tauri::command]
pub async fn save_memo(
    app: tauri::AppHandle,
    project: ProjectId,
    target: MemoTarget,
    title: String,
    body: String,
    id: Option<MemoId>,
) -> CmdResult<Memo> {
    super::with_state(app, move |state| {
        Ok(state
            .projects
            .save_memo(project, target, &title, &body, id)?)
    })
    .await
}

/// Deletes an analytic memo by id.
#[tauri::command]
pub async fn delete_memo(app: tauri::AppHandle, project: ProjectId, id: MemoId) -> CmdResult<()> {
    super::with_state(app, move |state| {
        Ok(state.projects.delete_memo(project, id)?)
    })
    .await
}

/// Exports all analytic memos of a project as Markdown at `path`.
#[tauri::command]
pub async fn export_memos_markdown(
    state: State<'_, AppState>,
    project: ProjectId,
    path: String,
) -> CmdResult<()> {
    let projects = state.projects.clone();
    super::off_thread(move || {
        let md = projects.memos_export(project)?;
        super::write_text(PathBuf::from(path), md)
    })
    .await
}
