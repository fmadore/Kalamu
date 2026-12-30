//! The reference a comparison made from finished work is scored against (#361): the earlier
//! job's corrected and reviewed pages, frozen when the comparison is made.
//!
//! The first time one job's researcher layer is read by another. It is read once, through the
//! same rule scoring follows within a job ([`crate::scores::reviewed`]: a page's correction
//! in any set-up, else a text marked reviewed as it stood, speakers named as the review names
//! them), and kept as #47's snapshots ([`kalamu_core::FrozenReference`]), never as a live link:
//! a correction made in the earlier job afterwards, or that job deleted, changes nothing of the
//! comparison's scores.
//!
//! Where the earlier job's set-ups cut a recording at different lengths ([`crate::cuts`]), its
//! reference is made of the parts of one cut, so that it never holds the same minutes twice.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use kalamu_core::provenance::ProvenanceReference;
use kalamu_core::snapshot::{PartText, build};
use kalamu_core::{
    FrozenReference, Job, JobId, PieceRef, Setup, SetupId, Snapshot, SourceFile, SourceId,
    Timestamp,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::cuts::{extent, part_of, reading_order};
use crate::scores::{Scored, reviewed, scored_text};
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
    /// The first of `from`, as a script reads it that knows of one job alone.
    pub job_id: JobId,
    pub job_name: Option<String>,
    pub frozen_at: Timestamp,
    /// Pages (or parts of a recording) in the reference, the researcher's corrections among
    /// them, and the documents they are of.
    pub pages: u32,
    pub corrected_pages: u32,
    pub documents: u32,
    /// Each job the reference was taken from, the first frozen first: one alone, but for a
    /// comparison made from a comparison whose own review had added to its reference.
    pub from: Vec<ReferenceFrom>,
}

/// What one job gave to a comparison's reference, as it stood on the day it was frozen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReferenceFrom {
    pub job_id: JobId,
    /// Its name, or `None` once it has been deleted: what it gave stays.
    pub job_name: Option<String>,
    pub frozen_at: Timestamp,
    pub pages: u32,
    pub corrected_pages: u32,
    pub documents: u32,
}

/// Snapshots of a reference counted together: their pages, those corrected and their documents.
#[derive(Default)]
struct Counted {
    pages: u32,
    corrected: u32,
    documents: HashSet<SourceId>,
}

impl Counted {
    fn add(&mut self, reference: &FrozenReference) {
        let parts = &reference.snapshot.parts;
        self.pages += parts.len() as u32;
        self.corrected += parts.iter().filter(|p| p.corrected).count() as u32;
        self.documents.insert(reference.source_id);
    }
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
    cut: Cut,
}

impl Planned {
    fn new(source: &SourceFile, cut: Cut) -> Self {
        Self {
            source_id: source.id,
            original_path: source.path.clone(),
            cut,
        }
    }
}

/// A document's reference as one of the job's set-ups cut it.
struct Cut {
    parts: Vec<Part>,
    /// The cut's pieces that are no reference, numbered from 1.
    missing: Vec<u32>,
}

impl Cut {
    fn corrected(&self) -> u32 {
        self.parts.iter().filter(|p| p.corrected).count() as u32
    }
}

/// The reviewed parts of a document that `kept` (a reference carried on, if any) does not hold,
/// as one of `setups` cut it: of those whose cut holds all of `kept`, the one with the most of
/// the document reviewed, the first when they are even. `None` when none of them holds it.
fn reviewed_cut(setups: &[Setup], pieces: &[Scored], kept: &[&PieceRef]) -> Option<Cut> {
    let kept: HashSet<PieceRef> = kept.iter().map(|p| part_of(p)).collect();
    let given: HashMap<PieceRef, (&Scored, &str)> = reviewed(pieces)
        .into_iter()
        .map(|(from, text)| (part_of(&from.piece), (from, text)))
        .collect();
    let mut most: Option<(u64, Cut)> = None;
    for setup in setups {
        let own = || pieces.iter().filter(|p| p.setup_id == setup.id);
        let held = own().filter(|p| kept.contains(&part_of(&p.piece)));
        if own().next().is_none() || held.count() < kept.len() {
            continue;
        }
        let mut cut = Cut {
            parts: Vec::new(),
            missing: Vec::new(),
        };
        let mut much = 0;
        for piece in own() {
            let part = part_of(&piece.piece);
            if kept.contains(&part) {
                continue;
            }
            match given.get(&part) {
                Some((from, text)) => {
                    much += extent(&part);
                    cut.parts.push(Part {
                        setup_id: from.setup_id,
                        piece: from.piece.clone(),
                        text: (*text).to_string(),
                        corrected: from.corrected_text.is_some(),
                        reviewed: from.reviewed,
                    });
                }
                None => cut.missing.push(piece.index + 1),
            }
        }
        if most.as_ref().is_none_or(|(so_far, _)| much > *so_far) {
            most = Some((much, cut));
        }
    }
    most.map(|(_, cut)| cut)
}

/// The numbers of the pieces that a document's frozen reference leaves out.
fn missing_of<'a>(references: impl IntoIterator<Item = &'a FrozenReference>) -> Vec<u32> {
    let numbers = references.into_iter().flat_map(|r| &r.snapshot.missing);
    let numbers: BTreeSet<u32> = numbers.copied().collect();
    numbers.into_iter().collect()
}

/// The parts a document's frozen reference holds, from each of its snapshots.
fn held<'a>(references: impl IntoIterator<Item = &'a FrozenReference>) -> Vec<&'a PieceRef> {
    let parts = references.into_iter().flat_map(|r| &r.snapshot.parts);
    parts.map(|p| &p.piece).collect()
}

/// A job's frozen references by the document each is of, each document's in the order listed.
pub(crate) fn by_source(
    references: Vec<FrozenReference>,
) -> HashMap<SourceId, Vec<FrozenReference>> {
    let mut of: HashMap<SourceId, Vec<FrozenReference>> = HashMap::new();
    for reference in references {
        of.entry(reference.source_id).or_default().push(reference);
    }
    of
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
        let frozen = by_source(self.store.references(job_id)?);
        let mut out = Vec::new();
        for source in &job.sources {
            if let Some(carried) = frozen.get(&source.id) {
                let parts = carried.iter().flat_map(|r| &r.snapshot.parts);
                let (mut pages, mut corrected_pages) = parts.fold((0u32, 0u32), |(n, c), p| {
                    (n + 1, c + u32::from(p.corrected))
                });
                let mut missing = missing_of(carried);
                if !missing.is_empty() {
                    let pieces = self.scored_pieces(&job, source.id)?;
                    let kept = held(carried);
                    if let Some(since) = reviewed_cut(&job.setups, &pieces, &kept) {
                        pages += since.parts.len() as u32;
                        corrected_pages += since.corrected();
                        missing = since.missing;
                    }
                }
                out.push(ReviewedSource {
                    source_id: source.id,
                    file_name: source.file_name.clone(),
                    pages,
                    corrected_pages,
                    of_pages: pages + missing.len() as u32,
                });
                continue;
            }
            let pieces = self.scored_pieces(&job, source.id)?;
            let Some(cut) = reviewed_cut(&job.setups, &pieces, &[]) else {
                continue;
            };
            if cut.parts.is_empty() {
                continue;
            }
            out.push(ReviewedSource {
                source_id: source.id,
                file_name: source.file_name.clone(),
                pages: cut.parts.len() as u32,
                corrected_pages: cut.corrected(),
                of_pages: (cut.parts.len() + cut.missing.len()) as u32,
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
        let mut frozen = by_source(self.store.references(earlier.id)?);
        for source in sources {
            if let Some(mut carried) = frozen.remove(&source.id) {
                // What the earlier comparison's own review has given since the reference was
                // frozen, on the parts that one leaves out.
                let since = if missing_of(&carried).is_empty() {
                    None
                } else {
                    let pieces = self.scored_pieces(earlier, source.id)?;
                    reviewed_cut(&earlier.setups, &pieces, &held(&carried))
                };
                if let Some(since) = since.filter(|cut| !cut.parts.is_empty()) {
                    // Fresh snapshot ids so `INSERT OR IGNORE` writes the narrowed `missing`
                    // list without mutating the earlier comparison's stored snapshots.
                    for reference in &mut carried {
                        reference.snapshot.id = Snapshot::new_id();
                        reference.snapshot.missing = since.missing.clone();
                    }
                    out.read.push(Planned::new(source, since));
                }
                out.carried.extend(carried);
                continue;
            }
            let pieces = self.scored_pieces(earlier, source.id)?;
            let cut = reviewed_cut(&earlier.setups, &pieces, &[]);
            if let Some(cut) = cut.filter(|cut| !cut.parts.is_empty()) {
                out.read.push(Planned::new(source, cut));
            }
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
                    .cut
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
                    missing: document.cut.missing.clone(),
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
            let task = reference.snapshot.task;
            frozen.pieces.extend(
                reference
                    .pieces()
                    .map(|(piece, text)| (piece.clone(), scored_text(task, text))),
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
        let chosen = references
            .all
            .iter()
            .filter(|r| only.is_none_or(|id| r.source_id == id));
        let mut total = Counted::default();
        // A reference carried on keeps the job it was first read from and the day it was frozen.
        let mut by_job: BTreeMap<(Timestamp, JobId), Counted> = BTreeMap::new();
        for reference in chosen {
            let Snapshot {
                created_at, job_id, ..
            } = reference.snapshot;
            total.add(reference);
            by_job
                .entry((created_at, job_id))
                .or_default()
                .add(reference);
        }
        let mut from = Vec::new();
        for ((frozen_at, job_id), counted) in by_job {
            from.push(ReferenceFrom {
                job_id,
                job_name: self.name_if_kept(job_id)?,
                frozen_at,
                pages: counted.pages,
                corrected_pages: counted.corrected,
                documents: counted.documents.len() as u32,
            });
        }
        Ok(from.first().cloned().map(|first| MeasuredAgainst {
            job_id: first.job_id,
            job_name: first.job_name,
            frozen_at: first.frozen_at,
            pages: total.pages,
            corrected_pages: total.corrected,
            documents: total.documents.len() as u32,
            from,
        }))
    }

    /// A job's name, or `None` once it has been deleted.
    fn name_if_kept(&self, job: JobId) -> Result<Option<String>, EngineError> {
        match self.store.job(job) {
            Ok(job) => Ok(Some(job.name)),
            Err(kalamu_core::StoreError::NotFound) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }
}
