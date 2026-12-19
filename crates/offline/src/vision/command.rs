//! What `llama-server` is started with and asked for offline OCR vision models, and how its
//! OpenAI-compatible `/v1/chat/completions` answer is read back.

use base64::Engine as _;
use kalamu_core::ProviderError;
use serde_json::{Value, json};

use super::{BATCH, Recipe};
use crate::llama::RunError;
use crate::llama_server::Reply;

/// The server's arguments: model + vision projector, Jinja chat template, fixed context and
/// batch sizes, single slot (`-np 1`), `--reasoning off` (keeps Qwen3.5-based OCR models such as
/// LightOnOCR-3 4B and Soma-1X Lite from emitting `<think>` reasoning), full page image-token
/// budget, GPU layer auto-fitting (`-ngl auto --fit on`), and loopback-only isolation.
pub(super) fn server_arguments(
    model: &str,
    encoder: &str,
    recipe: &Recipe,
    threads: i32,
) -> Vec<String> {
    let context = recipe.context.to_string();
    let batch = BATCH.to_string();
    let threads = threads.to_string();
    let image_tokens = recipe.image_max_tokens.to_string();
    [
        "-m",
        model,
        "--mmproj",
        encoder,
        "--jinja",
        "-c",
        &context,
        "-b",
        &batch,
        "-ub",
        &batch,
        "-np",
        "1",
        "-t",
        &threads,
        "-ngl",
        "auto",
        "--fit",
        "on",
        "--reasoning",
        "off",
        "--image-max-tokens",
        &image_tokens,
        "--no-warmup",
        "--offline",
        "--no-webui",
        "--no-slots",
    ]
    .iter()
    .map(|a| (*a).to_owned())
    .collect()
}

/// Request body for `POST /v1/chat/completions` with an inline base64 page image and greedy
/// decoding (`temperature: 0`).
pub(super) fn chat_body(
    recipe: &Recipe,
    image: &[u8],
    mime: &str,
) -> Result<Vec<u8>, ProviderError> {
    let encoded = base64::engine::general_purpose::STANDARD.encode(image);
    // Keep the trailing line break after the prompt for LightOnOCR / GLM-OCR (matches the
    // `<|image_pad|>grounding\n<|im_end|>` format those models expect).
    let prompt = if recipe.system_prompt.is_some() {
        recipe.prompt.to_owned()
    } else {
        format!("{}\n", recipe.prompt)
    };
    let mut messages = Vec::new();
    if let Some(system) = recipe.system_prompt {
        messages.push(json!({ "role": "system", "content": system }));
    }
    messages.push(json!({
        "role": "user",
        "content": [
            {
                "type": "image_url",
                "image_url": { "url": format!("data:{mime};base64,{encoded}") }
            },
            {
                "type": "text",
                "text": prompt
            }
        ]
    }));
    serde_json::to_vec(&json!({
        "model": recipe.model,
        "messages": messages,
        "temperature": 0,
        "max_tokens": recipe.max_tokens,
    }))
    .map_err(|e| ProviderError::Other(format!("Could not write the OCR request: {e}")))
}

/// A parsed OCR completion from `llama-server`.
pub(super) struct PageAnswer {
    pub text: String,
    pub generated: Option<u32>,
    pub truncated: bool,
}

/// Reads the page text, generated token count, and truncation state from `POST /v1/chat/completions`.
pub(super) fn parse_reply(reply: &Reply, limit: u32) -> Result<PageAnswer, RunError> {
    if reply.status != 200 {
        let detail = String::from_utf8_lossy(&reply.body);
        let detail = detail.trim();
        return Err(RunError::Failed(if detail.is_empty() {
            format!(
                "The offline OCR model's engine returned HTTP {}",
                reply.status
            )
        } else {
            format!(
                "The offline OCR model's engine returned HTTP {}: {detail}",
                reply.status
            )
        }));
    }
    let parsed: Value = serde_json::from_slice(&reply.body).map_err(|e| {
        RunError::Failed(format!(
            "The offline OCR model's engine sent unreadable JSON: {e}"
        ))
    })?;
    let choice = parsed
        .pointer("/choices/0")
        .ok_or_else(|| RunError::Failed("The offline OCR model returned no answer".into()))?;
    let content = choice
        .pointer("/message/content")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let finish_reason = choice
        .get("finish_reason")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let generated = parsed
        .pointer("/usage/completion_tokens")
        .and_then(Value::as_u64)
        .and_then(|n| u32::try_from(n).ok());
    let truncated = finish_reason == "length" || generated.is_some_and(|n| n >= limit);
    Ok(PageAnswer {
        text: content,
        generated,
        truncated,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::vision::recipe;

    #[test]
    fn server_arguments_configure_warm_loopback_ocr_server() {
        let lo4b = recipe("lightonocr-3-4b").unwrap();
        let args = server_arguments("m.gguf", "e.gguf", lo4b, 6);
        let pair = |flag: &str| {
            let i = args.iter().position(|a| a == flag).unwrap();
            args[i + 1].clone()
        };
        assert_eq!(pair("-m"), "m.gguf");
        assert_eq!(pair("--mmproj"), "e.gguf");
        assert_eq!(pair("-c"), lo4b.context.to_string());
        assert_eq!(pair("-b"), BATCH.to_string());
        assert_eq!(pair("-ub"), BATCH.to_string());
        assert_eq!(pair("-np"), "1");
        assert_eq!(pair("-t"), "6");
        assert_eq!(pair("-ngl"), "auto");
        assert_eq!(pair("--fit"), "on");
        assert_eq!(pair("--reasoning"), "off");
        assert_eq!(
            pair("--image-max-tokens"),
            lo4b.image_max_tokens.to_string()
        );
        assert!(args.iter().any(|a| a == "--jinja"));
        assert!(args.iter().any(|a| a == "--offline"));
        assert!(args.iter().any(|a| a == "--no-webui"));
        assert!(args.iter().any(|a| a == "--no-slots"));
        assert!(args.iter().any(|a| a == "--no-warmup"));
    }

    #[test]
    fn chat_body_formats_lighton_and_soma_prompts() {
        let lo4b = recipe("lightonocr-3-4b").unwrap();
        let bytes = chat_body(lo4b, b"img", "image/jpeg").unwrap();
        let json: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(json["temperature"], 0);
        assert_eq!(json["max_tokens"], lo4b.max_tokens);
        let messages = json["messages"].as_array().unwrap();
        assert_eq!(messages.len(), 1);
        assert_eq!(messages[0]["role"], "user");
        let parts = messages[0]["content"].as_array().unwrap();
        assert_eq!(parts[0]["image_url"]["url"], "data:image/jpeg;base64,aW1n");
        assert_eq!(parts[1]["text"], "grounding\n");

        let soma = recipe("soma-1x-lite").unwrap();
        let soma_bytes = chat_body(soma, b"png", "image/png").unwrap();
        let soma_json: Value = serde_json::from_slice(&soma_bytes).unwrap();
        let soma_msgs = soma_json["messages"].as_array().unwrap();
        assert_eq!(soma_msgs.len(), 2);
        assert_eq!(soma_msgs[0]["role"], "system");
        assert!(
            soma_msgs[0]["content"]
                .as_str()
                .unwrap()
                .contains("<block label=")
        );
        assert_eq!(
            soma_msgs[1]["content"][1]["text"],
            "Parse the page into layout blocks with their text."
        );
    }

    #[test]
    fn parse_reply_reads_content_tokens_and_truncation() {
        let ok = Reply {
            status: 200,
            body: r#"{"choices":[{"finish_reason":"stop","message":{"role":"assistant","content":"![title](10,20,900,80) # Bulletin"}}],"usage":{"prompt_tokens":1200,"completion_tokens":42}}"#
                .as_bytes()
                .to_vec(),
        };
        let parsed = parse_reply(&ok, 6144).unwrap();
        assert!(!parsed.truncated);
        assert_eq!(parsed.generated, Some(42));
        assert!(parsed.text.contains("# Bulletin"));

        let cut = Reply {
            status: 200,
            body: br#"{"choices":[{"finish_reason":"length","message":{"role":"assistant","content":"abc"}}],"usage":{"completion_tokens":100}}"#
                .to_vec(),
        };
        assert!(parse_reply(&cut, 6144).unwrap().truncated);
    }
}
