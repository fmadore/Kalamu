//! Project search: the passages of a project's documents that hold some words, found in the
//! local index of their corrected text. Nothing is sent; the index is brought up to date with
//! the store before each search, or ahead of it when the search opens, on a thread of its own so
//! the window stays free, telling the interface how far it has got.

use std::path::Path;
use std::sync::atomic::Ordering;

use kalamu_core::ProjectId;
use kalamu_core::dated::TimeStep;
use kalamu_projects::{Timeline, TimelineGroup};
use kalamu_search::{
    Concordance, ConcordanceRequest, MAX_LINES, QuotationReport, SearchError, SearchProgress,
    SearchRequest, SearchView, TextScope,
};
use kalamu_shell::quotations::NotChecked;
use tauri::{AppHandle, Emitter, State};

use super::projects::{write_table, written_otherwise};
use super::{AppState, Asked, off_thread};
use crate::SEARCH_PROGRESS_EVENT;
use crate::errors::CmdResult;

/// Tells the interface how far a project's text is prepared.
pub(super) fn tell(app: &AppHandle, project_id: ProjectId) -> impl Fn(u32, u32) {
    let app = app.clone();
    move |done, total| {
        let _ = app.emit(
            SEARCH_PROGRESS_EVENT,
            SearchProgress {
                project_id,
                done,
                total,
            },
        );
    }
}

/// Searches a project. A search begun while another is still indexing stops the older one,
/// which answers `search.stopped`.
#[tauri::command]
pub async fn project_search(
    app: AppHandle,
    state: State<'_, AppState>,
    project: ProjectId,
    request: SearchRequest,
) -> CmdResult<SearchView> {
    let generation = state.search_generation.clone();
    let mine = generation.fetch_add(1, Ordering::SeqCst) + 1;
    let search = state.search.clone();
    let engine = state.engine.clone();
    off_thread(move || {
        let stop = || generation.load(Ordering::SeqCst) != mine;
        let mut view = search.search(project, &request, &stop, &tell(&app, project))?;
        kalamu_shell::search::mark_stale(&engine, &mut view);
        Ok(view)
    })
    .await
}

/// Empties the index; the next search makes again what it needs from the results.
#[tauri::command]
pub async fn rebuild_search_index(state: State<'_, AppState>) -> CmdResult<()> {
    state.search_generation.fetch_add(1, Ordering::SeqCst);
    let search = state.search.clone();
    off_thread(move || Ok(search.rebuild()?)).await
}

/// Prepares the text of every result of a project ahead of its first search, telling the
/// interface how far it has got. A search begun meanwhile stops it, and finishes what it needs
/// itself; so does a newer preparation. Stopped, it answers without an error.
#[tauri::command]
pub async fn prepare_project_search(
    app: AppHandle,
    state: State<'_, AppState>,
    project: ProjectId,
) -> CmdResult<()> {
    let searches = state.search_generation.clone();
    let preparations = state.search_preparation.clone();
    let search_seen = searches.load(Ordering::SeqCst);
    let mine = preparations.fetch_add(1, Ordering::SeqCst) + 1;
    let search = state.search.clone();
    let prepared = off_thread(move || {
        let stop = || {
            searches.load(Ordering::SeqCst) != search_seen
                || preparations.load(Ordering::SeqCst) != mine
        };
        Ok(search.prepare(project, &stop, &tell(&app, project)))
    })
    .await?;
    match prepared {
        Ok(_) | Err(SearchError::Stopped) => Ok(()),
        Err(e) => Err(e.into()),
    }
}

/// Every place a word stands in a project's documents, with the words around it (#479). Stops
/// a search or another concordance still under way, as a newer search does.
#[tauri::command]
pub async fn project_concordance(
    app: AppHandle,
    state: State<'_, AppState>,
    project: ProjectId,
    request: ConcordanceRequest,
) -> CmdResult<Concordance> {
    let generation = state.search_generation.clone();
    let mine = generation.fetch_add(1, Ordering::SeqCst) + 1;
    let search = state.search.clone();
    off_thread(move || {
        let stop = || generation.load(Ordering::SeqCst) != mine;
        let tell = tell(&app, project);
        Ok(search.concordance(project, &request, Some(MAX_LINES), &stop, &tell)?)
    })
    .await
}

/// Writes a concordance whole, every line of it, or its counts by document, as a workbook at
/// `path` and as CSV beside it. Returns the files written under another name.
#[tauri::command]
pub async fn export_concordance(
    state: State<'_, AppState>,
    project: ProjectId,
    request: ConcordanceRequest,
    counts: bool,
    path: String,
) -> CmdResult<Vec<String>> {
    let search = state.search.clone();
    let ledger = state.exports.clone();
    off_thread(move || {
        let limit = counts.then_some(0);
        let found = search.concordance(project, &request, limit, &|| false, &|_, _| {})?;
        let table = if counts {
            found.documents_table()
        } else {
            found.lines_table()
        };
        write_table(Path::new(&path), Asked::Workbook, &table, &ledger)
    })
    .await
}

/// Looks for one quotation in a project's documents, and says what differs (#478).
#[tauri::command]
pub async fn check_quotation(
    app: AppHandle,
    state: State<'_, AppState>,
    project: ProjectId,
    text: String,
    scope: TextScope,
) -> CmdResult<QuotationReport> {
    let generation = state.search_generation.clone();
    let mine = generation.fetch_add(1, Ordering::SeqCst) + 1;
    let search = state.search.clone();
    off_thread(move || {
        let stop = || generation.load(Ordering::SeqCst) != mine;
        let tell = tell(&app, project);
        Ok(search.check_quotation(project, &text, &scope, &stop, &tell)?)
    })
    .await
}

/// Checks every quotation of the draft at `path`, which is only read (#478).
#[tauri::command]
pub async fn check_draft(
    app: AppHandle,
    state: State<'_, AppState>,
    project: ProjectId,
    path: String,
    scope: TextScope,
) -> CmdResult<QuotationReport> {
    let generation = state.search_generation.clone();
    let mine = generation.fetch_add(1, Ordering::SeqCst) + 1;
    let search = state.search.clone();
    off_thread(move || {
        let stop = || generation.load(Ordering::SeqCst) != mine;
        let tell = tell(&app, project);
        kalamu_shell::quotations::check_draft(
            &search,
            project,
            Path::new(&path),
            &scope,
            &stop,
            &tell,
        )
        .map_err(|e| match e {
            NotChecked::Draft(e) => kalamu_engine::EngineError::Media(e).into(),
            NotChecked::Search(e) => e.into(),
        })
    })
    .await
}

/// Writes what a check found, as it was shown: a workbook at `path`, and beside it the same as
/// CSV and a Word report to print. Returns the files written under another name.
#[tauri::command]
pub async fn export_quotations(
    state: State<'_, AppState>,
    report: QuotationReport,
    path: String,
) -> CmdResult<Vec<String>> {
    let ledger = state.exports.clone();
    off_thread(move || {
        written_otherwise(kalamu_shell::quotations::write(
            Path::new(&path),
            &report,
            &ledger,
        ))
    })
    .await
}

/// A project's documents over time, by the dates their descriptions give (#482).
#[tauri::command]
pub async fn project_timeline(
    state: State<'_, AppState>,
    project: ProjectId,
    groups: Vec<TimelineGroup>,
    step: TimeStep,
) -> CmdResult<Timeline> {
    let projects = state.projects.clone();
    off_thread(move || Ok(projects.timeline(project, &groups, step)?)).await
}

/// Writes a timeline's counts as a workbook at `path` and as CSV beside it.
#[tauri::command]
pub async fn export_timeline(
    state: State<'_, AppState>,
    project: ProjectId,
    groups: Vec<TimelineGroup>,
    step: TimeStep,
    path: String,
) -> CmdResult<Vec<String>> {
    let projects = state.projects.clone();
    let ledger = state.exports.clone();
    off_thread(move || {
        let table = projects.timeline(project, &groups, step)?.table();
        write_table(Path::new(&path), Asked::Workbook, &table, &ledger)
    })
    .await
}
