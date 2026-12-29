//! Aligning diarised speaker turns with timed ASR segments (a speech engine's lines or words),
//! numbering speakers in order of first appearance (`Speaker 1`, `Speaker 2`, …), and joining
//! consecutive clauses from the same speaker into readable turns, once the loops inside each
//! one's words are folded (`transcription/`).

use std::collections::HashMap;

use kalamu_core::Segment;

use crate::transcription::text::append;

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
pub(crate) const MAX_TURN_MS: u64 = 30_000;
/// Longest pause merged inside one speaker's turn.
pub(crate) const MAX_PAUSE_MS: u64 = 2_000;

/// Assigns speaker labels from `turns` to `segments`, and numbers speakers `Speaker 1`,
/// `Speaker 2`, … in order of first appearance.
pub(super) fn assign(mut segments: Vec<Segment>, turns: &[SpeakerTurn]) -> Vec<Segment> {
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
    segments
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
/// `crates/providers/src/turns.rs`: ordered by start, overlapping speakers kept separate, those
/// with no speaker left as they are.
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
            append(&mut last.text, seg.text.trim());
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
    use crate::transcription::text::{cleaned, without_repeated_lines};

    fn seg(start_ms: u64, end_ms: u64, text: &str) -> Segment {
        Segment {
            start_ms,
            end_ms,
            speaker: None,
            text: text.to_owned(),
            cue: None,
        }
    }

    fn turn(start_ms: u64, end_ms: u64, speaker: usize) -> SpeakerTurn {
        SpeakerTurn {
            start_ms,
            end_ms,
            speaker,
        }
    }

    /// What is kept of the lines a model wrote where `turns` were heard, as `finished` in
    /// `transcription/` keeps a piece's.
    fn kept(segments: Vec<Segment>, turns: &[SpeakerTurn]) -> Vec<Segment> {
        join_turns(without_repeated_lines(&assign(cleaned(segments), turns)))
    }

    fn said(segments: &[Segment]) -> Vec<(u64, u64, Option<&str>, &str)> {
        segments
            .iter()
            .map(|s| (s.start_ms, s.end_ms, s.speaker.as_deref(), s.text.as_str()))
            .collect()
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
        let out = kept(segments, &turns);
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
    fn what_one_voice_says_in_a_script_without_spaces_is_joined_without() {
        let lines = vec![
            seg(0, 900, "我们好"),
            seg(1_000, 1_900, "谢谢"),
            seg(2_000, 2_900, "OK"),
        ];
        assert_eq!(
            said(&kept(lines, &[turn(0, 3_000, 0)])),
            [(0, 2_900, Some("Speaker 1"), "我们好谢谢 OK")]
        );
    }

    #[test]
    fn borrows_nearest_turn_within_margin_and_leaves_far_segment_unlabelled() {
        let turns = [turn(2_000, 4_000, 1)];
        let segments = vec![
            seg(1_000, 1_400, "Oui."),     // 800 ms before turn -> borrows Speaker 1
            seg(10_000, 10_500, "Allô ?"), // 6 s after turn -> stays None
        ];
        let out = kept(segments, &turns);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].speaker.as_deref(), Some("Speaker 1"));
        assert_eq!(out[1].speaker, None);
    }

    #[test]
    fn preserves_segments_unchanged_when_no_turns_found() {
        let segments = vec![seg(0, 1_000, "Bonjour.")];
        let out = kept(segments.clone(), &[]);
        assert_eq!(out, segments);
    }

    #[test]
    fn the_same_reply_of_several_people_stays_one_for_each() {
        // Half a minute apart.
        let replies = vec![
            seg(0, 1_000, "Oui."),
            seg(30_000, 31_000, "Oui."),
            seg(65_000, 66_000, "Oui."),
        ];
        let turns = [
            turn(0, 1_000, 0),
            turn(30_000, 31_000, 1),
            turn(65_000, 66_000, 2),
        ];
        assert_eq!(
            said(&kept(replies, &turns)),
            [
                (0, 1_000, Some("Speaker 1"), "Oui."),
                (30_000, 31_000, Some("Speaker 2"), "Oui."),
                (65_000, 66_000, Some("Speaker 3"), "Oui."),
            ]
        );
        // One after another.
        let replies: Vec<_> = (0..5)
            .map(|i| seg(i * 1_200, i * 1_200 + 1_000, "Oui."))
            .collect();
        let turns: Vec<_> = (0..5)
            .map(|i| turn(i * 1_200, i * 1_200 + 1_000, usize::from(i % 2 == 1)))
            .collect();
        let speakers: Vec<_> = kept(replies, &turns)
            .into_iter()
            .map(|s| (s.start_ms, s.speaker.unwrap_or_default()))
            .collect();
        assert_eq!(
            speakers,
            [
                (0, "Speaker 1".to_owned()),
                (1_200, "Speaker 2".to_owned()),
                (2_400, "Speaker 1".to_owned()),
                (3_600, "Speaker 2".to_owned()),
                (4_800, "Speaker 1".to_owned()),
            ]
        );
    }

    #[test]
    fn a_loop_inside_one_speaker_s_words_is_still_folded() {
        let mut lines = vec![seg(0, 2_000, "Et après la guerre ?")];
        lines.extend((0..6).map(|i| seg(2_500 + i * 1_000, 3_500 + i * 1_000, "Merci.")));
        lines.push(seg(8_500, 10_000, "On est rentrés."));
        let turns = [turn(0, 2_000, 0), turn(2_400, 10_000, 1)];
        assert_eq!(
            said(&kept(lines, &turns)),
            [
                (0, 2_000, Some("Speaker 1"), "Et après la guerre ?"),
                (2_500, 10_000, Some("Speaker 2"), "Merci. On est rentrés."),
            ]
        );
    }
}
