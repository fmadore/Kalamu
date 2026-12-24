//! Mistral's chat models (Mistral 5, Large, Medium, Small) and the Z.ai GLM and DeepSeek models
//! Mistral hosts, through Chat Completions: with a strict JSON schema for analyses, and without
//! one for prompted text extraction (where PDF pages are rendered to images so the vision encoder
//! reads handwriting and degraded scans directly). A PDF sent here as `document_url` (whole-PDF
//! analyses) is read by Mistral's OCR before the model sees it ("Document QnA").
//!
//! `reasoning_effort` is the level set for the job, from the levels the catalogue lists for the
//! model, whose lowest is the suggestion: `none` for Mistral Small 4, whose answer then comes
//! back as one string, and `low` for Mistral 5, Large 4, GLM and DeepSeek, which may answer in
//! thinking and text chunks. A model the catalogue lacks is sent none, and thinks as much as
//! Mistral's default for it: no level is accepted by every model.
//! `max_tokens` is the model's documented output limit, and is left out where Mistral documents
//! none, so the model writes until it is done.
//!
//! Every request carries a `prompt_cache_key` ([`cache_key`]), as Mistral's prompt caching
//! guide recommends for requests that share a beginning: a job's documents share the system
//! prompt, whose cached tokens are billed at a tenth.

use kalamu_core::{
    AnalysisSchema, ProcessOutput, ProcessRequest, ProviderError, RequestSetting, Tuning,
};
use serde_json::{Value, json};

use crate::analysis;
use crate::chat_completions;
use crate::http::data_url;

pub(super) fn request_settings(tuning: &Tuning) -> Vec<RequestSetting> {
    let mut settings = Vec::new();
    if let Some(effort) = &tuning.reasoning {
        settings.push(RequestSetting::new("reasoning_effort", effort.as_str()));
    }
    if let Some(max) = tuning.max_output_tokens {
        settings.push(RequestSetting::new("max_tokens", max));
    }
    settings
}

pub(super) fn body(request: &ProcessRequest<'_>, fields: &AnalysisSchema) -> Value {
    request_body(request, Some(analysis::schema(fields)))
}

/// Prompted text extraction through Chat Completions: the page image (or document) with the
/// researcher's system and user prompts, no analysis `response_format`, and the same cache key,
/// reasoning level and output limit as analyses.
pub(super) fn extraction_body(request: &ProcessRequest<'_>) -> Value {
    request_body(request, None)
}

fn request_body(request: &ProcessRequest<'_>, schema: Option<Value>) -> Value {
    let input = request.input;
    let media = if input.mime == "text/plain" {
        json!({ "type": "text", "text": analysis::tagged_document(input) })
    } else if input.mime == "application/pdf" {
        json!({
            "type": "document_url",
            "document_url": data_url(&input.mime, &input.bytes),
            "document_name": input.file_name,
        })
    } else {
        json!({ "type": "image_url", "image_url": data_url(&input.mime, &input.bytes) })
    };
    let key = cache_key(request.model, request.prompt, schema.as_ref());
    let mut body = json!({
        "model": request.model,
        "prompt_cache_key": key,
        "messages": [
            { "role": "system", "content": request.prompt },
            {
                "role": "user",
                "content": [media, { "type": "text", "text": request.user_prompt }],
            },
        ],
    });
    if let Some(schema) = schema {
        body["response_format"] = chat_completions::response_format(schema);
    }
    if let Some(effort) = &request.tuning.reasoning {
        body["reasoning_effort"] = json!(effort);
    }
    if let Some(max) = request.tuning.max_output_tokens {
        body["max_tokens"] = json!(max);
    }
    body
}

/// The key that steers requests sharing a beginning to the same cache: one per model, system
/// prompt and answer's form, the same for every document of a job and for its batches, and the
/// same again when the job is run later. A hash, so it carries none of the prompt's words and
/// nothing of the researcher's (Mistral asks for no sensitive data in it).
fn cache_key(model: &str, prompt: &str, schema: Option<&Value>) -> String {
    analysis::prompt_cache_key(model, prompt, schema)
}

/// The answer, read as every Chat Completions answer is ([`chat_completions`]). With reasoning
/// on, thinking and text come as chunks, and only the text is the answer. An early stop with text
/// keeps it, marked as cut off: Mistral documents `length`, `model_length` and `error`.
pub(super) fn parse(response: &Value) -> Result<ProcessOutput, ProviderError> {
    let text = chat_completions::text(response);
    if text.is_empty() {
        return Err(chat_completions::no_text("Mistral", response));
    }
    Ok(chat_completions::output(response, text))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use kalamu_core::CutReason;

    use super::*;

    #[test]
    fn reads_the_answer_from_a_string_or_from_text_chunks() {
        for content in [
            json!("{\"summary\":\"x\"}"),
            json!([
                { "type": "thinking", "thinking": [{ "type": "text", "text": "Hmm." }] },
                { "type": "text", "text": "{\"summary\":\"x\"}" },
            ]),
        ] {
            let out = parse(&json!({
                "model": "mistral-small-2603",
                "choices": [{ "index": 0, "finish_reason": "stop",
                    "message": { "role": "assistant", "content": content } }],
                "usage": { "prompt_tokens": 120, "completion_tokens": 8, "total_tokens": 128 },
            }))
            .unwrap();
            assert_eq!(out.text, "{\"summary\":\"x\"}");
            assert_eq!((out.usage.input_tokens, out.usage.output_tokens), (120, 8));
            assert_eq!(out.model_version.as_deref(), Some("mistral-small-2603"));
        }
        let empty = parse(&json!({
            "choices": [{ "index": 0, "finish_reason": "length",
                "message": { "role": "assistant", "content": "" } }],
        }));
        assert!(
            matches!(&empty, Err(ProviderError::Unusable { reason, .. }) if reason.contains("length")),
            "{empty:?}"
        );
        let cut = parse(&json!({
            "choices": [{ "index": 0, "finish_reason": "length",
                "message": { "role": "assistant", "content": "{\"summary\":\"Bamako, le" } }],
        }))
        .unwrap();
        assert!(cut.truncated, "kept, and marked as cut off");
        assert_eq!(cut.cut_reason, CutReason::Limit);
        assert!(!out_of(&json!("{}")).truncated);
    }

    #[test]
    fn an_answer_stopped_for_another_reason_says_so() {
        let stopped = |finish: &str| {
            parse(&json!({
                "choices": [{ "index": 0, "finish_reason": finish,
                    "message": { "role": "assistant", "content": "{\"summary\":\"Bamako" } }],
            }))
            .unwrap()
        };
        let context = stopped("model_length");
        assert!(context.truncated);
        assert_eq!(context.cut_reason, CutReason::Limit);
        let error = stopped("error");
        assert!(error.truncated);
        assert_eq!(error.cut_reason, CutReason::Other);
    }

    #[test]
    fn the_cache_key_follows_the_prompt_and_tells_nothing_of_it() {
        let schema = json!({ "type": "object" });
        let key = cache_key(
            "mistral-small-2603",
            "Résumez la lettre de Samory.",
            Some(&schema),
        );
        assert_eq!(key.len(), "kalamu-".len() + 32);
        assert!(!key.contains("Samory"));
        assert_eq!(
            key,
            cache_key(
                "mistral-small-2603",
                "Résumez la lettre de Samory.",
                Some(&schema),
            )
        );
        assert_ne!(
            key,
            cache_key(
                "mistral-large-4-0",
                "Résumez la lettre de Samory.",
                Some(&schema),
            )
        );
        assert_ne!(
            key,
            cache_key("mistral-small-2603", "Autre consigne.", Some(&schema))
        );
        assert_ne!(
            key,
            cache_key("mistral-small-2603", "Résumez la lettre de Samory.", None)
        );
    }

    #[test]
    fn extraction_body_sends_prompts_and_image_without_analysis_schema() {
        let input = kalamu_core::PreparedInput {
            piece: kalamu_core::PieceRef::page(1),
            mime: "image/png".into(),
            bytes: vec![0x89, 0x50, 0x4E, 0x47].into(),
            file_name: "page-1.png".into(),
        };
        let languages = kalamu_core::LanguageChoice::Auto;
        let options = kalamu_core::SetupOptions::default();
        let tuning = Tuning {
            reasoning: Some("low".into()),
            max_output_tokens: Some(256_000),
            ..Tuning::default()
        };
        let stop = kalamu_core::StopSignal::default();
        let request = ProcessRequest {
            task: kalamu_core::Task::TextExtraction,
            model: "mistral-5-flash",
            prompt: "Transcribe diplomatically.",
            user_prompt: "Transcribe this page.",
            input: &input,
            languages: &languages,
            options: &options,
            tuning: &tuning,
            analysis: None,
            questions: None,
            stop: &stop,
        };
        let body = extraction_body(&request);
        assert_eq!(body["model"], "mistral-5-flash");
        assert_eq!(body["reasoning_effort"], "low");
        assert_eq!(body["max_tokens"], 256_000);
        assert!(body.get("response_format").is_none());
        assert_eq!(
            body["prompt_cache_key"],
            cache_key("mistral-5-flash", "Transcribe diplomatically.", None)
        );
        assert_eq!(body["messages"][0]["role"], "system");
        assert_eq!(body["messages"][0]["content"], "Transcribe diplomatically.");
        assert_eq!(body["messages"][1]["content"][0]["type"], "image_url");
        assert_eq!(
            body["messages"][1]["content"][1]["text"],
            "Transcribe this page."
        );
    }

    fn out_of(content: &Value) -> ProcessOutput {
        parse(&json!({
            "choices": [{ "index": 0, "finish_reason": "stop",
                "message": { "role": "assistant", "content": content } }],
        }))
        .unwrap()
    }
}
