//! A recording's parts set on one clock: each piece's lines moved from the piece's own times to
//! the recording's, and the words two pieces both heard at a cut said once.

use kalamu_core::{ExportPart, PieceRef, Segment};

/// Whether an audio piece starts before the previous piece ended (a cut with no pause, where
/// the next piece repeats two seconds so the word on the cut is heard whole).
pub(super) fn overlaps_previous(piece: &PieceRef, previous_end: Option<u64>) -> bool {
    match (piece, previous_end) {
        (PieceRef::Segment { start_ms, .. }, Some(end)) => end > *start_ms,
        _ => false,
    }
}

/// The words at the end of a transcribed audio piece, for trimming any repeated opening of the
/// next piece at a cut without a pause. Joins the trailing segments within ten seconds of the
/// piece's end (or the last non-empty segment if all ended earlier) so a two-second overlap split
/// across short subtitle lines is still matched whole.
pub(super) fn trailing_text(part: &ExportPart) -> String {
    if part.segments.is_empty() {
        return part.text.trim().to_owned();
    }
    let piece_end = match part.piece {
        PieceRef::Segment { end_ms, .. } => end_ms,
        _ => 0,
    };
    let tail_from = piece_end.saturating_sub(10_000);
    let recent: Vec<&str> = part
        .segments
        .iter()
        .filter(|s| s.end_ms >= tail_from)
        .map(|s| s.text.trim())
        .filter(|t| !t.is_empty())
        .collect();
    if !recent.is_empty() {
        return recent.join(" ");
    }
    part.segments
        .iter()
        .rev()
        .map(|s| s.text.trim())
        .find(|t| !t.is_empty())
        .unwrap_or_default()
        .to_owned()
}

/// Segment times from a provider are relative to the piece; exports want the recording's clock.
/// Where a piece starts before the previous one ended (a cut with no pause, repeated so the
/// word on it is heard whole), segments that end inside the repeat were already transcribed; a
/// segment that straddles the boundary has any repeated opening trimmed against `previous_text`
/// and its start clamped so timestamps never move backwards.
pub(super) fn absolute(
    piece: &PieceRef,
    segments: &[Segment],
    previous_end: Option<u64>,
    previous_text: &str,
) -> Vec<Segment> {
    let offset = match piece {
        PieceRef::Segment { start_ms, .. } => *start_ms,
        PieceRef::Page { .. }
        | PieceRef::Whole
        | PieceRef::Passage { .. }
        | PieceRef::Chapter { .. }
        | PieceRef::Turns { .. } => 0,
    };
    let repeated_until = previous_end.filter(|end| *end > offset);
    let mut out = Vec::with_capacity(segments.len());
    for s in segments {
        let mut start_ms = s.start_ms + offset;
        let end_ms = s.end_ms + offset;
        let mut text = s.text.clone();
        if let Some(end) = repeated_until {
            if end_ms <= end {
                continue;
            }
            if start_ms < end {
                if !previous_text.is_empty() {
                    let trimmed =
                        kalamu_core::timed::trim_overlap(previous_text, text.trim(), true);
                    if trimmed.is_empty() {
                        continue;
                    }
                    text = trimmed.to_owned();
                }
                start_ms = end;
            }
        }
        out.push(Segment {
            start_ms,
            end_ms: end_ms.max(start_ms),
            speaker: s.speaker.clone(),
            text,
            cue: s.cue.clone(),
        });
    }
    out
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
            cue: None,
        }
    }

    #[test]
    fn straddling_segment_trims_repeated_words_and_clamps_start() {
        // Piece 0 ended at 60_000 ms; piece 1 starts 2 s early at 58_000 ms (no pause at cut).
        let piece1 = PieceRef::Segment {
            index: 1,
            start_ms: 58_000,
            end_ms: 120_000,
        };
        let segments = vec![
            // Wholly inside the 2 s overlap -> dropped.
            seg(0, 1_500, "et puis nous"),
            // Straddles 60_000 ms (59_500..63_000) -> opening overlap trimmed, start clamped.
            seg(1_500, 5_000, "sommes allés au marché hier."),
            // Wholly after 60_000 ms -> kept as is.
            seg(5_000, 8_000, "Il faisait beau."),
        ];
        let kept = absolute(
            &piece1,
            &segments,
            Some(60_000),
            "et puis nous sommes allés au marché.",
        );
        assert_eq!(kept.len(), 2);
        assert_eq!(kept[0].start_ms, 60_000);
        assert_eq!(kept[0].end_ms, 63_000);
        assert_eq!(kept[0].text, "hier.");
        assert_eq!(kept[1].start_ms, 63_000);
        assert_eq!(kept[1].end_ms, 66_000);
        assert_eq!(kept[1].text, "Il faisait beau.");
    }

    #[test]
    fn straddling_segment_wholly_repeated_is_dropped() {
        let piece1 = PieceRef::Segment {
            index: 1,
            start_ms: 58_000,
            end_ms: 120_000,
        };
        let segments = vec![
            seg(1_000, 2_500, "au marché."),
            seg(2_500, 5_000, "Ensuite nous sommes rentrés."),
        ];
        let kept = absolute(
            &piece1,
            &segments,
            Some(60_000),
            "nous sommes allés au marché",
        );
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].start_ms, 60_500);
        assert_eq!(kept[0].text, "Ensuite nous sommes rentrés.");
    }

    #[test]
    fn straddling_segment_in_unspaced_script_trims_by_characters() {
        let piece1 = PieceRef::Segment {
            index: 1,
            start_ms: 58_000,
            end_ms: 120_000,
        };
        let segments = vec![seg(1_000, 4_000, "世界朋友再见")];
        let kept = absolute(&piece1, &segments, Some(60_000), "你好世界朋友。");
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].start_ms, 60_000);
        assert_eq!(kept[0].end_ms, 62_000);
        assert_eq!(kept[0].text, "再见");
    }

    #[test]
    fn touching_cut_with_no_overlap_keeps_repeated_speech() {
        let piece1 = PieceRef::Segment {
            index: 1,
            start_ms: 60_000,
            end_ms: 120_000,
        };
        let segments = vec![seg(0, 2_000, "oui oui")];
        let kept = absolute(&piece1, &segments, Some(60_000), "oui oui");
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].start_ms, 60_000);
        assert_eq!(kept[0].text, "oui oui");
    }
}
