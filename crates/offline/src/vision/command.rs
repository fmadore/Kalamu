//! What `llama-server` is started with and asked for offline OCR vision models, and how its
//! OpenAI-compatible `/v1/chat/completions` answer is read back.

use base64::Engine as _;
use kalamu_core::ProviderError;
use serde_json::json;

use super::{BATCH, Recipe};
use crate::llama::RunError;
use crate::llama_server::Reply;
use crate::llama_server::chat::{self, ChatServer, Images};

/// The server's arguments for `recipe`, as every chat server's (`llama_server/chat.rs`).
pub(super) fn server_arguments(
    model: &str,
    encoder: &str,
    recipe: &Recipe,
    threads: i32,
) -> Vec<String> {
    ChatServer {
        model,
        images: Some(Images {
            encoder,
            max_tokens: recipe.image_max_tokens,
        }),
        context: recipe.context,
        batch: BATCH,
        threads,
    }
    .arguments()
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
    let mut content = vec![json!({
        "type": "image_url",
        "image_url": { "url": format!("data:{mime};base64,{encoded}") }
    })];
    if !recipe.prompt.is_empty() {
        content.push(json!({ "type": "text", "text": prompt }));
    }
    let mut messages = Vec::new();
    if let Some(system) = recipe.system_prompt {
        messages.push(json!({ "role": "system", "content": system }));
    }
    messages.push(json!({ "role": "user", "content": content }));
    let mut request = json!({
        "model": recipe.model,
        "messages": messages,
        "temperature": 0,
        "max_tokens": recipe.max_tokens,
    });
    if let Some(repeats) = recipe.repeats {
        request["repeat_penalty"] = json!(repeats.penalty);
        request["repeat_last_n"] = json!(repeats.window);
    }
    chat::streamed(request)
}

/// A parsed OCR completion from `llama-server`.
pub(super) struct PageAnswer {
    pub text: String,
    pub generated: Option<u32>,
    pub truncated: bool,
}

/// Reads the page text, generated token count, and truncation state from `POST /v1/chat/completions`.
pub(super) fn parse_reply(reply: &Reply, limit: u32) -> Result<PageAnswer, RunError> {
    let completion = chat::parse_reply(reply, limit, "offline OCR model")?;
    Ok(PageAnswer {
        text: completion.content,
        generated: completion
            .completion_tokens
            .and_then(|n| u32::try_from(n).ok()),
        truncated: completion.truncated,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::vision::recipe;
    use serde_json::Value;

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
        assert_eq!(pair("--cache-ram"), "0");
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

    /// The German handwriting model is given the page alone; the penalty its author asks for is
    /// sent, and none to a model that does not.
    #[test]
    fn a_model_without_an_instruction_is_sent_the_page_alone() {
        let body = |model: &str| -> Value {
            let recipe = recipe(model).unwrap();
            serde_json::from_slice(&chat_body(recipe, b"img", "image/png").unwrap()).unwrap()
        };
        let german = body("german-handwriting-1b");
        let parts = german["messages"][0]["content"].as_array().unwrap();
        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0]["type"], "image_url");
        assert_eq!(german["repeat_penalty"], 1.1);
        assert_eq!(german["repeat_last_n"], 20);
        let nuqta = body("nuqta-ocr-0.8b");
        assert!(nuqta.get("repeat_penalty").is_none());
        assert_eq!(nuqta["messages"][0]["content"].as_array().unwrap().len(), 2);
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
