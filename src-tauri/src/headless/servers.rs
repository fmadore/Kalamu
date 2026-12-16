//! The researcher's servers (`servers.json`, Settings › *Ollama and other servers*) as each shell
//! starts with them: read, and handed to the providers. Written only by the app's Settings.

use std::path::Path;
use std::sync::Arc;

use kalamu_catalog::OwnServers;
use kalamu_core::Provider;
use kalamu_providers::own::{self, ModelConfig, ServerConfig};

/// The servers `servers.json` holds, or none. A file that cannot be read or fails its checks
/// does not block the launch and is never overwritten: it is moved aside, as the settings are
/// (`servers.json.bad`), and the app starts with no servers.
pub fn load(path: &Path) -> OwnServers {
    let failure = match std::fs::read_to_string(path) {
        Ok(text) => match OwnServers::from_json(&text) {
            Ok(servers) => return servers,
            Err(e) => e.to_string(),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return OwnServers::default(),
        Err(e) => e.to_string(),
    };
    let aside = super::settings::set_aside_name(path, |p| p.symlink_metadata().is_ok());
    match std::fs::rename(path, &aside) {
        Ok(()) => tracing::warn!(
            error = %failure,
            "your servers could not be read: none is in use, the file is kept as {}",
            aside.display()
        ),
        Err(e) => tracing::warn!(
            error = %failure,
            "your servers could not be read, nor moved aside ({e}): none is in use"
        ),
    }
    OwnServers::default()
}

/// The researcher's stored entries as the providers take them.
pub fn configs(servers: &OwnServers) -> Vec<ServerConfig> {
    servers
        .servers
        .iter()
        .map(|server| ServerConfig {
            id: server.id.clone(),
            name: server.name.clone(),
            address: server.address.clone(),
            dialect: server.dialect,
            key: server.key,
            at_once: usize::try_from(server.at_once).unwrap_or(1).max(1),
            models: server
                .models
                .iter()
                .map(|model| ModelConfig {
                    id: model.id.clone(),
                    context: model.context,
                })
                .collect(),
        })
        .collect()
}

/// The search by meaning's embedders of the servers, one per server that can embed (#373).
pub fn embedders(
    http: &reqwest::Client,
    servers: &OwnServers,
) -> Vec<Arc<dyn kalamu_core::Embedder>> {
    own::embedders(http.clone(), &configs(servers))
}

/// The providers the engine is handed: the fixed ones, then one per server.
pub fn providers(
    fixed: &[Arc<dyn Provider>],
    http: &reqwest::Client,
    servers: &OwnServers,
) -> Vec<Arc<dyn Provider>> {
    let mut all = fixed.to_vec();
    all.extend(own::providers(http.clone(), &configs(servers)));
    all
}
