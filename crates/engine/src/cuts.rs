//! How a document is cut into pieces, and where two cuts of it line up. The set-ups of a
//! comparison made from finished work may have cut one recording at different lengths, each
//! keeping the parts its answers were read in ([`crate::plan::SourcePlan`]): a piece's number
//! then says nothing of what it holds. What two set-ups read is compared where it is the same
//! part of the document ([`part_of`]), and texts cut otherwise from end to end only.

use kalamu_core::timed::trim_overlap;
use kalamu_core::{PageHalf, PieceRef};
use kalamu_media::OVERLAP_MS;

/// The part of the document a piece is, whatever its number among its set-up's: equal for two
/// pieces that hold the same page, or the same minutes of a recording.
pub(crate) fn part_of(piece: &PieceRef) -> PieceRef {
    match piece {
        PieceRef::Segment {
            start_ms, end_ms, ..
        } => PieceRef::Segment {
            index: 0,
            start_ms: *start_ms,
            end_ms: *end_ms,
        },
        other => other.clone(),
    }
}

/// Where a piece stands in its document: pages by number and half, a recording's parts by
/// their start, then their end.
pub(crate) fn reading_order(piece: &PieceRef) -> (u64, u64) {
    match piece {
        PieceRef::Page { number, half } => {
            let side = match half {
                None => 0,
                Some(PageHalf::Left) => 1,
                Some(PageHalf::Right) => 2,
            };
            (u64::from(*number), side)
        }
        PieceRef::Segment {
            start_ms, end_ms, ..
        } => (*start_ms, *end_ms),
        PieceRef::Passage { number } | PieceRef::Turns { number, .. } => (u64::from(*number), 0),
        PieceRef::Chapter { number, part, .. } => {
            (u64::from(*number), u64::from(part.unwrap_or(0)))
        }
        // What brings the others together comes after them.
        PieceRef::Whole => (u64::MAX, 0),
    }
}

/// Whether two pieces hold some of the same document, cut alike or not. Two parts of a
/// recording that repeat only what a cut without a pause repeats are one after the other.
pub(crate) fn share(a: &PieceRef, b: &PieceRef) -> bool {
    match (a, b) {
        _ if part_of(a) == part_of(b) => true,
        (
            PieceRef::Segment {
                start_ms: a_start,
                end_ms: a_end,
                ..
            },
            PieceRef::Segment {
                start_ms: b_start,
                end_ms: b_end,
                ..
            },
        ) => {
            let (from, to) = (*a_start.max(b_start), *a_end.min(b_end));
            to.saturating_sub(from) > OVERLAP_MS
        }
        (PieceRef::Page { number: a, half: x }, PieceRef::Page { number: b, half: y }) => {
            a == b && (x.is_none() || y.is_none())
        }
        (
            PieceRef::Chapter {
                number: a, part: x, ..
            },
            PieceRef::Chapter {
                number: b, part: y, ..
            },
        ) => a == b && (x.is_none() || y.is_none() || x == y),
        (PieceRef::Whole, _) | (_, PieceRef::Whole) => true,
        _ => false,
    }
}

/// Whether `others`, parts of the same document, hold between them all that `piece` does, but for
/// what a cut without a pause repeats.
pub(crate) fn held_by(piece: &PieceRef, others: &[&PieceRef]) -> bool {
    let minutes = |piece: &PieceRef| match piece {
        PieceRef::Segment {
            start_ms, end_ms, ..
        } => Some((*start_ms, *end_ms)),
        _ => None,
    };
    let Some((start, end)) = minutes(piece) else {
        return others.iter().any(|other| part_of(other) == part_of(piece));
    };
    let mut held: Vec<(u64, u64)> = others.iter().filter_map(|other| minutes(other)).collect();
    held.sort_unstable();
    held.push((end, end));
    let (mut reached, mut missing) = (start, 0);
    for (from, to) in held {
        missing += from.min(end).saturating_sub(reached);
        reached = reached.max(to);
    }
    missing <= OVERLAP_MS && missing < end.saturating_sub(start)
}

/// How much of a document a piece holds, beside others of the same document: the length of a
/// recording's part, and one for a page or a passage.
pub(crate) fn extent(piece: &PieceRef) -> u64 {
    match piece {
        PieceRef::Segment {
            start_ms, end_ms, ..
        } => end_ms.saturating_sub(*start_ms),
        _ => 1,
    }
}

/// Whether two cuts are of one recording from the same moment to the same moment, so that what
/// was read of each can be compared from end to end.
pub(crate) fn same_recording<'a>(
    cut: impl IntoIterator<Item = &'a PieceRef>,
    other: impl IntoIterator<Item = &'a PieceRef>,
) -> bool {
    let from_to = stretch(cut);
    from_to.is_some() && from_to == stretch(other)
}

/// From where to where a recording's pieces go together; `None` for any other document.
fn stretch<'a>(pieces: impl IntoIterator<Item = &'a PieceRef>) -> Option<(u64, u64)> {
    pieces.into_iter().fold(None, |found, piece| match piece {
        PieceRef::Segment {
            start_ms, end_ms, ..
        } => {
            let (from, to) = found.unwrap_or((*start_ms, *end_ms));
            Some((from.min(*start_ms), to.max(*end_ms)))
        }
        _ => found,
    })
}

/// A document's text from end to end: its pieces' in reading order, the words that two parts of
/// a recording both heard at a cut without a pause said once, as in the files written.
pub(crate) fn joined<'a>(pieces: impl IntoIterator<Item = (&'a PieceRef, &'a str)>) -> String {
    let mut out = String::new();
    let mut before: Option<(u64, &str)> = None;
    for (piece, mut text) in pieces {
        if let PieceRef::Segment {
            start_ms, end_ms, ..
        } = piece
        {
            if let Some((_, heard)) = before.filter(|(end, _)| end > start_ms) {
                text = trim_overlap(heard, text.trim(), true);
            }
            before = Some((*end_ms, text));
        }
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(text);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINUTE: u64 = 60_000;

    fn minutes(index: u32, from: u64, to: u64) -> PieceRef {
        PieceRef::Segment {
            index,
            start_ms: from * MINUTE,
            end_ms: to * MINUTE,
        }
    }

    #[test]
    fn a_part_is_known_by_its_minutes_and_not_by_its_number() {
        assert_eq!(part_of(&minutes(1, 18, 36)), part_of(&minutes(2, 18, 36)));
        assert_ne!(part_of(&minutes(0, 0, 12)), part_of(&minutes(0, 0, 24)));
        assert_ne!(part_of(&PieceRef::page(1)), part_of(&PieceRef::page(2)));
    }

    #[test]
    fn parts_that_repeat_the_two_seconds_of_a_cut_hold_nothing_in_common() {
        assert!(share(&minutes(0, 0, 18), &minutes(0, 0, 36)));
        assert!(share(&minutes(1, 9, 18), &minutes(0, 0, 18)));
        assert!(!share(&minutes(0, 0, 18), &minutes(1, 18, 36)));
        let repeated = PieceRef::Segment {
            index: 1,
            start_ms: 18 * MINUTE - OVERLAP_MS,
            end_ms: 36 * MINUTE,
        };
        assert!(!share(&minutes(0, 0, 18), &repeated));
        let half = |half| PieceRef::Page {
            number: 4,
            half: Some(half),
        };
        assert!(share(&half(PageHalf::Left), &PieceRef::page(4)));
        assert!(!share(&half(PageHalf::Left), &half(PageHalf::Right)));
        assert!(!share(&PieceRef::page(4), &PieceRef::page(5)));
    }

    #[test]
    fn a_part_is_held_by_others_when_none_of_its_minutes_is_missing() {
        let held = |piece: &PieceRef, others: &[PieceRef]| {
            held_by(piece, &others.iter().collect::<Vec<_>>())
        };
        let all = minutes(0, 0, 36);
        assert!(held(&minutes(0, 0, 12), std::slice::from_ref(&all)));
        assert!(held(&all, &[minutes(2, 24, 36), minutes(0, 0, 24)]));
        assert!(!held(&all, &[minutes(0, 0, 12), minutes(2, 24, 36)]));
        assert!(!held(&minutes(1, 12, 36), &[minutes(0, 0, 24)]));
        assert!(!held(&minutes(1, 12, 24), &[minutes(0, 0, 12)]));
        assert!(!held(&all, &[]));
        // The seconds that a cut repeats are said in the part before it too.
        let seconds = |start_ms, end_ms| PieceRef::Segment {
            index: 0,
            start_ms,
            end_ms,
        };
        let after = seconds(18 * MINUTE - OVERLAP_MS, 36 * MINUTE);
        assert!(held(&after, &[minutes(1, 18, 36)]));
        // A part as short as that is still one.
        let last = seconds(36 * MINUTE, 36 * MINUTE + OVERLAP_MS);
        assert!(!held(&last, std::slice::from_ref(&all)));
        assert!(held(&PieceRef::page(1), &[PieceRef::page(1)]));
        assert!(!held(&PieceRef::page(1), &[PieceRef::page(2)]));
    }

    #[test]
    fn a_transcript_from_end_to_end_says_once_what_two_parts_both_heard() {
        let (one, two) = (
            minutes(0, 0, 18),
            PieceRef::Segment {
                index: 1,
                start_ms: 18 * MINUTE - OVERLAP_MS,
                end_ms: 36 * MINUTE,
            },
        );
        let read = [
            (&one, "Il est parti à Ségou, en 1957."),
            (&two, "en 1957, avec son frère."),
        ];
        assert_eq!(
            joined(read),
            "Il est parti à Ségou, en 1957.\navec son frère."
        );
        // Cut at a pause, nothing is repeated: the same words said twice were said twice.
        let next = minutes(1, 18, 36);
        assert_eq!(joined([(&one, "Oui."), (&next, "Oui.")]), "Oui.\nOui.");
    }

    #[test]
    fn two_cuts_are_of_one_recording_when_they_go_from_its_start_to_its_end() {
        let halves = [minutes(0, 0, 18), minutes(1, 18, 36)];
        assert!(same_recording(&halves, &[minutes(0, 0, 36)]));
        assert!(!same_recording(&halves, &[minutes(0, 0, 24)]));
        assert!(!same_recording(&halves, &[]));
        // Pages are the same pages whoever reads them.
        assert!(!same_recording(&[PieceRef::page(1)], &[PieceRef::page(1)]));
    }
}
