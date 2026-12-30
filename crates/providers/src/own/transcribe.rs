//! Audio transcription on an OpenAI-style server of the researcher's own
//! (`/audio/transcriptions`, #283 / #466): `speaches`, `faster-whisper-server`, `whisper.cpp`
//! server, `vLLM`, university gateways and any server that speaks OpenAI's multipart
//! transcription endpoint.
//!
//! - **Format.** Asks for `verbose_json` first so the review's player gets segment timestamps
//!   (and speaker labels where the server returns them). If the server refuses with an invalid
//!   request (e.g. a server that only supports `json`), falls back once to `json`; the record
//!   of an answer names the format it came in.
//! - **Language & vocabulary.** A single two-letter language code is sent as `language`; names
//!   and words to spell ([`SetupOptions::vocabulary_terms`]) are joined into `prompt` up to
//!   [`VOCABULARY_CHARS`] characters (Whisper's 224-token prompt limit).
//! - **Trial.** Sends a short generated 16 kHz mono WAV clip with `response_format=json` and
//!   accepts a JSON object carrying a `text` string field, so a dedicated speech server is
//!   recognised without requiring a spoken word in any particular language.

use kalamu_core::timed::join_turns;
use kalamu_core::{
    ApiKey, LanguageChoice, PieceRef, ProcessOutput, ProcessRequest, ProviderError, RequestSetting,
    Segment, SetupOptions, Usage,
};
use reqwest::multipart::{Form, Part};
use serde_json::Value;

use super::OwnServer;
use crate::http::file_part;
use crate::turns::{check_transcript, secs_to_ms, speaker_label};

/// Audio MIME types accepted by OpenAI-compatible transcription servers.
pub(super) const AUDIO_INPUTS: [&str; 6] = [
    "audio/ogg",
    "audio/mpeg",
    "audio/wav",
    "audio/mp4",
    "audio/flac",
    "audio/webm",
];

/// Most characters of vocabulary terms sent in `prompt` (~224 Whisper tokens).
const VOCABULARY_CHARS: usize = 600;

/// Single two-letter ISO-639-1 language hint, when chosen; any other choice lets the server
/// detect the language.
fn language(languages: &LanguageChoice) -> Option<&str> {
    match languages {
        LanguageChoice::Explicit(codes) => match codes.as_slice() {
            [only] if only.as_str().len() == 2 => Some(only.as_str()),
            _ => None,
        },
        _ => None,
    }
}

/// Vocabulary terms joined with `", "` up to [`VOCABULARY_CHARS`] characters.
fn vocabulary_prompt(options: &SetupOptions) -> Option<String> {
    let mut out = String::new();
    let mut chars = 0;
    for term in options.vocabulary_terms() {
        let sep = if out.is_empty() { 0 } else { 2 };
        let term_chars = term.chars().count();
        if chars + sep + term_chars > VOCABULARY_CHARS {
            break;
        }
        if sep > 0 {
            out.push_str(", ");
        }
        out.push_str(&term);
        chars += sep + term_chars;
    }
    (!out.is_empty()).then_some(out)
}

/// The format asked for, of a model that takes `verbose_json` or, `plain_only`, that refused it.
fn response_format(plain_only: bool) -> &'static str {
    if plain_only { "json" } else { "verbose_json" }
}

/// Settings Kalamu sets on an own-server transcription, for provenance.
pub(super) fn settings(plain_only: bool) -> Vec<RequestSetting> {
    vec![RequestSetting::new(
        "response_format",
        response_format(plain_only),
    )]
}

/// Multipart form for `POST {base}/audio/transcriptions`.
fn form(request: &ProcessRequest<'_>, response_format: &str) -> Result<Form, ProviderError> {
    let input = request.input;
    let file = file_part(input)?;
    let mut form = Form::new()
        .part("file", file)
        .text("model", request.model.to_string())
        .text("response_format", response_format.to_string());
    if let Some(code) = language(request.languages) {
        form = form.text("language", code.to_string());
    }
    if let Some(prompt) = vocabulary_prompt(request.options) {
        form = form.text("prompt", prompt);
    }
    Ok(form)
}

/// A valid 0.5-second 16 kHz mono 16-bit PCM WAV clip used to test whether a model serves
/// `/audio/transcriptions`, generated in memory so no audio asset is bundled.
pub(super) fn trial_wav() -> Vec<u8> {
    const SAMPLE_RATE: u32 = 16_000;
    const SAMPLES: usize = 8_000; // 0.5 s
    let data_bytes = (SAMPLES * 2) as u32;
    let riff_size = 36 + data_bytes;
    let mut wav = Vec::with_capacity(44 + data_bytes as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&riff_size.to_le_bytes());
    wav.extend_from_slice(b"WAVE");
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16u32.to_le_bytes()); // PCM fmt chunk size
    wav.extend_from_slice(&1u16.to_le_bytes()); // PCM format
    wav.extend_from_slice(&1u16.to_le_bytes()); // 1 channel (mono)
    wav.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    wav.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes()); // byte rate
    wav.extend_from_slice(&2u16.to_le_bytes()); // block align
    wav.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_bytes.to_le_bytes());
    // Gentle 440 Hz tone at low amplitude so servers with strict non-zero PCM checks accept it.
    let step = std::f32::consts::TAU * 440.0 / SAMPLE_RATE as f32;
    for i in 0..SAMPLES {
        let sample = ((i as f32 * step).sin() * 800.0) as i16;
        wav.extend_from_slice(&sample.to_le_bytes());
    }
    wav
}

/// Reads a JSON or `verbose_json` answer from `/audio/transcriptions`.
pub(super) fn parse(
    response: &Value,
    name: &str,
    piece: &PieceRef,
    diarized: bool,
) -> Result<ProcessOutput, ProviderError> {
    let raw_segments: Vec<Segment> = response
        .get("segments")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|s| {
            let text = s
                .get("text")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_string();
            if text.is_empty() {
                return None;
            }
            let speaker = s
                .get("speaker")
                .or_else(|| s.get("speaker_id"))
                .and_then(|v| {
                    v.as_str()
                        .map(str::to_string)
                        .or_else(|| v.as_u64().map(|n| n.to_string()))
                })
                .filter(|id| !id.trim().is_empty())
                .map(|id| speaker_label(&id));
            Some(Segment {
                start_ms: secs_to_ms(s.get("start")),
                end_ms: secs_to_ms(s.get("end")),
                speaker,
                text,
                cue: None,
            })
        })
        .collect();
    let segments = join_turns(raw_segments.clone());
    let text = match response.get("text").and_then(Value::as_str) {
        Some(text) => text.trim().to_string(),
        None if !segments.is_empty() => segments
            .iter()
            .map(|s| s.text.as_str())
            .collect::<Vec<_>>()
            .join("\n"),
        None => {
            return Err(ProviderError::Other(format!(
                "{name} answered without a text field"
            )));
        }
    };
    let detected_language = response
        .get("language")
        .and_then(Value::as_str)
        .and_then(super::heard::language);
    let audio_seconds = response
        .get("duration")
        .and_then(Value::as_f64)
        .or_else(|| response.pointer("/usage/seconds").and_then(Value::as_f64))
        .or_else(|| {
            response
                .pointer("/usage/prompt_audio_seconds")
                .and_then(Value::as_f64)
        })
        .unwrap_or(0.0);
    let model_version = response
        .get("model")
        .and_then(Value::as_str)
        .map(str::to_string);
    let mut output = ProcessOutput {
        text,
        segments,
        detected_language,
        usage: Usage {
            audio_seconds,
            ..Usage::default()
        },
        model_version,
        ..ProcessOutput::default()
    };
    check_transcript(&mut output, &raw_segments, piece, diarized)?;
    Ok(output)
}

impl OwnServer {
    /// Whether `model` refused `verbose_json` and answered in `json`.
    pub(super) fn plain_only(&self, model: &str) -> bool {
        super::lock(&self.plain_json).contains(model)
    }

    /// Sends a recording to `POST {base}/audio/transcriptions`, falling back once from
    /// `verbose_json` to `json` if the server rejects the request as invalid. A model that took
    /// only `json` is remembered, so a recording's next parts are not each sent twice.
    pub(super) async fn transcribe(
        &self,
        key: &ApiKey,
        request: &ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        let url = format!("{}/audio/transcriptions", self.base());
        let plain_only = self.plain_only(request.model);
        let first = form(request, response_format(plain_only))?;
        let response = match self
            .send(
                self.client.post(&url).multipart(first),
                key,
                Some(request.model),
            )
            .await
        {
            Ok(response) => response,
            Err(ProviderError::InvalidRequest(ref msg))
                if !plain_only && super::failure::refused_for(msg) == (false, false) =>
            {
                let fallback = form(request, response_format(true))?;
                let answer = self
                    .send(
                        self.client.post(&url).multipart(fallback),
                        key,
                        Some(request.model),
                    )
                    .await?;
                crate::own::lock(&self.plain_json).insert(request.model.to_string());
                answer
            }
            Err(err) => return Err(err),
        };
        parse(
            &response,
            &self.config.name,
            &request.input.piece,
            request.options.diarize,
        )
    }

    /// Probes whether `model` answers on `POST {base}/audio/transcriptions` with a JSON object
    /// carrying a `text` string field.
    pub(super) async fn try_audio(&self, key: &ApiKey, model: &str) -> Result<(), ProviderError> {
        let file = Part::bytes(trial_wav())
            .file_name("trial.wav")
            .mime_str("audio/wav")
            .map_err(|e| ProviderError::InvalidRequest(e.to_string()))?;
        let form = Form::new()
            .part("file", file)
            .text("model", model.to_string())
            .text("response_format", "json".to_string());
        let url = format!("{}/audio/transcriptions", self.base());
        let response = self
            .send(self.client.post(url).multipart(form), key, Some(model))
            .await?;
        if response.get("text").and_then(Value::as_str).is_some() {
            Ok(())
        } else {
            Err(ProviderError::Other(format!(
                "{} answered without a text field",
                self.config.name
            )))
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use kalamu_core::LanguageCode;
    use serde_json::json;

    use super::*;

    #[test]
    fn trial_wav_has_valid_riff_pcm_header() {
        let wav = trial_wav();
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(&wav[12..16], b"fmt ");
        assert_eq!(&wav[36..40], b"data");
        assert_eq!(wav.len(), 44 + 8_000 * 2);
        let data_len = u32::from_le_bytes([wav[40], wav[41], wav[42], wav[43]]);
        assert_eq!(data_len, 16_000);
    }

    #[test]
    fn parse_reads_verbose_json_segments_speakers_language_and_duration() {
        let out = parse(
            &json!({
                "text": "  Bonjour, je suis à Bamako. ",
                "language": "french",
                "duration": 4.25,
                "segments": [
                    { "start": 0.0, "end": 1.5, "speaker": "A", "text": " Bonjour," },
                    { "start": 1.6, "end": 4.2, "speaker": "A", "text": "je suis à Bamako." },
                    { "start": 4.2, "end": 4.25, "text": "   " }
                ]
            }),
            "Lab Whisper",
            &PieceRef::Whole,
            true,
        )
        .unwrap();
        assert_eq!(out.text, "Bonjour, je suis à Bamako.");
        assert_eq!(out.detected_language, Some(LanguageCode::new("fr")));
        assert!((out.usage.audio_seconds - 4.25).abs() < 1e-6);
        assert_eq!(out.segments.len(), 1);
        assert_eq!(out.segments[0].speaker.as_deref(), Some("Speaker A"));
        assert_eq!(out.segments[0].start_ms, 0);
        assert_eq!(out.segments[0].end_ms, 4_200);
        assert_eq!(out.segments[0].text, "Bonjour, je suis à Bamako.");
    }

    #[test]
    fn parse_accepts_plain_json_and_rejects_missing_text() {
        let out = parse(
            &json!({ "text": "Hello" }),
            "Lab Whisper",
            &PieceRef::Whole,
            false,
        )
        .unwrap();
        assert_eq!(out.text, "Hello");
        assert!(out.segments.is_empty());

        let err = parse(
            &json!({ "ok": true }),
            "Lab Whisper",
            &PieceRef::Whole,
            false,
        )
        .unwrap_err();
        assert!(err.to_string().contains("Lab Whisper"));
    }

    #[test]
    fn vocabulary_prompt_respects_budget() {
        let long = "a".repeat(VOCABULARY_CHARS - 10);
        let opts = SetupOptions {
            vocabulary: Some(format!("Bamako\n{long}\nOuagadougou")),
            ..SetupOptions::default()
        };
        let prompt = vocabulary_prompt(&opts).unwrap();
        assert!(prompt.starts_with("Bamako, "));
        assert!(!prompt.contains("Ouagadougou"));
        assert!(prompt.chars().count() <= VOCABULARY_CHARS);
        assert_eq!(vocabulary_prompt(&SetupOptions::default()), None);
    }

    #[test]
    fn only_single_two_letter_language_is_sent() {
        let one = |c: &str| LanguageChoice::Explicit(vec![LanguageCode::new(c)]);
        assert_eq!(language(&one("fr")), Some("fr"));
        assert_eq!(language(&one("mos")), None);
        let two = LanguageChoice::Explicit(vec![LanguageCode::new("fr"), LanguageCode::new("en")]);
        assert_eq!(language(&two), None);
        assert_eq!(language(&LanguageChoice::Auto), None);
    }
}
