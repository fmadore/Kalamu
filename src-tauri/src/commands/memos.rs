//! Analytic memos and fieldnotes attached to documents, themes or quotations.

use std::collections::HashMap;
use std::path::PathBuf;

use kalamu_core::{Memo, MemoId, MemoTarget, ProjectId};
use kalamu_projects::memos_markdown;
use tauri::State;

use super::AppState;
use crate::errors::CmdResult;

/// Lists a project's analytic memos, optionally filtered to one target.
#[tauri::command]
pub fn list_memos(
    state: State<'_, AppState>,
    project: ProjectId,
    target: Option<MemoTarget>,
) -> CmdResult<Vec<Memo>> {
    Ok(state.projects.memos(project, target.as_ref())?)
}

/// Creates or updates a researcher analytic memo.
#[tauri::command]
pub fn save_memo(
    state: State<'_, AppState>,
    project: ProjectId,
    target: MemoTarget,
    title: String,
    body: String,
    id: Option<MemoId>,
) -> CmdResult<Memo> {
    Ok(state
        .projects
        .save_memo(project, target, &title, &body, id)?)
}

/// Deletes an analytic memo by id.
#[tauri::command]
pub fn delete_memo(state: State<'_, AppState>, project: ProjectId, id: MemoId) -> CmdResult<()> {
    Ok(state.projects.delete_memo(project, id)?)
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
        let view = projects.view(project)?;
        let memos = projects.memos(project, None)?;
        let doc_titles: HashMap<_, _> = view
            .documents
            .iter()
            .map(|d| (d.document.id, d.document.title.clone()))
            .collect();
        let md = memos_markdown(&view.project.name, &memos, &doc_titles);
        super::write_text(PathBuf::from(path), md)
    })
    .await
}
