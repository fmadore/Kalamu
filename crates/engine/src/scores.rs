//! A job's error rates against the researcher's review, document by document and over all of
//! them, and how far the set-ups of a comparison agree with each other; the error rates
//! themselves are [`crate::compare`]'s.
//!
//! A page's reference is the researcher's correction of it, or else a text they marked as
//! reviewed as it stood, in any of the job's set-ups. A comparison made from finished work
//! (#361) is scored first against the earlier job's reference, frozen when it was made
//! ([`crate::reference`]), its own review serving only what that reference does not cover.
//!
//! The set-ups of such a comparison may have cut one recording at different lengths (#642), so
//! what is compared is always the same part of the document, never two pieces of one number
//! ([`crate::cuts`]): a set-up that cut it otherwise is scored over the whole recording when the
//! reference covers all of it ([`against`]), and so is the agreement of two such set-ups.
//!
//! The same rates over all of a project's jobs, a row for each model, are [`by_model`]'s.

mod against;
mod by_model;

use kalamu_core::speakers::{rename_text, words_said};
use kalamu_core::{Job, JobId, PieceRef, Setup, SetupId, SourceId, Task, Timestamp};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::compare::{Tally, cer};
use crate::cuts::{part_of, reading_order, same_recording};
use crate::reference::{Frozen, MeasuredAgainst};
use crate::{Engine, EngineError};

pub(crate) use against::reviewed;
use against::{Against, read_whole};
pub use by_model::{
    AskedWith, ENOUGH_PAGES, ModelScore, ModelScores, OnSamePages, SamePages, TaskScores,
};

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
    /// The pages of the reference this set-up could not be scored on: a page of a frozen
    /// reference it did not read, or a part of a recording it cut otherwise, when the reference
    /// does not cover all of it. Absent when there is none, but in a comparison made from
    /// finished work.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub unscored_pages: Option<u32>,
    /// The recordings this set-up cut otherwise than the reference, scored over their whole
    /// text rather than part by part. Absent when there is none, but in a comparison made from
    /// finished work.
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
    /// The piece's number, from 0, in the first set-up that has it.
    pub index: u32,
    /// The part of the document it is: two set-ups may cut one recording otherwise.
    pub piece: PieceRef,
    /// Character error rate between each pair of set-ups that read this part, in set-up order:
    /// `(a, b, rate)`.
    pub agreement: Vec<(SetupId, SetupId, f64)>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ComparisonReport {
    pub scores: Vec<SetupScore>,
    /// The document's parts, in reading order.
    pub pages: Vec<PageComparison>,
    /// Character error rate between the whole texts of each pair of set-ups that cut the same
    /// recording otherwise, once both have read all of it: `(a, b, rate)`.
    pub whole: Vec<(SetupId, SetupId, f64)>,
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
    /// When the researcher last corrected it or marked it reviewed.
    pub(crate) checked_at: Option<Timestamp>,
    pub(crate) cost_usd: Option<f64>,
}

/// A text as it is scored and set against another: of a transcript, the words said alone
/// ([`words_said`]), so that a turn timed a second apart or a speaker named by the researcher is
/// no word misread, and a model that names no speaker is not marked down for it.
pub(crate) fn scored_text(task: Task, text: &str) -> String {
    match task {
        Task::AudioTranscription => words_said(text),
        _ => text.to_string(),
    }
}

/// The pieces with their texts as they are scored.
fn as_scored(task: Task, mut pieces: Vec<Scored>) -> Vec<Scored> {
    let texts = pieces
        .iter_mut()
        .flat_map(|p| [&mut p.ai_text, &mut p.corrected_text]);
    for text in texts.flatten() {
        *text = scored_text(task, text);
    }
    pieces
}

/// Extracted text, transcriptions, corrections and translations have a text to score, against
/// the researcher's own correction of it; analyses and tables of contents answer in fields, and
/// an imported transcript is no model's.
fn scored(job: &Job) -> bool {
    job.task.yields_text() && !job.is_imported()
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
        unscored_pages: (frozen || tally.unscored > 0).then_some(tally.unscored),
        whole_documents: (frozen || tally.whole_documents > 0).then_some(tally.whole_documents),
    }
}

/// A set-up's pieces of a document, in reading order.
fn of_setup(pieces: &[Scored], setup: SetupId) -> Vec<&Scored> {
    pieces.iter().filter(|p| p.setup_id == setup).collect()
}

/// How far each pair of set-ups differs on each part of the document that both read.
fn part_agreement(pieces: &[Scored]) -> Vec<PageComparison> {
    let mut out = Vec::new();
    for same in pieces.chunk_by(|a, b| part_of(&a.piece) == part_of(&b.piece)) {
        let Some(first) = same.first() else { continue };
        let mut agreement = Vec::new();
        for (i, a) in same.iter().enumerate() {
            for b in &same[i + 1..] {
                if let (Some(ta), Some(tb)) = (&a.ai_text, &b.ai_text) {
                    agreement.push((a.setup_id, b.setup_id, cer(tb, ta)));
                }
            }
        }
        out.push(PageComparison {
            index: first.index,
            piece: first.piece.clone(),
            agreement,
        });
    }
    out
}

/// How far each pair of set-ups that cut one recording otherwise differs over all of it, once
/// both have read it from end to end.
fn whole_agreement(job: &Job, pieces: &[Scored]) -> Vec<(SetupId, SetupId, f64)> {
    let cuts: Vec<(SetupId, Vec<&Scored>)> = job
        .setups
        .iter()
        .map(|s| (s.id, of_setup(pieces, s.id)))
        .collect();
    let parts =
        |own: &[&Scored]| -> Vec<PieceRef> { own.iter().map(|p| part_of(&p.piece)).collect() };
    let mut out = Vec::new();
    for (i, (a, one)) in cuts.iter().enumerate() {
        for (b, other) in &cuts[i + 1..] {
            let (cut, cut_otherwise) = (parts(one), parts(other));
            if cut == cut_otherwise || !same_recording(&cut, &cut_otherwise) {
                continue;
            }
            if let (Some(ta), Some(tb)) = (read_whole(one), read_whole(other)) {
                out.push((*a, *b, cer(&tb, &ta)));
            }
        }
    }
    out
}

impl Engine {
    /// Each piece of a source with the texts scoring reads, in reading order and then in set-up
    /// order. Lighter than the review's pieces: no preview, timings or original text.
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
                    checked_at: correction.map(|c| c.updated_at),
                    cost_usd: result.as_ref().and_then(|r| r.cost_usd),
                });
            }
        }
        let order = |id: SetupId| job.setups.iter().position(|s| s.id == id);
        out.sort_by_key(|p| (reading_order(&p.piece), order(p.setup_id)));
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
        let setups: Vec<SetupId> = job.setups.iter().map(|s| s.id).collect();
        let against = scored(job).then(|| Against::new(&setups, pieces, frozen));
        job.setups
            .iter()
            .map(|setup| {
                let own = of_setup(pieces, setup.id);
                let costs = own.iter().filter_map(|p| p.cost_usd);
                let cost = costs.reduce(|spent, cost| spent + cost);
                let tally = against.as_ref().map(|a| a.tally(&own));
                (tally.unwrap_or_default(), cost)
            })
            .collect()
    }

    /// Scores every set-up of a job on one source.
    ///
    /// A page counts as a reference when the researcher corrected it, or marked it as reviewed
    /// without changing it, in any set-up; that text is the reference for every set-up that read
    /// the same page, or the same minutes of a recording. A comparison made from finished work is
    /// scored first against its frozen reference.
    pub fn compare(
        &self,
        job_id: JobId,
        source_id: SourceId,
    ) -> Result<ComparisonReport, EngineError> {
        let job = self.store.job(job_id)?;
        let pieces = as_scored(job.task, self.scored_pieces(&job, source_id)?);
        let references = self.frozen_of(job_id)?;
        let frozen = references.by_source.get(&source_id);
        let scores = job
            .setups
            .iter()
            .zip(self.tally(&job, &pieces, frozen))
            .map(|(setup, (tally, cost))| score(&tally, setup, cost, !references.is_empty()))
            .collect();
        Ok(ComparisonReport {
            scores,
            pages: part_agreement(&pieces),
            whole: whole_agreement(&job, &pieces),
            against: self.measured_against(&references, Some(source_id))?,
        })
    }

    /// A job's error rates against the pages the researcher reviewed or corrected: for each
    /// document, and over all of them.
    pub fn job_scores(&self, job_id: JobId) -> Result<JobScores, EngineError> {
        let job = self.store.job(job_id)?;
        if !scored(&job) {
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
            let pieces = as_scored(job.task, self.scored_pieces(&job, source.id)?);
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
