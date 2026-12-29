//! A job's pieces and corrections, read once and looked up by result: what a project's screens,
//! its exports, the dictionary and the search each read before they read any answer. One
//! place holds the rules they share: a result is a set-up over a source; a long text's parts
//! stand behind the whole that brought them together ([`crate::PieceRef::is_window`]) and are
//! not a result's pieces; a result's pieces are read in their order; a piece's correction is
//! found without reading the job's list again ([`CorrectionIndex`]).

use std::collections::{HashMap, HashSet};

use crate::{
    CacheKey, Correction, CorrectionIndex, FieldAnswer, JobId, JobStore, PieceState, PieceStatus,
    SetupId, SourceId, SpeakerIndex, StoreError,
};

/// One result counted, a set-up over a source: its pieces without a long text's parts, and
/// every correction made under it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ResultCounts {
    pub pieces: u32,
    /// Pieces read, by this job or taken from the cache.
    pub finished: u32,
    pub failed: u32,
    /// Corrections that mark their piece as reviewed.
    pub reviewed: u32,
    /// Corrections that change a text or an analysis's answers.
    pub corrected: u32,
}

/// What the answers of one result were billed, those taken from the cache at what they cost the
/// job that paid for them: what reading a page, or an hour of a recording, costs that way.
/// Answers with no price (an engine on this computer) are not among them.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Priced {
    pub cost_usd: f64,
    /// The answers that have a price.
    pub pieces: u32,
    /// How long the parts of a recording among them are together.
    pub ms: u64,
}

impl Priced {
    pub fn add(&mut self, piece: &crate::PieceRef, cost_usd: f64) {
        let ms = match piece {
            crate::PieceRef::Segment {
                start_ms, end_ms, ..
            } => end_ms.saturating_sub(*start_ms),
            _ => 0,
        };
        self.merge(&Self {
            cost_usd,
            pieces: 1,
            ms,
        });
    }

    pub fn merge(&mut self, other: &Self) {
        self.cost_usd += other.cost_usd;
        self.pieces += other.pieces;
        self.ms += other.ms;
    }
}

/// A job's pieces and corrections, read once.
#[derive(Debug, Clone, Default)]
pub struct JobReading {
    /// Every piece, as the store gave them.
    pieces: Vec<PieceState>,
    corrections: CorrectionIndex,
    /// Each result's pieces that stand for the document, in their order, by position in
    /// `pieces`.
    results: HashMap<(SetupId, SourceId), Vec<usize>>,
    /// Each result's corrections, counted: `reviewed` and `corrected` alone are filled.
    corrected: HashMap<(SetupId, SourceId), ResultCounts>,
}

impl JobReading {
    /// From a job's pieces and corrections as [`JobStore::pieces`] and
    /// [`JobStore::corrections`] give them.
    pub fn new(pieces: Vec<PieceState>, corrections: Vec<Correction>) -> Self {
        let mut results: HashMap<(SetupId, SourceId), Vec<usize>> = HashMap::new();
        for (at, piece) in pieces.iter().enumerate() {
            if !piece.piece.is_window() {
                results
                    .entry((piece.setup_id, piece.source_id))
                    .or_default()
                    .push(at);
            }
        }
        for positions in results.values_mut() {
            positions.sort_by_key(|at| pieces[*at].index);
        }
        let mut corrected: HashMap<(SetupId, SourceId), ResultCounts> = HashMap::new();
        for c in &corrections {
            let counts = corrected.entry((c.setup_id, c.source_id)).or_default();
            counts.reviewed += u32::from(c.reviewed);
            counts.corrected += u32::from(c.changes());
        }
        Self {
            pieces,
            corrections: CorrectionIndex::new(corrections),
            results,
            corrected,
        }
    }

    /// Reads a job's pieces and corrections from `store`.
    pub fn read<S: JobStore + ?Sized>(store: &S, job: JobId) -> Result<Self, StoreError> {
        Ok(Self::new(store.pieces(job)?, store.corrections(job)?))
    }

    /// Every piece of the job, a long text's parts included, as the store gave them.
    pub fn pieces(&self) -> &[PieceState] {
        &self.pieces
    }

    /// The pieces alone, for a caller that keeps them once the corrections are read.
    pub fn into_pieces(self) -> Vec<PieceState> {
        self.pieces
    }

    /// The correction made to `piece`: what [`Correction::of`] answers.
    pub fn correction(&self, piece: &PieceState) -> Option<&Correction> {
        self.corrections.of(piece)
    }

    /// One result's pieces, in their order: a set-up's pages or segments of a source, without
    /// the parts a long text was read in.
    pub fn of(&self, setup: SetupId, source: SourceId) -> impl Iterator<Item = &PieceState> {
        self.results
            .get(&(setup, source))
            .into_iter()
            .flatten()
            .map(|at| &self.pieces[*at])
    }

    /// One result's pieces that were read, in their order.
    pub fn finished(&self, setup: SetupId, source: SourceId) -> impl Iterator<Item = &PieceState> {
        self.of(setup, source).filter(|p| p.status.is_finished())
    }

    /// Whether any piece of a result was marked as reviewed.
    pub fn any_reviewed(&self, setup: SetupId, source: SourceId) -> bool {
        self.corrected
            .get(&(setup, source))
            .is_some_and(|c| c.reviewed > 0)
    }

    /// One result, counted; all zero for a result with no piece and no correction.
    pub fn counts_of(&self, setup: SetupId, source: SourceId) -> ResultCounts {
        let mut counts = self
            .corrected
            .get(&(setup, source))
            .copied()
            .unwrap_or_default();
        for piece in self.of(setup, source) {
            counts.pieces += 1;
            counts.finished += u32::from(piece.status.is_finished());
            counts.failed += u32::from(piece.status == PieceStatus::Failed);
        }
        counts
    }

    /// Every result with a piece or a correction, counted: what [`JobStore::result_counts`]
    /// answers.
    pub fn counts(&self) -> HashMap<(SetupId, SourceId), ResultCounts> {
        let results: HashSet<(SetupId, SourceId)> = self
            .results
            .keys()
            .chain(self.corrected.keys())
            .copied()
            .collect();
        results
            .into_iter()
            .map(|(setup, source)| ((setup, source), self.counts_of(setup, source)))
            .collect()
    }

    /// A finished analysis piece's answers as the researcher left them: the corrected ones,
    /// else the model's. What [`JobStore::answers`] answers.
    pub fn answers<S: JobStore + ?Sized>(
        &self,
        store: &S,
        piece: &PieceState,
    ) -> Result<Option<Vec<FieldAnswer>>, StoreError> {
        if let Some(fields) = self.correction(piece).and_then(|c| c.fields.clone()) {
            return Ok(Some(fields));
        }
        Ok(store.finished_result(piece)?.map(|r| r.output.fields))
    }

    /// A finished piece's text as the researcher left it, with the speakers' names applied.
    /// What [`JobStore::text`] answers.
    pub fn text<S: JobStore + ?Sized>(
        &self,
        store: &S,
        piece: &PieceState,
        speakers: &SpeakerIndex,
    ) -> Result<Option<String>, StoreError> {
        let names = speakers.of(piece.setup_id, piece.source_id);
        let corrected = self.correction(piece).and_then(|c| c.text.as_deref());
        if let Some(text) = corrected {
            return Ok(Some(crate::speakers::rename_text(text, names)));
        }
        Ok(store
            .finished_result(piece)?
            .map(|r| crate::speakers::rename_text(&r.output.text, names)))
    }

    /// The answers of each of `results`, a set-up over one source, corrected: those of its first
    /// piece read (an analysis reads a document whole, in one piece; a long one in parts, whose
    /// answers stand only through the step that brought them together, after them). The model's
    /// answers they need are read from the store together ([`JobStore::stored_fields`]) rather
    /// than result by result. A result with no answer is left out.
    pub fn first_answers_of<S: JobStore + ?Sized>(
        &self,
        store: &S,
        results: impl IntoIterator<Item = (SetupId, SourceId)>,
    ) -> Result<HashMap<(SetupId, SourceId), Vec<FieldAnswer>>, StoreError> {
        let results: HashSet<(SetupId, SourceId)> = results.into_iter().collect();
        // The answer each result reads first, where no correction stands in its place.
        let mut keys: Vec<CacheKey> = Vec::new();
        let mut asked: HashSet<&str> = HashSet::new();
        for (setup, source) in &results {
            let Some(first) = self.finished(*setup, *source).next() else {
                continue;
            };
            if self.correction(first).is_some_and(|c| c.fields.is_some()) {
                continue;
            }
            if let Some(key) = first.cache_key.as_deref()
                && asked.insert(key)
            {
                keys.push(CacheKey(key.to_string()));
            }
        }
        let stored = if keys.is_empty() {
            HashMap::new()
        } else {
            store.stored_fields(&keys)?
        };
        let mut out = HashMap::new();
        for (setup, source) in results {
            for piece in self.finished(setup, source) {
                let corrected = self.correction(piece).and_then(|c| c.fields.clone());
                let answers = match (corrected, piece.cache_key.as_deref()) {
                    (Some(fields), _) => Some(fields),
                    // Asked with the others: there, or no longer stored.
                    (None, Some(key)) if asked.contains(key) => stored.get(key).cloned(),
                    (None, _) => self.answers(store, piece)?,
                };
                if let Some(answers) = answers {
                    out.insert((setup, source), answers);
                    break;
                }
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{PieceRef, Timestamp};

    fn piece(
        setup: SetupId,
        source: SourceId,
        index: u32,
        of: PieceRef,
        status: PieceStatus,
    ) -> PieceState {
        PieceState {
            job_id: JobId::new(),
            setup_id: setup,
            source_id: source,
            index,
            piece: of,
            status,
            cache_key: None,
            error: None,
            reason: None,
            attempts: 1,
            updated_at: Timestamp(1),
            alone: false,
        }
    }

    fn correction(
        setup: SetupId,
        source: SourceId,
        index: u32,
        text: Option<&str>,
        reviewed: bool,
    ) -> Correction {
        Correction {
            job_id: JobId::new(),
            setup_id: setup,
            source_id: source,
            index,
            text: text.map(String::from),
            fields: None,
            reviewed,
            updated_at: Timestamp(1),
        }
    }

    /// What every reader did by hand before: a result's pieces are its set-up's over its
    /// source, without a long text's parts, in their order whatever order the store gave.
    #[test]
    fn a_result_s_pieces_are_its_own_in_order_without_the_parts() {
        let (setup, other) = (SetupId::new(), SetupId::new());
        let (source, elsewhere) = (SourceId::new(), SourceId::new());
        let turns = PieceRef::Turns {
            number: 1,
            first: 1,
            last: 9,
        };
        let pieces = vec![
            piece(setup, source, 2, PieceRef::page(3), PieceStatus::Failed),
            piece(setup, source, 0, turns, PieceStatus::Done),
            piece(other, source, 0, PieceRef::page(1), PieceStatus::Done),
            piece(setup, source, 1, PieceRef::page(2), PieceStatus::Cached),
            piece(setup, elsewhere, 0, PieceRef::Whole, PieceStatus::Pending),
            piece(setup, source, 3, PieceRef::Whole, PieceStatus::Done),
        ];
        let reading = JobReading::new(pieces.clone(), Vec::new());
        assert_eq!(reading.pieces(), pieces.as_slice(), "all of them, as given");

        let by_hand = |finished: bool| -> Vec<u32> {
            let mut mine: Vec<&PieceState> = pieces
                .iter()
                .filter(|p| p.setup_id == setup && p.source_id == source)
                .filter(|p| !p.piece.is_window())
                .filter(|p| !finished || p.status.is_finished())
                .collect();
            mine.sort_by_key(|p| p.index);
            mine.iter().map(|p| p.index).collect()
        };
        let indexes = |it: &mut dyn Iterator<Item = &PieceState>| -> Vec<u32> {
            it.map(|p| p.index).collect()
        };
        assert_eq!(indexes(&mut reading.of(setup, source)), by_hand(false));
        assert_eq!(indexes(&mut reading.of(setup, source)), [1, 2, 3]);
        assert_eq!(indexes(&mut reading.finished(setup, source)), by_hand(true));
        assert_eq!(indexes(&mut reading.finished(setup, source)), [1, 3]);
        assert_eq!(reading.of(other, elsewhere).count(), 0);
        assert_eq!(
            reading.counts_of(setup, source),
            ResultCounts {
                pieces: 3,
                finished: 2,
                failed: 1,
                reviewed: 0,
                corrected: 0
            }
        );
    }

    /// A result's corrections are counted whatever piece each was made to, as the project's
    /// table counted them, and found by their piece.
    #[test]
    fn corrections_are_counted_by_result_and_found_by_piece() {
        let (setup, other) = (SetupId::new(), SetupId::new());
        let source = SourceId::new();
        let pieces = vec![
            piece(setup, source, 0, PieceRef::page(1), PieceStatus::Done),
            piece(setup, source, 1, PieceRef::page(2), PieceStatus::Done),
        ];
        let corrections = vec![
            correction(setup, source, 0, None, true),
            correction(setup, source, 1, Some("Bamako"), false),
            // Of a piece the job no longer holds: still counted under its result.
            correction(setup, source, 7, Some("Kayes"), true),
            correction(other, source, 0, Some("Ségou"), false),
        ];
        let reading = JobReading::new(pieces.clone(), corrections.clone());
        for p in &pieces {
            assert_eq!(reading.correction(p), Correction::of(&corrections, p));
        }
        let counts = reading.counts();
        assert_eq!(counts.len(), 2);
        assert_eq!(
            counts[&(setup, source)],
            ResultCounts {
                pieces: 2,
                finished: 2,
                failed: 0,
                reviewed: 2,
                corrected: 2
            }
        );
        // A result with corrections and no piece is counted too.
        assert_eq!(
            counts[&(other, source)],
            ResultCounts {
                corrected: 1,
                ..ResultCounts::default()
            }
        );
        assert!(reading.any_reviewed(setup, source));
        assert!(!reading.any_reviewed(other, source));
        assert_eq!(
            reading.counts_of(other, SourceId::new()),
            ResultCounts::default()
        );
    }
}
