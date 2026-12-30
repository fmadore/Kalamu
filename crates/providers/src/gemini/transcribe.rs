//! Google's speech-to-text models (`gemini-transcribe-1`, `gemini-3.5-transcribe` before it): the
//! recording and `audioTranscriptionConfig` only, no prompt, system instruction or thinking.
//! Speakers and word timings come back beside the text, one part per utterance, and become timed
//! segments. Google describes Transcribe 1 as taking the same request as 3.5 Transcribe.
//!
//! Google's transcription page now shows only the Interactions API; `generateContent` still
//! takes `generationConfig.audioTranscriptionConfig`, with `diarization`, `wordTimestamp` and
//! `languageCodes` none of them deprecated, in the API's description of 2 December 2026
//! (`languageHints`, `languageAuto` and `adaptationPhrases` are, and are not sent).

use kalamu_core::timed::{MAX_TURN_MS, join_turns};
use kalamu_core::{
    LanguageChoice, LanguageCode, PieceRef, ProcessOutput, ProcessRequest, ProviderError,
    RequestSetting, Segment, SetupOptions, StoredResult, Tuning,
};
use serde_json::{Value, json};

use super::Gemini;
use crate::http::base64;
use crate::turns::{check_transcript, lines, speaker_label};

/// The most terms Google's `customVocabulary` accepts in one request (Gemini Transcribe 1).
const MAX_CUSTOM_VOCABULARY: usize = 1_000;

/// The language codes Gemini Transcribe 1 documents, the only ones its hints take. Supported
/// variants come before Experimental ones (`es-ES` before `es-419`), so hinting a base language
/// never picks an Experimental regional code. The catalogue lists the same languages, by
/// Kalamu's codes, for New job to offer.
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
    "en-US",
    "en-AU",
    "en-GB",
    "en-IN",
    "es-ES",
    "es-US",
    "es-419",
    "et-EE",
    "fa-IR",
    "fi-FI",
    "fil-PH",
    "fr-FR",
    "fr-CA",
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

/// A speech-to-text model's request with the audio inline: the recording and what to mark in its
/// transcript.
pub(super) fn body(request: &ProcessRequest<'_>) -> Value {
    let input = request.input;
    build_body(
        request,
        json!({
            "inlineData": {
                "mimeType": input.mime,
                "data": base64(&input.bytes),
            }
        }),
    )
}

/// A speech-to-text model's request referencing an audio file uploaded via Google's Files API
/// (used for pieces over 15 minutes or 15 MB, where Google warns inline synchronous requests may
/// time out; #466).
pub(super) fn body_for_file(request: &ProcessRequest<'_>, file_uri: &str) -> Value {
    build_body(
        request,
        json!({
            "fileData": {
                "mimeType": request.input.mime,
                "fileUri": file_uri,
            }
        }),
    )
}

fn build_body(request: &ProcessRequest<'_>, audio_part: Value) -> Value {
    let mut config = config(request.options);
    // Every regional variant Google documents for each chosen language (#466), so hinting English
    // or French never biases against a Canadian, British or Indian accent; with none it detects.
    if let LanguageChoice::Explicit(codes) = request.languages {
        let mut hints: Vec<&str> = Vec::new();
        for code in codes {
            for variant in transcribe_languages(code.as_str()) {
                if !hints.contains(&variant) {
                    hints.push(variant);
                }
            }
        }
        if !hints.is_empty() {
            config["languageCodes"] = json!(hints);
        }
    }
    // Names and words to spell, up to Google's 1,000-term limit.
    let vocabulary: Vec<String> = request
        .options
        .vocabulary_terms()
        .into_iter()
        .take(MAX_CUSTOM_VOCABULARY)
        .collect();
    if !vocabulary.is_empty() {
        config["customVocabulary"] = json!(vocabulary);
    }
    json!({
        "contents": [{
            "role": "user",
            "parts": [audio_part],
        }],
        "generationConfig": {
            "audioTranscriptionConfig": config,
        },
        // Not logged in the account's project, as every other request (see the module above).
        "store": false,
    })
}

/// Whether `candidate` carries transcript text or words inside `audioTranscription`, even when
/// top-level `part.text` is empty (for example on a `MAX_TOKENS` response).
pub(super) fn has_transcript(candidate: &Value) -> bool {
    candidate
        .pointer("/content/parts")
        .and_then(Value::as_array)
        .is_some_and(|parts| {
            parts.iter().any(|p| {
                part_text(p).is_some()
                    || p.pointer("/audioTranscription/words")
                        .and_then(Value::as_array)
                        .is_some_and(|w| !w.is_empty())
            })
        })
}

/// The text of one part: `part.text`, falling back to `part.audioTranscription.text`.
fn part_text(part: &Value) -> Option<&str> {
    part.get("text")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .or_else(|| {
            part.pointer("/audioTranscription/text")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|t| !t.is_empty())
        })
}

/// The language Google reported in `audioTranscription.languageCode`, normalised from BCP-47 to
/// Kalamu's ISO 639 base code (`cmn` -> `zh`).
fn detected_language(parts: &[Value]) -> Option<LanguageCode> {
    let raw = parts.iter().find_map(|p| {
        p.pointer("/audioTranscription/languageCode")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|l| !l.is_empty())
    })?;
    let base = raw
        .split(['-', '_'])
        .next()
        .unwrap_or(raw)
        .to_ascii_lowercase();
    let code = if base == "cmn" { "zh" } else { base.as_str() };
    Some(LanguageCode::new(code))
}

/// A speech-to-text model's answer: its text, detected language, and a segment for each
/// utterance timed by its words, a speaker's clauses joined into one turn.
pub(super) fn parse(
    response: &Value,
    piece: &PieceRef,
    diarized: bool,
) -> Result<ProcessOutput, ProviderError> {
    let mut output = Gemini::parse(response)?;
    let parts = response
        .pointer("/candidates/0/content/parts")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    let raw_segments: Vec<Segment> = parts.iter().flat_map(utterances).collect();
    // Without word timings there is nothing to place the lines by.
    if raw_segments.iter().any(|s| s.end_ms > 0) {
        output.segments = join_turns(raw_segments.clone());
    }
    output.detected_language = detected_language(parts);
    let lines: Vec<&str> = parts.iter().filter_map(part_text).collect();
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
    check_transcript(&mut output, &raw_segments, piece, diarized)?;
    Ok(output)
}

/// One part of the answer as segments: one for the part, or one for each run of words a
/// speaker said when its words carry their own `speakerLabel` (#384: a long recording came back
/// as a single part of 89 seconds, its speakers not on the part); and several for a run that
/// lasts longer than a turn (#687: three quarters of an hour came back as a single part). A part
/// without timed words gives nothing.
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
    // A part said by one speaker keeps its own text; a part cut between speakers is made of its
    // words.
    let own = part_text(part).filter(|_| runs.len() == 1);
    let timed = |word: &Value| {
        let start_ms = offset_ms(word.get("startOffset"));
        let said = word.get("word").and_then(Value::as_str);
        Segment {
            start_ms,
            end_ms: offset_ms(word.get("endOffset")).max(start_ms),
            speaker: label_of(word, part_label).map(speaker),
            text: said.unwrap_or_default().to_string(),
            cue: None,
        }
    };
    runs.into_iter()
        .flat_map(|run| lines(&run.iter().map(timed).collect::<Vec<_>>(), own))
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

const DIARIZATION: &str = "generationConfig.audioTranscriptionConfig.diarization";
const WORD_TIMES: &str = "generationConfig.audioTranscriptionConfig.wordTimestamp";
/// Recorded with them, though Google is not sent it: what one voice says on end is cut into lines
/// by the times of its words (#687), which versions up to 2.3.0 did not do nor say.
const LINES_BY_WORDS: &str = "lines_by_word_times";

/// The settings a speech-to-text request carries, decided as [`config`] decides, and how its
/// answer's lines are made.
pub(super) fn settings(options: &SetupOptions) -> Vec<RequestSetting> {
    let config = config(options);
    let asked = |name: &str| config[name].as_bool().unwrap_or(false);
    let mut settings = vec![
        RequestSetting::new(DIARIZATION, asked("diarization")),
        RequestSetting::new(WORD_TIMES, asked("wordTimestamp")),
        RequestSetting::new("store", false),
    ];
    if asked("wordTimestamp") {
        settings.push(RequestSetting::new(LINES_BY_WORDS, true));
    }
    settings
}

/// Whether `earlier`, a transcript without speakers, keeps minutes of speech as one line with one
/// time, as versions up to 2.3.0 did, the times of its words being lost.
pub(super) fn has_one_time_for_minutes(earlier: &StoredResult) -> bool {
    let lasts = |line: &Segment| line.end_ms.saturating_sub(line.start_ms);
    earlier.sent_with(WORD_TIMES, true)
        && earlier.sent_with(DIARIZATION, false)
        && !earlier.sent_with(LINES_BY_WORDS, true)
        && earlier
            .output
            .segments
            .iter()
            .any(|l| lasts(l) > MAX_TURN_MS)
}

/// A speaker as the transcript names them. The live API labels speakers `spk:0`, `spk:1`…,
/// counted from nought, where Google's page shows `spk_1`: both read from one, as Gemini's chat
/// models number them.
fn speaker(label: &str) -> String {
    match label.trim().strip_prefix("spk:").map(str::parse::<u32>) {
        Some(Ok(n)) => format!("Speaker {}", u64::from(n) + 1),
        _ => speaker_label(label),
    }
}

/// Every regional transcription code Google documents for a base language (#466), Mandarin for
/// Chinese. Sending all variants avoids biasing against non-default accents (`fr-CA`, `en-GB`,
/// `pt-PT`, etc.).
fn transcribe_languages(code: &str) -> Vec<&'static str> {
    let code = if code == "zh" { "cmn" } else { code };
    TRANSCRIBE_LANGUAGES
        .iter()
        .filter(|c| c.split('-').next() == Some(code))
        .copied()
        .collect()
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
    fn a_language_is_hinted_by_every_regional_variant_the_model_documents() {
        assert_eq!(transcribe_languages("fr"), ["fr-FR", "fr-CA"]);
        assert_eq!(
            transcribe_languages("en"),
            ["en-US", "en-AU", "en-GB", "en-IN"]
        );
        assert_eq!(transcribe_languages("es"), ["es-ES", "es-US", "es-419"]);
        assert_eq!(transcribe_languages("pt"), ["pt-BR", "pt-PT"]);
        assert_eq!(transcribe_languages("zh"), ["cmn-Hans-CN"]);
        assert_eq!(transcribe_languages("kea"), ["kea-CV"]);
        // A language the model does not list gets no hint: it detects the language instead.
        assert!(transcribe_languages("yo").is_empty());
    }

    #[test]
    fn speakers_are_numbered_from_one() {
        assert_eq!(speaker("spk:0"), "Speaker 1");
        assert_eq!(speaker("spk:1"), "Speaker 2");
        assert_eq!(speaker("spk:4294967295"), "Speaker 4294967296");
        // The documented form keeps its own number.
        assert_eq!(speaker("spk_1"), "Speaker 1");
    }

    #[test]
    fn custom_vocabulary_is_sent_and_capped_at_one_thousand_terms() {
        let vocab = (1..=1_050)
            .map(|i| format!("Term{i}"))
            .collect::<Vec<_>>()
            .join("\n");
        let input = kalamu_core::PreparedInput {
            piece: kalamu_core::PieceRef::Whole,
            mime: "audio/ogg".into(),
            bytes: vec![1, 2, 3].into(),
            file_name: "clip.ogg".into(),
        };
        let options = SetupOptions {
            vocabulary: Some(vocab),
            ..SetupOptions::default()
        };
        let languages = LanguageChoice::Auto;
        let tuning = Tuning {
            no_prompt: true,
            ..Tuning::default()
        };
        let stop = kalamu_core::StopSignal::default();
        let req = ProcessRequest {
            questions: None,
            task: kalamu_core::Task::AudioTranscription,
            model: "gemini-transcribe-1",
            prompt: "",
            user_prompt: "",
            input: &input,
            languages: &languages,
            options: &options,
            tuning: &tuning,
            analysis: None,
            stop: &stop,
        };
        let sent = body(&req);
        let terms = sent
            .pointer("/generationConfig/audioTranscriptionConfig/customVocabulary")
            .and_then(Value::as_array)
            .unwrap_or_else(|| panic!("customVocabulary missing: {sent}"));
        assert_eq!(terms.len(), 1_000);
        assert_eq!(terms.first().and_then(Value::as_str), Some("Term1"));
        assert_eq!(terms.last().and_then(Value::as_str), Some("Term1000"));
    }

    #[test]
    fn detected_language_and_nested_text_are_read_even_when_cut_at_max_tokens() {
        let answer = json!({
            "candidates": [{
                "finishReason": "MAX_TOKENS",
                "content": { "role": "model", "parts": [{
                    "audioTranscription": {
                        "languageCode": "fr-FR",
                        "text": "Bonjour de Bamako.",
                        "words": [
                            { "word": "Bonjour", "startOffset": "0.0s", "endOffset": "0.5s" },
                            { "word": "de", "startOffset": "0.5s", "endOffset": "0.7s" },
                            { "word": "Bamako.", "startOffset": "0.7s", "endOffset": "1.2s" }
                        ]
                    }
                }]}
            }]
        });
        let out = parse(&answer, &PieceRef::Whole, false).unwrap_or_else(|e| panic!("{e}"));
        assert!(out.truncated);
        assert_eq!(out.detected_language, Some(LanguageCode::new("fr")));
        assert_eq!(out.text, "Bonjour de Bamako.");
        assert_eq!(out.segments.len(), 1);
        assert_eq!(out.segments[0].text, "Bonjour de Bamako.");

        // Mandarin BCP-47 maps back to Kalamu's `zh`.
        let zh = json!({
            "candidates": [{ "content": { "role": "model", "parts": [{
                "audioTranscription": {
                    "languageCode": "cmn-Hans-CN",
                    "text": "你好"
                }
            }]}}]
        });
        let out = parse(&zh, &PieceRef::Whole, false).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(out.detected_language, Some(LanguageCode::new("zh")));
        assert_eq!(out.text, "你好");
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
        let out = parse(&answer, &PieceRef::Whole, true).unwrap_or_default();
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

    /// #687: without speakers, 46 minutes came back in one part, and as one line of the transcript.
    #[test]
    fn a_long_part_is_cut_into_lines_with_the_times_of_their_words() {
        let sentence = ["Ina", "kwana?", "Mun", "gode", "wa", "Allah."];
        let words: Vec<Value> = (0..600)
            .map(|i| {
                json!({
                    "word": sentence[i % 6],
                    "startOffset": format!("{:.3}s", 3.0 + i as f64 * 0.5),
                    "endOffset": format!("{:.3}s", 3.4 + i as f64 * 0.5),
                })
            })
            .collect();
        let text = vec![sentence.join(" "); 100].join(" ");
        let answer = json!({
            "candidates": [{ "content": { "role": "model", "parts": [{
                "text": text,
                "audioTranscription": { "text": text, "words": words }
            }]}}]
        });
        let out = parse(&answer, &PieceRef::Whole, false).unwrap_or_default();
        // The model's text as it came, and a line about every twelve seconds.
        assert_eq!(out.text, text);
        assert!(
            (20..=30).contains(&out.segments.len()),
            "{}",
            out.segments.len()
        );
        assert_eq!(out.segments[0].start_ms, 3_000);
        assert_eq!(out.segments.last().map(|s| s.end_ms), Some(302_900));
        assert!(
            out.segments.windows(2).all(|two| {
                two[0].end_ms <= two[1].start_ms && two[0].text.ends_with(['?', '.'])
            })
        );
        assert!(out.warnings.is_empty(), "{:?}", out.warnings);
    }

    /// #687 again: what was kept as one line has no times but its own, so it is asked again.
    #[test]
    fn minutes_kept_as_one_line_are_given_more_times_now() {
        let kept = |minutes: u64, diarize: bool, said: fn(&RequestSetting) -> bool| StoredResult {
            cache_key: "k".into(),
            provider: kalamu_core::ProviderId::new("gemini"),
            model: "gemini-transcribe-1".into(),
            output: ProcessOutput {
                segments: vec![Segment {
                    start_ms: 0,
                    end_ms: minutes * 60_000,
                    speaker: None,
                    text: "Mun gode wa Allah.".into(),
                    cue: None,
                }],
                ..ProcessOutput::default()
            },
            request: settings(&SetupOptions {
                diarize,
                timestamps: true,
                ..SetupOptions::default()
            })
            .into_iter()
            .filter(said)
            .collect(),
            cost_usd: None,
            duration_ms: 0,
            created_at: kalamu_core::Timestamp(0),
            read_on: None,
        };
        let before = |s: &RequestSetting| s.name != LINES_BY_WORDS;
        assert!(has_one_time_for_minutes(&kept(7, false, before)));
        // A few seconds are one line today as well, and so is what a speaker said on end.
        assert!(!has_one_time_for_minutes(&kept(0, false, before)));
        assert!(!has_one_time_for_minutes(&kept(7, true, before)));
        // Given now, it was cut already.
        assert!(!has_one_time_for_minutes(&kept(7, false, |_| true)));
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
        let out = parse(&answer, &PieceRef::Whole, true).unwrap_or_default();
        assert_eq!(out.segments.len(), 1);
        assert_eq!(out.segments[0].text, "你好世界");
        assert_eq!(out.segments[0].speaker, None);
        assert_eq!(out.warnings, [kalamu_core::ResultWarning::NoSpeakers]);
    }

    #[test]
    fn offsets_are_read_in_seconds() {
        assert_eq!(offset_ms(Some(&json!("1.250s"))), 1_250);
        assert_eq!(offset_ms(Some(&json!("3s"))), 3_000);
        assert_eq!(offset_ms(Some(&json!(0.5))), 500);
        assert_eq!(offset_ms(None), 0);
    }
}
