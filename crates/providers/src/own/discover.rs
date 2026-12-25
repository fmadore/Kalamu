//! Finding what a server is and what it has, from its address alone: `GET /api/version`
//! answered means Ollama, whose models come from `/api/tags` and what each can do from
//! `/api/show`, asked a few at a time and never for a model run at ollama.com; else
//! `GET /v1/models`, then `/models`, means an OpenAI-style server, whose models are enriched
//! quietly from `/api/v1/models` and `/props` where offered. Nothing to choose by hand. A server
//! that starts only when it is asked, or that says it is not ready, is given the time it is worth
//! ([`Patience`]), and told apart from an address where nothing answers (#606).
//!
//! The shapes read are those Ollama 0.40.21 gave on the first run by hand
//! (`tests/fixtures/own/ollama_show*.json`): `capabilities`, a list of words (`completion`,
//! `vision`, `thinking`, `embedding`, `audio`, `tools`); `thinking`, an object whose `values`
//! lists the `think` the model takes (`[true]` for a model that cannot stop thinking);
//! `details.parameter_size` and `details.quantization_level`; and `parameters`, the model's
//! settings as lines of text, among them `num_ctx` where the server sets the context.

mod ollama;
mod openai_style;

use std::time::{Duration, Instant};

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

/// How long a server has to say what it is and which models it has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Patience {
    /// For any one answer.
    pub answer: Duration,
    /// For the server to be ready, from the first question put to it. One that starts only when
    /// it is asked keeps that question waiting, or says to come back, and is asked again.
    pub ready: Duration,
}

impl Patience {
    /// Asked in passing, as Settings opens or before a job starts, which wait for it: a server
    /// that has not answered in a moment says nothing.
    pub const IN_PASSING: Self = Self {
        answer: Duration::from_secs(10),
        ready: Duration::ZERO,
    };
    /// The researcher asked for the server. A serverless endpoint with no machine running took
    /// 62 s to answer its first question on the report of 24 December 2026 (#606).
    pub const ASKED_FOR: Self = Self {
        ready: Duration::from_secs(180),
        ..Self::IN_PASSING
    };
}

/// Between two questions to a server that says it is not ready, when it does not say when to come
/// back: twice as long each time, up to the longest.
const ASKED_AGAIN: Duration = Duration::from_secs(2);
const ASKED_AGAIN_AT_MOST: Duration = Duration::from_secs(15);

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
    /// It took the connection and gave no answer in time, or says it is starting or busy: after
    /// how long to come back, where it says.
    #[error(
        "The server at {host} is there, but not ready: it is starting, or busy. One that starts \
         only when it is asked can take several minutes: ask again in a few minutes"
    )]
    NotReady {
        host: String,
        after: Option<Duration>,
    },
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
            Self::NotReady { .. } => "server.not_ready",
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
            | Self::NotReady { host, .. }
            | Self::NotAServer { host }
            | Self::KeyNeeded { host }
            | Self::KeyRefused { host }
            | Self::Other { host, .. } => Some(host),
        }
    }
}

/// Finds the server at `address` and lists its models, `patience` saying how long it is waited
/// for. `key` is sent where the researcher gave one.
pub async fn discover(
    client: &Client,
    address: &str,
    key: Option<&ApiKey>,
    patience: Patience,
) -> Result<Found, DiscoverError> {
    let address = checked_address(address)?;
    let client = client_for(client, &address);
    let probe = Probe {
        client: &client,
        host: host_of(&address),
        key,
        answer: patience.answer,
        ready_by: Instant::now() + patience.ready,
    };
    let mut again = ASKED_AGAIN;
    loop {
        let after = match identify(&probe, &address).await {
            Err(DiscoverError::NotReady { after, .. }) => after,
            known => return known,
        };
        // Asked again when it says, unless that is past the time there is.
        let wait = after.unwrap_or(again).max(ASKED_AGAIN);
        if wait >= probe.left() {
            return Err(probe.not_ready(after));
        }
        tokio::time::sleep(wait).await;
        again = (again * 2).min(ASKED_AGAIN_AT_MOST);
    }
}

/// Asks each route in turn, once: what the server is, or why it was not found. A route that says
/// it is not ready may be one the server does not have, so the others are asked before that is
/// the answer.
async fn identify(probe: &Probe<'_>, address: &str) -> Result<Found, DiscoverError> {
    let mut auth_error = None;
    let mut not_ready = None;
    match probe.first(format!("{address}/api/version")).await {
        Ok(Said::Json(answer)) => {
            if let Some(version) = answer.get("version").and_then(Value::as_str) {
                let models = ollama_models(probe, address).await?;
                return Ok(Found {
                    dialect: Dialect::Ollama,
                    address: address.to_string(),
                    version: Some(version.to_string()),
                    models,
                });
            }
        }
        Ok(Said::NotReady(after)) => not_ready = Some(after),
        Ok(Said::Other) => {}
        // An OpenAI-style gateway may answer 401/403 on an unknown `/api/version` route while
        // serving `/models` or `/v1/models`; keep the auth failure only if those fail too.
        Err(err @ (DiscoverError::KeyNeeded { .. } | DiscoverError::KeyRefused { .. })) => {
            auth_error = Some(err);
        }
        Err(err) => return Err(err),
    }
    let bases = if address.ends_with("/v1") {
        vec![address.to_string()]
    } else {
        vec![format!("{address}/v1"), address.to_string()]
    };
    for base in bases {
        match probe.first(format!("{base}/models")).await {
            Ok(Said::Json(list)) => {
                if let Some(data) = list.get("data").and_then(Value::as_array) {
                    let mut models: Vec<FoundModel> =
                        data.iter().filter_map(openai_model).collect();
                    enrich_openai(probe, &base, &mut models).await;
                    return Ok(Found {
                        dialect: Dialect::OpenAi,
                        address: base,
                        version: None,
                        models,
                    });
                }
            }
            Ok(Said::NotReady(after)) => not_ready = Some(after),
            Ok(Said::Other) => {}
            Err(err @ (DiscoverError::KeyNeeded { .. } | DiscoverError::KeyRefused { .. })) => {
                auth_error = Some(err);
            }
            Err(err) => return Err(err),
        }
    }
    Err(match (not_ready, auth_error) {
        (Some(after), _) => probe.not_ready(after),
        (None, Some(auth)) => auth,
        (None, None) => DiscoverError::NotAServer {
            host: probe.host.clone(),
        },
    })
}

/// How one of the questions that say what a server is was answered.
enum Said {
    Json(Value),
    /// With something else: the address is not this kind of server.
    Other,
    /// That it is not ready, and after how long to come back where it says.
    NotReady(Option<Duration>),
}

/// Whether an answer says that the server behind it is not ready, and may be later: a program
/// that is starting or reading its model, a gateway with nothing running behind it yet, too many
/// requests. The codes from 520 are Cloudflare's, before a server that is late to answer it.
fn not_ready_yet(status: StatusCode) -> bool {
    matches!(status.as_u16(), 408 | 429 | 502..=504 | 520..=524)
}

struct Probe<'a> {
    client: &'a Client,
    host: String,
    key: Option<&'a ApiKey>,
    /// How long any one answer is waited for.
    answer: Duration,
    /// Until when the server may take to be ready.
    ready_by: Instant,
}

impl Probe<'_> {
    /// The time there still is for the server to be ready.
    fn left(&self) -> Duration {
        self.ready_by.saturating_duration_since(Instant::now())
    }

    fn not_ready(&self, after: Option<Duration>) -> DiscoverError {
        DiscoverError::NotReady {
            host: self.host.clone(),
            after,
        }
    }

    /// Asks `url`, one of the questions that say what the server is: any may be what starts it,
    /// and is waited for as long as it may take to be ready. No answer by then is an error.
    async fn first(&self, url: String) -> Result<Said, DiscoverError> {
        let wait = self.left().max(self.answer);
        let answer = self.send(self.get(url).timeout(wait)).await?;
        if not_ready_yet(answer.status) {
            // Said by a proxy on the way: it could not reach the server.
            if answer.proxied {
                return Err(DiscoverError::NothingAnswers {
                    host: self.host.clone(),
                });
            }
            let after = answer.heard.retry_after.filter(|s| *s > 0.0);
            return Ok(Said::NotReady(
                after.and_then(|s| Duration::try_from_secs_f64(s).ok()),
            ));
        }
        Ok(match json_of(&answer) {
            Some(value) => Said::Json(value),
            None => Said::Other,
        })
    }

    fn get(&self, url: String) -> RequestBuilder {
        self.authorised(self.client.get(url))
    }

    fn post(&self, url: String, body: &Value) -> RequestBuilder {
        self.authorised(self.client.post(url).json(body))
    }

    fn authorised(&self, request: RequestBuilder) -> RequestBuilder {
        let request = request.timeout(self.answer);
        match self.key {
            Some(key) if !key.expose().is_empty() => request.bearer_auth(key.expose()),
            _ => request,
        }
    }

    /// The JSON of a successful answer, or `None` for any other, from a server known to be one.
    async fn json(&self, request: RequestBuilder) -> Result<Option<Value>, DiscoverError> {
        Ok(json_of(&self.send(request).await?))
    }

    async fn send(&self, request: RequestBuilder) -> Result<Exchange, DiscoverError> {
        let host = self.host.clone();
        let answer = exchange(request).await.map_err(|e| {
            if e.is_connect() {
                DiscoverError::NothingAnswers { host: host.clone() }
            } else if e.is_timeout() {
                self.not_ready(None)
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

fn json_of(answer: &Exchange) -> Option<Value> {
    answer
        .status
        .is_success()
        .then(|| serde_json::from_str(&answer.body).ok())
        .flatten()
}

fn tokens(n: u64) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}
