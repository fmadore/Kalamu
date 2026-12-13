//! The exact model a server serves under a name, asked once at a job's start and at each resume
//! (#372), for the cache and for provenance: on Ollama, the model's `digest`, quantisation and
//! size in parameters (`/api/tags`), the temperature its settings state (`/api/show`'s
//! `parameters`) and Ollama's version (`/api/version`); on an OpenAI-style server, what its list
//! of models says of the model, in its own words and no more, since such servers share no form
//! for it. Each request may fail on its own: what could not be read is left unsaid, and a model
//! of which nothing could be read has no identity, which the cache never takes for a change.

use std::collections::BTreeMap;
use std::time::Duration;

use kalamu_core::{ApiKey, ModelIdentity};
use serde_json::{Value, json};

use super::{Dialect, OwnServer};

/// How long each request waits: the job is about to start, and a server that does not answer
/// will be said to by its first page.
const TIMEOUT: Duration = Duration::from_secs(10);

/// The most entries kept from an OpenAI-style list, so a list that says much stays a record.
const MOST_LISTED: usize = 16;
/// The longest key or value kept from an OpenAI-style list entry, in bytes.
const MAX_LISTED_KEY: usize = 128;
const MAX_LISTED_VALUE: usize = 256;

impl OwnServer {
    /// What the server says of `model` now; `None` when it says nothing.
    pub(super) async fn identity_of(&self, key: &ApiKey, model: &str) -> Option<ModelIdentity> {
        let identity = match self.config.dialect {
            Dialect::Ollama => {
                let version = self.read(self.client.get(self.at("api/version")), key);
                let tags = self.read(self.client.get(self.at("api/tags")), key);
                let show = self.read(
                    self.client
                        .post(self.at("api/show"))
                        .json(&json!({ "model": model })),
                    key,
                );
                let (version, tags, show) = futures::join!(version, tags, show);
                ollama(model, version.as_ref(), tags.as_ref(), show.as_ref())
            }
            Dialect::OpenAi => {
                let root = self
                    .base()
                    .strip_suffix("/v1")
                    .unwrap_or_else(|| self.base());
                let list = self.read(self.client.get(self.at("models")), key);
                let api_models = self.read(self.client.get(format!("{root}/api/v1/models")), key);
                let (list, api_models) = futures::join!(list, api_models);
                let mut id = list.as_ref().map(|l| listed(model, l)).unwrap_or_default();
                if let Some(api) = api_models.as_ref() {
                    merge_api_model(&mut id, model, api);
                }
                id
            }
        };
        (!identity.is_empty()).then_some(identity)
    }

    fn at(&self, path: &str) -> String {
        format!("{}/{path}", self.base())
    }

    /// The JSON of a successful answer, or nothing: a failure here is not the job's.
    async fn read(&self, request: reqwest::RequestBuilder, key: &ApiKey) -> Option<Value> {
        match self.send(request.timeout(TIMEOUT), key, None).await {
            Ok(value) => Some(value),
            Err(e) => {
                tracing::info!(server = %self.config.name, error = %e, "the model's identity could not be read");
                None
            }
        }
    }
}

/// What Ollama's three answers say of `model`.
fn ollama(
    model: &str,
    version: Option<&Value>,
    tags: Option<&Value>,
    show: Option<&Value>,
) -> ModelIdentity {
    let tag = tags
        .and_then(|t| t.get("models"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .find(|t| {
            ["name", "model"].iter().any(|k| {
                t.get(k)
                    .and_then(Value::as_str)
                    .is_some_and(|listed| super::same_model_name(listed, model))
            })
        });
    let text = |v: Option<&Value>| {
        v.and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    };
    let detail = |key: &str| {
        let at = format!("/details/{key}");
        text(tag.and_then(|t| t.pointer(&at))).or_else(|| text(show.and_then(|s| s.pointer(&at))))
    };
    ModelIdentity {
        digest: text(tag.and_then(|t| t.get("digest"))),
        quantisation: detail("quantization_level"),
        parameter_size: detail("parameter_size"),
        server_version: text(version.and_then(|v| v.get("version"))),
        temperature: show
            .and_then(|s| s.get("parameters"))
            .and_then(Value::as_str)
            .and_then(temperature),
        listed: BTreeMap::new(),
    }
}

/// `temperature` among a model's `parameters`, one a line: the name, spaces, the value.
fn temperature(parameters: &str) -> Option<String> {
    parameters.lines().find_map(|line| {
        let mut words = line.split_whitespace();
        (words.next() == Some("temperature"))
            .then(|| words.next())
            .flatten()
            .filter(|v| v.parse::<f64>().is_ok())
            .map(str::to_string)
    })
}

/// What an OpenAI-style list says of `model`: its entry's values other than its id, nested ones
/// one level down by a dotted name (llama.cpp's `meta.n_params`), as written.
fn listed(model: &str, list: &Value) -> ModelIdentity {
    let entry = list
        .get("data")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .find(|m| m.get("id").and_then(Value::as_str) == Some(model));
    let mut listed = BTreeMap::new();
    let mut keep = |name: String, value: &Value| {
        if name.len() > MAX_LISTED_KEY {
            return;
        }
        let value = match value {
            Value::String(s) if !s.is_empty() => truncate_bytes(s, MAX_LISTED_VALUE),
            Value::Number(n) => truncate_bytes(&n.to_string(), MAX_LISTED_VALUE),
            Value::Bool(b) => b.to_string(),
            _ => return,
        };
        if listed.len() < MOST_LISTED {
            listed.insert(name, value);
        }
    };
    if let Some(Value::Object(fields)) = entry {
        for (name, value) in fields {
            if name == "id" || name == "object" {
                continue;
            }
            match value {
                Value::Object(inner) => {
                    for (sub, value) in inner {
                        keep(format!("{name}.{sub}"), value);
                    }
                }
                other => keep(name.clone(), other),
            }
        }
    }
    let quantisation = entry.and_then(|e| {
        ["/meta/ftype", "/quant"].iter().find_map(|at| {
            e.pointer(at)
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
        })
    });
    ModelIdentity {
        quantisation,
        listed,
        ..ModelIdentity::default()
    }
}

/// Adds provenance details from LM Studio's `/api/v1/models` when available.
fn merge_api_model(identity: &mut ModelIdentity, model: &str, api: &Value) {
    let Some(entry) = api
        .get("models")
        .and_then(Value::as_array)
        .and_then(|models| {
            models
                .iter()
                .find(|m| m.get("key").and_then(Value::as_str) == Some(model))
        })
    else {
        return;
    };
    let text = |at: &str| {
        entry
            .pointer(at)
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    };
    if identity.quantisation.is_none() {
        identity.quantisation = text("/quantization/name");
    }
    if identity.parameter_size.is_none() {
        identity.parameter_size = text("/params_string");
    }
    for key in ["format", "architecture", "publisher", "display_name"] {
        if identity.listed.len() >= MOST_LISTED {
            break;
        }
        if !identity.listed.contains_key(key)
            && let Some(val) = entry
                .get(key)
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
        {
            identity
                .listed
                .insert(key.to_string(), truncate_bytes(val, MAX_LISTED_VALUE));
        }
    }
}

fn truncate_bytes(text: &str, max: usize) -> String {
    if text.len() <= max {
        return text.to_string();
    }
    let mut end = max;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}…", &text[..end])
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> Value {
        let path = format!("{}/tests/fixtures/own/{name}", env!("CARGO_MANIFEST_DIR"));
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
    }

    #[test]
    fn ollama_s_answers_give_the_model_s_identity() {
        let version = fixture("ollama_version.json");
        let tags = fixture("ollama_tags.json");
        let show = fixture("ollama_show_thinking.json");
        let qwen = ollama("qwen3:4b", Some(&version), Some(&tags), Some(&show));
        assert_eq!(
            qwen.digest.as_deref(),
            Some("359d7dd4bcdab3d86b87d73ac27966f4dbb9f5efdfcc75d34a8764a09474fae7")
        );
        assert_eq!(qwen.quantisation.as_deref(), Some("Q4_K_M"));
        assert_eq!(qwen.parameter_size.as_deref(), Some("4.0B"));
        assert_eq!(qwen.server_version.as_deref(), Some("0.40.21"));
        assert_eq!(qwen.temperature.as_deref(), Some("0.6"));
        // A model whose settings state no temperature, and a server that answered only in part.
        let text_only = fixture("ollama_show_text_only.json");
        let gemma = ollama("gemma3:270m", None, Some(&tags), Some(&text_only));
        assert_eq!(gemma.temperature, None);
        assert_eq!(gemma.server_version, None);
        assert_eq!(gemma.quantisation.as_deref(), Some("Q8_0"));
        // A model the server no longer lists: no digest, so never taken for another.
        let gone = ollama("mistral:7b", Some(&version), Some(&tags), None);
        assert_eq!(gone.digest, None);
        assert!(!gone.is_empty(), "the version is still said");
    }

    #[test]
    fn an_openai_style_list_is_recorded_as_it_says() {
        let vllm = listed("Qwen/Qwen3-VL-8B-Instruct", &fixture("vllm_models.json"));
        assert_eq!(vllm.digest, None);
        assert_eq!(
            vllm.listed.get("owned_by").map(String::as_str),
            Some("vllm")
        );
        assert_eq!(
            vllm.listed.get("max_model_len").map(String::as_str),
            Some("32768")
        );
        assert!(!vllm.listed.contains_key("id") && !vllm.listed.contains_key("parent"));
        let other = fixture("other_models.json");
        let llama = listed("gemma-3-12b-it-Q4_K_M.gguf", &other);
        assert_eq!(
            llama.listed.get("meta.n_params").map(String::as_str),
            Some("11765788416")
        );
        assert!(listed("absent", &other).is_empty());

        let llamacpp = listed("gemma-4-E2B_q4_0-it.gguf", &fixture("llamacpp_models.json"));
        assert_eq!(llamacpp.quantisation.as_deref(), Some("Q4_0"));
        assert_eq!(
            llamacpp.listed.get("meta.n_ctx").map(String::as_str),
            Some("8192")
        );

        let mut lm = listed("gemma-4-e2b-it", &fixture("lmstudio_models.json"));
        merge_api_model(
            &mut lm,
            "gemma-4-e2b-it",
            &fixture("lmstudio_api_models.json"),
        );
        assert_eq!(lm.quantisation.as_deref(), Some("Q4_0"));
        assert_eq!(lm.parameter_size.as_deref(), Some("4.6B"));
        assert_eq!(lm.listed.get("format").map(String::as_str), Some("gguf"));

        let unsloth = listed("local/GLM-OCR-GGUF", &fixture("unsloth_models.json"));
        assert_eq!(unsloth.quantisation.as_deref(), Some("Q8_0"));
    }

    #[test]
    fn the_temperature_is_read_among_the_parameters() {
        assert_eq!(
            temperature("top_p 0.95\ntemperature                    1\ntop_k 64").as_deref(),
            Some("1")
        );
        assert_eq!(temperature("top_k 20"), None);
        assert_eq!(temperature("temperature hot"), None);
    }
}
