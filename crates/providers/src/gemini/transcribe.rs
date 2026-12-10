//! Google's speech-to-text models (`gemini-transcribe-1`, `gemini-3.5-transcribe` before it): the
//! recording and `audioTranscriptionConfig` only, no prompt, system instruction or thinking.
//! Speakers and word timings come back beside the text, one part per utterance, and become timed
//! segments. Google describes Transcribe 1 as taking the same request as 3.5 Transcribe.
//!
//! Google's transcription page now shows only the Interactions API; `generateContent` still
//! takes `generationConfig.audioTranscriptionConfig`, with `diarization`, `wordTimestamp` and
//! `languageCodes` none of them deprecated, in the API's description of 2 December 2026
//! (`languageHints`, `languageAuto` and `adaptationPhrases` are, and are not sent).

use kalamu_core::{
    LanguageChoice, ProcessOutput, ProcessRequest, ProviderError, RequestSetting, Segment,
    SetupOptions, Tuning,
};
use serde_json::{Value, json};

use super::Gemini;
use crate::http::{base64, join_turns, speaker_label};

/// The language codes Gemini 3.5 Transcribe documents, the only ones its hints take; Gemini
/// Transcribe 1 documents the same, with three more regional variants a hint never needs. The
/// catalogue lists the same languages, by Kalamu's codes, for New job to offer.
const TRANSCRIBE_LANGUAGES: &[&str] = &[
    "af-ZA",
    "am-ET",
    "ar-EG",
    "as-IN",
    "az-AZ",
    "be-BY",
    "bg-BG",
    "bn-BD",
    "bn-IN",
    "bs-BA",
    "ca-ES",
    "ceb",
    "cmn-Hans-CN",
    "cs-CZ",
    "da-DK",
    "de-DE",
    "el-GR",
    "en-GB",
    "en-IN",
    "en-US",
    "es-419",
    "es-US",
    "et-EE",
    "fa-IR",
    "fi-FI",
    "fil-PH",
    "fr-FR",
    "gl-ES",
    "gu-IN",
    "ha-NG",
    "he-IL",
    "hi-IN",
    "hr-HR",
    "hu-HU",
    "hy-AM",
    "id-ID",
    "is-IS",
    "it-IT",
    "ja-JP",
    "jv-ID",
    "ka-GE",
    "kea-CV",
    "kk-KZ",
    "km-KH",
    "kn-IN",
    "ko-KR",
    "ky-KG",
    "ln-CD",
    "lt-LT",
    "lv-LV",
    "mk-MK",
    "ml-IN",
    "mn-MN",
    "mr-IN",
    "ms-MY",
    "mt-MT",
    "my-MM",
    "nb-NO",
    "ne-NP",
    "nl-NL",
    "or-IN",
    "pa-IN",
    "pa-Guru-IN",
    "pl-PL",
    "pt-BR",
    "pt-PT",
    "ro-RO",
    "ru-RU",
    "rup-BG",
    "sd-Arab-IN",
    "sk-SK",
    "sl-SI",
    "sr-RS",
    "sv-SE",
    "sw-KE",
    "te-IN",
    "tg-TJ",
    "th-TH",
    "tr-TR",
    "uk-UA",
    "uz-UZ",
    "vi-VN",
    "yue-Hant-HK",
];

/// A speech-to-text model's request: the recording and what to mark in its transcript.
pub(super) fn body(request: &ProcessRequest<'_>) -> Value {
    let input = request.input;
    let mut config = config(request.options);
    // The languages chosen, as the model's own codes; with none it detects the language.
    if let LanguageChoice::Explicit(codes) = request.languages {
        let hints: Vec<&str> = codes
            .iter()
            .filter_map(|c| transcribe_language(c.as_str()))
            .collect();
        if !hints.is_empty() {
            config["languageCodes"] = json!(hints);
        }
    }
    json!({
        "contents": [{
            "role": "user",
            "parts": [{
                "inlineData": {
                    "mimeType": input.mime,
                    "data": base64(&input.bytes),
                }
            }],
        }],
        "generationConfig": {
            "audioTranscriptionConfig": config,
        },
        // Not logged in the account's project, as every other request (see the module above).
        "store": false,
    })
}

/// A speech-to-text model's answer: its text, and a segment for each utterance timed by its
/// words, a speaker's clauses joined into one turn.
pub(super) fn parse(response: &Value, diarized: bool) -> Result<ProcessOutput, ProviderError> {
    let mut output = Gemini::parse(response)?;
    let parts = response
        .pointer("/candidates/0/content/parts")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    let segments: Vec<Segment> = parts.iter().flat_map(utterances).collect();
    if diarized && !segments.iter().any(|s| s.speaker.is_some()) {
        // Asked for and not given (#384): said in the log, so a transcript of one voice is
        // told apart from a label Kalamu failed to read.
        tracing::warn!(
            parts = parts.len(),
            "Gemini's speech-to-text was asked for speakers and labelled none"
        );
    }
    // Without word timings there is nothing to place the lines by.
    if segments.iter().any(|s| s.end_ms > 0) {
        output.segments = join_turns(segments);
    }
    let lines: Vec<&str> = parts
        .iter()
        .filter_map(|p| p.get("text").and_then(Value::as_str))
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .collect();
    output.text = if lines.is_empty() {
        output
            .segments
            .iter()
            .map(|s| s.text.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    } else {
        lines.join("\n")
    };
    Ok(output)
}

/// One part of the answer as segments: one for the part, or one for each run of words a
/// speaker said when its words carry their own `speakerLabel` (#384: a long recording came back
/// as a single part of 89 seconds, its speakers not on the part). A part without timed words
/// gives nothing.
fn utterances(part: &Value) -> Vec<Segment> {
    let Some(said) = part.get("audioTranscription") else {
        return Vec::new();
    };
    let words: &[Value] = said
        .get("words")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    let part_label = said.get("speakerLabel").and_then(Value::as_str);
    fn label_of<'a>(w: &'a Value, part_label: Option<&'a str>) -> Option<&'a str> {
        w.get("speakerLabel").and_then(Value::as_str).or(part_label)
    }
    // Runs of consecutive words with the same speaker.
    let mut runs: Vec<&[Value]> = Vec::new();
    let mut start = 0;
    for i in 1..=words.len() {
        if i == words.len()
            || label_of(&words[i], part_label) != label_of(&words[start], part_label)
        {
            runs.push(&words[start..i]);
            start = i;
        }
    }
    let whole = runs.len() == 1;
    runs.into_iter()
        .filter_map(|run| {
            let (first, last) = (run.first()?, run.last()?);
            let joined = || {
                run.iter()
                    .filter_map(|w| w.get("word").and_then(Value::as_str))
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            // A part said by one speaker keeps its own text, with the spacing of languages
            // written without spaces; a part cut between speakers is made of its words.
            let text = if whole {
                part.get("text")
                    .and_then(Value::as_str)
                    .map(|t| t.trim().to_string())
                    .filter(|t| !t.is_empty())
                    .unwrap_or_else(joined)
            } else {
                joined()
            };
            Some(Segment {
                start_ms: offset_ms(first.get("startOffset")),
                end_ms: offset_ms(last.get("endOffset")),
                speaker: label_of(first, part_label).map(speaker),
                text,
            })
        })
        .collect()
}

/// One of Google's speech-to-text models: a model the catalogue says takes no prompt, since
/// every other Gemini model is sent instructions.
pub(super) fn transcriber(tuning: &Tuning) -> bool {
    tuning.no_prompt
}

/// Speakers when asked for; word timings whenever timestamps or speakers are, since the lines
/// of a transcript are placed by them.
fn config(options: &SetupOptions) -> Value {
    json!({
        "diarization": options.diarize,
        "wordTimestamp": options.timestamps || options.diarize,
    })
}

/// The settings a speech-to-text request carries, decided as `transcription_config` decides.
pub(super) fn settings(options: &SetupOptions) -> Vec<RequestSetting> {
    let config = config(options);
    ["diarization", "wordTimestamp"]
        .into_iter()
        .map(|name| {
            RequestSetting::new(
                &format!("generationConfig.audioTranscriptionConfig.{name}"),
                config[name].as_bool().unwrap_or(false),
            )
        })
        .chain([RequestSetting::new("store", false)])
        .collect()
}

/// A speaker as the transcript names them. The live API labels speakers `spk:0`, `spk:1`…,
/// counted from nought, where Google's page shows `spk_1`: both read from one, as Gemini's chat
/// models number them.
fn speaker(label: &str) -> String {
    match label.trim().strip_prefix("spk:").map(str::parse::<u32>) {
        Some(Ok(n)) => format!("Speaker {}", n + 1),
        _ => speaker_label(label),
    }
}

/// Google's transcription code for a language: the first it documents for it, Mandarin for
/// Chinese.
fn transcribe_language(code: &str) -> Option<&'static str> {
    let code = if code == "zh" { "cmn" } else { code };
    TRANSCRIBE_LANGUAGES
        .iter()
        .find(|c| c.split('-').next() == Some(code))
        .copied()
}

/// A duration as Google writes it (`"1.250s"`), in milliseconds.
fn offset_ms(value: Option<&Value>) -> u64 {
    let seconds = match value {
        Some(Value::String(s)) => s.trim_end_matches('s').parse::<f64>().ok(),
        Some(v) => v.as_f64(),
        None => None,
    };
    seconds.map_or(0, |s| (s * 1000.0).round().max(0.0) as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_language_is_hinted_by_the_code_the_model_documents() {
        assert_eq!(transcribe_language("fr"), Some("fr-FR"));
        assert_eq!(transcribe_language("zh"), Some("cmn-Hans-CN"));
        assert_eq!(transcribe_language("kea"), Some("kea-CV"));
        // A language the model does not list gets no hint: it detects the language instead.
        assert_eq!(transcribe_language("yo"), None);
    }

    #[test]
    fn speakers_are_numbered_from_one() {
        assert_eq!(speaker("spk:0"), "Speaker 1");
        assert_eq!(speaker("spk:1"), "Speaker 2");
        // The documented form keeps its own number.
        assert_eq!(speaker("spk_1"), "Speaker 1");
    }

    #[test]
    fn a_part_said_by_two_speakers_is_cut_where_its_words_change_speaker() {
        // #384: one part for the whole recording, the speakers on its words.
        let answer = json!({
            "candidates": [{ "content": { "role": "model", "parts": [{
                "text": "Bonjour. Merci à vous.",
                "audioTranscription": {
                    "text": "Bonjour. Merci à vous.",
                    "words": [
                        { "word": "Bonjour.", "startOffset": "0.100s", "endOffset": "0.800s", "speakerLabel": "spk:0" },
                        { "word": "Merci", "startOffset": "5.000s", "endOffset": "5.400s", "speakerLabel": "spk:1" },
                        { "word": "à", "startOffset": "5.400s", "endOffset": "5.500s", "speakerLabel": "spk:1" },
                        { "word": "vous.", "startOffset": "5.500s", "endOffset": "5.900s", "speakerLabel": "spk:1" }
                    ]
                }
            }]}}]
        });
        let out = parse(&answer, true).unwrap_or_default();
        let lines: Vec<(Option<&str>, &str, u64, u64)> = out
            .segments
            .iter()
            .map(|s| (s.speaker.as_deref(), s.text.as_str(), s.start_ms, s.end_ms))
            .collect();
        assert_eq!(
            lines,
            [
                (Some("Speaker 1"), "Bonjour.", 100, 800),
                (Some("Speaker 2"), "Merci à vous.", 5_000, 5_900),
            ]
        );
    }

    #[test]
    fn a_part_without_speakers_keeps_its_own_text_as_one_segment() {
        let answer = json!({
            "candidates": [{ "content": { "role": "model", "parts": [{
                "text": "你好世界",
                "audioTranscription": {
                    "words": [
                        { "word": "你好", "startOffset": "0s", "endOffset": "0.5s" },
                        { "word": "世界", "startOffset": "0.5s", "endOffset": "1s" }
                    ]
                }
            }]}}]
        });
        let out = parse(&answer, true).unwrap_or_default();
        assert_eq!(out.segments.len(), 1);
        assert_eq!(out.segments[0].text, "你好世界");
        assert_eq!(out.segments[0].speaker, None);
    }

    #[test]
    fn offsets_are_read_in_seconds() {
        assert_eq!(offset_ms(Some(&json!("1.250s"))), 1_250);
        assert_eq!(offset_ms(Some(&json!("3s"))), 3_000);
        assert_eq!(offset_ms(Some(&json!(0.5))), 500);
        assert_eq!(offset_ms(None), 0);
    }
}
