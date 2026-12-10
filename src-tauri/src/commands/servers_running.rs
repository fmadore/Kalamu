//! What the researcher's saved servers hold in memory, asked for the diagnostics file (#375):
//! for each one that says (Ollama), its version and the models it has loaded, with their sizes,
//! the part of each in the graphics memory and its context. Asked at once, each with the
//! providers' few seconds; a server that does not answer says nothing. Handed to
//! `kalamu_diagnostics` as plain values, matched to `own_servers` by place, never by name or
//! address, and cut down there with the rest of `about.json`.

use kalamu_core::ApiKey;
use kalamu_diagnostics::{LoadedModel, ServerRunning};
use kalamu_engine::KeySource;
use kalamu_providers::own::OwnServer;

use super::AppState;

/// What each saved server says now, in the order `servers.json` lists them.
pub(crate) async fn asked(state: &AppState) -> Vec<ServerRunning> {
    let servers = state.servers.lock().map(|s| s.clone()).unwrap_or_default();
    let mut asking = Vec::new();
    for (index, config) in super::servers::configs(&servers).into_iter().enumerate() {
        // A key saved for the server goes with the request, as with any other.
        let key = if config.key {
            let (keys, id) = (state.keys.clone(), config.id.clone());
            super::off_thread(move || Ok(keys.key(&id)))
                .await
                .ok()
                .flatten()
        } else {
            None
        };
        let server = OwnServer::new(state.http.clone(), config);
        asking.push((
            index,
            tokio::spawn(
                async move { server.state(&key.unwrap_or_else(|| ApiKey::new(""))).await },
            ),
        ));
    }
    let mut said = Vec::new();
    for (index, asked) in asking {
        let Ok(running) = asked.await else {
            continue;
        };
        if running.version.is_none() && running.loaded.is_empty() {
            continue;
        }
        said.push(ServerRunning {
            server: index,
            version: running.version,
            loaded: running
                .loaded
                .into_iter()
                .map(|load| LoadedModel {
                    model: load.model,
                    size_bytes: load.size_bytes,
                    graphics_bytes: load.graphics_bytes,
                    context: load.context,
                })
                .collect(),
        });
    }
    said
}
