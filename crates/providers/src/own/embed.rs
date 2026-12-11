//! A server's embedding models for the search by meaning, the documents' neighbours and their
//! map (#373): Ollama's `POST /api/embed`, several texts a call, with the model's context
//! (`options.num_ctx`) and `truncate: false`, so that a text longer than the model reads is
//! refused, never embedded in part; the tokens it read (`prompt_eval_count`) counted. The checks
//! every embedder shares ([`crate::embed`]) are made before and after.
//!
//! The answer's shape is written from Ollama's documentation (docs.ollama.com/api/embed) and the
//! refusal's words from its source ("the input length exceeds the context length", HTTP 400):
//! no answer of `/api/embed` was recorded on the first run by hand
//! (`tests/fixtures/own/ollama_embed*.json` are written, not captured).
//!
//! The model's version is the digest `/api/tags` gives for it now
//! ([`Embedder::version`]): a model pulled again under its name is another space.
//!
//! An OpenAI-style server's `/v1/embeddings` is not spoken: its list does not say which models
//! embed, so each would have to be tried, and its answer cannot be held to the text sent
//! (left for later, decision of 10 December 2026).

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use kalamu_core::{
    ApiKey, EmbedLimits, EmbedRequest, Embedded, Embedder, Provider, ProviderError, ProviderId,
    Reach,
};
use reqwest::Client;
use serde_json::{Value, json};

use super::failure::overflows;
use super::{DEFAULT_CONTEXT, Dialect, OwnServer, STOP_CHECK, ServerConfig};
use crate::embed::{chars_for, check, finish, vector};
use crate::http::{error_message, exchange};

/// Texts in one call: a batch a slow computer embeds in a minute or so, the run's progress
/// written after each.
pub const TEXTS_PER_CALL: usize = 8;

/// How long `/api/tags` waits when checking an embedding model's digest.
const TAGS_TIMEOUT: Duration = Duration::from_secs(10);

/// The embedders of the servers the researcher added that speak Ollama's own way, sharing one
/// HTTP client: the registration line beside [`super::providers`]. The models offered are those
/// the catalogue lists for each server, as its trial showed them.
pub fn embedders(client: Client, servers: &[ServerConfig]) -> Vec<Arc<dyn Embedder>> {
    servers
        .iter()
        .filter(|s| s.dialect == Dialect::Ollama)
        .map(|s| Arc::new(OwnServer::new(client.clone(), s.clone())) as Arc<dyn Embedder>)
        .collect()
}

impl OwnServer {
    /// The context `model` is run with: its *Reads up to*, as for its other requests.
    fn embed_context(&self, model: &str) -> u32 {
        self.config
            .models
            .iter()
            .find(|m| m.id == model || super::same_model_name(&m.id, model))
            .map(|m| m.context)
            .filter(|c| *c > 0)
            .unwrap_or(DEFAULT_CONTEXT)
    }

    /// `/api/embed`, its answer read whole; a stop closes the connection, which is how Ollama
    /// is told to stop computing, as for its answers.
    async fn embed_call(
        &self,
        key: &ApiKey,
        request: &EmbedRequest<'_>,
    ) -> Result<(Vec<Vec<f32>>, u64), ProviderError> {
        let name = self.config.name.as_str();
        let mut body = json!({
            "model": request.model,
            "input": request.texts,
            "truncate": false,
            "options": { "num_ctx": self.embed_context(request.model) },
        });
        if let Some(dimensions) = request.dimensions {
            body["dimensions"] = json!(dimensions);
        }
        let _turn = self.turn(request.stop).await?;
        let url = format!("{}/api/embed", self.base());
        let sent = exchange(self.authorised(self.client.post(url).json(&body), key));
        tokio::pin!(sent);
        let answer = loop {
            tokio::select! {
                answer = &mut sent => break answer.map_err(|e| self.unreachable(&e))?,
                () = tokio::time::sleep(STOP_CHECK) => {
                    if request.stop.is_stopped() {
                        return Err(ProviderError::Interrupted);
                    }
                }
            }
        };
        if !answer.status.is_success() {
            let message = error_message(&answer.body, answer.status, name);
            if overflows(&message.to_lowercase()) {
                return Err(ProviderError::InvalidRequest(format!(
                    "A passage is longer than {} reads on {name}: nothing of it was embedded. \
                     ({message})",
                    request.model
                )));
            }
            return Err(self.refused(&answer, Some(request.model)));
        }
        let response: Value = serde_json::from_str(&answer.body).map_err(|e| {
            ProviderError::Other(format!(
                "{name} answered with something other than JSON: {e}"
            ))
        })?;
        let vectors = response
            .get("embeddings")
            .and_then(Value::as_array)
            .ok_or_else(|| ProviderError::Other(format!("{name} sent no vectors")))?
            .iter()
            .enumerate()
            .map(|(i, v)| {
                vector(Some(v)).ok_or_else(|| {
                    ProviderError::Other(format!("vector {} is not a list of numbers", i + 1))
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let tokens = response
            .get("prompt_eval_count")
            .and_then(Value::as_u64)
            .unwrap_or(0);
        Ok((vectors, tokens))
    }

    /// The digest `/api/tags` gives for `model` now.
    async fn digest_now(&self, key: &ApiKey, model: &str) -> Result<Option<String>, ProviderError> {
        let url = format!("{}/api/tags", self.base());
        let tags = self
            .send(self.client.get(url).timeout(TAGS_TIMEOUT), key, None)
            .await?;
        let listed = tags
            .get("models")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .find(|m| {
                ["name", "model"].iter().any(|k| {
                    m.get(k)
                        .and_then(Value::as_str)
                        .is_some_and(|listed| super::same_model_name(listed, model))
                })
            })
            .ok_or_else(|| {
                ProviderError::InvalidRequest(format!(
                    "{model} is no longer on {}: it may have been removed or renamed there",
                    self.config.name
                ))
            })?;
        Ok(listed
            .get("digest")
            .and_then(Value::as_str)
            .map(str::to_string))
    }
}

#[async_trait]
impl Embedder for OwnServer {
    fn id(&self) -> ProviderId {
        self.config.id.clone()
    }

    fn needs_key(&self) -> bool {
        self.config.key
    }

    /// Decided by the address alone, as for its other work: never by whether it needs a key.
    fn reach(&self) -> Reach {
        Provider::reach(self)
    }

    /// As many characters as two tokens each leave room for in the model's context.
    fn limits(&self, model: &str) -> EmbedLimits {
        let context = self.embed_context(model) as usize;
        EmbedLimits {
            texts: TEXTS_PER_CALL,
            chars: chars_for(context.max(200), 0).max(100),
        }
    }

    async fn version(
        &self,
        key: Option<&ApiKey>,
        model: &str,
    ) -> Result<Option<String>, ProviderError> {
        if self.config.dialect != Dialect::Ollama {
            return Ok(None);
        }
        let none = ApiKey::new("");
        self.digest_now(key.unwrap_or(&none), model).await
    }

    async fn embed(
        &self,
        key: Option<&ApiKey>,
        request: EmbedRequest<'_>,
    ) -> Result<Embedded, ProviderError> {
        if self.config.dialect != Dialect::Ollama {
            return Err(ProviderError::Unsupported(format!(
                "{} is not used for the search by meaning in this version of Kalamu",
                self.config.name
            )));
        }
        if let Some(nothing) = check(&request, Embedder::limits(self, request.model))? {
            return Ok(nothing);
        }
        let none = ApiKey::new("");
        let (vectors, tokens) = self.embed_call(key.unwrap_or(&none), &request).await?;
        finish(&request, vectors, tokens)
    }
}
