//! Ollama at its own address, `POST /api/chat` (docs.ollama.com/api/chat), never its `/v1`:
//! only here can the context be set and a cut refused. Every request carries the model's
//! context (`options.num_ctx`), the longest answer (`options.num_predict`), `truncate: false`
//! and `shift: false`, so a text longer than the context is an error 400 rather than a reading
//! in part. `think` goes only to a model whose server said it thinks: the reasoning level chosen
//! in New job, from the levels its server listed at the trial (`none` as `false`, a named level
//! by its name, any other as `true`), or for a model tried before the levels were read, the
//! catalogue's fixed `think` (`false` where taken); both in [`Tuning`]. A model without thinking
//! refuses `think: true` with an error 400 and is sent nothing. What the model thinks is never
//! part of the answer, and the time it takes is in the durations and token counts Ollama gives
//! for the answer (`eval_count`, `eval_duration`). A structured answer is asked for with
//! `format`, the schema. The
//! answer is streamed (`stream: true`) and read line by line ([`super::stream`]).

use kalamu_core::{
    AnalysisSchema, CutReason, ProcessOutput, ProcessRequest, ProviderError, RequestSetting,
    Tuning, Usage,
};
use serde_json::{Value, json};

use super::markers::without_picture_markers;
use super::{Input, Limits, input_kind, without_thinking};
use crate::analysis;
use crate::http::base64;

/// What every request carries beyond the prompt and the input, as provenance records it: the
/// values [`body`] writes, from the same [`Limits`] and [`Tuning`], each named by its path in
/// the body; `think` only where it is sent.
pub(super) fn settings(limits: &Limits, tuning: &Tuning) -> Vec<RequestSetting> {
    let mut settings = vec![
        RequestSetting::new("options.num_ctx", limits.context),
        RequestSetting::new("options.num_predict", limits.answer),
        RequestSetting::new("truncate", false),
        RequestSetting::new("shift", false),
    ];
    if let Some(think) = think(tuning) {
        let value = match think {
            Value::String(level) => level,
            other => other.to_string(),
        };
        settings.push(RequestSetting::new("think", value));
    }
    settings
}

/// The `think` a request carries: for a model with reasoning levels, the level chosen (`none`
/// as `false`, a level by its name where the server takes names, any other as `true`); for one
/// tried before its levels were read, the catalogue's fixed `think`; else nothing.
fn think(tuning: &Tuning) -> Option<Value> {
    match tuning.reasoning.as_deref() {
        Some("none") => Some(json!(false)),
        Some(level) if tuning.think_levels => Some(json!(level)),
        Some(_) => Some(json!(true)),
        None => tuning.think.map(|t| json!(t)),
    }
}

pub(super) fn body(
    request: &ProcessRequest<'_>,
    fields: Option<&AnalysisSchema>,
    limits: &Limits,
    name: &str,
) -> Result<Value, ProviderError> {
    let input = request.input;
    let user = match input_kind(request, name)? {
        Input::Text => json!({
            "role": "user",
            "content": format!("{}\n\n{}", analysis::tagged_document(input), request.user_prompt),
        }),
        Input::Image => json!({
            "role": "user",
            "content": request.user_prompt,
            "images": [base64(&input.bytes)],
        }),
    };
    let mut messages = Vec::new();
    if !request.prompt.trim().is_empty() {
        messages.push(json!({ "role": "system", "content": request.prompt }));
    }
    messages.push(user);
    let mut body = json!({
        "model": request.model,
        "messages": messages,
        "stream": true,
        "truncate": false,
        "shift": false,
        "options": {
            "num_ctx": limits.context,
            "num_predict": limits.answer,
        },
    });
    if let Some(think) = think(request.tuning) {
        body["think"] = think;
    }
    if let Some(fields) = fields {
        body["format"] = analysis::schema(fields);
    }
    Ok(body)
}

/// The answer gathered from the lines' `message.content`, never `message.thinking` nor the
/// reasoning a model writes into the content although `think: false` was sent, or none
/// ([`without_thinking`]), nor a picture's marker echoed at its start or end
/// ([`without_picture_markers`]); `last` is the last line, which says why the answer ended and
/// what it counted.
pub(super) fn parse(
    content: &str,
    last: &Value,
    name: &str,
) -> Result<ProcessOutput, ProviderError> {
    let text = without_picture_markers(without_thinking(content));
    let done = last.get("done_reason").and_then(Value::as_str);
    if text.trim().is_empty() {
        return Err(ProviderError::Other(format!(
            "{name} returned no text (done reason: {})",
            done.unwrap_or("unknown")
        )));
    }
    let count = |key: &str| last.get(key).and_then(Value::as_u64).unwrap_or(0);
    // Nanoseconds, for the log: where a slow page spent its time.
    let ms = |key: &str| count(key) / 1_000_000;
    tracing::debug!(
        server = name,
        total_ms = ms("total_duration"),
        load_ms = ms("load_duration"),
        reading_ms = ms("prompt_eval_duration"),
        writing_ms = ms("eval_duration"),
        "Ollama's answer"
    );
    Ok(ProcessOutput {
        text: text.to_string(),
        truncated: done == Some("length"),
        cut_reason: CutReason::Limit,
        usage: Usage {
            input_tokens: count("prompt_eval_count"),
            output_tokens: count("eval_count"),
            ..Usage::default()
        },
        ..ProcessOutput::default()
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn the_answer_is_the_content_and_never_the_thinking() {
        let last = json!({
            "model": "qwen3:8b",
            "message": { "role": "assistant", "content": "" },
            "done": true, "done_reason": "stop",
            "prompt_eval_count": 26, "eval_count": 3,
        });
        let out = parse("<think>x</think>Bamako", &last, "Office Mac").unwrap();
        assert_eq!(out.text, "Bamako");
        assert!(!out.truncated);
        assert_eq!((out.usage.input_tokens, out.usage.output_tokens), (26, 3));
        assert_eq!(out.model_version, None);
        let empty = parse(
            "",
            &json!({ "message": { "role": "assistant", "content": "" },
                "done": true, "done_reason": "length" }),
            "Office Mac",
        );
        assert!(
            matches!(empty, Err(ProviderError::Other(m)) if m.contains("Office Mac") && m.contains("length"))
        );
    }
}
