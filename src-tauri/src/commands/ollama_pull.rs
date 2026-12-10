//! A suggested model downloaded by Ollama on this computer, asked from Settings › *Other
//! servers* (#374). Wiring only: the list is the catalogue's (`ollama_suggested.json`, shipped
//! with the app), the download the providers' (`own::pull`, refused for any address but this
//! computer); here the free space checked first, one download at a time, its progress sent to
//! the interface and its stop. The download is Ollama's, from ollama.com
//! ([decision](../../../docs/decisions/2026-11-26-a-server-of-the-researchers-own.md)).

use std::sync::{Mutex, MutexGuard, OnceLock};

use kalamu_catalog::{SuggestedModel, ollama_suggested_without, ollama_suggestion};
use kalamu_core::StopSignal;
use kalamu_core::address::{checked_address, on_this_computer};
use kalamu_core::pull::PullEnd;
use kalamu_providers::own::{self, PullError};
use tauri::{AppHandle, Emitter, Manager, State};

use super::AppState;
use crate::OLLAMA_PULL_EVENT;
use crate::errors::{AppError, CmdResult};

/// The download under way's stop; none while nothing downloads.
fn pulling() -> MutexGuard<'static, Option<StopSignal>> {
    static PULLING: OnceLock<Mutex<Option<StopSignal>>> = OnceLock::new();
    PULLING
        .get_or_init(|| Mutex::new(None))
        .lock()
        .unwrap_or_else(|p| p.into_inner())
}

/// Clears the download under way on every way out, an error included.
struct Pulling;

impl Drop for Pulling {
    fn drop(&mut self) {
        *pulling() = None;
    }
}

/// A download refused or failed: the sentence names the model or the host; Ollama's own
/// words, where it gave some, are the detail.
fn pull_error(e: &PullError) -> AppError {
    let mut error = AppError::with(e.code(), e.params());
    error.detail = e.words().map(str::to_string);
    error
}

/// The suggested models not among `models`, the models Ollama on this computer lists now: a
/// model already there is never offered again.
#[tauri::command]
pub fn ollama_suggestions(models: Vec<String>) -> Vec<SuggestedModel> {
    ollama_suggested_without(&models)
}

/// Asks Ollama at `address`, which must be this computer, to download `model`, which must be
/// on the suggested list, once the disk where Ollama keeps its models by default has room for
/// it. Its progress goes to the interface as [`OLLAMA_PULL_EVENT`]; [`stop_ollama_pull`] ends
/// it, Ollama keeping what came down. Returns once Ollama says the model is there, or stopped.
#[tauri::command]
pub async fn pull_ollama_model(
    app: AppHandle,
    state: State<'_, AppState>,
    address: String,
    model: String,
) -> CmdResult<PullEnd> {
    let Some(suggested) = ollama_suggestion(&model) else {
        return Err(AppError::with(
            "ollama.pull_not_suggested",
            [("model", model)],
        ));
    };
    // Refused before the disk is looked at; `own::pull` refuses again.
    let Some(address) = checked_address(&address)
        .ok()
        .filter(|a| on_this_computer(a))
    else {
        let host = own::host_of(&address);
        return Err(pull_error(&PullError::NotThisComputer { host }));
    };
    // Where Ollama keeps its models by default, or where `OLLAMA_MODELS` in Kalamu's own
    // environment says: Ollama may have been started with another, which no check here can
    // know, and then its own failure says the disk is full.
    if let Some(bytes) = suggested.download_bytes {
        let home = app.path().home_dir().ok();
        let setting = std::env::var_os("OLLAMA_MODELS");
        if let Some(folder) = own::ollama_models_folder(home.as_deref(), setting.as_deref()) {
            crate::storage::room_at(&folder, kalamu_core::disk::room_to_write(bytes))?;
        }
    }
    let stop = StopSignal::default();
    {
        let mut current = pulling();
        if current.is_some() {
            return Err(AppError::with("ollama.pull_busy", []));
        }
        *current = Some(stop.clone());
    }
    let _pulling = Pulling;
    let tell = app.clone();
    let ended = own::pull(
        &state.http,
        &address,
        &suggested.id,
        &stop,
        move |progress| {
            let _ = tell.emit(OLLAMA_PULL_EVENT, progress);
        },
    )
    .await;
    match &ended {
        Ok(end) => tracing::info!(model = %suggested.id, ?end, "a model pulled by Ollama here"),
        Err(e) => tracing::warn!(model = %suggested.id, error = %e, "a model not pulled"),
    }
    ended.map_err(|e| pull_error(&e))
}

/// Stops the download under way: the connection is closed, Ollama stops and keeps what came
/// down, and the download asked again goes on from there.
#[tauri::command]
pub fn stop_ollama_pull() {
    if let Some(stop) = pulling().as_ref() {
        stop.stop();
    }
}
