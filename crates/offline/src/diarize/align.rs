//! Aligning diarised speaker turns with timed ASR segments (Whisper or Cohere Transcribe 2),
//! numbering speakers in order of first appearance (`Speaker 1`, `Speaker 2`, …), and joining
//! consecutive clauses from the same speaker into readable turns.

use std::collections::HashMap;

use kalamu_core::Segment;

/// One diarised speech turn on the piece's clock, before alignment with ASR text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct SpeakerTurn {
    pub start_ms: u64,
    pub end_ms: u64,
    pub speaker: usize,
}

/// How far from the nearest diarised turn an ASR segment with no direct overlap still borrows
/// that turn's speaker (handles slight timestamp drift on short utterances at boundaries).
const NEAREST_TURN_MARGIN_MS: u64 = 1_500;
/// Longest merged turn, matching `crates/providers/src/turns.rs` so subtitle cues stay tight.
const MAX_TURN_MS: u64 = 30_000;
/// Longest pause merged inside one speaker's turn.
const MAX_PAUSE_MS: u64 = 2_000;

/// Assigns speaker labels from `turns` to `segments`, numbers speakers `Speaker 1`, `Speaker 2`,
/// … in order of first appearance, and merges consecutive same-speaker clauses into turns.
pub(super) fn assign_and_join(mut segments: Vec<Segment>, turns: &[SpeakerTurn]) -> Vec<Segment> {
    if segments.is_empty() || turns.is_empty() {
        return segments;
    }

    let mut assigned: Vec<Option<usize>> = Vec::with_capacity(segments.len());
    for seg in &segments {
        assigned.push(speaker_for_span(seg.start_ms, seg.end_ms, turns));
    }

    // Renumber speakers cleanly in order of first appearance (1-based).
    let mut order: HashMap<usize, usize> = HashMap::new();
    let mut next_number = 1usize;
    for (seg, raw_speaker) in segments.iter_mut().zip(assigned) {
        if let Some(raw) = raw_speaker {
            let number = *order.entry(raw).or_insert_with(|| {
                let n = next_number;
                next_number += 1;
                n
            });
            seg.speaker = Some(format!("Speaker {number}"));
        }
    }

    join_turns(segments)
}

/// The diarised speaker with the longest overlap with `[start_ms, end_ms]`, or the nearest turn
/// within [`NEAREST_TURN_MARGIN_MS`] when no turn overlaps (for example, a quick word slightly
/// shifted by VAD padding).
fn speaker_for_span(start_ms: u64, end_ms: u64, turns: &[SpeakerTurn]) -> Option<usize> {
    let mut overlap_by_speaker: HashMap<usize, u64> = HashMap::new();
    for turn in turns {
        let lo = start_ms.max(turn.start_ms);
        let hi = end_ms.min(turn.end_ms);
        if hi > lo {
            *overlap_by_speaker.entry(turn.speaker).or_insert(0) += hi - lo;
        }
    }
    if let Some((&speaker, _)) = overlap_by_speaker
        .iter()
        .max_by(|(a_spk, a_ov), (b_spk, b_ov)| a_ov.cmp(b_ov).then_with(|| b_spk.cmp(a_spk)))
    {
        return Some(speaker);
    }

    // Nearest turn within margin.
    let mid = start_ms.saturating_add(end_ms) / 2;
    turns
        .iter()
        .map(|turn| {
            let distance = if mid < turn.start_ms {
                turn.start_ms - mid
            } else {
                mid.saturating_sub(turn.end_ms)
            };
            (distance, turn.speaker)
        })
        .filter(|&(d, _)| d <= NEAREST_TURN_MARGIN_MS)
        .min_by_key(|&(d, spk)| (d, spk))
        .map(|(_, spk)| spk)
}

/// Consecutive segments from the same speaker joined into one turn, matching
/// `crates/providers/src/turns.rs`: ordered by start, overlapping speakers kept separate.
fn join_turns(mut segments: Vec<Segment>) -> Vec<Segment> {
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
            last.text = format!("{} {}", last.text, seg.text).trim().to_string();
            last.end_ms = last.end_ms.max(seg.end_ms);
            continue;
        }
        last_overlapped = overlapped;
        out.push(seg);
    }
    out
}

fn overlapping_speakers(segments: &[Segment]) -> Vec<bool> {
    let mut overlapped = vec![false; segments.len()];
    for (i, seg) in segments.iter().enumerate() {
        if seg.speaker.is_none() {
            continue;
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn seg(start_ms: u64, end_ms: u64, text: &str) -> Segment {
        Segment {
            start_ms,
            end_ms,
            speaker: None,
            text: text.to_owned(),
        }
    }

    fn turn(start_ms: u64, end_ms: u64, speaker: usize) -> SpeakerTurn {
        SpeakerTurn {
            start_ms,
            end_ms,
            speaker,
        }
    }

    #[test]
    fn renumbers_by_first_appearance_and_joins_same_speaker_clauses() {
        let turns = [
            turn(0, 4_000, 7),
            turn(4_500, 9_000, 2),
            turn(9_200, 12_000, 7),
        ];
        let segments = vec![
            seg(100, 1_500, "Bonjour,"),
            seg(1_600, 3_900, "comment allez-vous ?"),
            seg(4_600, 8_800, "Très bien, merci."),
            seg(9_300, 11_800, "Parfait."),
        ];
        let out = assign_and_join(segments, &turns);
        assert_eq!(out.len(), 3);
        assert_eq!(out[0].speaker.as_deref(), Some("Speaker 1"));
        assert_eq!(out[0].text, "Bonjour, comment allez-vous ?");
        assert_eq!((out[0].start_ms, out[0].end_ms), (100, 3_900));
        assert_eq!(out[1].speaker.as_deref(), Some("Speaker 2"));
        assert_eq!(out[1].text, "Très bien, merci.");
        assert_eq!(out[2].speaker.as_deref(), Some("Speaker 1"));
        assert_eq!(out[2].text, "Parfait.");
    }

    #[test]
    fn borrows_nearest_turn_within_margin_and_leaves_far_segment_unlabelled() {
        let turns = [turn(2_000, 4_000, 1)];
        let segments = vec![
            seg(1_000, 1_400, "Oui."),     // 800 ms before turn -> borrows Speaker 1
            seg(10_000, 10_500, "Allô ?"), // 6 s after turn -> stays None
        ];
        let out = assign_and_join(segments, &turns);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].speaker.as_deref(), Some("Speaker 1"));
        assert_eq!(out[1].speaker, None);
    }

    #[test]
    fn preserves_segments_unchanged_when_no_turns_found() {
        let segments = vec![seg(0, 1_000, "Bonjour.")];
        let out = assign_and_join(segments.clone(), &[]);
        assert_eq!(out, segments);
    }
}
