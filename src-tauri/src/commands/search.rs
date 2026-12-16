//! Project search: the passages of a project's documents that hold some words, found in the
//! local index of their corrected text. Nothing is sent; the index is brought up to date with
//! the store before each search, or ahead of it when the search opens, on a thread of its own so
//! the window stays free, telling the interface how far it has got.

use std::sync::atomic::Ordering;

use kalamu_core::ProjectId;
use kalamu_search::{SearchError, SearchProgress, SearchRequest, SearchView};
use tauri::{AppHandle, Emitter, State};

use super::{AppState, off_thread};
use crate::SEARCH_PROGRESS_EVENT;
use crate::errors::CmdResult;

/// Tells the interface how far a project's text is prepared.
fn tell(app: &AppHandle, project_id: ProjectId) -> impl Fn(u32, u32) {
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
        crate::headless::search::mark_stale(&engine, &mut view);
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
