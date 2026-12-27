//! What the researcher's saved servers hold in memory, asked for the diagnostics file (#375):
//! for each one that says (Ollama), its version and the models it has loaded, with their sizes,
//! the part of each in the graphics memory and its context. Asked at once, each with the
//! providers' few seconds; a server that does not answer says nothing, and one on the internet
//! is not asked ([`to_ask`]). Handed to `kalamu_diagnostics` as plain values, matched to
//! `own_servers` by place, never by name or address, and cut down there with the rest of
//! `about.json`.

use kalamu_core::{ApiKey, address};
use kalamu_diagnostics::{LoadedModel, ServerRunning};
use kalamu_engine::KeySource;
use kalamu_providers::own::{OwnServer, ServerConfig};

use super::AppState;

/// The servers asked, each with its place in `servers.json`: those on this computer or its
/// network. One on the internet may sleep until it is asked, and be paid for while it is awake,
/// and the researcher asked for a file, not for that.
fn to_ask(servers: Vec<ServerConfig>) -> impl Iterator<Item = (usize, ServerConfig)> {
    servers
        .into_iter()
        .enumerate()
        .filter(|(_, server)| !server.another_computer && address::on_this_network(&server.address))
}

/// What each saved server says now, in the order `servers.json` lists them.
pub(crate) async fn asked(state: &AppState) -> Vec<ServerRunning> {
    let servers = crate::lock(&state.servers).clone();
    let mut asking = Vec::new();
    for (index, config) in to_ask(super::servers::configs(&servers)) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use kalamu_core::{Dialect, ProviderId};

    #[test]
    fn a_server_on_the_internet_is_not_woken_and_the_others_keep_their_place() {
        let servers = [
            ("https://ollama-abc.a.run.app", false),
            ("http://localhost:11434", false),
            ("https://llm.uni.example", false),
            ("http://192.168.1.20:11434", false),
            ("http://localhost:11435", true),
        ]
        .map(|(address, another_computer)| ServerConfig {
            id: ProviderId::new("own-0000abcd"),
            name: "Lab".into(),
            address: address.into(),
            dialect: Dialect::Ollama,
            key: false,
            at_once: 1,
            models: Vec::new(),
            another_computer,
        });
        let asked: Vec<_> = to_ask(servers.into())
            .map(|(place, server)| (place, server.address))
            .collect();
        assert_eq!(
            asked,
            [
                (1, "http://localhost:11434".to_string()),
                (3, "http://192.168.1.20:11434".to_string())
            ]
        );
    }
}
