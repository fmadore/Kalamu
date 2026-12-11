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

/// Scrubs scheme-less private registry hostnames/ports (`host[:port]/ns/model:tag`) from a
/// loaded model name so internal registries never leak into `about.json`.
fn scrub_model_name(model: &str) -> String {
    let Some((first, rest)) = model.split_once('/') else {
        return model.to_string();
    };
    let is_host =
        first.contains('.') || first.contains(':') || first.eq_ignore_ascii_case("localhost");
    if !is_host {
        return model.to_string();
    }
    let tail = rest.rsplit('/').next().unwrap_or(rest);
    format!("(registry)/{tail}")
}

/// `about` with what the servers said under [`SERVERS_RUNNING`]; as it was when they said
/// nothing.
pub(crate) fn with_servers(
    about: serde_json::Value,
    servers: &[ServerRunning],
) -> serde_json::Value {
    match about {
        serde_json::Value::Object(mut map) if !servers.is_empty() => {
            let scrubbed: Vec<ServerRunning> = servers
                .iter()
                .map(|server| ServerRunning {
                    loaded: server
                        .loaded
                        .iter()
                        .map(|m| LoadedModel {
                            model: scrub_model_name(&m.model),
                            ..m.clone()
                        })
                        .collect(),
                    ..server.clone()
                })
                .collect();
            map.insert(
                SERVERS_RUNNING.into(),
                serde_json::to_value(&scrubbed).unwrap_or_default(),
            );
            serde_json::Value::Object(map)
        }
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::scrub_model_name;

    #[test]
    fn private_registry_prefixes_are_scrubbed_from_loaded_model_names() {
        assert_eq!(scrub_model_name("gemma3:12b"), "gemma3:12b");
        assert_eq!(scrub_model_name("library/gemma3:12b"), "library/gemma3:12b");
        assert_eq!(
            scrub_model_name("registry.uni.example:5000/lab/gemma3:12b"),
            "(registry)/gemma3:12b"
        );
        assert_eq!(
            scrub_model_name("10.0.0.5/team/qwen3:4b"),
            "(registry)/qwen3:4b"
        );
        assert_eq!(
            scrub_model_name("localhost:5000/custom:latest"),
            "(registry)/custom:latest"
        );
    }
}
