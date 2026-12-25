//! An OpenAI-style server (vLLM, llama.cpp, LM Studio, a university's gateway, OpenRouter),
//! `POST {base}/chat/completions`, with only what every such server reads: system and user
//! messages, a page as an `image_url` object, `max_tokens` (Ollama's `/v1` ignores
//! `max_completion_tokens`), and for a structured answer a strict `json_schema`. No reasoning
//! level. OpenRouter's compression of long texts is turned off.
//!
//! Such a server may cut a long text without a word: after an answer to a text, the tokens it
//! says it read are compared with the characters sent, and fewer than one token for eight
//! characters is refused as a reading in part. An answer without `usage` is taken on its word.

use kalamu_core::{AnalysisSchema, ProcessOutput, ProcessRequest, ProviderError, RequestSetting};
use serde_json::{Value, json};

use super::blocks;
use super::markers::without_picture_markers;
use super::{Input, Limits, input_kind, without_thinking};
use crate::analysis;
use crate::chat_completions;
use crate::http::data_url;

/// Fewer tokens read than one for this many characters sent is a reading in part: no language
/// is written so compactly.
const MAX_CHARS_PER_TOKEN: u64 = 8;

/// What every request carries beyond the prompt and the input, as provenance records it: the
/// value [`body`] writes, from the same [`Limits`].
pub(super) fn settings(limits: &Limits) -> Vec<RequestSetting> {
    vec![RequestSetting::new("max_tokens", limits.answer)]
}

/// A request's body, and for one that carries a text, the characters of text its messages hold.
pub(super) struct Sent {
    pub body: Value,
    pub text_chars: Option<usize>,
}

pub(super) fn body(
    request: &ProcessRequest<'_>,
    fields: Option<&AnalysisSchema>,
    limits: &Limits,
    openrouter: bool,
    name: &str,
) -> Result<Sent, ProviderError> {
    let input = request.input;
    let mut chars = request.prompt.chars().count();
    let (content, text) = match input_kind(request, name)? {
        Input::Text => {
            let text = format!(
                "{}\n\n{}",
                analysis::tagged_document(input),
                request.user_prompt
            );
            chars += text.chars().count();
            (json!(text), true)
        }
        Input::Image => (
            json!([
                { "type": "image_url", "image_url": { "url": data_url(&input.mime, &input.bytes) } },
                { "type": "text", "text": request.user_prompt },
            ]),
            false,
        ),
    };
    let mut messages = Vec::new();
    if !request.prompt.trim().is_empty() {
        messages.push(json!({ "role": "system", "content": request.prompt }));
    }
    messages.push(json!({ "role": "user", "content": content }));
    let mut body = json!({
        "model": request.model,
        "messages": messages,
        "stream": false,
        "max_tokens": limits.answer,
    });
    if let Some(fields) = fields {
        body["response_format"] = chat_completions::response_format(analysis::schema(fields));
    }
    if openrouter {
        body["plugins"] = json!([{ "id": "context-compression", "enabled": false }]);
    }
    Ok(Sent {
        body,
        text_chars: text.then_some(chars),
    })
}

/// The answer in `choices[0].message.content` ([`chat_completions`]), never `reasoning` or
/// `reasoning_content`, nor a `<think>` block written before it, nor a picture's marker echoed
/// at its start or end ([`without_picture_markers`]); `text_chars` as [`body`] counted them.
/// Of a page asked for in blocks (`in_blocks`), the reading, wherever the server put it
/// ([`blocks::reading`]).
pub(super) fn parse(
    response: &Value,
    name: &str,
    text_chars: Option<usize>,
    in_blocks: bool,
) -> Result<ProcessOutput, ProviderError> {
    if let (Some(chars), Some(read)) = (
        text_chars,
        chat_completions::count(response, "prompt_tokens"),
    ) && read.saturating_mul(MAX_CHARS_PER_TOKEN) < chars as u64
    {
        return Err(ProviderError::Unusable {
            reason: format!(
                "{name} read only part of the text: it counted {read} tokens for {chars} \
                 characters sent, fewer than one token for {MAX_CHARS_PER_TOKEN} characters. The \
                 server may cut a text longer than its model's context; send shorter pieces, or \
                 raise the model's context on the server."
            ),
            usage: chat_completions::usage(response),
        });
    }
    let content = chat_completions::text(response);
    let field = |name: &str| {
        response
            .pointer(&format!("/choices/0/message/{name}"))
            .and_then(Value::as_str)
            .unwrap_or_default()
    };
    // What the server took for thinking goes by one of two names: llama.cpp's, and vLLM's.
    let reading = in_blocks
        .then(|| blocks::reading([&content, field("reasoning_content"), field("reasoning")]))
        .flatten();
    let text = reading.unwrap_or_else(|| without_picture_markers(without_thinking(&content)));
    if text.trim().is_empty() {
        return Err(chat_completions::no_text(name, response));
    }
    Ok(chat_completions::output(response, text.to_string()))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use kalamu_core::CutReason;

    use super::*;

    fn answer(content: Value, finish: &str) -> Value {
        json!({
            "model": "qwen3-vl",
            "choices": [{ "index": 0, "finish_reason": finish,
                "message": { "role": "assistant", "content": content,
                    "reasoning_content": "Thinking aloud." } }],
            "usage": { "prompt_tokens": 100, "completion_tokens": 5 },
        })
    }

    #[test]
    fn reads_the_answer_from_a_string_or_text_chunks_without_the_thinking() {
        let out = parse(
            &answer(json!("<think>a</think>4729"), "stop"),
            "Lab",
            None,
            false,
        )
        .unwrap();
        assert_eq!(out.text, "4729");
        assert!(!out.truncated);
        let unopened = answer(json!("Reasoning first.\n</think>\n\n4729"), "stop");
        assert_eq!(parse(&unopened, "Lab", None, false).unwrap().text, "4729");
        let chunks = json!([{ "type": "text", "text": "4729" }]);
        assert_eq!(
            parse(&answer(chunks, "stop"), "Lab", None, false)
                .unwrap()
                .text,
            "4729"
        );
        let filtered = parse(&answer(json!("Bam"), "content_filter"), "Lab", None, false).unwrap();
        assert!(filtered.truncated);
        assert_eq!(filtered.cut_reason, CutReason::Filter);
        let empty = parse(&answer(json!(""), "length"), "Lab", None, false);
        assert!(
            matches!(&empty, Err(ProviderError::Unusable { reason, usage })
                if reason.starts_with("Lab ") && usage.input_tokens == 100),
            "{empty:?}"
        );
    }

    #[test]
    fn a_reading_in_part_is_refused() {
        // 100 tokens for 800 characters is one for eight: accepted; for 801, refused.
        assert!(parse(&answer(json!("ok"), "stop"), "Lab", Some(800), false).is_ok());
        let part = parse(&answer(json!("ok"), "stop"), "Lab", Some(801), false);
        assert!(
            matches!(&part, Err(ProviderError::Unusable { reason, usage })
                if reason.contains("Lab read only part") && !reason.contains("  ")
                    && (usage.input_tokens, usage.output_tokens) == (100, 5)),
            "{part:?}"
        );
        assert!(!part.as_ref().unwrap_err().is_retryable());
        assert!(!part.unwrap_err().is_fatal_for_job());
    }

    /// A page in blocks from a server that takes every word of the model for its thinking, under
    /// either name such servers give it: read all the same. Any other answer's thinking never is.
    #[test]
    fn a_page_in_blocks_is_read_where_the_server_put_it() {
        const PAGE: &str = "<block label=\"text\" box=\"1 2 3 4\">Bamako</block>";
        for key in ["reasoning_content", "reasoning"] {
            let mut thought = answer(json!(""), "stop");
            thought["choices"][0]["message"][key] = json!(PAGE);
            assert_eq!(parse(&thought, "Lab", None, true).unwrap().text, PAGE);
            assert!(parse(&thought, "Lab", None, false).is_err(), "{key}");
            // Its own words over the thinking's, and no text at all still refused.
            thought["choices"][0]["message"]["content"] = json!("[EMPTY PAGE]");
            assert_eq!(
                parse(&thought, "Lab", None, true).unwrap().text,
                "[EMPTY PAGE]"
            );
        }
        let plain = answer(json!("<think>Hmm.</think>Bamako"), "stop");
        assert_eq!(parse(&plain, "Lab", None, true).unwrap().text, "Bamako");
        assert!(parse(&answer(json!(""), "stop"), "Lab", None, true).is_err());
    }
}
