//! What `llama-server` is started with and asked for offline language models, and how its
//! OpenAI-compatible `/v1/chat/completions` answer is read back.

use base64::Engine as _;
use kalamu_core::{ProviderError, Usage};
use serde_json::{Value, json};

use super::{BATCH, Recipe};
use crate::llama::RunError;
use crate::llama_server::Reply;

/// The server's arguments: model + multimodal projector, Jinja chat template, fixed context and
/// batch sizes, single slot (`-np 1`), greedy-ready `--reasoning off`, fixed image-token budget,
/// GPU layer auto-fitting (`-ngl auto --fit on`), and loopback-only isolation (`--offline`,
/// `--no-webui`, `--no-slots`, `--no-warmup`).
pub(super) fn server_arguments(
    model: &str,
    encoder: &str,
    recipe: &Recipe,
    threads: i32,
) -> Vec<String> {
    let context = recipe.context_tokens.to_string();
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

/// Request body for `POST /v1/chat/completions` with strict JSON schema output and greedy
/// decoding (`temperature: 0`).
pub(super) fn chat_body(
    model: &str,
    system: &str,
    user: &str,
    image: Option<(&[u8], &str)>,
    schema: &Value,
    max_tokens: u32,
) -> Result<Vec<u8>, ProviderError> {
    let user_content = match image {
        None => Value::String(user.to_owned()),
        Some((bytes, mime)) => {
            let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
            // Image first, then instructions/request (as Gemma 4 and Qwen 4 vision models expect).
            json!([
                {
                    "type": "image_url",
                    "image_url": { "url": format!("data:{mime};base64,{encoded}") }
                },
                {
                    "type": "text",
                    "text": user
                }
            ])
        }
    };
    serde_json::to_vec(&json!({
        "model": model,
        "messages": [
            { "role": "system", "content": system },
            { "role": "user", "content": user_content }
        ],
        "temperature": 0,
        "max_tokens": max_tokens,
        "response_format": {
            "type": "json_schema",
            "json_schema": {
                "name": "analysis",
                "strict": true,
                "schema": schema,
            }
        }
    }))
    .map_err(|e| ProviderError::Other(format!("Could not write the request: {e}")))
}

/// A parsed completion from `llama-server`.
pub(super) struct ChatAnswer {
    pub text: String,
    pub usage: Usage,
    pub truncated: bool,
}

/// Whether a 400 error body from `llama-server` means the prompt exceeded the model's context
/// window (a request fault, never the graphics processor's).
pub(super) fn is_context_overflow(status: u16, body: &[u8]) -> bool {
    if status != 400 {
        return false;
    }
    let text = String::from_utf8_lossy(body).to_ascii_lowercase();
    text.contains("exceeds the available context size")
        || text.contains("context size")
        || text.contains("too long")
        || text.contains("n_ctx")
}

/// Reads the JSON answer and token counts from `POST /v1/chat/completions`.
pub(super) fn parse_reply(reply: &Reply, limit: u32) -> Result<ChatAnswer, RunError> {
    if reply.status != 200 {
        let detail = String::from_utf8_lossy(&reply.body);
        let detail = detail.trim();
        return Err(RunError::Failed(if detail.is_empty() {
            format!(
                "The offline language model's engine returned HTTP {}",
                reply.status
            )
        } else {
            format!(
                "The offline language model's engine returned HTTP {}: {detail}",
                reply.status
            )
        }));
    }
    let parsed: Value = serde_json::from_slice(&reply.body).map_err(|e| {
        RunError::Failed(format!(
            "The offline language model's engine sent unreadable JSON: {e}"
        ))
    })?;
    let choice = parsed
        .pointer("/choices/0")
        .ok_or_else(|| RunError::Failed("The offline language model returned no answer".into()))?;
    let content = choice
        .pointer("/message/content")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let finish_reason = choice
        .get("finish_reason")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let prompt_tokens = parsed
        .pointer("/usage/prompt_tokens")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let completion_tokens = parsed
        .pointer("/usage/completion_tokens")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let truncated = finish_reason == "length" || completion_tokens >= u64::from(limit);
    Ok(ChatAnswer {
        text: answer(content).to_owned(),
        usage: Usage {
            input_tokens: prompt_tokens,
            output_tokens: completion_tokens,
            ..Usage::default()
        },
        truncated,
    })
}

/// Extracts the JSON object from `printed`, trimming any stray text or whitespace around it.
pub(super) fn answer(printed: &str) -> &str {
    let printed = printed.trim();
    match (printed.find('{'), printed.rfind('}')) {
        (Some(start), Some(end)) if start < end => &printed[start..=end],
        _ => printed,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::llm::RECIPES;
    use crate::llm::tests::summary;
    use kalamu_core::{FieldValue, ProcessOutput, structured};

    #[test]
    fn server_arguments_configure_warm_loopback_multimodal_server() {
        let recipe = &RECIPES[0];
        let args = server_arguments("m.gguf", "e.gguf", recipe, 6);
        let pair = |flag: &str| {
            let i = args.iter().position(|a| a == flag).unwrap();
            args[i + 1].clone()
        };
        assert_eq!(pair("-m"), "m.gguf");
        assert_eq!(pair("--mmproj"), "e.gguf");
        assert_eq!(pair("-c"), recipe.context_tokens.to_string());
        assert_eq!(pair("-np"), "1");
        assert_eq!(pair("-t"), "6");
        assert_eq!(pair("-ngl"), "auto");
        assert_eq!(pair("--fit"), "on");
        assert_eq!(pair("--reasoning"), "off");
        assert_eq!(
            pair("--image-max-tokens"),
            recipe.image_max_tokens.to_string()
        );
        assert!(args.iter().any(|a| a == "--jinja"));
        assert!(args.iter().any(|a| a == "--offline"));
        assert!(args.iter().any(|a| a == "--no-webui"));
        assert!(args.iter().any(|a| a == "--no-slots"));
        assert!(args.iter().any(|a| a == "--no-warmup"));
    }

    #[test]
    fn chat_body_supports_text_and_multimodal_page_images() {
        let schema = structured::schema(&summary());
        let text_bytes = chat_body("gemma-4-12b", "Sys", "User text", None, &schema, 2048).unwrap();
        let text_json: Value = serde_json::from_slice(&text_bytes).unwrap();
        assert_eq!(text_json["temperature"], 0);
        assert_eq!(text_json["max_tokens"], 2048);
        assert_eq!(text_json["messages"][0]["content"], "Sys");
        assert_eq!(text_json["messages"][1]["content"], "User text");
        assert_eq!(text_json["response_format"]["type"], "json_schema");
        assert_eq!(text_json["response_format"]["json_schema"]["strict"], true);

        let img_bytes = chat_body(
            "gemma-4-26b",
            "Sys",
            "Read page",
            Some((b"pngbytes", "image/png")),
            &schema,
            2048,
        )
        .unwrap();
        let img_json: Value = serde_json::from_slice(&img_bytes).unwrap();
        let parts = img_json["messages"][1]["content"].as_array().unwrap();
        assert_eq!(parts[0]["type"], "image_url");
        assert_eq!(
            parts[0]["image_url"]["url"],
            "data:image/png;base64,cG5nYnl0ZXM="
        );
        assert_eq!(parts[1]["type"], "text");
        assert_eq!(parts[1]["text"], "Read page");
    }

    #[test]
    fn parse_reply_extracts_json_usage_and_truncation() {
        let ok = Reply {
            status: 200,
            body: r#"{"choices":[{"finish_reason":"stop","message":{"role":"assistant","content":"{\"summary\":\"Une réunion.\"}"}}],"usage":{"prompt_tokens":120,"completion_tokens":15}}"#
                .as_bytes()
                .to_vec(),
        };
        let parsed = parse_reply(&ok, 8192).unwrap();
        assert!(!parsed.truncated);
        assert_eq!(parsed.usage.input_tokens, 120);
        assert_eq!(parsed.usage.output_tokens, 15);
        let output = structured::finish(
            ProcessOutput {
                text: parsed.text,
                usage: parsed.usage,
                ..ProcessOutput::default()
            },
            &summary(),
        )
        .unwrap();
        assert_eq!(
            output.fields[0].value,
            FieldValue::Text("Une réunion.".into())
        );

        let cut = Reply {
            status: 200,
            body: br#"{"choices":[{"finish_reason":"length","message":{"content":"{\"summary\":\"cut"}}],"usage":{"prompt_tokens":10,"completion_tokens":512}}"#
                .to_vec(),
        };
        assert!(parse_reply(&cut, 512).unwrap().truncated);

        assert!(is_context_overflow(
            400,
            br#"{"error":{"message":"request (40000 tokens) exceeds the available context size (32768 tokens)"}}"#
        ));
        assert!(!is_context_overflow(
            500,
            b"exceeds the available context size"
        ));
    }
}
