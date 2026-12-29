//! What a document's pieces are scored against, and each set-up's tally over it: part by part
//! where the reference has the parts the set-up read ([`crate::cuts::part_of`]), and from end to
//! end where the set-up cut a recording otherwise and the reference covers all of it. What
//! neither reaches is counted as not scored, never set against other minutes.

use std::collections::HashMap;

use kalamu_core::{PieceRef, SetupId};

use super::Scored;
use crate::compare::Tally;
use crate::cuts::{held_by, joined, part_of, same_recording, share};
use crate::reference::Frozen;

/// Each part of a document the researcher reviewed, in reading order: the piece whose text is
/// its reference, and that text. The researcher's correction is one, in any set-up, or else a
/// model's own text that they marked as reviewed without changing it; with several, the first
/// set-up's wins. `pieces` are in reading order, then in set-up order.
pub(crate) fn reviewed(pieces: &[Scored]) -> Vec<(&Scored, &str)> {
    pieces
        .chunk_by(|a, b| part_of(&a.piece) == part_of(&b.piece))
        .filter_map(|same| {
            same.iter()
                .find_map(|p| p.corrected_text.as_deref().map(|t| (p, t)))
                .or_else(|| {
                    same.iter()
                        .filter(|p| p.reviewed)
                        .find_map(|p| p.ai_text.as_deref().map(|t| (p, t)))
                })
        })
        .collect()
}

/// A set-up's text from end to end, once it has read every piece of the document.
pub(super) fn read_whole(own: &[&Scored]) -> Option<String> {
    let read: Vec<(&PieceRef, &str)> = own
        .iter()
        .map(|p| p.ai_text.as_deref().map(|text| (&p.piece, text)))
        .collect::<Option<_>>()?;
    (!read.is_empty()).then(|| joined(read))
}

/// A part of a document whose right text the researcher has given.
#[derive(Clone, Copy)]
struct Part<'a> {
    piece: &'a PieceRef,
    text: &'a str,
    /// From the reference frozen when a comparison was made, rather than the job's own review.
    frozen: bool,
}

/// What one set-up's reading of a document came to against its reference: the edits of each part
/// scored by itself, or of the whole recording for a set-up that cut it otherwise.
#[derive(Default)]
pub(super) struct Compared {
    pub(super) parts: HashMap<PieceRef, Tally>,
    pub(super) whole: Option<Tally>,
    /// The parts of the reference it could not be scored on.
    pub(super) left: Vec<PieceRef>,
}

impl Compared {
    /// The edits over the document, however they were counted.
    pub(super) fn total(&self) -> Tally {
        let mut total = Tally::default();
        for tally in self.parts.values().chain(&self.whole) {
            total.merge(tally);
        }
        total.unscored += self.left.len() as u32;
        total
    }
}

/// What one document's pieces are scored against.
pub(super) struct Against<'a> {
    parts: HashMap<PieceRef, Part<'a>>,
    /// The parts that make up the whole document, in reading order, when the researcher gave the
    /// right text of all of it as one set-up cut it.
    whole: Option<Vec<Part<'a>>>,
}

impl<'a> Against<'a> {
    /// The frozen reference first. The job's own review serves only what that one says nothing
    /// of: a page marked reviewed in a comparison, where the set-up copied shows the model's raw
    /// text, never replaces what the researcher corrected in the earlier job.
    pub(super) fn new(
        setups: &[SetupId],
        pieces: &'a [Scored],
        frozen: Option<&'a Frozen>,
    ) -> Self {
        let earlier: Vec<Part<'a>> = frozen
            .into_iter()
            .flat_map(|f| &f.pieces)
            .map(|(piece, text)| Part {
                piece,
                text,
                frozen: true,
            })
            .collect();
        let all_earlier = frozen.is_some_and(|f| f.whole);
        let own = reviewed(pieces)
            .into_iter()
            .map(|(from, text)| Part {
                piece: &from.piece,
                text,
                frozen: false,
            })
            .filter(|p| !all_earlier && !earlier.iter().any(|e| share(e.piece, p.piece)));
        let parts: HashMap<PieceRef, Part<'a>> = earlier
            .iter()
            .copied()
            .chain(own)
            .map(|p| (part_of(p.piece), p))
            .collect();
        let whole = if all_earlier {
            Some(earlier)
        } else {
            setups.iter().find_map(|setup| {
                let cut: Vec<Part<'a>> = pieces
                    .iter()
                    .filter(|p| p.setup_id == *setup)
                    .map(|p| parts.get(&part_of(&p.piece)).copied())
                    .collect::<Option<_>>()?;
                // With everything the frozen reference says, which this one stands for.
                let holds_earlier = cut.iter().filter(|p| p.frozen).count() == earlier.len();
                (!cut.is_empty() && holds_earlier).then_some(cut)
            })
        };
        Self { parts, whole }
    }

    /// One set-up's edits over the document, `own` being its pieces in reading order.
    pub(super) fn tally(&self, own: &[&Scored]) -> Tally {
        self.compared(own).total()
    }

    /// One set-up's edits, for each part it could be scored on, and what it could not be.
    pub(super) fn compared(&self, own: &[&Scored]) -> Compared {
        let mut out = Compared::default();
        let read: HashMap<PieceRef, &Scored> =
            own.iter().map(|p| (part_of(&p.piece), *p)).collect();
        if let Some(whole) = self.whole_for(own, &read)
            && let Some(text) = read_whole(own)
        {
            let reference = joined(whole.iter().map(|p| (p.piece, p.text)));
            let mut tally = Tally::default();
            tally.add_pages(&text, &reference, whole.len() as u32);
            tally.whole_documents += 1;
            out.whole = Some(tally);
            return out;
        }
        let (mut scored, mut left) = (Vec::new(), Vec::new());
        for (part, reference) in &self.parts {
            match read.get(part).map(|p| &p.ai_text) {
                Some(Some(text)) => {
                    let mut tally = Tally::default();
                    tally.add(text, reference.text);
                    out.parts.insert(part.clone(), tally);
                    scored.push(reference.piece);
                }
                // The job's own page, failed or not read yet: its row on the job's page says so.
                Some(None) if !reference.frozen => {}
                None if !reference.frozen && own.is_empty() => {}
                Some(None) | None => left.push(reference.piece),
            }
        }
        // A part reviewed in another cut too, all its minutes scored in this set-up's own, leaves
        // nothing out.
        left.retain(|piece| !held_by(piece, &scored));
        out.left = left.into_iter().cloned().collect();
        out
    }

    /// How many parts make up the whole document, when the researcher gave the right text of all
    /// of it.
    pub(super) fn whole_parts(&self) -> Option<usize> {
        self.whole.as_ref().map(Vec::len)
    }

    /// The whole reference, for a set-up that cut the same recording otherwise and read some of
    /// it in parts that have no reference of their own.
    fn whole_for(&self, own: &[&Scored], read: &HashMap<PieceRef, &Scored>) -> Option<&[Part<'a>]> {
        let whole = self.whole.as_deref()?;
        let part_by_part = own
            .iter()
            .all(|p| self.parts.contains_key(&part_of(&p.piece)))
            || whole.iter().all(|p| read.contains_key(&part_of(p.piece)));
        let same = same_recording(own.iter().map(|p| &p.piece), whole.iter().map(|p| p.piece));
        (!part_by_part && same).then_some(whole)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piece(
        setup_id: SetupId,
        piece: PieceRef,
        ai: &str,
        corrected: Option<&str>,
        reviewed: bool,
    ) -> Scored {
        Scored {
            setup_id,
            index: 0,
            piece,
            ai_text: Some(ai.into()),
            corrected_text: corrected.map(Into::into),
            reviewed,
            checked_at: None,
            cost_usd: None,
        }
    }

    fn texts(pieces: &[Scored]) -> Vec<(SetupId, &str)> {
        let reviewed = reviewed(pieces).into_iter();
        reviewed.map(|(from, text)| (from.setup_id, text)).collect()
    }

    #[test]
    fn a_page_reviewed_as_it_stands_is_its_own_reference() {
        let setup = SetupId::new();
        let pieces = [
            piece(setup, PieceRef::page(1), "Ségou", None, true),
            piece(setup, PieceRef::page(2), "Bamak0", Some("Bamako"), true),
            piece(setup, PieceRef::page(3), "Kayes", None, false),
        ];
        assert_eq!(
            texts(&pieces),
            [(setup, "Ségou"), (setup, "Bamako")],
            "page 3 is not reviewed: no reference"
        );
    }

    #[test]
    fn a_correction_wins_over_a_text_reviewed_as_it_stands() {
        let (a, b) = (SetupId::new(), SetupId::new());
        let pieces = [
            piece(a, PieceRef::page(1), "Ségou", None, true),
            piece(b, PieceRef::page(1), "Segou", Some("Ségou-ville"), false),
        ];
        assert_eq!(
            texts(&pieces),
            [(b, "Ségou-ville")],
            "from the set-up it was corrected in"
        );
    }

    /// A stretch of a recording, in seconds.
    fn at(start: u64, end: u64) -> PieceRef {
        PieceRef::Segment {
            index: 0,
            start_ms: start * 1000,
            end_ms: end * 1000,
        }
    }

    #[test]
    fn a_recording_cut_otherwise_is_scored_whole_only_when_it_is_all_reference() {
        let setup = SetupId::new();
        // The reference's two segments; the new set-up cut the recording in one.
        let frozen = |whole| Frozen {
            pieces: vec![
                (at(0, 30), "قال الإمام".into()),
                (at(30, 60), "السلام عليكم".into()),
            ],
            whole,
        };
        let read = [piece(
            setup,
            at(0, 60),
            "قال الإمام السلام عليكم",
            None,
            false,
        )];
        let own: Vec<&Scored> = read.iter().collect();
        let counted = |frozen: &Frozen| {
            let tally = Against::new(&[setup], &read, Some(frozen)).tally(&own);
            (
                tally.pages,
                tally.whole_documents,
                tally.unscored,
                tally.char_edits,
            )
        };
        // A line break between pieces is no error.
        assert_eq!(counted(&frozen(true)), (2, 1, 0, 0));
        // A reference of part of the recording only: nothing can be lined up.
        assert_eq!(counted(&frozen(false)), (0, 0, 2, 0));
    }
}
