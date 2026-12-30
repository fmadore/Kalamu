//! A voice's clauses joined into turns: what every speech model Kalamu runs or asks gives as short
//! lines, each with its speaker, read as people speak.

use super::append;
use crate::Segment;

/// The longest turn [`join_turns`] makes, so that subtitles cut from it keep close times.
pub const MAX_TURN_MS: u64 = 30_000;
/// The longest pause inside one turn.
pub const MAX_PAUSE_MS: u64 = 2_000;

/// Consecutive segments from the same speaker joined into one turn; those with no speaker are left
/// as they are. A model that tells the voices apart returns a segment per clause, which reads as a
/// new line at every comma.
///
/// Segments are first ordered by their start (in a stable order, so segments without times keep
/// theirs), since such a model may give two speakers the same stretch of time (Voxtral 3: "order
/// segments by `start`, and keep both segments when their times overlap"). A segment that overlaps
/// another speaker's is kept whole, as a turn of its own: joining it to its speaker's next clause
/// would stretch the turn over the other voice.
pub fn join_turns(mut segments: Vec<Segment>) -> Vec<Segment> {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn seg(start: u64, end: u64, speaker: &str, text: &str) -> Segment {
        Segment {
            start_ms: start,
            end_ms: end,
            speaker: (!speaker.is_empty()).then(|| speaker.into()),
            text: text.into(),
            cue: None,
        }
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
        // Segments without speakers stay in the order given.
        let plain = join_turns(vec![seg(0, 0, "", "un"), seg(0, 0, "", "deux")]);
        let texts: Vec<&str> = plain.iter().map(|t| t.text.as_str()).collect();
        assert_eq!(texts, ["un", "deux"]);
    }
}
