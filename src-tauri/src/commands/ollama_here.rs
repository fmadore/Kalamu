//! Ollama on this computer, found without a terminal (#374): Settings › *Other servers* asks,
//! once as it opens, whether Ollama answers at its usual address and is not added yet. Wiring
//! only: the question is the providers' (`own::ollama_here`, briefly, without a proxy), whether
//! it is added the catalogue's (`OwnServers::ollama_here`, through the one address rule)
//! ([decision](../../../docs/decisions/2026-11-26-a-server-of-the-researchers-own.md)).

use kalamu_catalog::OllamaHere;
use kalamu_providers::own;
use tauri::State;

use super::AppState;
use crate::errors::CmdResult;

/// Ollama answering at `http://localhost:11434` and not yet among the researcher's servers;
/// nothing when nothing answers there or it is added. Asks nothing else, nowhere else.
#[tauri::command]
pub async fn ollama_here(state: State<'_, AppState>) -> CmdResult<Option<OllamaHere>> {
    let version = own::ollama_here(&state.http).await;
    let servers = state.servers.lock().unwrap_or_else(|p| p.into_inner());
    Ok(servers.ollama_here(own::OLLAMA_HERE, version))
}
