//! Reused passages (#672): the passages a document of a project shares with the others, what the
//! researcher says of each, and both written as tables. Found in the search's local index;
//! nothing is sent.

use std::path::Path;
use std::sync::atomic::Ordering;

use kalamu_core::{JobId, ProjectId, SourceId};
use kalamu_search::{
    DecidedReuse, ReadDocument, ReuseMark, ReuseReport, ReuseRequest, ReuseSaid, decisions_table,
};
use tauri::{AppHandle, State};

use super::projects::write_table;
use super::search::tell;
use super::{AppState, Asked, off_thread};
use crate::errors::CmdResult;

/// The passages a document shares with the others. Stops a search still under way, as a newer
/// search does.
#[tauri::command]
pub async fn project_reused(
    app: AppHandle,
    state: State<'_, AppState>,
    project: ProjectId,
    request: ReuseRequest,
) -> CmdResult<ReuseReport> {
    let generation = state.search_generation.clone();
    let mine = generation.fetch_add(1, Ordering::SeqCst) + 1;
    let search = state.search.clone();
    off_thread(move || {
        let stop = || generation.load(Ordering::SeqCst) != mine;
        Ok(search.reused(project, &request, &stop, &tell(&app, project))?)
    })
    .await
}

/// The documents of projects that a job's file is: where some of its words can be looked for
/// from its review.
#[tauri::command]
pub async fn documents_read(
    state: State<'_, AppState>,
    job: JobId,
    source: SourceId,
) -> CmdResult<Vec<ReadDocument>> {
    let search = state.search.clone();
    off_thread(move || Ok(search.documents_read(job, source)?)).await
}

/// Keeps what the researcher says of a passage as it was shown, or takes it back. How it is
/// marked then.
#[tauri::command]
pub async fn say_reused(
    state: State<'_, AppState>,
    project: ProjectId,
    said: ReuseSaid,
) -> CmdResult<Option<ReuseMark>> {
    let search = state.search.clone();
    off_thread(move || Ok(search.say_reused(project, &said)?)).await
}

/// Everything said of the project's passages, and whether both texts still read so.
#[tauri::command]
pub async fn reuse_decisions(
    app: AppHandle,
    state: State<'_, AppState>,
    project: ProjectId,
) -> CmdResult<Vec<DecidedReuse>> {
    let generation = state.search_generation.clone();
    let mine = generation.fetch_add(1, Ordering::SeqCst) + 1;
    let search = state.search.clone();
    off_thread(move || {
        let stop = || generation.load(Ordering::SeqCst) != mine;
        Ok(search.reuse_decisions(project, &stop, &tell(&app, project))?)
    })
    .await
}

/// Writes the passages found, as they were shown, as a workbook at `path` and as CSV beside it.
/// Returns the files written under another name.
#[tauri::command]
pub async fn export_reused(
    state: State<'_, AppState>,
    report: ReuseReport,
    path: String,
) -> CmdResult<Vec<String>> {
    let ledger = state.exports.clone();
    off_thread(move || write_table(Path::new(&path), Asked::Workbook, &report.table(), &ledger))
        .await
}

/// Writes everything said of the project's passages in the same two files.
#[tauri::command]
pub async fn export_reuse_decisions(
    state: State<'_, AppState>,
    project: ProjectId,
    path: String,
) -> CmdResult<Vec<String>> {
    let search = state.search.clone();
    let ledger = state.exports.clone();
    off_thread(move || {
        let decided = search.reuse_decisions(project, &|| false, &|_, _| {})?;
        write_table(
            Path::new(&path),
            Asked::Workbook,
            &decisions_table(&decided),
            &ledger,
        )
    })
    .await
}
