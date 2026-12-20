//! An OpenAI-style server's side of finding it: a model of its list read, then enriched quietly
//! from `/api/v1/models` and `/props` where the server offers them.

use serde_json::Value;

use super::{FoundModel, Probe, tokens};

/// A model of an OpenAI-style list, with context, running context, loaded state, size and
/// quantisation where the server gives them: vLLM's `max_model_len`, OpenRouter's `context_length`,
/// llama.cpp's `meta` / `status.args`, Unsloth's `max_context_length` / `context_length` / `loaded`.
pub(super) fn openai_model(model: &Value) -> Option<FoundModel> {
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
    // llama.cpp's server says a native decision model by `decisions` among what it produces,
    // even for a model not loaded (its README, v1.2.0): only what is tried in its trial counts.
    let decides = model
        .pointer("/architecture/output_modalities")
        .and_then(Value::as_array)
        .is_some_and(|m| m.iter().any(|v| v.as_str() == Some("decisions")));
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
        decides,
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
pub(super) async fn enrich_openai(probe: &Probe<'_>, base: &str, models: &mut [FoundModel]) {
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
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use serde_json::json;

    use super::*;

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
}
