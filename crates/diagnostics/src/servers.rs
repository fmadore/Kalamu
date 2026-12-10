//! What the diagnostics file says of the researcher's servers as they run (#375): for each saved
//! server that says, its program's version and the models it holds in memory, each with its
//! size, the part of it in the graphics memory and its context; the commonest reason a page
//! takes long. The shell asks the servers and hands the answers here as plain values; nothing
//! of a server's name or address is among them, and `about.json` is cut down as every file is.

use serde::Serialize;

/// The key under which `about.json` holds them, beside `own_servers`.
pub const SERVERS_RUNNING: &str = "own_servers_running";

/// What one saved server said when the file was made.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ServerRunning {
    /// Its place in `own_servers`, from 0: how the two are matched, never by name.
    pub server: usize,
    /// The version of the program serving it (Ollama's), where it says.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// The models it holds in memory.
    pub loaded: Vec<LoadedModel>,
}

/// A model a server holds in memory, as it says.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct LoadedModel {
    pub model: String,
    pub size_bytes: u64,
    pub graphics_bytes: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context: Option<u32>,
}

/// `about` with what the servers said under [`SERVERS_RUNNING`]; as it was when they said
/// nothing.
pub(crate) fn with_servers(
    about: serde_json::Value,
    servers: &[ServerRunning],
) -> serde_json::Value {
    match about {
        serde_json::Value::Object(mut map) if !servers.is_empty() => {
            map.insert(
                SERVERS_RUNNING.into(),
                serde_json::to_value(servers).unwrap_or_default(),
            );
            serde_json::Value::Object(map)
        }
        other => other,
    }
}
