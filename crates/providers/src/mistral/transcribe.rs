//! Voxtral's transcriptions (`/v1/audio/transcriptions`), sent one by one as a multipart form or
//! in a batch as a JSON body naming an uploaded recording (`file_id`). Both are written from the
//! same fields ([`fields`]), so a batch asks exactly what a request sent at once asks.
//!
//! - **Segments, always.** `timestamp_granularities=segment` is sent with every request, so the
//!   review's player can follow the text; `diarize` when speakers are asked for. Voxtral 2 took
//!   a language or timestamps, not both; Voxtral 3's guide sends them together, and so does
//!   Kalamu ([decision](../../../../docs/decisions/2026-12-02-mistral-after-the-audit.md)).
//! - **The language.** One chosen language with a two-letter code is sent as `language`; any
//!   other choice lets Voxtral detect it, and `return_language` asks it to say which, since the
//!   response's `language` is otherwise `null`.
//! - **Names and words to spell** ([`SetupOptions::vocabulary_terms`]) go as `context_bias`, one
//!   field per entry. They share Voxtral's context with the audio, and a request over it fails
//!   whole, so no more than [`CONTEXT_BIAS_CHARS`] characters of them are sent.

use kalamu_core::{
    LanguageChoice, LanguageCode, PieceRef, ProcessOutput, ProcessRequest, ProviderError,
    RequestSetting, Segment, SetupOptions, Usage,
};
use reqwest::multipart::{Form, Part};
use serde_json::{Value, json};

use crate::turns::{check_transcript, join_turns, secs_to_ms, speaker_label};

/// The most characters of names and words sent as `context_bias`: about 2,000 tokens at three
/// characters a token, which accented names rarely beat. With a piece of at most 16 minutes
/// (four fifths of the catalogue's 20-minute `max_audio_minutes`) at 25 audio tokens a second,
/// 24,000 tokens, the request stays inside the 32K context the model pages state, and far inside
/// the 65,536 tokens of the limits page.
pub(super) const CONTEXT_BIAS_CHARS: usize = 6_000;

/// The one language Voxtral is told, when one with a two-letter code was chosen: it takes no
/// other (`422 Invalid language alpha2 code`), and detects the language otherwise.
fn language(languages: &LanguageChoice) -> Option<&str> {
    match languages {
        LanguageChoice::Explicit(codes) => match codes.as_slice() {
            [only] if only.as_str().len() == 2 => Some(only.as_str()),
            _ => None,
        },
        _ => None,
    }
}

/// The names and words to spell, in the researcher's order, as many as fit
/// [`CONTEXT_BIAS_CHARS`].
pub(super) fn context_bias(options: &SetupOptions) -> Vec<String> {
    let mut used = 0;
    options
        .vocabulary_terms()
        .into_iter()
        .take_while(|term| {
            used += term.chars().count();
            used <= CONTEXT_BIAS_CHARS
        })
        .collect()
}

/// The fields of a transcription request besides the recording and the model, in the order sent;
/// a list is one form field per entry.
pub(super) fn fields(request: &ProcessRequest<'_>) -> Vec<(&'static str, Value)> {
    let mut fields = Vec::new();
    match language(request.languages) {
        Some(code) => fields.push(("language", json!(code))),
        None => fields.push(("return_language", json!(true))),
    }
    fields.push(("timestamp_granularities", json!(["segment"])));
    if request.options.diarize {
        fields.push(("diarize", json!(true)));
    }
    let bias = context_bias(request.options);
    if !bias.is_empty() {
        fields.push(("context_bias", json!(bias)));
    }
    fields
}

/// The settings Kalamu itself sets on a transcription, for provenance: the names and words are
/// the researcher's own option, recorded apart.
pub(super) fn settings(request: &ProcessRequest<'_>) -> Vec<RequestSetting> {
    let mut settings = vec![RequestSetting::new("timestamp_granularities", "segment")];
    if language(request.languages).is_none() {
        settings.push(RequestSetting::new("return_language", true));
    }
    settings
}

/// The multipart form of a request sent at once: the recording, the model, then [`fields`].
pub(super) fn form(request: &ProcessRequest<'_>) -> Result<Form, ProviderError> {
    let input = request.input;
    let file = Part::bytes(input.bytes.clone())
        .file_name(input.file_name.clone())
        .mime_str(&input.mime)
        .map_err(|e| ProviderError::InvalidRequest(e.to_string()))?;
    let mut form = Form::new()
        .part("file", file)
        .text("model", request.model.to_string());
    for (name, value) in fields(request) {
        let values = match value {
            Value::Array(values) => values,
            one => vec![one],
        };
        for value in values {
            let text = match value {
                Value::String(text) => text,
                other => other.to_string(),
            };
            form = form.text(name, text);
        }
    }
    Ok(form)
}

/// The JSON body of one batched request: the recording uploaded as `file_id`, then [`fields`].
pub(super) fn body(request: &ProcessRequest<'_>, file_id: &str) -> Value {
    let mut body = json!({ "model": request.model, "file_id": file_id });
    for (name, value) in fields(request) {
        body[name] = value;
    }
    body
}

/// A transcription's answer: its text, its segments ordered and joined into turns, the language
/// detected when asked for, and the audio billed. Rejects malformed answers missing a `text`
/// field and guards against repetition loops, missing speakers and bad timestamps (#466).
pub(super) fn parse(
    response: &Value,
    piece: &PieceRef,
    diarized: bool,
) -> Result<ProcessOutput, ProviderError> {
    let usage = Usage {
        audio_seconds: response
            .pointer("/usage/prompt_audio_seconds")
            .and_then(Value::as_f64)
            .unwrap_or(0.0),
        input_tokens: response
            .pointer("/usage/prompt_tokens")
            .and_then(Value::as_u64)
            .unwrap_or(0),
        ..Usage::default()
    };
    let raw_segments: Vec<Segment> = response
        .get("segments")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|s| Segment {
            start_ms: secs_to_ms(s.get("start")),
            end_ms: secs_to_ms(s.get("end")),
            speaker: s
                .get("speaker_id")
                .and_then(|v| {
                    v.as_str()
                        .map(str::to_string)
                        .or_else(|| v.as_u64().map(|n| n.to_string()))
                })
                .map(|id| speaker_label(&id)),
            text: s
                .get("text")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_string(),
        })
        .collect();
    let text = match response.get("text").and_then(Value::as_str) {
        Some(text) => text.to_string(),
        None if !raw_segments.is_empty() => raw_segments
            .iter()
            .map(|s| s.text.as_str())
            .collect::<Vec<_>>()
            .join("\n"),
        None => {
            return Err(ProviderError::InvalidAnswer {
                usage,
                reason: "Mistral returned a transcription without a text field".into(),
            });
        }
    };
    let segments = join_turns(raw_segments.clone());
    let mut output = ProcessOutput {
        text,
        segments,
        detected_language: response
            .get("language")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(LanguageCode::new),
        usage,
        model_version: response
            .get("model")
            .and_then(Value::as_str)
            .map(str::to_string),
        ..ProcessOutput::default()
    };
    check_transcript(&mut output, &raw_segments, piece, diarized)?;
    Ok(output)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn names_are_sent_up_to_the_room_the_audio_leaves() {
        let long = "x".repeat(CONTEXT_BIAS_CHARS - 20);
        let options = SetupOptions {
            vocabulary: Some(format!("Samory Touré\n{long}\nOuagadougou")),
            ..SetupOptions::default()
        };
        // The first two fit; the third would pass the limit, and nothing after it is sent.
        assert_eq!(context_bias(&options), ["Samory Touré".to_string(), long]);
        assert!(context_bias(&SetupOptions::default()).is_empty());
    }

    #[test]
    fn only_one_two_letter_language_is_told() {
        let one = |code: &str| LanguageChoice::Explicit(vec![LanguageCode::new(code)]);
        assert_eq!(language(&one("fr")), Some("fr"));
        // Mooré has no two-letter code: Voxtral detects it.
        assert_eq!(language(&one("mos")), None);
        let two = LanguageChoice::Explicit(vec![LanguageCode::new("fr"), LanguageCode::new("en")]);
        assert_eq!(language(&two), None);
        assert_eq!(language(&LanguageChoice::Auto), None);
    }

    #[test]
    fn an_answer_s_language_is_read_when_given() {
        let out = parse(
            &json!({ "text": "Bonjour.", "language": "fr", "segments": [] }),
            &PieceRef::Whole,
            false,
        )
        .unwrap();
        assert_eq!(out.detected_language, Some(LanguageCode::new("fr")));
        let unsaid = parse(
            &json!({ "text": "Bonjour.", "language": null }),
            &PieceRef::Whole,
            false,
        )
        .unwrap();
        assert_eq!(unsaid.detected_language, None);
    }

    #[test]
    fn missing_text_field_fails_and_empty_or_missing_speakers_warn() {
        assert!(matches!(
            parse(&json!({}), &PieceRef::Whole, false),
            Err(ProviderError::InvalidAnswer { .. })
        ));
        let empty = parse(
            &json!({ "text": "   ", "segments": [] }),
            &PieceRef::Whole,
            false,
        )
        .unwrap();
        assert_eq!(
            empty.warnings,
            [kalamu_core::ResultWarning::EmptyTranscript]
        );
        let no_spk = parse(
            &json!({
                "text": "Bonjour.",
                "segments": [{ "start": 0.0, "end": 1.0, "text": "Bonjour." }]
            }),
            &PieceRef::Whole,
            true,
        )
        .unwrap();
        assert_eq!(no_spk.warnings, [kalamu_core::ResultWarning::NoSpeakers]);
    }
}
