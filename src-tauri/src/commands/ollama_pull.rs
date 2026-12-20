//! A suggested model downloaded by Ollama on this computer, or by a server marked as another
//! computer through an address on this one (an SSH tunnel's, #502), asked from Settings ›
//! *Ollama and other servers* (#374). Wiring only: the list is the catalogue's (`ollama_suggested.json`, shipped
//! with the app), the download the providers' (`own::pull`, refused for any address but this
//! computer); the checks before asking (suggested, this computer, room on the disk) are
//! `kalamu_shell::ollama`'s, which `kalamu-cli ollama pull` makes too; here one download at a time,
//! its progress sent to the interface and its stop. The download is Ollama's, from ollama.com
//! ([decision](../../../docs/decisions/2026-11-26-a-server-of-the-researchers-own.md)).

use std::sync::{Mutex, MutexGuard, OnceLock};

use kalamu_catalog::OllamaSuggestions;
use kalamu_core::StopSignal;
use kalamu_core::pull::PullEnd;
use kalamu_providers::own::{self, PullError};
use tauri::{AppHandle, Emitter, Manager, State};

use super::AppState;
use crate::OLLAMA_PULL_EVENT;
use crate::errors::{AppError, CmdResult, id};
use kalamu_shell::ollama::{self as shared, PullRefused, checked_pull};

/// The download under way's stop; none while nothing downloads.
fn pulling() -> MutexGuard<'static, Option<StopSignal>> {
    static PULLING: OnceLock<Mutex<Option<StopSignal>>> = OnceLock::new();
    crate::lock(PULLING.get_or_init(|| Mutex::new(None)))
}

/// Clears the download under way on every way out, an error included.
struct Pulling;

impl Drop for Pulling {
    fn drop(&mut self) {
        *pulling() = None;
    }
}

/// A download refused or failed: the sentence names the model or the host; Ollama's own
/// words, where it gave some, are the detail. Ollama unable to reach ollama.com is said to be on
/// the server's side for a server on another computer (`another_computer`).
fn pull_error(e: &PullError, another_computer: bool) -> AppError {
    let code = match e {
        PullError::RegistryLookup { .. } if another_computer => {
            id::OLLAMA_PULL_SERVER_REGISTRY_LOOKUP
        }
        PullError::RegistryUnreachable { .. } if another_computer => {
            id::OLLAMA_PULL_SERVER_REGISTRY_UNREACHABLE
        }
        _ => e.code(),
    };
    let mut error = AppError::with(code, e.params());
    error.detail = e.words().map(str::to_string);
    error
}

/// The suggested models not among `models`, the models the server lists now (a model already
/// there is never offered again), chosen for `memory_gb` when the server is on another computer
/// (`another_computer`) and its memory is typed ([`shared::suggestions`]).
#[tauri::command]
pub fn ollama_suggestions(
    models: Vec<String>,
    another_computer: bool,
    memory_gb: Option<u32>,
) -> OllamaSuggestions {
    shared::suggestions(&models, another_computer, memory_gb)
}

/// Asks Ollama at `address`, which must be this computer's (an SSH tunnel's end included), to
/// download `model`, which must be on the suggested list, once the disk where Ollama keeps its
/// models by default has room for it; for a server on another computer (`another_computer`),
/// whose disk nothing here can see, without that check. Its progress goes to the interface as [`OLLAMA_PULL_EVENT`]; [`stop_ollama_pull`] ends
/// it, Ollama keeping what came down. Returns once Ollama says the model is there, or stopped.
#[tauri::command]
pub async fn pull_ollama_model(
    app: AppHandle,
    state: State<'_, AppState>,
    address: String,
    model: String,
    another_computer: bool,
) -> CmdResult<PullEnd> {
    let home = app.path().home_dir().ok();
    let (address, suggested) = checked_pull(&address, &model, home.as_deref(), another_computer)
        .map_err(|e| match e {
            PullRefused::NotSuggested { model } => {
                AppError::with(id::OLLAMA_PULL_NOT_SUGGESTED, [("model", model)])
            }
            PullRefused::Pull(e) => pull_error(&e, another_computer),
            PullRefused::Room(e) => e.into(),
        })?;
    let stop = StopSignal::default();
    {
        let mut current = pulling();
        if current.is_some() {
            return Err(AppError::with(id::OLLAMA_PULL_BUSY, []));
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
    ended.map_err(|e| pull_error(&e, another_computer))
}

/// Stops the download under way: the connection is closed, Ollama stops and keeps what came
/// down, and the download asked again goes on from there.
#[tauri::command]
pub fn stop_ollama_pull() {
    if let Some(stop) = pulling().as_ref() {
        stop.stop();
    }
}
