//! Finding what a server is and what it has, from its address alone: `GET /api/version`
//! answered means Ollama, whose models come from `/api/tags` and what each can do from
//! `/api/show`, asked a few at a time and never for a model run at ollama.com; else
//! `GET /v1/models`, then `/models`, means an OpenAI-style server, whose models are enriched
//! quietly from `/api/v1/models` and `/props` where offered. Nothing to choose by hand.
//!
//! The shapes read are those Ollama 0.40.21 gave on the first run by hand
//! (`tests/fixtures/own/ollama_show*.json`): `capabilities`, a list of words (`completion`,
//! `vision`, `thinking`, `embedding`, `audio`, `tools`); `thinking`, an object whose `values`
//! lists the `think` the model takes (`[true]` for a model that cannot stop thinking);
//! `details.parameter_size` and `details.quantization_level`; and `parameters`, the model's
//! settings as lines of text, among them `num_ctx` where the server sets the context.

use std::time::Duration;

use futures::StreamExt;

use kalamu_core::ApiKey;
use reqwest::{Client, RequestBuilder, StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use thiserror::Error;

use super::address::client_for;
use super::{AddressError, Dialect, checked_address, host_of};
use crate::http::{Exchange, exchange, shortened};

/// How long each request of a discovery waits: a server that has not answered by then is not
/// one to wait for, and the researcher is waiting.
const TIMEOUT: Duration = Duration::from_secs(10);

/// How long one model's `/api/show` waits, once the server has answered: Ollama reads the
/// model's file to answer, and on a busy computer one answer took 7.2 s on the run by hand of
/// 10 December 2026 (#418). A model not described in time is listed with its abilities unknown.
const SHOW_TIMEOUT: Duration = Duration::from_secs(30);

/// How many `/api/show` are asked at the same time: a shared server with dozens of models
/// answers in a few seconds, and is not flooded.
const SHOWN_AT_ONCE: usize = 4;

/// What a server is and the models it lists.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Found {
    pub dialect: Dialect,
    /// The address to keep, requests being written after it: the one typed, checked, or with
    /// `/v1` where an OpenAI-style server answered only there.
    pub address: String,
    /// Ollama's version; `None` for an OpenAI-style server.
    pub version: Option<String>,
    pub models: Vec<FoundModel>,
}

/// A model as the server describes it. `None` wherever the server does not say.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FoundModel {
    pub id: String,
    /// Writes an answer (Ollama's `completion`). A model known not to is not tried: an
    /// embedding or speech model, shown apart.
    pub completion: Option<bool>,
    /// Reads pictures, as the server says (Ollama's `vision`, an OpenAI-style list's input
    /// modalities); the trial decides in the end.
    pub vision: Option<bool>,
    pub audio: Option<bool>,
    /// Turns texts into vectors (Ollama's `embedding`).
    pub embedding: Option<bool>,
    /// The length of the vectors it gives, as the server says (`*.embedding_length` among
    /// `/api/show`'s `model_info`), for an embedding model's trial (#373).
    pub vector_length: Option<u32>,
    /// Thinks before it answers (Ollama's `thinking`).
    pub thinking: Option<bool>,
    /// The values of `think` the model takes, as `/api/show`'s `thinking.values` lists them
    /// (`true`, `false`, or levels such as `high`), each as JSON writes it, a word without its
    /// quotes; empty where the server does not say.
    pub think_values: Vec<String>,
    /// The context the model was trained for, or the one the server gives it, in tokens.
    pub context: Option<u32>,
    /// The context the server already runs the model with: `num_ctx` among `/api/show`'s
    /// `parameters`, where its owner set one.
    pub serving_context: Option<u32>,
    /// Its size in parameters, as the server writes it (`3.9B`).
    pub parameter_size: Option<String>,
    /// How its weights are stored, as the server writes it (`Q4_K_M`).
    pub quantisation: Option<String>,
    /// Where it runs when not on this server: Ollama's `remote_host`, a model run at
    /// ollama.com. Such a model is shown but cannot be ticked.
    pub elsewhere: Option<String>,
    pub size_bytes: Option<u64>,
    pub digest: Option<String>,
    /// Whether the server says the model is currently loaded in memory; `None` where the server
    /// does not say.
    pub loaded: Option<bool>,
}

impl FoundModel {
    /// The `think` the model's requests carry: `false` for a model its server says thinks,
    /// unless the server lists what it takes and `false` is not among them (a model that
    /// cannot stop thinking, which ignores `false`); none for any other model: one without
    /// thinking refuses `true` and needs nothing.
    pub fn think(&self) -> Option<bool> {
        if self.thinking != Some(true) {
            return None;
        }
        let takes_false =
            self.think_values.is_empty() || self.think_values.iter().any(|v| v == "false");
        takes_false.then_some(false)
    }
}

/// Why no server was found at an address, in words a researcher can act on.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DiscoverError {
    #[error(transparent)]
    Address(#[from] AddressError),
    #[error(
        "Nothing answers at {host}: check the address, that the server is running, and that \
         it accepts connections from this computer"
    )]
    NothingAnswers { host: String },
    #[error(
        "Something answers at {host}, but it is not a server Kalamu knows: Ollama, or a server \
         that speaks like OpenAI's"
    )]
    NotAServer { host: String },
    #[error("The server at {host} asks for a key: tick “This server asks for a key” and give it")]
    KeyNeeded { host: String },
    #[error("The server at {host} refused the key")]
    KeyRefused { host: String },
    #[error("The server at {host} could not be read: {message}")]
    Other { host: String, message: String },
}

impl DiscoverError {
    /// The id the interface looks the sentence up by: the address's own where the address was
    /// refused, else one per way of failing.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Address(e) => e.code(),
            Self::NothingAnswers { .. } => "server.nothing_answers",
            Self::NotAServer { .. } => "server.not_a_server",
            Self::KeyNeeded { .. } => "server.key_needed",
            Self::KeyRefused { .. } => "server.key_refused",
            Self::Other { .. } => "server.unreadable",
        }
    }

    /// The host the failure names, with its port; none where the address was refused.
    pub fn host(&self) -> Option<&str> {
        match self {
            Self::Address(_) => None,
            Self::NothingAnswers { host }
            | Self::NotAServer { host }
            | Self::KeyNeeded { host }
            | Self::KeyRefused { host }
            | Self::Other { host, .. } => Some(host),
        }
    }
}

/// Finds the server at `address` and lists its models. `key` is sent where the researcher gave
/// one.
pub async fn discover(
    client: &Client,
    address: &str,
    key: Option<&ApiKey>,
) -> Result<Found, DiscoverError> {
    let address = checked_address(address)?;
    let client = client_for(client, &address);
    let probe = Probe {
        client: &client,
        host: host_of(&address),
        key,
    };
    let mut auth_error = None;
    match probe
        .json(probe.get(format!("{address}/api/version")))
        .await
    {
        Ok(Some(answer)) => {
            if let Some(version) = answer.get("version").and_then(Value::as_str) {
                let models = ollama_models(&probe, &address).await?;
                return Ok(Found {
                    dialect: Dialect::Ollama,
                    address,
                    version: Some(version.to_string()),
                    models,
                });
            }
        }
        Ok(None) => {}
        // An OpenAI-style gateway may answer 401/403 on an unknown `/api/version` route while
        // serving `/models` or `/v1/models`; keep the auth failure only if those fail too.
        Err(err @ (DiscoverError::KeyNeeded { .. } | DiscoverError::KeyRefused { .. })) => {
            auth_error = Some(err);
        }
        Err(err) => return Err(err),
    }
    let bases = if address.ends_with("/v1") {
        vec![address.clone()]
    } else {
        vec![format!("{address}/v1"), address.clone()]
    };
    for base in bases {
        match probe.json(probe.get(format!("{base}/models"))).await {
            Ok(Some(list)) => {
                if let Some(data) = list.get("data").and_then(Value::as_array) {
                    let mut models: Vec<FoundModel> =
                        data.iter().filter_map(openai_model).collect();
                    enrich_openai(&probe, &base, &mut models).await;
                    return Ok(Found {
                        dialect: Dialect::OpenAi,
                        address: base,
                        version: None,
                        models,
                    });
                }
            }
            Ok(None) => {}
            Err(err @ (DiscoverError::KeyNeeded { .. } | DiscoverError::KeyRefused { .. })) => {
                auth_error = Some(err);
            }
            Err(err) => return Err(err),
        }
    }
    Err(auth_error.unwrap_or(DiscoverError::NotAServer { host: probe.host }))
}

struct Probe<'a> {
    client: &'a Client,
    host: String,
    key: Option<&'a ApiKey>,
}

impl Probe<'_> {
    fn get(&self, url: String) -> RequestBuilder {
        self.authorised(self.client.get(url))
    }

    fn post(&self, url: String, body: &Value) -> RequestBuilder {
        self.authorised(self.client.post(url).json(body))
    }

    fn authorised(&self, request: RequestBuilder) -> RequestBuilder {
        let request = request.timeout(TIMEOUT);
        match self.key {
            Some(key) if !key.expose().is_empty() => request.bearer_auth(key.expose()),
            _ => request,
        }
    }

    /// The JSON of a successful answer; `None` for any other answer, which says the address is
    /// not this kind of server. A key refused or asked for, and an address where nothing
    /// answers, end the discovery.
    async fn json(&self, request: RequestBuilder) -> Result<Option<Value>, DiscoverError> {
        let answer = self.send(request).await?;
        if !answer.status.is_success() {
            return Ok(None);
        }
        Ok(serde_json::from_str(&answer.body).ok())
    }

    async fn send(&self, request: RequestBuilder) -> Result<Exchange, DiscoverError> {
        let host = self.host.clone();
        let answer = exchange(request).await.map_err(|e| {
            if e.is_timeout() || e.is_connect() {
                DiscoverError::NothingAnswers { host: host.clone() }
            } else {
                DiscoverError::Other {
                    host: host.clone(),
                    message: shortened(&e.to_string()),
                }
            }
        })?;
        match answer.status {
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => Err(match self.key {
                Some(key) if !key.expose().is_empty() => DiscoverError::KeyRefused { host },
                _ => DiscoverError::KeyNeeded { host },
            }),
            _ => Ok(answer),
        }
    }
}

/// Ollama's models (`/api/tags`), each with what `/api/show` says of it: asked
/// [`SHOWN_AT_ONCE`] at a time, in the list's order, and never for a model run at ollama.com,
/// which is shown and cannot be ticked.
async fn ollama_models(probe: &Probe<'_>, address: &str) -> Result<Vec<FoundModel>, DiscoverError> {
    let Some(tags) = probe.json(probe.get(format!("{address}/api/tags"))).await? else {
        return Err(DiscoverError::Other {
            host: probe.host.clone(),
            message: "Ollama did not list its models".into(),
        });
    };
    // Owned, so that the futures below borrow nothing but the probe and the address: a
    // discovery runs on a task of its own, and must be sendable to another thread.
    let listed: Vec<(String, Value)> = tags
        .get("models")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|tag| {
            let id = tag
                .get("name")
                .or_else(|| tag.get("model"))
                .and_then(Value::as_str)?;
            Some((id.to_string(), tag.clone()))
        })
        .collect();
    let models = futures::stream::iter(listed)
        .map(|(id, tag)| async move {
            let shown = if remote_host(&tag).is_some() {
                None
            } else {
                // A model whose details cannot be read is still listed, its abilities unknown.
                let show = probe
                    .post(format!("{address}/api/show"), &json!({ "model": id }))
                    .timeout(SHOW_TIMEOUT);
                probe.json(show).await.ok().flatten()
            };
            ollama_model(&id, &tag, shown.as_ref())
        })
        .buffered(SHOWN_AT_ONCE)
        .collect()
        .await;
    Ok(models)
}

/// Where Ollama runs a model when not on the server: `remote_host`, a model at ollama.com.
fn remote_host(tag: &Value) -> Option<&str> {
    tag.get("remote_host")
        .and_then(Value::as_str)
        .filter(|h| !h.is_empty())
}

/// A model as Ollama describes it: `/api/show`'s answer where there is one, else what
/// `/api/tags` says of it. A model that writes no answer is kept, for Settings to show apart.
fn ollama_model(id: &str, tag: &Value, shown: Option<&Value>) -> FoundModel {
    let capabilities = shown
        .and_then(|s| s.get("capabilities"))
        .or_else(|| tag.get("capabilities"))
        .and_then(Value::as_array);
    let can = |what: &str| capabilities.map(|c| c.iter().any(|v| v.as_str() == Some(what)));
    let trained = arch_info_u64(shown, "context_length").or_else(|| {
        tag.pointer("/details/context_length")
            .and_then(Value::as_u64)
    });
    let detail = |key: &str| {
        let at = format!("/details/{key}");
        shown
            .and_then(|s| s.pointer(&at))
            .or_else(|| tag.pointer(&at))
            .and_then(Value::as_str)
            .filter(|v| !v.is_empty())
            .map(str::to_string)
    };
    let think_values = shown
        .and_then(|s| s.pointer("/thinking/values"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|v| match v {
            Value::String(word) => word.clone(),
            other => other.to_string(),
        })
        .collect();
    FoundModel {
        id: id.to_string(),
        completion: can("completion"),
        vision: can("vision"),
        audio: can("audio"),
        embedding: can("embedding"),
        vector_length: super::embed_trial::vector_length(shown),
        thinking: can("thinking"),
        think_values,
        context: trained.map(tokens),
        serving_context: shown
            .and_then(|s| s.get("serving_context_length"))
            .and_then(Value::as_u64)
            .filter(|n| *n > 0)
            .map(tokens)
            .or_else(|| {
                shown
                    .and_then(|s| s.get("parameters"))
                    .and_then(Value::as_str)
                    .and_then(num_ctx)
            }),
        parameter_size: detail("parameter_size"),
        quantisation: detail("quantization_level"),
        elsewhere: remote_host(tag).map(str::to_string),
        size_bytes: tag.get("size").and_then(Value::as_u64),
        digest: tag
            .get("digest")
            .and_then(Value::as_str)
            .map(str::to_string),
        loaded: None,
    }
}

/// Reads `<general.architecture>.<suffix>` from `/api/show`'s `model_info` first, so multimodal
/// models with `<arch>.vision.<suffix>` keys do not shadow the main language/embedding value; falls
/// back to any non-vision `.<suffix>` key, then any `.<suffix>` key.
pub(super) fn arch_info_u64(shown: Option<&Value>, suffix: &str) -> Option<u64> {
    let info = shown?.get("model_info")?.as_object()?;
    if let Some(arch) = info
        .get("general.architecture")
        .and_then(Value::as_str)
        .filter(|a| !a.is_empty())
        && let Some(value) = info
            .get(&format!("{arch}.{suffix}"))
            .and_then(Value::as_u64)
    {
        return Some(value);
    }
    let dot = format!(".{suffix}");
    info.iter()
        .find(|(key, _)| key.ends_with(&dot) && !key.contains(".vision."))
        .or_else(|| info.iter().find(|(key, _)| key.ends_with(&dot)))
        .and_then(|(_, v)| v.as_u64())
}

/// `num_ctx` among a model's `parameters`, which Ollama writes one a line: the name, spaces,
/// then the value (`num_ctx                        2048`).
fn num_ctx(parameters: &str) -> Option<u32> {
    parameters.lines().find_map(|line| {
        let mut words = line.split_whitespace();
        if words.next() != Some("num_ctx") {
            return None;
        }
        words.next()?.parse::<u32>().ok().filter(|n| *n > 0)
    })
}

/// A model of an OpenAI-style list, with context, running context, loaded state, size and
/// quantisation where the server gives them: vLLM's `max_model_len`, OpenRouter's `context_length`,
/// llama.cpp's `meta` / `status.args`, Unsloth's `max_context_length` / `context_length` / `loaded`.
fn openai_model(model: &Value) -> Option<FoundModel> {
    let id = model.get("id").and_then(Value::as_str)?;
    let positive_u64 = |at: &str| model.pointer(at).and_then(Value::as_u64).filter(|n| *n > 0);
    let context = [
        "/max_context_length",
        "/native_context_length",
        "/meta/n_ctx_train",
        "/max_model_len",
        "/context_length",
    ]
    .iter()
    .find_map(|at| positive_u64(at));
    let has_native_max = positive_u64("/max_context_length").is_some()
        || positive_u64("/native_context_length").is_some();
    let serving_context = positive_u64("/meta/n_ctx")
        .map(tokens)
        .or_else(|| {
            has_native_max
                .then(|| positive_u64("/context_length").map(tokens))
                .flatten()
        })
        .or_else(|| args_ctx(model.pointer("/status/args")));
    let loaded = model
        .get("loaded")
        .and_then(Value::as_bool)
        .or_else(|| status_loaded(model.pointer("/status/value").and_then(Value::as_str)));
    let modalities = model
        .pointer("/architecture/input_modalities")
        .and_then(Value::as_array);
    let takes = |what: &str| modalities.map(|m| m.iter().any(|v| v.as_str() == Some(what)));
    let quantisation = ["/meta/ftype", "/quant"]
        .iter()
        .find_map(|at| non_empty_str(model.pointer(at)));
    Some(FoundModel {
        id: id.to_string(),
        completion: None,
        vision: takes("image"),
        audio: takes("audio"),
        embedding: None,
        vector_length: None,
        thinking: None,
        think_values: Vec::new(),
        context: context.map(tokens),
        serving_context,
        parameter_size: None,
        quantisation,
        elsewhere: None,
        size_bytes: positive_u64("/meta/size"),
        digest: None,
        loaded,
    })
}

fn non_empty_str(value: Option<&Value>) -> Option<String> {
    value
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn status_loaded(status: Option<&str>) -> Option<bool> {
    match status {
        Some("loaded") => Some(true),
        Some("unloaded" | "loading" | "sleeping" | "downloading" | "incomplete" | "failed") => {
            Some(false)
        }
        _ => None,
    }
}

/// Reads `--ctx-size` / `-c` from a router preset's command-line arguments when `--parallel` /
/// `-np` is not splitting that context across multiple slots without `--kv-unified` / `-kvu`.
fn args_ctx(args: Option<&Value>) -> Option<u32> {
    let items: Vec<&str> = args?.as_array()?.iter().filter_map(Value::as_str).collect();
    let unified = items.iter().any(|a| matches!(*a, "--kv-unified" | "-kvu"));
    let parallel = flag_u32(&items, &["--parallel", "-np"]);
    if !unified && parallel.is_some_and(|n| n > 1) {
        return None;
    }
    flag_u32(&items, &["--ctx-size", "-c"]).filter(|n| *n > 0)
}

fn flag_u32(items: &[&str], names: &[&str]) -> Option<u32> {
    for (i, item) in items.iter().enumerate() {
        if names.contains(item) {
            return items.get(i + 1).and_then(|v| v.parse::<u32>().ok());
        }
        for name in names {
            if let Some(rest) = item.strip_prefix(name).and_then(|s| s.strip_prefix('=')) {
                return rest.parse::<u32>().ok();
            }
        }
    }
    None
}

/// Asks optional server endpoints (`/api/v1/models` and `/props`) once for extra details.
/// Never queries `/props?model=<id>` on unloaded models, since llama-server autoloads on it.
async fn enrich_openai(probe: &Probe<'_>, base: &str, models: &mut [FoundModel]) {
    let root = base.strip_suffix("/v1").unwrap_or(base);
    let (api_models, props) = futures::join!(
        probe.json(probe.get(format!("{root}/api/v1/models"))),
        probe.json(probe.get(format!("{root}/props"))),
    );
    if let Ok(Some(body)) = api_models {
        apply_api_models(models, &body);
    }
    if let Ok(Some(body)) = props {
        apply_props(models, &body);
    }
}

fn apply_api_models(models: &mut [FoundModel], body: &Value) {
    let Some(listed) = body.get("models").and_then(Value::as_array) else {
        return;
    };
    for item in listed {
        let Some(key) = item.get("key").and_then(Value::as_str) else {
            continue;
        };
        let Some(target) = models.iter_mut().find(|m| m.id == key) else {
            continue;
        };
        match item.get("type").and_then(Value::as_str) {
            Some("llm") => target.completion = Some(true),
            Some("embedding") => {
                target.completion = Some(false);
                target.embedding = Some(true);
            }
            Some(other) if !other.is_empty() => target.completion = Some(false),
            _ => {}
        }
        if let Some(vision) = item
            .pointer("/capabilities/vision")
            .and_then(Value::as_bool)
        {
            target.vision = Some(vision);
        }
        if let Some(max_ctx) = item
            .get("max_context_length")
            .and_then(Value::as_u64)
            .filter(|n| *n > 0)
        {
            target.context = Some(tokens(max_ctx));
        }
        if let Some(instances) = item.get("loaded_instances").and_then(Value::as_array) {
            target.loaded = Some(!instances.is_empty());
            if let Some(ctx) = instances
                .first()
                .and_then(|inst| inst.pointer("/config/context_length"))
                .and_then(Value::as_u64)
                .filter(|n| *n > 0)
            {
                target.serving_context = Some(tokens(ctx));
            }
        }
        if target.quantisation.is_none() {
            target.quantisation = non_empty_str(item.pointer("/quantization/name"));
        }
        if target.parameter_size.is_none() {
            target.parameter_size = non_empty_str(item.get("params_string"));
        }
        if target.size_bytes.is_none() {
            target.size_bytes = item
                .get("size_bytes")
                .and_then(Value::as_u64)
                .filter(|n| *n > 0);
        }
    }
}

fn apply_props(models: &mut [FoundModel], body: &Value) {
    if body.get("role").and_then(Value::as_str) == Some("router") {
        return;
    }
    let target = if let Some(alias) = body.get("model_alias").and_then(Value::as_str)
        && let Some(matched) = models.iter_mut().find(|m| m.id == alias)
    {
        matched
    } else if models.len() == 1 {
        &mut models[0]
    } else {
        let mut loaded = models.iter_mut().filter(|m| m.loaded == Some(true));
        match (loaded.next(), loaded.next()) {
            (Some(single), None) => single,
            _ => return,
        }
    };
    if let Some(n_ctx) = body
        .pointer("/default_generation_settings/n_ctx")
        .and_then(Value::as_u64)
        .filter(|n| *n > 0)
    {
        target.serving_context = Some(tokens(n_ctx));
    }
    if target.vision.is_none() {
        target.vision = body.pointer("/modalities/vision").and_then(Value::as_bool);
    }
    if target.audio.is_none() {
        target.audio = body.pointer("/modalities/audio").and_then(Value::as_bool);
    }
    if target.quantisation.is_none() {
        target.quantisation = non_empty_str(body.get("model_ftype"));
    }
}

fn tokens(n: u64) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn num_ctx_is_read_among_the_parameters() {
        // As the recorded embedding model's parameters write it.
        assert_eq!(
            num_ctx("num_batch                      2048\nnum_ctx                        2048"),
            Some(2048)
        );
        assert_eq!(num_ctx("top_p 0.95\nstop \"<end_of_turn>\""), None);
        assert_eq!(num_ctx("num_ctx 0"), None);
        assert_eq!(num_ctx("num_ctx_extra 4096"), None);
    }

    fn model(thinking: Option<bool>, values: &[&str]) -> FoundModel {
        FoundModel {
            id: "m".into(),
            completion: Some(true),
            vision: None,
            audio: None,
            embedding: None,
            vector_length: None,
            thinking,
            think_values: values.iter().map(|v| v.to_string()).collect(),
            context: None,
            serving_context: None,
            parameter_size: None,
            quantisation: None,
            elsewhere: None,
            size_bytes: None,
            digest: None,
            loaded: None,
        }
    }

    #[test]
    fn openai_model_handles_null_meta_and_args_ctx_safely() {
        let with_null_meta = json!({ "id": "m", "meta": null });
        let parsed = openai_model(&with_null_meta).unwrap();
        assert_eq!(parsed.context, None);
        assert_eq!(parsed.serving_context, None);
        assert_eq!(parsed.quantisation, None);

        assert_eq!(
            args_ctx(Some(&json!([
                "llama-server",
                "--ctx-size",
                "4096",
                "--parallel",
                "1"
            ]))),
            Some(4096)
        );
        assert_eq!(
            args_ctx(Some(&json!(["llama-server", "-c=8192"]))),
            Some(8192)
        );
        // Multiple parallel slots without unified KV split the context, so do not guess it.
        assert_eq!(
            args_ctx(Some(&json!([
                "llama-server",
                "--ctx-size",
                "8192",
                "--parallel",
                "2"
            ]))),
            None
        );
        assert_eq!(
            args_ctx(Some(&json!([
                "llama-server",
                "--ctx-size",
                "8192",
                "--parallel",
                "2",
                "--kv-unified"
            ]))),
            Some(8192)
        );
    }

    #[test]
    fn unsloth_style_distinguishes_serving_context_from_trained_maximum() {
        let entry = json!({
            "id": "gemma-4-E2B_q4_0-it",
            "context_length": 8192,
            "max_context_length": 131072,
            "native_context_length": 131072,
            "loaded": true,
            "status": { "value": "loaded" }
        });
        let parsed = openai_model(&entry).unwrap();
        assert_eq!(parsed.context, Some(131_072));
        assert_eq!(parsed.serving_context, Some(8_192));
        assert_eq!(parsed.loaded, Some(true));
    }

    #[test]
    fn think_is_sent_only_where_the_server_says_the_model_takes_it() {
        // No thinking, or the server does not say: nothing sent.
        assert_eq!(model(Some(false), &[]).think(), None);
        assert_eq!(model(None, &[]).think(), None);
        // A model that thinks and takes false, or whose server does not say what it takes.
        assert_eq!(model(Some(true), &[]).think(), Some(false));
        assert_eq!(model(Some(true), &["true", "false"]).think(), Some(false));
        // One that cannot stop (the recorded qwen3:4b, `values: [true]`), or takes levels only.
        assert_eq!(model(Some(true), &["true"]).think(), None);
        assert_eq!(model(Some(true), &["low", "medium", "high"]).think(), None);
    }

    #[test]
    fn multimodal_model_info_prefers_general_architecture_and_serving_context_length() {
        let shown = json!({
            "capabilities": ["completion", "vision"],
            "serving_context_length": 8192,
            "parameters": "num_ctx 2048",
            "model_info": {
                "general.architecture": "qwen2vl",
                "qwen2vl.vision.embedding_length": 1152,
                "qwen2vl.embedding_length": 3584,
                "qwen2vl.vision.context_length": 1024,
                "qwen2vl.context_length": 32768
            }
        });
        let found = ollama_model("qwen2.5vl:7b", &json!({}), Some(&shown));
        assert_eq!(found.context, Some(32_768));
        assert_eq!(found.vector_length, Some(3_584));
        assert_eq!(found.serving_context, Some(8_192));
    }
}
