//! Ollama's side of finding a server: its models from `/api/tags`, and what each can do from
//! `/api/show`, in the shapes the module above describes.

use futures::StreamExt;
use serde_json::{Value, json};

use super::{DiscoverError, FoundModel, Probe, SHOW_TIMEOUT, SHOWN_AT_ONCE, tokens};

/// Ollama's models (`/api/tags`), each with what `/api/show` says of it: asked
/// [`SHOWN_AT_ONCE`] at a time, in the list's order, and never for a model run at ollama.com,
/// which is shown and cannot be ticked.
pub(super) async fn ollama_models(
    probe: &Probe<'_>,
    address: &str,
) -> Result<Vec<FoundModel>, DiscoverError> {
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
        vector_length: crate::own::embed_trial::vector_length(tag, shown),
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
        decides: can("decision") == Some(true),
    }
}

/// Reads `<general.architecture>.<suffix>` from `/api/show`'s `model_info` first, so multimodal
/// models with `<arch>.vision.<suffix>` keys do not shadow the main language/embedding value; falls
/// back to any non-vision `.<suffix>` key, then any `.<suffix>` key.
pub(in crate::own) fn arch_info_u64(shown: Option<&Value>, suffix: &str) -> Option<u64> {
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
