//! What `llama-server` is started with and asked for offline language models, and how its
//! OpenAI-compatible `/v1/chat/completions` answer is read back.

use base64::Engine as _;
use kalamu_core::{ProviderError, Usage};
use serde_json::{Value, json};

use super::{BATCH, Recipe};
use crate::llama::RunError;
use crate::llama_server::Reply;
use crate::llama_server::chat::{self, ChatServer, Images};

/// The server's arguments for `recipe`, as every chat server's (`llama_server/chat.rs`):
/// `encoder` is the image encoder's file, for a model that reads page images.
pub(super) fn server_arguments(
    model: &str,
    encoder: Option<&str>,
    recipe: &Recipe,
    threads: i32,
) -> Vec<String> {
    ChatServer {
        model,
        images: encoder.zip(recipe.pages).map(|(encoder, pages)| Images {
            encoder,
            max_tokens: pages.max_tokens,
        }),
        context: recipe.context_tokens,
        batch: BATCH,
        threads,
    }
    .arguments()
}

/// The messages of a request that is asked once: a text's, or a page image's before what is asked
/// of it.
pub(super) fn messages(system: &str, user: &str, image: Option<(&[u8], &str)>) -> Value {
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
    json!([
        { "role": "system", "content": system },
        { "role": "user", "content": user_content }
    ])
}

/// Request body for `POST /v1/chat/completions` with greedy decoding (`temperature: 0`), its
/// answer held to `schema`'s fields; with none, the answer is plain text (`plain.rs`).
pub(super) fn chat_body(
    model: &str,
    messages: Value,
    schema: Option<&Value>,
    max_tokens: u32,
) -> Result<Vec<u8>, ProviderError> {
    let mut body = json!({
        "model": model,
        "messages": messages,
        "temperature": 0,
        "max_tokens": max_tokens,
    });
    if let Some(schema) = schema {
        body["response_format"] = json!({
            "type": "json_schema",
            "json_schema": {
                "name": "analysis",
                "strict": true,
                "schema": schema,
            }
        });
    }
    chat::streamed(body)
}

/// A parsed completion from `llama-server`, as the model wrote it.
#[derive(Debug, Default)]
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

/// Reads the answer and token counts from `POST /v1/chat/completions`.
pub(super) fn parse_reply(reply: &Reply, limit: u32) -> Result<ChatAnswer, RunError> {
    let completion = chat::parse_reply(reply, limit, "offline language model")?;
    Ok(ChatAnswer {
        text: completion.content,
        usage: Usage {
            input_tokens: completion.prompt_tokens.unwrap_or(0),
            output_tokens: completion.completion_tokens.unwrap_or(0),
            ..Usage::default()
        },
        truncated: completion.truncated,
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
    use crate::llm::models::{RECIPES, recipe};
    use crate::llm::tests::summary;
    use kalamu_core::{FieldValue, ProcessOutput, structured};

    /// What a text's request answers in, in these tests.
    fn fields() -> Value {
        structured::schema(&summary())
    }

    #[test]
    fn server_arguments_configure_warm_loopback_multimodal_server() {
        let recipe = &RECIPES[0];
        let args = server_arguments("m.gguf", Some("e.gguf"), recipe, 6);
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
        assert_eq!(pair("--cache-ram"), "0");
        assert_eq!(pair("--reasoning"), "off");
        assert_eq!(
            pair("--image-max-tokens"),
            recipe.pages.unwrap().max_tokens.to_string()
        );
        assert!(args.iter().any(|a| a == "--jinja"));
        assert!(args.iter().any(|a| a == "--offline"));
        assert!(args.iter().any(|a| a == "--no-webui"));
        assert!(args.iter().any(|a| a == "--no-slots"));
        assert!(args.iter().any(|a| a == "--no-warmup"));
    }

    /// A model for texts is started without what reads images; everything else is the same.
    #[test]
    fn a_model_for_texts_is_started_without_an_encoder() {
        let recipe = recipe("afrique-qwen-8b").unwrap();
        let args = server_arguments("m.gguf", None, recipe, 6);
        for flag in ["--mmproj", "--image-max-tokens"] {
            assert!(!args.iter().any(|a| a == flag), "{flag}");
        }
        let with_pages = server_arguments("m.gguf", Some("e.gguf"), &RECIPES[0], 6);
        assert_eq!(args, with_pages[..args.len()]);
    }

    #[test]
    fn chat_body_supports_text_and_multimodal_page_images() {
        let schema = fields();
        let schema = Some(&schema);
        let text = messages("Sys", "User text", None);
        let text_bytes = chat_body("gemma-4-12b", text.clone(), schema, 2048).unwrap();
        let text_json: Value = serde_json::from_slice(&text_bytes).unwrap();
        assert_eq!(text_json["temperature"], 0);
        assert_eq!(text_json["max_tokens"], 2048);
        assert_eq!(text_json["messages"][0]["content"], "Sys");
        assert_eq!(text_json["messages"][1]["content"], "User text");
        assert_eq!(text_json["response_format"]["type"], "json_schema");
        assert_eq!(text_json["response_format"]["json_schema"]["strict"], true);

        let page = messages("Sys", "Read page", Some((b"pngbytes", "image/png")));
        let img_bytes = chat_body("gemma-4-26b", page, schema, 2048).unwrap();
        let img_json: Value = serde_json::from_slice(&img_bytes).unwrap();
        let parts = img_json["messages"][1]["content"].as_array().unwrap();
        assert_eq!(parts[0]["type"], "image_url");
        assert_eq!(
            parts[0]["image_url"]["url"],
            "data:image/png;base64,cG5nYnl0ZXM="
        );
        assert_eq!(parts[1]["type"], "text");
        assert_eq!(parts[1]["text"], "Read page");

        // Asked for no field, the answer is plain text: nothing holds it to a form.
        let plain = chat_body("sunflower-9b", text, None, 2048).unwrap();
        let plain: Value = serde_json::from_slice(&plain).unwrap();
        assert!(plain.get("response_format").is_none(), "{plain}");
        assert_eq!(plain["messages"], text_json["messages"]);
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
                text: answer(&parsed.text).to_owned(),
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
