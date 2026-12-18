//! An embedding model tried before it is offered for the search by meaning, as every task of a
//! server is earned (#373): one small request through the same body and reading as real work,
//! which must return one vector of the length the server said, every number finite and not all
//! zeros. The length is never declared: what came back is kept.

use kalamu_core::{ApiKey, EmbedRequest, EmbedRole, Embedder, StopSignal};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{ModelConfig, OwnServer, ServerConfig, TRIAL_CONTEXT, TrialFailure};
use crate::http::shortened;

/// A short text in two scripts, as a project's might be.
const TEXT: &str = "Réunion à la mosquée de Bamako, 3 mai 1957. اجتماع في المسجد";

/// What an embedding model did in its trial.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmbeddingTrial {
    /// The length of the vector it gave, or why it gave none that can be used.
    pub embeds: Result<u32, TrialFailure>,
}

/// Tries `model` on `server` with a context of `context` capped at [`TRIAL_CONTEXT`] (or
/// [`TRIAL_CONTEXT`] where none is given). `said` is the length of vector the server says the
/// model gives (`*.embedding_length`): a vector of another length is refused; where the server
/// does not say, the length returned is kept.
pub async fn try_embedding(
    client: &Client,
    server: &ServerConfig,
    model: &str,
    said: Option<u32>,
    context: Option<u32>,
    key: Option<&ApiKey>,
) -> EmbeddingTrial {
    let context = context
        .filter(|c| *c > 0)
        .map_or(TRIAL_CONTEXT, |c| c.min(TRIAL_CONTEXT));
    let config = ServerConfig {
        models: vec![ModelConfig {
            id: model.to_string(),
            context,
        }],
        at_once: 1,
        ..server.clone()
    };
    let tried = OwnServer::new(client.clone(), config);
    let stop = StopSignal::default();
    let texts = [TEXT.to_string()];
    let request = EmbedRequest {
        model,
        role: EmbedRole::Passage,
        texts: &texts,
        dimensions: None,
        stop: &stop,
    };
    let failed = |code: &str, words: String| EmbeddingTrial {
        embeds: Err(TrialFailure {
            code: code.to_string(),
            words,
        }),
    };
    // The shared reading refuses a vector of numbers not finite or all zeros, and one not
    // given for each text.
    let embedded = match tried.embed(key, request).await {
        Ok(embedded) => embedded,
        Err(e) => return failed(e.code(), shortened(&e.to_string())),
    };
    let length = embedded.vectors.first().map_or(0, Vec::len);
    let length = u32::try_from(length).unwrap_or(0);
    match said {
        _ if length == 0 => failed("provider.other", "it gave no vector".into()),
        Some(said) if said != length => failed(
            "provider.other",
            format!("it gave a vector of {length} numbers where {said} were said"),
        ),
        _ => EmbeddingTrial { embeds: Ok(length) },
    }
}

/// The length of the vectors a model gives, as Ollama reports it:
/// `<architecture>.embedding_length_out` in `/api/show`'s `model_info` (the projected output
/// dimension of GGUF models whose backbone width differs, such as `embeddinggemma-2:270m`: 512
/// hidden, 768 output), then `details.embedding_length` in `/api/show` or `/api/tags` (which
/// Ollama's MLX runner sets to 768 even when `model_info` carries only the 512 backbone width),
/// and finally `<architecture>.embedding_length` in `model_info` (`gemma3.embedding_length: 768`
/// for the first version). Read for every model; only an embedding model's is used.
pub(super) fn vector_length(tag: &Value, shown: Option<&Value>) -> Option<u32> {
    super::discover::arch_info_u64(shown, "embedding_length_out")
        .or_else(|| {
            shown
                .and_then(|s| s.pointer("/details/embedding_length"))
                .or_else(|| tag.pointer("/details/embedding_length"))
                .and_then(Value::as_u64)
        })
        .or_else(|| super::discover::arch_info_u64(shown, "embedding_length"))
        .and_then(|n| u32::try_from(n).ok())
        .filter(|n| *n > 0)
}
