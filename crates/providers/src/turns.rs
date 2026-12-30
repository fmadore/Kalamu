//! A diarizing model's segments read alike whatever the provider: its times in milliseconds,
//! its speakers named `Speaker …`, and what it gives at once cut into lines (`lines`). Its clauses
//! are joined into turns by `core`'s [`kalamu_core::timed::join_turns`], as the offline engines'
//! are.

mod lines;

pub(crate) use lines::lines;

use kalamu_core::{CutReason, PieceRef, ProcessOutput, ProviderError, ResultWarning, Segment};
use serde_json::Value;

use crate::repetition;

/// Seconds as a JSON number, in milliseconds.
pub(crate) fn secs_to_ms(value: Option<&Value>) -> u64 {
    value
        .and_then(Value::as_f64)
        .map(|s| (s * 1000.0).round().max(0.0) as u64)
        .unwrap_or(0)
}

/// `Speaker 1` from what a diarizing model calls a speaker: `A` (OpenAI), `speaker_1` (Voxtral),
/// `spk_1` (Gemini) or a number.
pub(crate) fn speaker_label(id: &str) -> String {
    let id = id.trim();
    let bare = ["speaker_", "speaker ", "spk_"]
        .iter()
        .find_map(|prefix| {
            id.get(..prefix.len())
                .filter(|p| p.eq_ignore_ascii_case(prefix))
                .map(|_| id[prefix.len()..].trim())
        })
        .unwrap_or(id);
    format!("Speaker {bare}")
}

/// Grace margin past a piece's duration before a segment timestamp is flagged as out of range
/// (container/VBR headers and rounding can drift by a few seconds).
const TIMESTAMP_GRACE_MS: u64 = 30_000;
/// How far backwards a non-diarized segment's start must jump before flagging bad timestamps
/// (ignores tiny alignment jitter while catching backwards runs).
const BACKWARDS_GRACE_MS: u64 = 5_000;

/// Checks a cloud or own-server transcription answer after parsing (#466):
///
/// - **Repetition loops** (`repetition::looping`) fail the piece as [`ProviderError::CutOff`]
///   with [`CutReason::Repetition`] so a looping answer is never cached silently.
/// - **Non-fatal quality problems** (empty transcript, requested speakers missing, or timestamps
///   that run backwards or past the piece's length) are attached as [`ResultWarning`] entries on
///   `output.warnings`; the model's immutable text and segments are never rewritten.
pub(crate) fn check_transcript(
    output: &mut ProcessOutput,
    raw_segments: &[Segment],
    piece: &PieceRef,
    diarized: bool,
) -> Result<(), ProviderError> {
    if repetition::looping(&output.text).is_some() {
        return Err(ProviderError::CutOff {
            usage: output.usage.clone(),
            reason: CutReason::Repetition,
        });
    }
    let has_text =
        !output.text.trim().is_empty() || output.segments.iter().any(|s| !s.text.trim().is_empty());
    if !has_text {
        push_warning(&mut output.warnings, ResultWarning::EmptyTranscript);
    } else if diarized && !output.segments.iter().any(|s| s.speaker.is_some()) {
        tracing::warn!(
            segments = output.segments.len(),
            "transcription was asked for speakers and labelled none"
        );
        push_warning(&mut output.warnings, ResultWarning::NoSpeakers);
    }
    if has_bad_timestamps(raw_segments, &output.segments, piece, &output.usage) {
        push_warning(&mut output.warnings, ResultWarning::BadTimestamps);
    }
    Ok(())
}

fn push_warning(warnings: &mut Vec<ResultWarning>, warning: ResultWarning) {
    if !warnings.contains(&warning) {
        warnings.push(warning);
    }
}

fn has_bad_timestamps(
    raw: &[Segment],
    joined: &[Segment],
    piece: &PieceRef,
    usage: &kalamu_core::Usage,
) -> bool {
    // Any segment whose end precedes its start is malformed.
    if raw.iter().any(|s| s.end_ms < s.start_ms) {
        return true;
    }
    // Without speakers, consecutive raw segments should not jump noticeably backwards.
    // (With speakers, overlapping turns from two voices may legitimately arrive out of order.)
    let has_speakers = raw.iter().any(|s| s.speaker.is_some());
    if !has_speakers {
        let mut prev_start = 0u64;
        for seg in raw {
            if seg.start_ms + BACKWARDS_GRACE_MS < prev_start {
                return true;
            }
            prev_start = seg.start_ms;
        }
    }
    let duration_ms = match piece {
        PieceRef::Segment {
            start_ms, end_ms, ..
        } => Some(end_ms.saturating_sub(*start_ms)),
        _ => (usage.audio_seconds > 0.0).then(|| (usage.audio_seconds * 1000.0).round() as u64),
    };
    if let Some(limit) = duration_ms.map(|d| d.saturating_add(TIMESTAMP_GRACE_MS))
        && joined.iter().any(|s| s.end_ms > limit)
    {
        return true;
    }
    false
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use kalamu_core::timed::join_turns;

    use super::*;

    fn seg(start: u64, end: u64, speaker: &str, text: &str) -> Segment {
        Segment {
            start_ms: start,
            end_ms: end,
            speaker: Some(speaker.into()),
            text: text.into(),
            cue: None,
        }
    }

    #[test]
    fn speakers_are_named_alike_whatever_the_model_calls_them() {
        assert_eq!(speaker_label("A"), "Speaker A");
        assert_eq!(speaker_label("speaker_1"), "Speaker 1");
        assert_eq!(speaker_label("spk_2"), "Speaker 2");
        assert_eq!(speaker_label("0"), "Speaker 0");
        assert_eq!(speaker_label("Speakerine"), "Speaker Speakerine");
    }

    #[test]
    fn check_transcript_flags_loops_missing_speakers_empty_and_bad_timestamps() {
        let piece = PieceRef::Segment {
            index: 0,
            start_ms: 0,
            end_ms: 60_000,
        };
        // Repetition loop fails as CutOff(Repetition) rather than being stored.
        let mut looping = ProcessOutput {
            text: "merci beaucoup. ".repeat(400),
            ..ProcessOutput::default()
        };
        assert!(matches!(
            check_transcript(&mut looping, &[], &piece, false),
            Err(ProviderError::CutOff {
                reason: CutReason::Repetition,
                ..
            })
        ));

        // Empty transcript warns without failing.
        let mut empty = ProcessOutput::default();
        check_transcript(&mut empty, &[], &piece, true).unwrap();
        assert_eq!(empty.warnings, [ResultWarning::EmptyTranscript]);

        // Requested speakers missing warns.
        let raw = vec![Segment {
            start_ms: 0,
            end_ms: 2_000,
            speaker: None,
            text: "Bonjour.".into(),
            cue: None,
        }];
        let mut no_speakers = ProcessOutput {
            text: "Bonjour.".into(),
            segments: raw.clone(),
            ..ProcessOutput::default()
        };
        check_transcript(&mut no_speakers, &raw, &piece, true).unwrap();
        assert_eq!(no_speakers.warnings, [ResultWarning::NoSpeakers]);

        // Backwards timestamps (end < start) or past piece duration warn.
        let bad_raw = vec![Segment {
            start_ms: 10_000,
            end_ms: 5_000,
            speaker: None,
            text: "Bonjour.".into(),
            cue: None,
        }];
        let mut backwards = ProcessOutput {
            text: "Bonjour.".into(),
            segments: bad_raw.clone(),
            ..ProcessOutput::default()
        };
        check_transcript(&mut backwards, &bad_raw, &piece, false).unwrap();
        assert_eq!(backwards.warnings, [ResultWarning::BadTimestamps]);

        let past_raw = vec![Segment {
            start_ms: 50_000,
            end_ms: 120_000,
            speaker: None,
            text: "Bonjour.".into(),
            cue: None,
        }];
        let mut past = ProcessOutput {
            text: "Bonjour.".into(),
            segments: past_raw.clone(),
            ..ProcessOutput::default()
        };
        check_transcript(&mut past, &past_raw, &piece, false).unwrap();
        assert_eq!(past.warnings, [ResultWarning::BadTimestamps]);

        // Overlapping speakers in any order do not falsely trigger BadTimestamps.
        let overlap = vec![
            seg(0, 2_000, "Speaker 1", "Première phrase."),
            seg(10_000, 12_000, "Speaker 2", "Oui."),
            seg(3_000, 5_000, "Speaker 1", "Suite."),
        ];
        let mut ok = ProcessOutput {
            text: "Première phrase. Oui. Suite.".into(),
            segments: join_turns(overlap.clone()),
            ..ProcessOutput::default()
        };
        check_transcript(&mut ok, &overlap, &piece, true).unwrap();
        assert!(ok.warnings.is_empty(), "{:?}", ok.warnings);
    }
}
