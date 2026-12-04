//! Settings › General › *Storage*: where the data folder is and what each part takes, the
//! copies for listening cleared, and the data folder moved: the destination checked, the copy
//! made off the window's thread with its progress sent to the interface, and the switch at the
//! restart (`crate::storage`). Everything decided is `kalamu_storage`'s, and so are the types
//! the interface reads.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use kalamu_storage::{
    MoveCheck, MoveError, MoveProgress, Places, Plan, Refusal, StorageReport, Switch,
};
use serde::Deserialize;
use tauri::{AppHandle, Emitter, State};
use ts_rs::TS;

use super::AppState;
use crate::errors::{AppError, CmdResult, id};
use crate::platform;

/// Name of the event carrying [`MoveProgress`].
pub const STORAGE_MOVE_EVENT: &str = "storage-move";

/// The copy of a move under way, to stop it.
static COPYING: Mutex<Option<Arc<AtomicBool>>> = Mutex::new(None);

fn shown(path: &Path) -> String {
    platform::shown_path(path).display().to_string()
}

/// The data folder, what each part takes, and where a move stands: measured off the window's
/// thread, from the folders' listings.
#[tauri::command]
pub async fn storage_report(state: State<'_, AppState>) -> CmdResult<StorageReport> {
    let data = state.paths.data.clone();
    let logs = state.paths.logs.clone();
    super::off_thread(move || Ok(report(&data, &logs))).await
}

fn report(data: &Path, logs: &Path) -> StorageReport {
    let at = crate::storage::at_launch();
    let switch = at.map(|a| &a.settled.switch);
    let previous = at
        .and_then(|a| kalamu_storage::pointer::read(&a.pointer))
        .and_then(|p| p.previous)
        .filter(|p| p.is_dir());
    StorageReport {
        folder: shown(data),
        measured: kalamu_storage::measure(data, Some(logs)),
        free: crate::storage::free_space(data).ok(),
        previous: previous.as_deref().map(shown),
        waiting: kalamu_storage::waiting(data).map(|r| shown(&r.to)),
        copying: COPYING
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .is_some(),
        failed: kalamu_storage::failed(data).map(|(to, _)| shown(&to)),
        moved_from: match switch {
            Some(Switch::Moved { from, .. }) => Some(shown(from)),
            _ => None,
        },
        missing: match switch {
            Some(Switch::Missing { folder }) => Some(shown(folder)),
            _ => None,
        },
        can_move: !platform::access().sandboxed,
    }
}

/// A folder of Kalamu's that Settings opens in File Explorer or the Finder.
#[derive(Debug, Clone, Copy, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ShownFolder {
    /// The data folder itself.
    Data,
    /// The job database's safety copies.
    Backups,
    /// The folder of Kalamu's own in the second place for the copies (#304), or the folder
    /// chosen while Kalamu has not made it yet.
    SecondPlace,
}

/// Opens `which` itself in File Explorer or the Finder, as the system's file manager shows it
/// (`platform::shown_path`). Revealing the folder, as rc1 did, opened its parent with it
/// selected. The shell names the folder, so the interface cannot open any other.
#[tauri::command]
pub async fn show_folder(
    app: AppHandle,
    state: State<'_, AppState>,
    database: State<'_, crate::database::Database>,
    which: ShownFolder,
) -> CmdResult<()> {
    use tauri_plugin_opener::OpenerExt;
    let folder = match which {
        ShownFolder::Data => state.paths.data.clone(),
        ShownFolder::Backups => database.protection.folder().to_path_buf(),
        ShownFolder::SecondPlace => {
            let place = database
                .protection
                .second_place()
                .ok_or_else(|| AppError::new(id::FILE_MISSING, "no second place"))?;
            if place.folder.is_dir() {
                place.folder
            } else {
                place.chosen
            }
        }
    };
    if !folder.is_dir() {
        return Err(AppError::new(id::FILE_MISSING, folder.display()));
    }
    app.opener()
        .open_path(shown(&folder), None::<&str>)
        .map_err(|e| AppError::new(id::OPEN, e))
}

/// Removes the copies of recording pieces converted for listening: made again, on this
/// computer and for nothing, the next time one is played. Returns the bytes freed.
#[tauri::command]
pub async fn clear_listening_copies(state: State<'_, AppState>) -> CmdResult<u64> {
    let folder = state.paths.data.join("listening");
    super::off_thread(move || {
        let freed = kalamu_storage::measure(&folder, None).bytes;
        match std::fs::remove_dir_all(&folder) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(AppError::new(id::FILE, e)),
        }
        tracing::info!(bytes = freed, "copies for listening cleared");
        Ok(freed)
    })
    .await
}

/// OneDrive's folders, as Windows names them; on a Mac none of these is set.
pub(crate) fn synced_folders() -> Vec<PathBuf> {
    ["OneDrive", "OneDriveConsumer", "OneDriveCommercial"]
        .iter()
        .filter_map(|name| std::env::var_os(name).map(PathBuf::from))
        .collect()
}

/// A move of the data folder `data` into `chosen`, checked with the places this system and
/// copy know.
fn checked(data: &Path, chosen: &Path) -> Result<Plan, Refusal> {
    let folder_name = crate::storage::at_launch()
        .and_then(|a| a.usual.file_name())
        .or_else(|| data.file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "Kalamu Data".into());
    let synced = synced_folders();
    let maybe: Vec<(PathBuf, String)> = platform::maybe_synced();
    let refused: Vec<PathBuf> = platform::redirected();
    let left: Vec<String> = platform::WEBVIEW_DATA
        .iter()
        .map(|s| (*s).to_string())
        .collect();
    kalamu_storage::plan(
        &Places {
            current: data,
            folder_name: &folder_name,
            synced: &synced,
            maybe_synced: &maybe,
            refused: &refused,
            left_behind: &left,
            free_space: crate::storage::free_space,
        },
        chosen,
    )
}

/// Checks a move of the data folder into `folder`, before the researcher agrees: what it would
/// copy and where, or why it is refused.
#[tauri::command]
pub async fn check_data_move(state: State<'_, AppState>, folder: String) -> CmdResult<MoveCheck> {
    if platform::access().sandboxed {
        return Err(AppError::with(id::MOVE_STORE_BUILD, []));
    }
    let data = state.paths.data.clone();
    // Counting what would be copied reads every listing: off the window's thread.
    super::off_thread(move || Ok(MoveCheck::from(checked(&data, Path::new(&folder))))).await
}

/// Copies the data folder into `folder`, checked as [`check_data_move`] checks it, off the
/// window's thread (the check reads every listing of the folder too); its progress arrives as
/// [`STORAGE_MOVE_EVENT`]. Refused while a job runs or another copy is under way, and in the Mac
/// App Store's build.
#[tauri::command]
pub async fn move_data_folder(
    app: AppHandle,
    state: State<'_, AppState>,
    folder: String,
) -> CmdResult<()> {
    if platform::access().sandboxed {
        return Err(AppError::with(id::MOVE_STORE_BUILD, []));
    }
    if super::window::jobs_running(&state) {
        return Err(AppError::new(id::JOBS_RUNNING, "move the data folder"));
    }
    let data = state.paths.data.clone();
    let plan = super::off_thread(move || {
        checked(&data, Path::new(&folder))
            .map_err(|refusal| AppError::new(id::MOVE_REFUSED, format!("{refusal:?}")))
    })
    .await?;
    let stop = Arc::new(AtomicBool::new(false));
    {
        let mut copying = COPYING.lock().unwrap_or_else(PoisonError::into_inner);
        if copying.is_some() {
            return Err(AppError::with(id::MOVE_BUSY, []));
        }
        *copying = Some(stop.clone());
    }
    tracing::info!(to = %plan.to.display(), bytes = plan.bytes, "copying the data folder");
    std::thread::spawn(move || {
        let mut last = Instant::now();
        let copied = kalamu_storage::copy(&plan, &stop, &mut |p| {
            // A few times a second, and at the end.
            if last.elapsed() >= Duration::from_millis(150) || p.bytes == p.total {
                last = Instant::now();
                let _ = app.emit(
                    STORAGE_MOVE_EVENT,
                    MoveProgress::Copying {
                        bytes: p.bytes,
                        total: p.total,
                        files: p.files,
                        total_files: p.total_files,
                    },
                );
            }
        });
        *COPYING.lock().unwrap_or_else(PoisonError::into_inner) = None;
        let outcome = match copied {
            Ok(request) => {
                tracing::info!(to = %request.to.display(), "data folder copied and checked");
                MoveProgress::Done {
                    to: shown(&request.to),
                }
            }
            Err(MoveError::Stopped) => MoveProgress::Stopped,
            Err(e) => {
                tracing::warn!(error = %e, "the data folder could not be copied");
                MoveProgress::Failed {
                    disk_full: matches!(e, MoveError::DiskFull),
                    reason: e.to_string(),
                }
            }
        };
        let _ = app.emit(STORAGE_MOVE_EVENT, outcome);
    });
    Ok(())
}

/// Stops a copy under way, or forgets a move waiting for the restart and removes its copy.
#[tauri::command]
pub async fn cancel_data_move(state: State<'_, AppState>) -> CmdResult<()> {
    if let Some(stop) = COPYING
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .as_ref()
    {
        stop.store(true, Ordering::SeqCst);
        return Ok(());
    }
    let data = state.paths.data.clone();
    super::off_thread(move || {
        kalamu_storage::cancel(&data).map_err(|e| AppError::new(id::FILE, e))?;
        tracing::info!("the move of the data folder was cancelled");
        Ok(())
    })
    .await
}

/// Restarts Kalamu to finish a move whose copy waits: the switch is made before anything opens
/// a file. Refused while a job runs.
#[tauri::command]
pub fn restart_to_move(app: AppHandle, state: State<'_, AppState>) -> CmdResult<()> {
    if super::window::jobs_running(&state) {
        return Err(AppError::new(id::JOBS_RUNNING, "move the data folder"));
    }
    tracing::info!("restarting to move the data folder");
    // Files left out of date are written, and Whisper let go, as at any exit.
    app.request_restart();
    Ok(())
}
