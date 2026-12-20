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

mod ollama;
mod openai_style;

use std::time::Duration;

use kalamu_core::ApiKey;
use reqwest::{Client, RequestBuilder, StatusCode};
use serde_json::Value;
use thiserror::Error;

use super::address::client_for;
use super::{AddressError, Dialect, checked_address, host_of};
use crate::http::{Exchange, exchange, shortened};
pub use kalamu_core::found::{Found, FoundModel};
pub(super) use ollama::arch_info_u64;
use ollama::ollama_models;
use openai_style::{enrich_openai, openai_model};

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

fn tokens(n: u64) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}
