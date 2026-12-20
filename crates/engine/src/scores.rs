//! A job's error rates against the researcher's review, document by document and over all of
//! them, and how far the set-ups of a comparison agree with each other; the error rates
//! themselves are [`crate::compare`]'s.
//!
//! A page's reference is the researcher's correction of it, or else a text they marked as
//! reviewed as it stood, in any of the job's set-ups. A comparison made from finished work
//! (#361) is scored first against the earlier job's reference, frozen when it was made
//! ([`crate::reference`]): its own corrections serve only the pages that reference does not
//! cover, so a page marked reviewed there, where the copied set-up shows the model's raw text,
//! never replaces what the researcher corrected in the earlier job. Pieces are matched to the
//! frozen reference by what they are ([`PieceRef`]); a set-up that cut a document otherwise is
//! scored over the whole document when the reference covers all of it.

use std::collections::{BTreeSet, HashSet};

use kalamu_core::speakers::rename_text;
use kalamu_core::{Job, JobId, PieceRef, Setup, SetupId, SourceId, Task};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::compare::{Tally, cer};
use crate::reference::{Frozen, MeasuredAgainst};
use crate::{Engine, EngineError};

/// How one set-up reads against the researcher's reference.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SetupScore {
    pub setup_id: SetupId,
    pub label: String,
    /// Character error rate over every scored page: edits divided by the reference's characters,
    /// runs of white space counting as one space. `None` when no page has a reference.
    pub cer: Option<f64>,
    /// Word error rate, likewise over words.
    pub wer: Option<f64>,
    /// Pages (or parts of a recording) with a reference that were scored.
    pub scored_pages: u32,
    pub cost_usd: Option<f64>,
    /// For a comparison made from finished work: the pages of the frozen reference this set-up
    /// could not be scored on (not read, or cut otherwise in a document the reference does not
    /// cover whole). Absent for any other job.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub unscored_pages: Option<u32>,
    /// For a comparison made from finished work: the documents this set-up cut otherwise than
    /// the reference, scored over their whole text rather than page by page. Absent for any
    /// other job.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub whole_documents: Option<u32>,
}

/// A document's scores, one per set-up.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SourceScores {
    pub source_id: SourceId,
    pub scores: Vec<SetupScore>,
}

/// A job's error rates against the pages the researcher reviewed or corrected.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JobScores {
    /// Over every document, one per set-up, in set-up order. Empty for tasks that are not
    /// scored (analyses, tables of contents).
    pub total: Vec<SetupScore>,
    /// The documents with at least one reference.
    pub sources: Vec<SourceScores>,
    /// For a comparison made from finished work, the reference its scores are measured
    /// against; absent for any other job, scored against its own review.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub against: Option<MeasuredAgainst>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PageComparison {
    pub index: u32,
    /// Character error rate between each pair of set-ups, in set-up order: `(a, b, rate)`.
    pub agreement: Vec<(SetupId, SetupId, f64)>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ComparisonReport {
    pub scores: Vec<SetupScore>,
    pub pages: Vec<PageComparison>,
    /// For a comparison made from finished work, this document's frozen reference; absent
    /// otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub against: Option<MeasuredAgainst>,
}

/// What scoring needs of one piece.
pub(crate) struct Scored {
    pub(crate) setup_id: SetupId,
    pub(crate) index: u32,
    pub(crate) piece: PieceRef,
    pub(crate) ai_text: Option<String>,
    pub(crate) corrected_text: Option<String>,
    pub(crate) reviewed: bool,
    pub(crate) cost_usd: Option<f64>,
}

/// The piece whose text is a page's reference, and that text: the researcher's correction, or
/// else a model's own text that they marked as reviewed without changing it. Pieces are in
/// set-up order, so with several the first set-up's wins.
pub(crate) fn reference_of(pieces: &[Scored], index: u32) -> Option<(&Scored, &str)> {
    let here = || pieces.iter().filter(move |p| p.index == index);
    here()
        .find_map(|p| p.corrected_text.as_deref().map(|t| (p, t)))
        .or_else(|| {
            here()
                .filter(|p| p.reviewed)
                .find_map(|p| p.ai_text.as_deref().map(|t| (p, t)))
        })
}

fn reference(pieces: &[Scored], index: u32) -> Option<&str> {
    reference_of(pieces, index).map(|(_, text)| text)
}

/// Extracted text, transcriptions, corrections and translations have a text to score, against
/// the researcher's own correction of it; analyses and tables of contents answer in fields.
fn scored(task: Task) -> bool {
    task.yields_text()
}

fn score(tally: &Tally, setup: &Setup, cost_usd: Option<f64>, frozen: bool) -> SetupScore {
    let scored = tally.pages > 0;
    SetupScore {
        setup_id: setup.id,
        label: setup.label.clone(),
        cer: scored.then(|| tally.cer()),
        wer: scored.then(|| tally.wer()),
        scored_pages: tally.pages,
        cost_usd,
        unscored_pages: frozen.then_some(tally.unscored),
        whole_documents: frozen.then_some(tally.whole_documents),
    }
}

/// One set-up's pieces of a document scored against its frozen reference: page by page where
/// every piece of the reference is one of the set-up's, over the whole document where they do
/// not and the reference covers all of it; otherwise not at all. Returns the pieces of the
/// set-up the reference covered, which the job's own review does not score again.
fn against_frozen<'p>(
    tally: &mut Tally,
    own: &[&'p Scored],
    frozen: &Frozen,
) -> HashSet<&'p PieceRef> {
    let mut covered = HashSet::new();
    let lines_up = frozen
        .pieces
        .iter()
        .all(|(piece, _)| own.iter().any(|p| &p.piece == piece));
    if lines_up {
        for (piece, reference) in &frozen.pieces {
            let Some(p) = own.iter().find(|p| &p.piece == piece) else {
                continue;
            };
            covered.insert(&p.piece);
            match &p.ai_text {
                Some(ai) => tally.add(ai, reference),
                None => tally.unscored += 1,
            }
        }
        return covered;
    }
    let pages = frozen.pieces.len() as u32;
    // Read whole by this set-up, every piece of it, and a reference of every page: the two
    // texts compared from end to end.
    let read: Option<Vec<&str>> = own.iter().map(|p| p.ai_text.as_deref()).collect();
    match read {
        Some(read) if frozen.whole && !read.is_empty() => {
            let reference: Vec<&str> = frozen.pieces.iter().map(|(_, t)| t.as_str()).collect();
            tally.add_pages(&read.join("\n"), &reference.join("\n"), pages);
            tally.whole_documents += 1;
            covered.extend(own.iter().map(|p| &p.piece));
        }
        _ => tally.unscored += pages,
    }
    covered
}

impl Engine {
    /// Each piece of a source with the texts scoring reads, in page and set-up order. Lighter
    /// than the review's pieces: no preview, timings or original text.
    pub(crate) fn scored_pieces(
        &self,
        job: &Job,
        source_id: SourceId,
    ) -> Result<Vec<Scored>, EngineError> {
        let mut out = Vec::new();
        // Only this source's rows, set-up by set-up: scoring every source of a large job reads
        // each row once.
        for setup in &job.setups {
            let corrections = kalamu_core::CorrectionIndex::new(
                self.store.source_corrections(job.id, setup.id, source_id)?,
            );
            let speakers = kalamu_core::SpeakerIndex::new(
                self.store
                    .source_speaker_names(job.id, setup.id, source_id)?,
            );
            // As the review shows them: with the researcher's names for the speakers.
            let speaker_names = speakers.of(setup.id, source_id);
            for state in self.store.source_pieces(job.id, setup.id, source_id)? {
                let result = self.store.finished_result(&state)?;
                let correction = corrections.of(&state);
                out.push(Scored {
                    setup_id: state.setup_id,
                    index: state.index,
                    piece: state.piece.clone(),
                    ai_text: result
                        .as_ref()
                        .map(|r| rename_text(&r.output.text, speaker_names)),
                    corrected_text: correction
                        .and_then(|c| c.text.as_deref())
                        .map(|t| rename_text(t, speaker_names)),
                    reviewed: correction.is_some_and(|c| c.reviewed),
                    cost_usd: result.as_ref().and_then(|r| r.cost_usd),
                });
            }
        }
        let order = |id: SetupId| job.setups.iter().position(|s| s.id == id);
        out.sort_by_key(|p| (p.index, order(p.setup_id)));
        Ok(out)
    }

    /// Each set-up's tally and cost on one source, against its frozen reference when it has
    /// one, and the job's own review on the pages that reference does not cover.
    fn tally(
        &self,
        job: &Job,
        pieces: &[Scored],
        frozen: Option<&Frozen>,
    ) -> Vec<(Tally, Option<f64>)> {
        job.setups
            .iter()
            .map(|setup| {
                let mut tally = Tally::default();
                let mut cost: Option<f64> = None;
                let own: Vec<&Scored> = pieces.iter().filter(|p| p.setup_id == setup.id).collect();
                for piece in &own {
                    if let Some(c) = piece.cost_usd {
                        cost = Some(cost.unwrap_or(0.0) + c);
                    }
                }
                if !scored(job.task) {
                    return (tally, cost);
                }
                let covered = match frozen {
                    Some(frozen) => against_frozen(&mut tally, &own, frozen),
                    None => HashSet::new(),
                };
                for piece in own.iter().filter(|p| !covered.contains(&p.piece)) {
                    if let (Some(reference), Some(ai)) =
                        (reference(pieces, piece.index), &piece.ai_text)
                    {
                        tally.add(ai, reference);
                    }
                }
                (tally, cost)
            })
            .collect()
    }

    /// Scores every set-up of a job on one source.
    ///
    /// A page counts as a reference when the researcher corrected it, or marked it as reviewed
    /// without changing it, in any set-up; that text is the reference for every set-up on the
    /// page. A comparison made from finished work is scored first against its frozen reference.
    pub fn compare(
        &self,
        job_id: JobId,
        source_id: SourceId,
    ) -> Result<ComparisonReport, EngineError> {
        let job = self.store.job(job_id)?;
        let pieces = self.scored_pieces(&job, source_id)?;
        let references = self.frozen_of(job_id)?;
        let frozen = references.by_source.get(&source_id);
        let indices: BTreeSet<u32> = pieces.iter().map(|p| p.index).collect();
        let text_of = |setup: SetupId, index: u32| -> Option<&Scored> {
            pieces
                .iter()
                .find(|p| p.setup_id == setup && p.index == index)
        };

        let scores = job
            .setups
            .iter()
            .zip(self.tally(&job, &pieces, frozen))
            .map(|(setup, (tally, cost))| score(&tally, setup, cost, !references.is_empty()))
            .collect();

        let mut pages = Vec::new();
        for &index in &indices {
            let mut agreement = Vec::new();
            for (i, a) in job.setups.iter().enumerate() {
                for b in job.setups.iter().skip(i + 1) {
                    let (Some(ta), Some(tb)) = (
                        text_of(a.id, index).and_then(|v| v.ai_text.as_deref()),
                        text_of(b.id, index).and_then(|v| v.ai_text.as_deref()),
                    ) else {
                        continue;
                    };
                    agreement.push((a.id, b.id, cer(tb, ta)));
                }
            }
            pages.push(PageComparison { index, agreement });
        }
        Ok(ComparisonReport {
            scores,
            pages,
            against: self.measured_against(&references, Some(source_id))?,
        })
    }

    /// A job's error rates against the pages the researcher reviewed or corrected: for each
    /// document, and over all of them.
    pub fn job_scores(&self, job_id: JobId) -> Result<JobScores, EngineError> {
        let job = self.store.job(job_id)?;
        if !scored(job.task) {
            return Ok(JobScores {
                total: Vec::new(),
                sources: Vec::new(),
                against: None,
            });
        }
        let references = self.frozen_of(job_id)?;
        let frozen_job = !references.is_empty();
        let mut totals = vec![(Tally::default(), None::<f64>); job.setups.len()];
        let mut sources = Vec::new();
        for source in &job.sources {
            let pieces = self.scored_pieces(&job, source.id)?;
            let frozen = references.by_source.get(&source.id);
            let tallies = self.tally(&job, &pieces, frozen);
            for ((total, total_cost), (tally, cost)) in totals.iter_mut().zip(&tallies) {
                total.merge(tally);
                if let Some(c) = cost {
                    *total_cost = Some(total_cost.unwrap_or(0.0) + c);
                }
            }
            if frozen.is_some() || tallies.iter().any(|(t, _)| t.pages > 0) {
                sources.push(SourceScores {
                    source_id: source.id,
                    scores: job
                        .setups
                        .iter()
                        .zip(&tallies)
                        .map(|(setup, (tally, cost))| score(tally, setup, *cost, frozen_job))
                        .collect(),
                });
            }
        }
        let total = job
            .setups
            .iter()
            .zip(&totals)
            .map(|(setup, (tally, cost))| score(tally, setup, *cost, frozen_job))
            .collect();
        Ok(JobScores {
            total,
            sources,
            against: self.measured_against(&references, None)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piece(
        setup: SetupId,
        index: u32,
        ai: &str,
        corrected: Option<&str>,
        reviewed: bool,
    ) -> Scored {
        Scored {
            setup_id: setup,
            index,
            piece: PieceRef::page(index + 1),
            ai_text: Some(ai.into()),
            corrected_text: corrected.map(Into::into),
            reviewed,
            cost_usd: None,
        }
    }

    #[test]
    fn a_page_reviewed_as_it_stands_is_its_own_reference() {
        let setup = SetupId::new();
        let pieces = [
            piece(setup, 0, "Ségou", None, true),
            piece(setup, 1, "Bamak0", Some("Bamako"), true),
            piece(setup, 2, "Kayes", None, false),
        ];
        assert_eq!(reference(&pieces, 0), Some("Ségou"));
        assert_eq!(reference(&pieces, 1), Some("Bamako"));
        assert_eq!(reference(&pieces, 2), None, "not reviewed: no reference");
    }

    #[test]
    fn a_correction_wins_over_a_text_reviewed_as_it_stands() {
        let (a, b) = (SetupId::new(), SetupId::new());
        let pieces = [
            piece(a, 0, "Ségou", None, true),
            piece(b, 0, "Segou", Some("Ségou-ville"), false),
        ];
        assert_eq!(reference(&pieces, 0), Some("Ségou-ville"));
        let (from, _) = reference_of(&pieces, 0).unwrap_or_else(|| panic!("a reference"));
        assert_eq!(from.setup_id, b, "the set-up it was corrected in");
    }

    fn frozen(pieces: &[(PieceRef, &str)], whole: bool) -> Frozen {
        Frozen {
            pieces: pieces
                .iter()
                .map(|(p, t)| (p.clone(), (*t).to_string()))
                .collect(),
            whole,
        }
    }

    #[test]
    fn pieces_cut_otherwise_are_scored_over_the_whole_document_only_when_it_is_all_reference() {
        let setup = SetupId::new();
        // The reference's two segments; the new set-up cut the recording in one.
        let at = |start_ms, end_ms| PieceRef::Segment {
            index: 0,
            start_ms,
            end_ms,
        };
        let reference = [
            (at(0, 30_000), "قال الإمام"),
            (at(30_000, 60_000), "السلام عليكم"),
        ];
        let own = [Scored {
            piece: at(0, 60_000),
            ..piece(setup, 0, "قال الإمام السلام عليكم", None, false)
        }];
        let own: Vec<&Scored> = own.iter().collect();
        let mut tally = Tally::default();
        let covered = against_frozen(&mut tally, &own, &frozen(&reference, true));
        assert_eq!(
            (tally.pages, tally.whole_documents, tally.unscored),
            (2, 1, 0)
        );
        assert_eq!(
            tally.char_edits, 0,
            "a line break between pieces is no error"
        );
        assert_eq!(covered.len(), 1);

        // A reference of part of the document only: nothing can be lined up.
        let mut tally = Tally::default();
        against_frozen(&mut tally, &own, &frozen(&reference, false));
        assert_eq!(
            (tally.pages, tally.whole_documents, tally.unscored),
            (0, 0, 2)
        );
    }
}
