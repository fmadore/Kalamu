//! A diarizing model's segments read alike whatever the provider: its times in milliseconds,
//! its speakers named `Speaker …`, its clauses joined into turns, and what it gives at once cut
//! into lines (`lines`).

mod lines;

pub(crate) use lines::lines;

use kalamu_core::timed::append;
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

/// Longest turn made by [`join_turns`], so subtitle cues cut from it keep close timings.
const MAX_TURN_MS: u64 = 30_000;
/// Longest pause inside one turn.
const MAX_PAUSE_MS: u64 = 2_000;

/// Consecutive segments from the same speaker joined into one turn. Diarizing models return a
/// segment per clause, which reads as a new line at every comma.
///
/// Segments are first ordered by their start (in a stable order, so segments without times keep
/// theirs), since a diarizing model may give two speakers the same stretch of time (Voxtral 3:
/// "order segments by `start`, and keep both segments when their times overlap"). A segment
/// that overlaps another speaker's is kept whole, as a turn of its own: joining it to its
/// speaker's next clause would stretch the turn over the other voice.
pub(crate) fn join_turns(mut segments: Vec<Segment>) -> Vec<Segment> {
    segments.sort_by_key(|s| s.start_ms);
    let overlapped = overlapping_speakers(&segments);
    let mut out: Vec<Segment> = Vec::with_capacity(segments.len());
    let mut last_overlapped = false;
    for (seg, overlapped) in segments.into_iter().zip(overlapped) {
        if let Some(last) = out.last_mut()
            && !overlapped
            && !last_overlapped
            && seg.speaker.is_some()
            && last.speaker == seg.speaker
            && seg.start_ms.saturating_sub(last.end_ms) <= MAX_PAUSE_MS
            && seg.end_ms.saturating_sub(last.start_ms) <= MAX_TURN_MS
        {
            let mut text = last.text.trim().to_string();
            append(&mut text, seg.text.trim());
            last.text = text;
            last.end_ms = last.end_ms.max(seg.end_ms);
            continue;
        }
        last_overlapped = overlapped;
        out.push(seg);
    }
    out
}

/// For each segment of `segments`, ordered by start, whether its time overlaps a segment of
/// another speaker. Segments without a speaker overlap nobody.
fn overlapping_speakers(segments: &[Segment]) -> Vec<bool> {
    let mut overlapped = vec![false; segments.len()];
    for (i, seg) in segments.iter().enumerate() {
        if seg.speaker.is_none() {
            continue;
        }
        // Ordered by start: only the segments that start before this one ends can overlap it.
        for (j, other) in segments.iter().enumerate().skip(i + 1) {
            if other.start_ms >= seg.end_ms {
                break;
            }
            if other.speaker.is_some() && other.speaker != seg.speaker {
                overlapped[i] = true;
                overlapped[j] = true;
            }
        }
    }
    overlapped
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
    fn clauses_from_one_speaker_become_one_turn() {
        let turns = join_turns(vec![
            seg(0, 900, "Speaker A", "Bonjour,"),
            seg(1_000, 2_000, "Speaker A", "merci de me recevoir."),
            seg(2_200, 4_000, "Speaker B", "Je vous en prie."),
            // A long pause starts a new turn.
            seg(7_000, 8_000, "Speaker B", "Alors,"),
        ]);
        let texts: Vec<&str> = turns.iter().map(|t| t.text.as_str()).collect();
        assert_eq!(
            texts,
            [
                "Bonjour, merci de me recevoir.",
                "Je vous en prie.",
                "Alors,"
            ]
        );
        assert_eq!((turns[0].start_ms, turns[0].end_ms), (0, 2_000));
        // A script written without spaces is given none.
        let turns = join_turns(vec![
            seg(0, 900, "Speaker A", "你好，"),
            seg(1_000, 2_000, "Speaker A", "请坐。"),
        ]);
        assert_eq!(turns[0].text, "你好，请坐。");
        // Turns stay short enough for subtitles.
        let long: Vec<Segment> = (0..40)
            .map(|i| seg(i * 1_000, i * 1_000 + 900, "Speaker A", "mot"))
            .collect();
        assert_eq!(join_turns(long).len(), 2);
    }

    /// Voxtral 3 may give two speakers the same stretch of time, in any order: the turns are
    /// ordered by start, both voices kept, and no turn stretched over the other's.
    #[test]
    fn overlapping_speech_keeps_both_voices_in_order() {
        let turns = join_turns(vec![
            seg(0, 900, "Speaker 1", "Je suis arrivé"),
            // Given out of order, and spoken over Speaker 1's next clause.
            seg(1_500, 2_200, "Speaker 2", "Oui."),
            seg(1_000, 2_500, "Speaker 1", "à Bamako en 1962,"),
            seg(2_600, 3_500, "Speaker 1", "après l'indépendance."),
        ]);
        let said: Vec<(u64, &str, &str)> = turns
            .iter()
            .map(|t| {
                (
                    t.start_ms,
                    t.speaker.as_deref().unwrap_or(""),
                    t.text.as_str(),
                )
            })
            .collect();
        assert_eq!(
            said,
            [
                (0, "Speaker 1", "Je suis arrivé"),
                (1_000, "Speaker 1", "à Bamako en 1962,"),
                (1_500, "Speaker 2", "Oui."),
                (2_600, "Speaker 1", "après l'indépendance."),
            ]
        );
        // Without overlap, the same clauses join as before; segments without speakers stay
        // in the order given.
        let plain = join_turns(vec![
            Segment {
                start_ms: 0,
                end_ms: 0,
                speaker: None,
                text: "un".into(),
                cue: None,
            },
            Segment {
                start_ms: 0,
                end_ms: 0,
                speaker: None,
                text: "deux".into(),
                cue: None,
            },
        ]);
        let texts: Vec<&str> = plain.iter().map(|t| t.text.as_str()).collect();
        assert_eq!(texts, ["un", "deux"]);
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
