//! How a model runs on the server, and whether it stays loaded through a job (#375).
//!
//! Ollama's `GET /api/ps` lists the models it holds in memory: each one's `size`, the part of
//! it in the graphics memory (`size_vram`), the context it was loaded with (`context_length`)
//! and when it will be unloaded (`expires_at`). Read into [`ModelLoad`], asked after a trial and
//! after a model's first answer of a job, and for the diagnostics file with Ollama's version
//! ([`ServerState`]). No answer of `/api/ps` was recorded on a real server: the fixture is
//! written from Ollama's documentation (docs.ollama.com/api/ps). An OpenAI-style server says
//! nothing of it.
//!
//! Ollama unloads a model five minutes after its last request (`keep_alive`), so a job that
//! pauses on a conversion or on its pace paid the loading again. A job's requests to a server
//! on this computer now carry `keep_alive` of [`KEEP_ALIVE`]: the model stays through the
//! pauses, and leaves on its own once that time is over after the job's last request. A server
//! on the network keeps its own setting, since others share it; Kalamu never unloads a model.

use std::time::Duration;

use kalamu_core::{ApiKey, ModelLoad};
use serde_json::Value;

use super::{Dialect, OwnServer};

/// How long a model stays loaded after a job's request, on a server on this computer: longer
/// than the pauses a job makes (a conversion, its pace), short enough to give the memory back
/// soon after the job ends.
pub const KEEP_ALIVE: &str = "15m";

/// How long each request waits: what it says is a comfort, and a server that does not answer
/// is said to by the work itself.
const TIMEOUT: Duration = Duration::from_secs(10);

/// What the diagnostics file says of a server: Ollama's version and the models it holds in
/// memory. Nothing of its name or address.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ServerState {
    pub version: Option<String>,
    pub loaded: Vec<ModelLoad>,
}

impl OwnServer {
    /// The `keep_alive` a job's request carries: [`KEEP_ALIVE`] to a server on this computer,
    /// none to one on the network, whose owner sets it for everyone who uses it. Asked by the one
    /// rule, not the address: a server through a tunnel the researcher said leads to another
    /// computer may be shared, and keeping a model loaded there holds memory others may need.
    pub(super) fn keep_alive(&self) -> Option<&'static str> {
        (self.keep_loaded && self.config.on_this_computer()).then_some(KEEP_ALIVE)
    }

    /// The models the server holds in memory; `None` where it does not say (an OpenAI-style
    /// server) or does not answer.
    pub(super) async fn loaded_now(&self, key: &ApiKey) -> Option<Vec<ModelLoad>> {
        match self.config.dialect {
            Dialect::Ollama => {
                let url = format!("{}/api/ps", self.base());
                let answer = self.quietly(self.client.get(url), key).await?;
                Some(loads(&answer))
            }
            Dialect::OpenAi => None,
        }
    }

    /// How `model` runs now, if the server holds it in memory and says so.
    pub async fn load_of(&self, key: &ApiKey, model: &str) -> Option<ModelLoad> {
        self.loaded_now(key)
            .await?
            .into_iter()
            .find(|load| super::same_model_name(&load.model, model))
    }

    /// What the diagnostics file says of the server: Ollama's version and what it holds in
    /// memory; nothing for an OpenAI-style server.
    pub async fn state(&self, key: &ApiKey) -> ServerState {
        if self.config.dialect != Dialect::Ollama {
            return ServerState::default();
        }
        let url = format!("{}/api/version", self.base());
        let (version, loaded) = futures::join!(
            self.quietly(self.client.get(url), key),
            self.loaded_now(key)
        );
        ServerState {
            version: version
                .as_ref()
                .and_then(|v| v.get("version"))
                .and_then(Value::as_str)
                .map(str::to_string),
            loaded: loaded.unwrap_or_default(),
        }
    }

    /// The JSON of a successful answer, or nothing: a failure here is nobody's.
    async fn quietly(&self, request: reqwest::RequestBuilder, key: &ApiKey) -> Option<Value> {
        match self.send(request.timeout(TIMEOUT), key, None).await {
            Ok(value) => Some(value),
            Err(e) => {
                tracing::info!(server = %self.config.name, error = %e, "the server did not say what it holds in memory");
                None
            }
        }
    }
}

/// The models of `/api/ps`'s answer; an entry without a name or a size is left out.
fn loads(answer: &Value) -> Vec<ModelLoad> {
    answer
        .get("models")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let name = ["name", "model"]
                .iter()
                .find_map(|k| entry.get(k).and_then(Value::as_str))?;
            let size = entry.get("size").and_then(Value::as_u64)?;
            let graphics = entry.get("size_vram").and_then(Value::as_u64).unwrap_or(0);
            let context = entry
                .get("context_length")
                .and_then(Value::as_u64)
                .and_then(|c| u32::try_from(c).ok())
                .filter(|c| *c > 0);
            let until = entry
                .get("expires_at")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(str::to_string);
            Some(ModelLoad::new(name, size, graphics, context, until))
        })
        .collect()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use kalamu_core::LoadPlace;

    use super::*;

    const PS: &str = include_str!("../../tests/fixtures/own/ollama_ps.json");

    #[test]
    fn what_ollama_holds_in_memory_is_read_as_documented() {
        let loads = loads(&serde_json::from_str(PS).unwrap());
        assert_eq!(loads.len(), 2);
        let partly = &loads[0];
        assert_eq!(partly.model, "gemma3:12b");
        assert_eq!(partly.size_bytes, 10_342_436_864);
        assert_eq!(partly.graphics_bytes, 6_442_450_944);
        assert_eq!(partly.place, LoadPlace::Partly);
        assert_eq!(partly.graphics_percent, 62);
        assert_eq!(partly.context, Some(16_384));
        assert_eq!(
            partly.until.as_deref(),
            Some("2026-12-10T14:38:31.83753+01:00")
        );
        let whole = &loads[1];
        assert_eq!(
            (whole.model.as_str(), whole.place),
            ("gemma3:4b", LoadPlace::Graphics)
        );
        // A model on the processor alone, and an entry Ollama writes without its context.
        let none = loads_of(r#"{"models":[{"name":"gemma3:4b","size":3100000000,"size_vram":0}]}"#);
        assert_eq!(none[0].place, LoadPlace::Processor);
        assert_eq!(none[0].context, None);
        assert!(loads_of(r#"{"models":[]}"#).is_empty());
        assert!(loads_of(r#"{"models":[{"name":"no size"}]}"#).is_empty());
    }

    fn loads_of(json: &str) -> Vec<ModelLoad> {
        loads(&serde_json::from_str(json).unwrap())
    }
}
