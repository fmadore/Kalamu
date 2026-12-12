//! A project's originals found again (#213): the files its documents name that are not where
//! they say, looked for by their fingerprints in a folder the researcher chose, off the window's
//! thread and stoppable, then, once the researcher confirms, its documents and their jobs pointed
//! at the files found. What is missing is `kalamu_projects`'; the folder is read by
//! `kalamu_media` (never written); pointing is the job database's (`ProjectArchive`).

use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use kalamu_core::originals::set_against;
use kalamu_core::{FoundOriginal, OriginalsProgress, OriginalsSearch, ProjectId, StopSignal};
use tauri::{AppHandle, Emitter, State};

use super::AppState;
use crate::ORIGINALS_PROGRESS_EVENT;
use crate::errors::{AppError, CmdResult, id};

/// The search under way, by its number, to stop it: one at a time, a new one stopping the one
/// before.
static SEARCHING: Mutex<Option<(u64, StopSignal)>> = Mutex::new(None);
static SEARCHES: AtomicU64 = AtomicU64::new(0);

/// Looks through `folder` and its sub-folders for the project's missing originals, by their
/// fingerprints; its progress arrives as [`ORIGINALS_PROGRESS_EVENT`]. Nothing is changed:
/// what is found is only shown until [`relink_originals`] is asked.
#[tauri::command]
pub async fn find_originals(
    app: AppHandle,
    state: State<'_, AppState>,
    project: ProjectId,
    folder: String,
) -> CmdResult<OriginalsSearch> {
    let projects = state.projects.clone();
    let stop = StopSignal::default();
    let number = SEARCHES.fetch_add(1, Ordering::Relaxed);
    if let Some((_, before)) = SEARCHING
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .replace((number, stop.clone()))
    {
        before.stop();
    }
    let signal = stop;
    let searched = super::off_thread(move || {
        let missing = projects.missing_originals(project)?;
        if missing.is_empty() {
            return Ok(set_against(&folder, missing, Default::default()));
        }
        let mut last = Instant::now();
        let mut tell = |p: OriginalsProgress| {
            // A few times a second: a folder of small files is looked through fast.
            if last.elapsed() >= Duration::from_millis(150) {
                last = Instant::now();
                let _ = app.emit(ORIGINALS_PROGRESS_EVENT, p);
            }
        };
        let looked = kalamu_media::look_for(
            Path::new(&folder),
            &missing,
            kalamu_media::Bounds::default(),
            &signal,
            &mut tell,
        )
        .map_err(|e| AppError::new(id::FILE, e))?;
        tracing::info!(
            looked_at = looked.looked_at,
            stopped = looked.stopped,
            cut_short = looked.cut_short,
            "looked for a project's originals"
        );
        Ok(set_against(&folder, missing, looked))
    })
    .await;
    let mut searching = SEARCHING.lock().unwrap_or_else(PoisonError::into_inner);
    if searching.as_ref().is_some_and(|(n, _)| *n == number) {
        *searching = None;
    }
    searched
}

/// Stops the search under way, if any: what it found so far is shown.
#[tauri::command]
pub async fn stop_finding_originals() -> CmdResult<()> {
    if let Some((_, stop)) = SEARCHING
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .as_ref()
    {
        stop.stop();
    }
    Ok(())
}

/// Points the project's documents, and the jobs that read them, at the files found; returns
/// how many documents now name a file found. Each is checked again by the job database: a path
/// the project names with that fingerprint, still missing, and a file found that is there.
#[tauri::command]
pub async fn relink_originals(
    state: State<'_, AppState>,
    project: ProjectId,
    found: Vec<FoundOriginal>,
) -> CmdResult<u32> {
    let archive = state.archive.clone();
    super::off_thread(move || Ok(archive.relink_originals(project, &found)?)).await
}
