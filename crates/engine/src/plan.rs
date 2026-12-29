//! Planning a source's work: the pieces it is cut into for the job's task, and each piece ×
//! set-up recorded in the store before anything is sent, so totals and the resume screen are
//! right at once and a piece already answered under the same key is not sent again.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use kalamu_core::identity::root_of;
use kalamu_core::{
    CacheKey, Job, PieceRef, PieceState, PieceStatus, ProgressEvent, Setup, SetupId, SourceFile,
    SourceId, Task, Timestamp,
};
use kalamu_media::OpenSource;

use crate::aligned::Lines;
use crate::failure::Failure;
use crate::placed::PlacedPages;
use crate::{Engine, EngineError};

/// The pieces a job has recorded, by set-up, source and index.
pub(crate) type Existing = HashMap<(SetupId, SourceId, u32), PieceState>;

/// A piece still to read for one set-up, recorded as pending, with the key its answer is
/// stored under. The set-up is the run's one copy: a piece never copies its prompt or schema.
pub(crate) type Work = (Arc<Setup>, PieceState, CacheKey);

/// A source's planned pieces: shared by every set-up for documents and fresh jobs, or per
/// set-up when an audio comparison preserves an earlier set-up's cached segment cuts beside a
/// new set-up cut at its own length.
#[derive(Debug, Clone)]
pub(crate) enum SourcePlan {
    Shared(Vec<PieceRef>),
    /// A text's passages, cut otherwise than an earlier version cut them.
    CutAnew(Vec<PieceRef>),
    PerSetup(HashMap<SetupId, Vec<PieceRef>>),
}

impl SourcePlan {
    pub(crate) fn for_setup(&self, setup: SetupId) -> &[PieceRef] {
        match self {
            Self::Shared(pieces) | Self::CutAnew(pieces) => pieces,
            Self::PerSetup(by_setup) => by_setup.get(&setup).map_or(&[], Vec::as_slice),
        }
    }

    /// What the pieces' keys say of how they were cut: a passage's holds its number, not its
    /// words, so another cut without it would be given the earlier passages' answers.
    fn fix(&self) -> Option<String> {
        matches!(self, Self::CutAnew(_)).then(|| "cut_at_paragraphs".to_string())
    }

    pub(crate) fn piece_count(&self) -> usize {
        match self {
            Self::Shared(pieces) | Self::CutAnew(pieces) => pieces.len(),
            Self::PerSetup(by_setup) => by_setup.values().map(Vec::len).max().unwrap_or(0),
        }
    }

    /// Copies the pieces for `setup`, adding `PieceRef::Whole` when `Task::Contents` needs its
    /// combining step.
    fn with_contents(mut self, task: Task) -> Self {
        if task != Task::Contents {
            return self;
        }
        match &mut self {
            Self::Shared(pieces) | Self::CutAnew(pieces) => {
                if pieces.last() != Some(&PieceRef::Whole) {
                    pieces.push(PieceRef::Whole);
                }
            }
            Self::PerSetup(by_setup) => {
                for pieces in by_setup.values_mut() {
                    if pieces.last() != Some(&PieceRef::Whole) {
                        pieces.push(PieceRef::Whole);
                    }
                }
            }
        }
        self
    }
}

/// A job's set-ups as a run shares them: copied once, then counted by every piece's work.
pub(crate) fn shared_setups(job: &Job) -> Vec<Arc<Setup>> {
    job.setups.iter().cloned().map(Arc::new).collect()
}

impl Engine {
    /// The pieces a source is cut into for the job's task, of the pages chosen in it alone when
    /// some were. An error is the source's own (a correction or a translation of a file with no
    /// text, a file that has none of the pages chosen), reported and skipped by the caller.
    /// A translation of a transcript's timed `lines` reads them in passages of whole lines.
    pub(crate) async fn plan(
        &self,
        job: &Job,
        source: &SourceFile,
        opened: &Arc<OpenSource>,
        existing: &Existing,
        lines: Option<&Lines>,
        placed: Option<&PlacedPages>,
    ) -> Result<Result<SourcePlan, Failure>, EngineError> {
        let pages = job.settings.pages_read(source);
        let plan = if let Some(lines) = lines {
            // Timed lines are tried on their first passages: New job spreads a sample only
            // through a document's pages.
            SourcePlan::Shared(lines.pieces(job.settings.sample_pages))
        } else if let Some(placed) = placed {
            // A correction of a frozen extraction reads its pages one by one (#262), so each
            // corrected page maps back to its frozen regions and original scan page.
            SourcePlan::Shared(placed.pieces(&pages))
        } else if job.task == Task::Analysis && !reads_in_pages(job, source) {
            // An analysis reads the whole document at once; records read a text file whole too,
            // but for a bibliography's.
            SourcePlan::Shared(vec![PieceRef::Whole])
        } else if job.task.rewrites_text()
            || (job.task == Task::Analysis && source.kind == kalamu_core::InputKind::Text)
        {
            // A correction or a translation reads the text there is: a PDF's pages, a text
            // file's passages; so does what reads a text's bibliography.
            let (opened, pages) = (opened.clone(), pages.clone());
            let planned = tokio::task::spawn_blocking(move || {
                Ok::<_, kalamu_media::MediaError>((opened.text_pieces(pages)?, opened.cut_anew()?))
            })
            .await
            .map_err(|e| EngineError::Output(e.to_string()))?;
            match planned {
                Ok((pieces, false)) => SourcePlan::Shared(pieces),
                Ok((pieces, true)) => SourcePlan::CutAnew(pieces),
                Err(e) => return Ok(Err(Failure::media(&e, source))),
            }
        } else if source.kind == kalamu_core::InputKind::Audio
            || (source.kind == kalamu_core::InputKind::Video && job.task != Task::QuickDecision)
        {
            // A recording resumed or compared keeps each set-up's stored segments so cached
            // answers are never invalidated when a new set-up uses a different piece length.
            let mut by_setup: HashMap<SetupId, Vec<PieceRef>> = HashMap::new();
            let mut by_length: HashMap<u64, Vec<PieceRef>> = HashMap::new();
            for setup in &job.setups {
                let stored = stored_pieces_for(existing, setup.id, source);
                if !stored.is_empty() {
                    let length = self.setup_piece_length(job.task, setup);
                    by_length.entry(length).or_insert_with(|| stored.clone());
                    by_setup.insert(setup.id, stored);
                }
            }
            if by_setup.is_empty() {
                // Fresh job: plan once at the length shared by every set-up.
                let (opened, split, length) =
                    (opened.clone(), source.split_spreads, self.piece_length(job));
                let planned =
                    tokio::task::spawn_blocking(move || opened.try_pieces(split, pages, length))
                        .await
                        .map_err(|e| EngineError::Output(e.to_string()))?;
                match planned {
                    Ok(pieces) => SourcePlan::Shared(pieces),
                    Err(e) => return Ok(Err(Failure::media(&e, source))),
                }
            } else {
                for setup in &job.setups {
                    if by_setup.contains_key(&setup.id) {
                        continue;
                    }
                    let length = self.setup_piece_length(job.task, setup);
                    let pieces = if let Some(reused) = by_length.get(&length) {
                        reused.clone()
                    } else {
                        let (opened, split, pages) =
                            (opened.clone(), source.split_spreads, pages.clone());
                        let planned = tokio::task::spawn_blocking(move || {
                            opened.try_pieces(split, pages, length)
                        })
                        .await
                        .map_err(|e| EngineError::Output(e.to_string()))?;
                        let pieces = match planned {
                            Ok(pieces) => pieces,
                            Err(e) => return Ok(Err(Failure::media(&e, source))),
                        };
                        by_length.insert(length, pieces.clone());
                        pieces
                    };
                    by_setup.insert(setup.id, pieces);
                }
                SourcePlan::PerSetup(by_setup)
            }
        } else {
            let (opened, split, length) =
                (opened.clone(), source.split_spreads, self.piece_length(job));
            // Fails only when stopped, which the caller reads from the job's control.
            let planned =
                tokio::task::spawn_blocking(move || opened.try_pieces(split, pages, length))
                    .await
                    .map_err(|e| EngineError::Output(e.to_string()))?;
            match planned {
                Ok(pieces) => SourcePlan::Shared(pieces),
                Err(e) => return Ok(Err(Failure::media(&e, source))),
            }
        };
        // Pages chosen that the file does not have, whose number was not known then: said, and
        // never taken for a document with nothing to read.
        if !source.chosen_pages.is_empty() && plan.piece_count() == 0 {
            let pages = kalamu_core::page_ranges::written(&source.chosen_pages);
            let none = kalamu_media::MediaError::NoSuchPage(pages);
            return Ok(Err(Failure::media(&none, source)));
        }
        Ok(Ok(plan.with_contents(job.task)))
    }

    /// Records every piece × set-up of a source, all at once, and returns those still to read:
    /// a piece finished under the same key is skipped, one in a batch the provider still holds
    /// is left to be collected.
    #[cfg(test)]
    pub(crate) fn record_pieces(
        &self,
        job: &Job,
        source: &SourceFile,
        pieces: &[PieceRef],
        existing: &Existing,
        lines: Option<&Lines>,
    ) -> Result<Vec<Work>, EngineError> {
        let plan = SourcePlan::Shared(pieces.to_vec());
        let setups = shared_setups(job);
        self.record_pieces_quoting(
            job, &setups, source, &plan, existing, lines, None, None, None,
        )
    }

    /// [`Engine::record_pieces`], with the text a cited analysis quotes and any frozen
    /// extraction pages a correction reads. `setups` are the job's, shared by the run
    /// ([`shared_setups`]).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn record_pieces_quoting(
        &self,
        job: &Job,
        setups: &[Arc<Setup>],
        source: &SourceFile,
        plan: &SourcePlan,
        existing: &Existing,
        lines: Option<&Lines>,
        quotable: Option<&crate::cited::Quotable>,
        placed: Option<&PlacedPages>,
        glossed: Option<&crate::glossary::Glossed>,
    ) -> Result<Vec<Work>, EngineError> {
        let mut work = Vec::new();
        // Written together, so a close part-way never leaves a recording's plan recorded in
        // part, which a resume would take for the whole plan.
        let mut rows = Vec::new();
        for setup in setups {
            let pieces = plan.for_setup(setup.id);
            // Pages read several at a time are answered in another context than alone: their
            // keys say so, and an answer read one way is never reused for the other.
            let mut fixes = crate::output::preprocessing(source, self.sends_text(job, setup));
            fixes.extend(plan.fix());
            if let Some(side) = self.image_max_side(&setup.provider, &setup.model) {
                fixes.push(format!("image_max_side:{side}"));
            }
            let together = self.pages_per_call(job, source, setup);
            if together > 1 {
                fixes.push(format!("pages_per_call:{together}"));
            }
            // Timed lines are sent and answered otherwise than the same text read in passages,
            // and other lines behind the same text would be answered otherwise again.
            if let Some(lines) = lines {
                fixes.push(lines.fix().to_string());
            }
            // Frozen extraction pages read page by page, line-by-line layout correction, and
            // vision-assisted *with the page* correction each get distinct cache keys (#262).
            if let Some(placed) = placed {
                fixes.push(placed.fix().to_string());
            }
            if job.task == Task::TextCorrection && crate::placed::is_keep_layout(setup) {
                fixes.push("keep_layout".to_string());
            }
            if job.task == Task::TextCorrection
                && setup.options.with_page
                && crate::placed::source_has_pages(source)
            {
                let image_id = placed
                    .and_then(|p| p.original_source.as_ref())
                    .map_or(source.sha256.as_str(), |o| o.sha256.as_str());
                fixes.push(format!("with_page:{image_id}"));
            }
            // A set-up whose fields cite the text is sent its turns numbered: other turns
            // behind the same text would be answered otherwise. Other set-ups keep their keys.
            if let Some(quotable) = quotable.filter(|_| crate::cited::cites(setup)) {
                fixes.push(quotable.fix().to_string());
            }
            // A text too long for this set-up's model is read in parts, then brought together.
            let parts = quotable
                .filter(|_| crate::cited::cites(setup))
                .and_then(|q| q.parts(setup))
                .map(|mut parts| {
                    parts.push(PieceRef::Whole);
                    parts
                });
            let in_parts = parts.is_some();
            // Read with the page before: every page goes to the chain, in order, its key made
            // when it is sent from what its page before gave ([`crate::page_before`]). Pages
            // already recorded are left as they are until the chain reaches them.
            if crate::page_before::chained(setup, source) {
                for (index, piece) in pieces.iter().enumerate() {
                    let index = index as u32;
                    let state = match existing.get(&(setup.id, source.id, index)) {
                        Some(s) => s.clone(),
                        None => {
                            let new = pending(job, setup, source, index, piece, None);
                            rows.push(new.clone());
                            new
                        }
                    };
                    let (content, at) = source.cache_identity(piece);
                    let key = CacheKey::compute(
                        job.task,
                        content,
                        &at,
                        setup,
                        &job.settings.languages,
                        &fixes,
                    );
                    work.push((Arc::clone(setup), state, key));
                }
                continue;
            }
            for (index, piece) in parts.as_deref().unwrap_or(pieces).iter().enumerate() {
                let index = index as u32;
                // The combining step's key depends on the pages' results: it is worked out
                // once they are read (`second_step`).
                if (job.task == Task::Contents || in_parts) && *piece == PieceRef::Whole {
                    if !existing.contains_key(&(setup.id, source.id, index)) {
                        rows.push(pending(job, setup, source, index, piece, None));
                    }
                    continue;
                }
                // A page of a document of images is keyed by its own file, never by where it
                // stands, so a page moved is not read again.
                let (content, at) = source.cache_identity(piece);
                // A page prepared before it is read (#53) is another piece than as
                // photographed: its preparation enters its key, and only its key.
                let mut page_fixes = piece_fixes(&fixes, source, piece);
                // The glossary's terms this page holds (#167), and no other's.
                if let Some(found) = glossed.and_then(|g| g.found(setup.id, piece)) {
                    page_fixes.push(found.fix());
                }
                let key = CacheKey::compute(
                    job.task,
                    content,
                    &at,
                    setup,
                    &job.settings.languages,
                    &page_fixes,
                );
                let stored = existing.get(&(setup.id, source.id, index));
                // The answer to this very request that came in a project file, for the job it
                // came with and one made from it ([`crate::brought`]).
                let held = stored.and_then(|s| s.cache_key.as_deref());
                let key = self.key_held(job.id, setup.id, held, key);
                // When a set-up's server has since been removed, the catalogue no longer holds its
                // `image_max_side`, so a recomputed key would miss the cached answer seeded from
                // the earlier job (#497). Keep the stored key when the cache still serves it.
                let removed_cached = if self.provider(&setup.provider).is_err() {
                    stored
                        .and_then(|s| s.cache_key.as_ref().map(|k| (s, CacheKey(k.clone()))))
                        .filter(|(_, k)| {
                            self.would_serve(
                                job.task,
                                &setup.provider,
                                &setup.model,
                                setup.options.reasoning.as_deref(),
                                k,
                            )
                            .unwrap_or(false)
                        })
                } else {
                    None
                };
                if let Some((s, stored_key)) = removed_cached {
                    if s.status.is_finished() {
                        continue;
                    }
                    work.push((Arc::clone(setup), s.clone(), stored_key));
                    continue;
                }
                let state = match stored {
                    // Finished under this key, or under the key of its answer read again
                    // with a longer answer or by another model under its name
                    // ([`crate::served`]).
                    Some(s)
                        if s.status.is_finished()
                            && s.cache_key.as_deref().map(root_of) == Some(key.root()) =>
                    {
                        continue;
                    }
                    // In a batch the provider still holds: collected later.
                    Some(s) if s.status == PieceStatus::Submitted => continue,
                    Some(s) => PieceState {
                        status: PieceStatus::Pending,
                        cache_key: Some(key.0.clone()),
                        piece: piece.clone(),
                        ..s.clone()
                    },
                    None => pending(job, setup, source, index, piece, Some(key.0.clone())),
                };
                rows.push(state.clone());
                work.push((Arc::clone(setup), state, key));
            }
        }
        self.store.upsert_pieces(&rows)?;
        Ok(work)
    }

    /// Reports a source that could not be opened or planned, and keeps the reason where failed
    /// pieces keep theirs, so it is still there after a restart: its pieces not yet read fail
    /// with it, and a source never planned gets one failed piece standing for the whole file
    /// under each set-up. That piece is retried like any other; the first plan that succeeds
    /// takes its place, at index 0.
    pub(crate) fn source_failed(
        &self,
        job: &Job,
        source: &SourceFile,
        existing: &Existing,
        failure: &Failure,
    ) -> Result<(), EngineError> {
        self.emit(ProgressEvent::SourceFailed {
            job_id: job.id,
            source_id: source.id,
            error: failure.sentence.clone(),
        });
        for setup in &job.setups {
            let mut mine: Vec<PieceState> = existing
                .values()
                .filter(|p| p.setup_id == setup.id && p.source_id == source.id)
                .cloned()
                .collect();
            if mine.is_empty() {
                mine.push(pending(job, setup, source, 0, &PieceRef::Whole, None));
            }
            mine.sort_by_key(|p| p.index);
            for mut state in mine {
                // Pieces read are kept, and those a batch holds are collected.
                if state.status.is_finished() || state.status == PieceStatus::Submitted {
                    continue;
                }
                failure.mark(&mut state);
                self.save(&mut state, None)?;
            }
        }
        Ok(())
    }
}

/// The preprocessing fixes for one piece: when the page has a preparation (#53), its fix is
/// added, and `split_spreads` is left out (a prepared page is split where its own preparation
/// says or not at all), but for a page only turned upright by its file, split as any other.
pub(crate) fn piece_fixes(base: &[String], source: &SourceFile, piece: &PieceRef) -> Vec<String> {
    let mut fixes = base.to_vec();
    if let Some(page) = source.prepared_piece(piece) {
        if !page.by_file {
            fixes.retain(|f| f != "split_spreads");
        }
        fixes.push(page.preparation.fix());
    }
    fixes
}

/// Whether a job is records: an analysis whose every set-up's fields are one repeating group
/// ([`kalamu_core::records`]), so each page of a scan is read on its own, its entries one row
/// each. Decided by the fields frozen into the job, never by a preset's name.
pub(crate) fn reads_by_page(job: &Job) -> bool {
    job.task == Task::Analysis
        && !job.setups.is_empty()
        && job.setups.iter().all(|s| {
            s.prompt
                .schema
                .as_ref()
                .is_some_and(kalamu_core::records::is_records)
        })
}

/// Whether an analysis reads `source` page by page: records do, but for a text, read whole
/// unless its bibliography is looked for ([`crate::references`]).
fn reads_in_pages(job: &Job, source: &SourceFile) -> bool {
    reads_by_page(job)
        && (source.kind != kalamu_core::InputKind::Text
            || crate::references::reads_bibliography(job))
}

/// A piece recorded for the first time, not yet sent.
fn pending(
    job: &Job,
    setup: &Setup,
    source: &SourceFile,
    index: u32,
    piece: &PieceRef,
    cache_key: Option<String>,
) -> PieceState {
    PieceState {
        job_id: job.id,
        setup_id: setup.id,
        source_id: source.id,
        index,
        piece: piece.clone(),
        status: PieceStatus::Pending,
        cache_key,
        error: None,
        reason: None,
        attempts: 0,
        updated_at: Timestamp::now(),
        alone: false,
    }
}

/// The audio segments already recorded for `setup` on `source`, in order; empty for
/// documents, for a recording not started yet or never planned (its one piece is the whole file
/// that failed, [`Engine::source_failed`]), and for a plan that does not run without a gap to
/// the recording's end, which is planned again.
fn stored_pieces_for(existing: &Existing, setup: SetupId, source: &SourceFile) -> Vec<PieceRef> {
    if !matches!(
        source.kind,
        kalamu_core::InputKind::Audio | kalamu_core::InputKind::Video
    ) {
        return Vec::new();
    }
    let mine: Vec<&PieceState> = existing
        .values()
        .filter(|p| p.setup_id == setup && p.source_id == source.id)
        .collect();
    gapless_segments_of(mine, source)
}

/// The sources of a job with nothing left to read: each set-up has its pieces of theirs, which
/// are recorded all together, every one is read, and none was made from another read again
/// since. So what brought a text's parts together must be of those parts
/// ([`crate::contents::step_stands`]), and pages each read with the page before are always gone
/// through again ([`crate::page_before`]), as a recording whose segments leave a gap is planned
/// again ([`stored_pieces_for`]).
pub(crate) fn read_whole(job: &Job, pieces: &[PieceState]) -> HashSet<SourceId> {
    let mut held: HashMap<(SourceId, SetupId), Vec<&PieceState>> = HashMap::new();
    for piece in pieces {
        let key = (piece.source_id, piece.setup_id);
        held.entry(key).or_default().push(piece);
    }
    let segment = |p: &&PieceState| matches!(p.piece, PieceRef::Segment { .. });
    let read = |source: &SourceFile, setup: &Setup| {
        let Some(mine) = held.get(&(source.id, setup.id)) else {
            return false;
        };
        mine.iter().all(|p| p.status.is_finished())
            && (!mine.iter().any(segment) || !gapless_segments_of(mine.clone(), source).is_empty())
            && !crate::page_before::chained(setup, source)
            && crate::contents::step_stands(job, source, setup, mine)
    };
    job.sources
        .iter()
        .filter(|source| job.setups.iter().all(|setup| read(source, setup)))
        .map(|source| source.id)
        .collect()
}

/// Complete, gapless audio segments for `setup` on `source` among `pieces`.
pub(crate) fn gapless_segments(
    pieces: &[PieceState],
    setup: SetupId,
    source: &SourceFile,
) -> Vec<PieceRef> {
    if !matches!(
        source.kind,
        kalamu_core::InputKind::Audio | kalamu_core::InputKind::Video
    ) {
        return Vec::new();
    }
    let mine: Vec<&PieceState> = pieces
        .iter()
        .filter(|p| p.setup_id == setup && p.source_id == source.id)
        .collect();
    gapless_segments_of(mine, source)
}

fn gapless_segments_of(mut mine: Vec<&PieceState>, source: &SourceFile) -> Vec<PieceRef> {
    mine.retain(|p| matches!(p.piece, PieceRef::Segment { .. }));
    mine.sort_by_key(|p| p.index);
    let gapless = mine.iter().enumerate().all(|(i, p)| p.index == i as u32);
    let to_the_end = match mine.last().map(|p| &p.piece) {
        Some(PieceRef::Segment { end_ms, .. }) => *end_ms >= source.duration_ms.unwrap_or(0),
        Some(_) => true,
        None => false,
    };
    if !gapless || !to_the_end {
        return Vec::new();
    }
    mine.into_iter().map(|p| p.piece.clone()).collect()
}
