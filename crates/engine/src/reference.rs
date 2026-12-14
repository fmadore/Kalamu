//! The reference a comparison made from finished work is scored against (#361): the earlier
//! job's corrected and reviewed pages, frozen when the comparison is made.
//!
//! The first time one job's researcher layer is read by another. It is read once, through the
//! same rule scoring follows within a job ([`crate::scores::reference_of`]: a page's correction
//! in any set-up, else a text marked reviewed as it stood, speakers named as the review names
//! them), and kept as #47's snapshots ([`kalamu_core::FrozenReference`]), never as a live link:
//! a correction made in the earlier job afterwards, or that job deleted, changes nothing of the
//! comparison's scores.

use std::collections::{BTreeSet, HashMap, HashSet};

use kalamu_core::provenance::ProvenanceReference;
use kalamu_core::snapshot::{PartText, build};
use kalamu_core::{
    FrozenReference, Job, JobId, PieceRef, SetupId, Snapshot, SourceFile, SourceId, Timestamp,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::scores::{Scored, reference_of};
use crate::{Engine, EngineError};

/// A document of a finished job that has a reference: what a comparison made from it can be
/// scored against.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReviewedSource {
    pub source_id: SourceId,
    pub file_name: String,
    /// Pages (or parts of a recording) corrected or marked reviewed, and of those, corrected.
    pub pages: u32,
    pub corrected_pages: u32,
    /// The document's pages in the job.
    pub of_pages: u32,
}

/// What a comparison made from finished work is measured against (#361): the earlier job's
/// corrected and reviewed pages, frozen when the comparison was made.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MeasuredAgainst {
    /// The earlier job the reference was taken from.
    pub job_id: JobId,
    /// Its name, or `None` once it has been deleted: the reference stays.
    pub job_name: Option<String>,
    /// When the reference was frozen.
    pub frozen_at: Timestamp,
    /// Pages (or parts of a recording) in the reference, the researcher's corrections among
    /// them, and the documents they are of.
    pub pages: u32,
    pub corrected_pages: u32,
    pub documents: u32,
}

/// One document's frozen reference as scoring reads it: each piece's text in reading order,
/// and whether every piece of the document is in it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Frozen {
    pub(crate) pieces: Vec<(PieceRef, String)>,
    pub(crate) whole: bool,
}

/// A job's frozen reference: every snapshot, and each document's as scoring reads it.
#[derive(Debug, Default)]
pub(crate) struct Frozens {
    pub(crate) all: Vec<FrozenReference>,
    pub(crate) by_source: HashMap<SourceId, Frozen>,
}

impl Frozens {
    pub(crate) fn is_empty(&self) -> bool {
        self.all.is_empty()
    }
}

/// One piece of a reference, as it is taken from the earlier job.
struct Part {
    setup_id: SetupId,
    piece: PieceRef,
    text: String,
    corrected: bool,
    reviewed: bool,
}

/// A comparison's reference before the comparison exists: each document's read from the
/// earlier job, or, when the earlier job is itself a comparison with a frozen reference there,
/// that reference carried on unchanged.
#[derive(Default)]
pub(crate) struct ReferencePlan {
    read: Vec<Planned>,
    carried: Vec<FrozenReference>,
}

/// A document's reference read from the earlier job.
struct Planned {
    source_id: SourceId,
    original_path: String,
    parts: Vec<Part>,
    /// The document's pieces that are no reference, numbered from 1.
    missing: Vec<u32>,
}

/// The pieces of a document that are a reference, in page order, and those that are not
/// (numbered from 1).
fn reference_parts(pieces: &[Scored]) -> (Vec<Part>, Vec<u32>) {
    let indices: BTreeSet<u32> = pieces.iter().map(|p| p.index).collect();
    let mut parts = Vec::new();
    let mut missing = Vec::new();
    for index in indices {
        match reference_of(pieces, index) {
            Some((from, text)) => parts.push(Part {
                setup_id: from.setup_id,
                piece: from.piece.clone(),
                text: text.to_string(),
                corrected: from.corrected_text.is_some(),
                reviewed: from.reviewed,
            }),
            None => missing.push(index + 1),
        }
    }
    (parts, missing)
}

/// Newly corrected or reviewed pieces of an earlier comparison whose frozen reference left those
/// 1-based piece numbers missing.
fn newly_reviewed(pieces: &[Scored], missing: &BTreeSet<u32>) -> (Vec<Part>, Vec<u32>) {
    let mut parts = Vec::new();
    let mut remaining = Vec::new();
    for &num in missing {
        let Some(index) = num.checked_sub(1) else {
            continue;
        };
        match reference_of(pieces, index) {
            Some((from, text)) => parts.push(Part {
                setup_id: from.setup_id,
                piece: from.piece.clone(),
                text: text.to_string(),
                corrected: from.corrected_text.is_some(),
                reviewed: from.reviewed,
            }),
            None => remaining.push(num),
        }
    }
    (parts, remaining)
}

/// Where a piece stands in its document, for a reference drawn from several set-ups: pages by
/// number and half, a recording's parts by their start.
fn reading_order(piece: &PieceRef) -> (u64, u64) {
    match piece {
        PieceRef::Page { number, half } => {
            let side = match half {
                None => 0,
                Some(kalamu_core::PageHalf::Left) => 1,
                Some(kalamu_core::PageHalf::Right) => 2,
            };
            (u64::from(*number), side)
        }
        PieceRef::Segment {
            start_ms, index, ..
        } => (*start_ms, u64::from(*index)),
        PieceRef::Passage { number } | PieceRef::Turns { number, .. } => (u64::from(*number), 0),
        PieceRef::Whole => (0, 0),
    }
}

impl Engine {
    /// The documents of a finished job that have a reference, with how many of their pages
    /// are one: what a comparison made from it is scored on, offered as its first choice of
    /// documents. Empty for a task whose results are not scored. A document the job is itself
    /// scored on against a frozen reference counts that one, as [`Self::reference_plan`]
    /// carries it on: a comparison made from a comparison is scored, though nothing was
    /// corrected in the comparison itself.
    pub fn reviewed_sources(&self, job_id: JobId) -> Result<Vec<ReviewedSource>, EngineError> {
        let job = self.store.job(job_id)?;
        if !job.task.yields_text() {
            return Ok(Vec::new());
        }
        let frozen = self.store.references(job_id)?;
        let mut out = Vec::new();
        for source in &job.sources {
            let carried: Vec<&FrozenReference> =
                frozen.iter().filter(|r| r.source_id == source.id).collect();
            if !carried.is_empty() {
                let parts = carried.iter().flat_map(|r| &r.snapshot.parts);
                let (mut pages, mut corrected_pages) = parts.fold((0u32, 0u32), |(n, c), p| {
                    (n + 1, c + u32::from(p.corrected))
                });
                let missing_nums: BTreeSet<u32> = carried
                    .iter()
                    .flat_map(|r| r.snapshot.missing.iter().copied())
                    .collect();
                let missing = if missing_nums.is_empty() {
                    0
                } else {
                    let pieces = self.scored_pieces(&job, source.id)?;
                    let (extra, remaining) = newly_reviewed(&pieces, &missing_nums);
                    pages += extra.len() as u32;
                    corrected_pages += extra.iter().filter(|p| p.corrected).count() as u32;
                    remaining.len() as u32
                };
                out.push(ReviewedSource {
                    source_id: source.id,
                    file_name: source.file_name.clone(),
                    pages,
                    corrected_pages,
                    of_pages: pages + missing,
                });
                continue;
            }
            let pieces = self.scored_pieces(&job, source.id)?;
            let (parts, missing) = reference_parts(&pieces);
            if parts.is_empty() {
                continue;
            }
            out.push(ReviewedSource {
                source_id: source.id,
                file_name: source.file_name.clone(),
                pages: parts.len() as u32,
                corrected_pages: parts.iter().filter(|p| p.corrected).count() as u32,
                of_pages: (parts.len() + missing.len()) as u32,
            });
        }
        Ok(out)
    }

    /// The reference of each of `sources` in the earlier job, read now; documents with none
    /// are left out. A document the earlier job is itself scored on against a frozen reference
    /// keeps that one, so a comparison made from a comparison measures against what the
    /// researcher first corrected.
    pub(crate) fn reference_plan(
        &self,
        earlier: &Job,
        sources: &[SourceFile],
    ) -> Result<ReferencePlan, EngineError> {
        if !earlier.task.yields_text() {
            return Ok(ReferencePlan::default());
        }
        let mut out = ReferencePlan::default();
        let frozen = self.store.references(earlier.id)?;
        for source in sources {
            let mut carried: Vec<FrozenReference> = frozen
                .iter()
                .filter(|r| r.source_id == source.id)
                .cloned()
                .collect();
            if !carried.is_empty() {
                let missing_nums: BTreeSet<u32> = carried
                    .iter()
                    .flat_map(|r| r.snapshot.missing.iter().copied())
                    .collect();
                if !missing_nums.is_empty() {
                    let pieces = self.scored_pieces(earlier, source.id)?;
                    let (extra, remaining) = newly_reviewed(&pieces, &missing_nums);
                    if !extra.is_empty() {
                        // Fresh snapshot ids so `INSERT OR IGNORE` writes the narrowed `missing`
                        // list without mutating the earlier comparison's stored snapshots.
                        for reference in &mut carried {
                            reference.snapshot.id = Snapshot::new_id();
                            reference.snapshot.missing = remaining.clone();
                        }
                        out.carried.extend(carried);
                        out.read.push(Planned {
                            source_id: source.id,
                            original_path: source.path.clone(),
                            parts: extra,
                            missing: remaining,
                        });
                        continue;
                    }
                }
                out.carried.extend(carried);
                continue;
            }
            let pieces = self.scored_pieces(earlier, source.id)?;
            let (parts, missing) = reference_parts(&pieces);
            if parts.is_empty() {
                continue;
            }
            out.read.push(Planned {
                source_id: source.id,
                original_path: source.path.clone(),
                parts,
                missing,
            });
        }
        Ok(out)
    }

    /// Keeps the reference read from `earlier` as the comparison `job`'s: for each document,
    /// one snapshot of the pieces taken from each of the earlier job's set-ups.
    pub(crate) fn keep_reference(
        &self,
        job: JobId,
        earlier: &Job,
        plan: ReferencePlan,
    ) -> Result<(), EngineError> {
        for carried in plan.carried {
            self.store.put_reference(&FrozenReference {
                job_id: job,
                ..carried
            })?;
        }
        let now = Timestamp::now();
        for document in plan.read {
            for setup in &earlier.setups {
                let parts: Vec<&Part> = document
                    .parts
                    .iter()
                    .filter(|p| p.setup_id == setup.id)
                    .collect();
                if parts.is_empty() {
                    continue;
                }
                let texts: Vec<PartText<'_>> = parts
                    .iter()
                    .map(|p| PartText {
                        piece: &p.piece,
                        text: &p.text,
                        reviewed: p.reviewed,
                        corrected: p.corrected,
                        failed: false,
                    })
                    .collect();
                let (text, spans) = build(&texts);
                let snapshot = Snapshot {
                    id: Snapshot::new_id(),
                    job_id: earlier.id,
                    setup_id: setup.id,
                    source_id: document.source_id,
                    task: earlier.task,
                    original_path: document.original_path.clone(),
                    sha256: kalamu_core::fingerprint::sha256_hex(text.as_bytes()),
                    parts: spans,
                    missing: document.missing.clone(),
                    created_at: now,
                    lines: Vec::new(),
                    turns: Vec::new(),
                    speaker_roles: Default::default(),
                    page_regions: Vec::new(),
                    original_source: None,
                };
                self.store.put_reference(&FrozenReference {
                    job_id: job,
                    source_id: document.source_id,
                    snapshot,
                    text,
                })?;
            }
        }
        Ok(())
    }

    /// A job's frozen reference, as scoring reads it; empty for a job with none.
    pub(crate) fn frozen_of(&self, job: JobId) -> Result<Frozens, EngineError> {
        let all = self.store.references(job)?;
        let mut by_source: HashMap<SourceId, Frozen> = HashMap::new();
        for reference in &all {
            let frozen = by_source.entry(reference.source_id).or_insert(Frozen {
                pieces: Vec::new(),
                whole: true,
            });
            frozen.whole &= reference.whole();
            frozen.pieces.extend(
                reference
                    .pieces()
                    .map(|(piece, text)| (piece.clone(), text.to_string())),
            );
        }
        for frozen in by_source.values_mut() {
            frozen.pieces.sort_by_key(|(piece, _)| reading_order(piece));
        }
        Ok(Frozens { all, by_source })
    }

    /// What a comparison's `provenance.json` says of the reference of one document; empty for
    /// any other job.
    pub(crate) fn reference_provenance(
        &self,
        job: JobId,
        source: SourceId,
    ) -> Result<Vec<ProvenanceReference>, EngineError> {
        Ok(self
            .store
            .references(job)?
            .iter()
            .filter(|r| r.source_id == source)
            .map(|r| ProvenanceReference::of(&r.snapshot))
            .collect())
    }

    /// What a comparison's scores are measured against, over every document or one; `None`
    /// for a job with no frozen reference, or a document the reference does not cover.
    pub(crate) fn measured_against(
        &self,
        references: &Frozens,
        only: Option<SourceId>,
    ) -> Result<Option<MeasuredAgainst>, EngineError> {
        let chosen: Vec<&kalamu_core::FrozenReference> = references
            .all
            .iter()
            .filter(|r| only.is_none_or(|id| r.source_id == id))
            .collect();
        let Some(first) = chosen.first() else {
            return Ok(None);
        };
        let job_id = first.snapshot.job_id;
        // A name looked up once: the earlier job may have been deleted since.
        let job_name = match self.store.job(job_id) {
            Ok(job) => Some(job.name),
            Err(kalamu_core::StoreError::NotFound) => None,
            Err(e) => return Err(e.into()),
        };
        let mut documents: HashSet<SourceId> = HashSet::new();
        let mut frozen_at = first.snapshot.created_at;
        let (mut pages, mut corrected_pages) = (0, 0);
        for r in &chosen {
            documents.insert(r.source_id);
            frozen_at = frozen_at.min(r.snapshot.created_at);
            pages += r.snapshot.parts.len() as u32;
            corrected_pages += r.snapshot.parts.iter().filter(|p| p.corrected).count() as u32;
        }
        Ok(Some(MeasuredAgainst {
            job_id,
            job_name,
            frozen_at,
            pages,
            corrected_pages,
            documents: documents.len() as u32,
        }))
    }
}
