//! Snapshots of corrected text, read by later work instead of a file (#47's first increment).
//!
//! The corrected view of one source under one set-up (the text the researcher would export,
//! corrections and speaker names applied) is frozen as a text file named by its hash in the
//! app's data folder, never changed again, and recorded with where it came from. A later
//! analysis reads it as an ordinary text source carrying `derived_from`: its cache keys hold
//! the snapshot's hash, so a corrected text is analysed again and an unchanged one is not, and
//! a correction made afterwards never changes what an earlier analysis read; it only marks it
//! as out of date.
//!
//! A transcript whose every part read has its times is frozen with its timed lines too
//! (`Snapshot::lines`, `DerivedFrom::timed`), for a translation that keeps them
//! ([`crate::aligned`]). The text itself, and so every cache key made from it, is the same as
//! without them.
//!
//! Every snapshot of a text keeps its turns too (`Snapshot::turns`): where each speaker's
//! words, or each paragraph, sit in the text, read from the export document's parts with the
//! text itself ([`kalamu_core::snapshot::build_with_turns`]), so the two cannot disagree.

use std::collections::BTreeMap;

use kalamu_core::snapshot::{
    Built, PartText, SnapshotPageRegions, TimedPart, build_with_turns, plain, turns_of,
};
use kalamu_core::{
    DerivedFrom, InputKind, Job, JobId, PieceRef, PieceStatus, SetupId, Snapshot, SourceFile,
    SourceId, SpeakerRole, Task, Timestamp,
};

use crate::document::Rows;
use crate::{Engine, EngineError};

mod freshness;

pub(crate) use freshness::Remade;
pub use freshness::{DerivedState, Freshness};

/// A result's corrected text as a snapshot keeps it.
struct Frozen {
    text: String,
    /// What the text was made from ([`DerivedFrom::made_from`]).
    made_from: String,
    parts: Vec<kalamu_core::SnapshotPart>,
    missing: Vec<u32>,
    task: Task,
    /// A transcript's timed lines, for a translation that keeps them; empty for other text.
    lines: Vec<kalamu_core::Segment>,
    /// Where each turn sits in the text ([`kalamu_core::Turn`]).
    turns: Vec<kalamu_core::Turn>,
    speaker_roles: BTreeMap<String, SpeakerRole>,
    /// Frozen text positions per page from a placed extraction (#262).
    page_regions: Vec<SnapshotPageRegions>,
    /// The original scan or PDF whose pages this snapshot came from (#262).
    original_source: Option<SourceFile>,
}

impl Engine {
    /// The corrected view of a source under a set-up as a snapshot's text, its parts, the
    /// pieces not read (numbered from 1), failed or still to do, and a transcript's timed lines
    /// when every part read has them.
    fn frozen_text(
        &self,
        job: &Job,
        setup_id: SetupId,
        source_id: SourceId,
    ) -> Result<Frozen, EngineError> {
        if !job.task.yields_text() {
            return Err(EngineError::NotText);
        }
        let rows = Rows::of(self.store.as_ref(), job.id, setup_id, source_id)?;
        let made_from = rows.made_from()?;
        let doc = self.document_from(job, &rows)?;
        // Each part with its segments, on the recording's clock as the export document gives
        // them, so the turns are read with the text and cannot disagree with it.
        let texts: Vec<TimedPart<'_>> = doc
            .parts
            .iter()
            .map(|p| TimedPart {
                text: PartText {
                    piece: &p.piece,
                    text: &p.text,
                    reviewed: p.reviewed,
                    corrected: p.corrected,
                    failed: p.failed.is_some(),
                },
                segments: &p.segments,
            })
            .collect();
        let Built { text, parts, turns } = build_with_turns(job.task, &texts);
        let speaker_roles = kalamu_core::speakers::resolved_speaker_roles(
            rows.names(),
            rows.speakers.roles_of(setup_id, source_id),
        );
        let missing = rows
            .states
            .iter()
            .filter(|p| !p.status.is_finished() || p.status == PieceStatus::Failed)
            .map(|p| p.index + 1)
            .collect();
        let page_regions: Vec<SnapshotPageRegions> = doc
            .parts
            .iter()
            .filter(|p| {
                p.failed.is_none()
                    && matches!(p.piece, PieceRef::Page { .. })
                    && (!p.regions.is_empty() || !p.researcher.is_empty())
            })
            .map(|p| SnapshotPageRegions {
                piece: p.piece.clone(),
                regions: p.regions.clone(),
                researcher: p.researcher.clone(),
                drawn_dpi: p.drawn_dpi,
            })
            .collect();
        let layout_src = doc.layout_source();
        let original_source = (matches!(layout_src.kind, InputKind::Pdf | InputKind::Image)
            && doc
                .parts
                .iter()
                .any(|p| p.failed.is_none() && matches!(p.piece, PieceRef::Page { .. })))
        .then(|| layout_src.clone());
        Ok(Frozen {
            text,
            made_from,
            parts,
            missing,
            task: job.task,
            lines: kalamu_core::aligned::lines_of(job.task, &doc.parts).unwrap_or_default(),
            turns,
            speaker_roles,
            page_regions,
            original_source,
        })
    }

    /// Freezes the corrected text of every source of a job under one set-up, for a later job
    /// to read, and returns them as sources. Sources with nothing read yet are left out.
    pub fn snapshot(
        &self,
        job_id: JobId,
        setup_id: SetupId,
    ) -> Result<Vec<SourceFile>, EngineError> {
        self.snapshot_sources(job_id, setup_id, None)
    }

    /// Freezes the corrected text of one source of a job, or of all of them with `None`: a
    /// project's document sends only its own text on.
    pub fn snapshot_sources(
        &self,
        job_id: JobId,
        setup_id: SetupId,
        only: Option<SourceId>,
    ) -> Result<Vec<SourceFile>, EngineError> {
        let job = self.store.job(job_id)?;
        if !job.setups.iter().any(|s| s.id == setup_id)
            || only.is_some_and(|id| !job.sources.iter().any(|s| s.id == id))
        {
            return Err(EngineError::Store(kalamu_core::StoreError::NotFound));
        }
        let mut out = Vec::new();
        for source in job
            .sources
            .iter()
            .filter(|s| only.is_none_or(|id| s.id == id))
        {
            if let Some((frozen, snapshot)) = self.frozen_source(&job, setup_id, source)? {
                self.store.put_snapshot(&snapshot)?;
                out.push(frozen);
            }
        }
        if out.is_empty() {
            return Err(EngineError::NothingRead);
        }
        Ok(out)
    }

    /// The corrected text of one of `job`'s sources under a set-up as a source a later job
    /// reads, kept by its content in the snapshots folder, and the snapshot that says where it
    /// came from, not recorded yet; none when nothing of it was read.
    pub(crate) fn frozen_source(
        &self,
        job: &Job,
        setup_id: SetupId,
        source: &SourceFile,
    ) -> Result<Option<(SourceFile, Snapshot)>, EngineError> {
        let Frozen {
            text,
            made_from,
            parts,
            missing,
            task,
            lines,
            turns,
            speaker_roles,
            page_regions,
            original_source,
        } = self.frozen_text(job, setup_id, source.id)?;
        let timed = !lines.is_empty();
        let placed = !page_regions.is_empty();
        let has_pages = original_source.is_some();
        if parts.is_empty() || text.trim().is_empty() {
            return Ok(None);
        }
        let sha256 = kalamu_core::fingerprint::sha256_hex(text.as_bytes());
        std::fs::create_dir_all(&self.config.snapshots)
            .map_err(|e| EngineError::written(&self.config.snapshots, e))?;
        let path = self.config.snapshots.join(format!("{sha256}.txt"));
        // Named by its content: the same text frozen twice is one file, written again only
        // when the file there no longer holds it.
        write_frozen(&path, &text, &sha256)?;
        let original_path = source.original_path().to_string();
        let page_count = (placed || has_pages)
            .then(|| {
                parts
                    .iter()
                    .filter(|p| matches!(p.piece, PieceRef::Page { .. }))
                    .count() as u32
            })
            .filter(|&n| n > 0);
        let snapshot = Snapshot {
            id: Snapshot::new_id(),
            job_id: job.id,
            setup_id,
            source_id: source.id,
            task,
            original_path: original_path.clone(),
            sha256: sha256.clone(),
            parts,
            missing,
            created_at: Timestamp::now(),
            lines,
            turns,
            speaker_roles,
            page_regions,
            original_source,
        };
        let stem = crate::source_stem(&source.file_name, "document");
        let frozen = SourceFile {
            id: SourceId::new(),
            path: path.display().to_string(),
            file_name: format!("{stem}.txt"),
            sha256,
            size_bytes: text.len() as u64,
            modified_ms: None,
            kind: InputKind::Text,
            page_count,
            duration_ms: None,
            split_spreads: false,
            even_out_volume: false,
            dense_pages: None,
            title: None,
            derived_from: Some(DerivedFrom {
                snapshot_id: snapshot.id.clone(),
                job_id: job.id,
                setup_id,
                source_id: source.id,
                original_path,
                unit: None,
                timed,
                pseudonymised: false,
                made_with: None,
                upstream_sha256: None,
                made_from: Some(made_from),
                placed,
                has_pages,
            }),
            pages: Vec::new(),
            prepared: Vec::new(),
            // A text read from a pseudonymised copy names the original no more than it.
            origin_sha256: source.origin_sha256.clone(),
            origin_path: None,
            chosen_pages: Vec::new(),
            imported: None,
            imported_ocr: None,
            read_as: None,
        };
        Ok(Some((frozen, snapshot)))
    }

    /// Freezes a pseudonymised text (already replaced by the project dictionary) as a snapshot
    /// linked back to `(job_id, setup_id, source_id)` with `pseudonymised = true`, so later
    /// cloud or local analyses see only pseudonyms while `kept.rs` still traces its project.
    /// `file_name` is the copy's, which goes to the model with the text and names the results:
    /// never the original's.
    #[allow(clippy::too_many_arguments)] // the result's place, then each part of the copy
    pub fn snapshot_pseudonymised(
        &self,
        job_id: JobId,
        setup_id: SetupId,
        source_id: SourceId,
        file_name: String,
        pseudonymised_text: String,
        made_with: String,
        speaker_roles: BTreeMap<String, SpeakerRole>,
    ) -> Result<SourceFile, EngineError> {
        let job = self.store.job(job_id)?;
        if !job.setups.iter().any(|s| s.id == setup_id) {
            return Err(EngineError::Store(kalamu_core::StoreError::NotFound));
        }
        let source = job
            .source(source_id)
            .ok_or(EngineError::Store(kalamu_core::StoreError::NotFound))?;
        if pseudonymised_text.trim().is_empty() {
            return Err(EngineError::NothingRead);
        }
        let upstream = self.frozen_text(&job, setup_id, source_id)?;
        let upstream_sha256 = kalamu_core::fingerprint::sha256_hex(upstream.text.as_bytes());
        let (text, parts) = plain(&pseudonymised_text);
        let turns = turns_of(job.task, &text, &parts);
        let sha256 = kalamu_core::fingerprint::sha256_hex(text.as_bytes());
        std::fs::create_dir_all(&self.config.snapshots)
            .map_err(|e| EngineError::written(&self.config.snapshots, e))?;
        let path = self.config.snapshots.join(format!("{sha256}.txt"));
        write_frozen(&path, &text, &sha256)?;
        let snapshot = Snapshot {
            id: Snapshot::new_id(),
            job_id,
            setup_id,
            source_id: source.id,
            task: job.task,
            original_path: source.original_path().to_string(),
            sha256: sha256.clone(),
            parts,
            missing: Vec::new(),
            created_at: Timestamp::now(),
            lines: Vec::new(),
            turns,
            speaker_roles,
            page_regions: Vec::new(),
            original_source: None,
        };
        self.store.put_snapshot(&snapshot)?;
        let origin_sha256 = source
            .origin_sha256
            .clone()
            .or_else(|| Some(source.sha256.clone()));
        Ok(SourceFile {
            id: SourceId::new(),
            path: path.display().to_string(),
            file_name,
            sha256,
            size_bytes: text.len() as u64,
            modified_ms: None,
            kind: InputKind::Text,
            page_count: None,
            duration_ms: None,
            split_spreads: false,
            even_out_volume: false,
            dense_pages: None,
            title: None,
            derived_from: Some(DerivedFrom {
                snapshot_id: snapshot.id,
                job_id,
                setup_id,
                source_id: source.id,
                original_path: source.original_path().to_string(),
                unit: None,
                timed: false,
                pseudonymised: true,
                made_with: Some(made_with),
                upstream_sha256: Some(upstream_sha256),
                made_from: Some(upstream.made_from),
                placed: false,
                has_pages: false,
            }),
            pages: Vec::new(),
            prepared: Vec::new(),
            origin_sha256,
            origin_path: None,
            chosen_pages: Vec::new(),
            imported: None,
            imported_ocr: None,
            read_as: None,
        })
    }

    /// Freezes a pseudonymised copy of a plain-text source (`TextOf::Own`) into the snapshots
    /// folder, keeping `origin_sha256` pointing at the original file's hash so `kept.rs` still
    /// traces it back to a project kept on this computer, and `origin_path` at the file, beside
    /// which the results go. `file_name` is the copy's, never the original's.
    pub fn snapshot_pseudonymised_own(
        &self,
        original: &SourceFile,
        file_name: String,
        pseudonymised_text: String,
    ) -> Result<SourceFile, EngineError> {
        if pseudonymised_text.trim().is_empty() {
            return Err(EngineError::NothingRead);
        }
        std::fs::create_dir_all(&self.config.snapshots)
            .map_err(|e| EngineError::written(&self.config.snapshots, e))?;
        let sha256 = kalamu_core::fingerprint::sha256_hex(pseudonymised_text.as_bytes());
        let path = self.config.snapshots.join(format!("{sha256}.txt"));
        write_frozen(&path, &pseudonymised_text, &sha256)?;
        let origin_sha256 = original
            .origin_sha256
            .clone()
            .or_else(|| Some(original.sha256.clone()));
        Ok(SourceFile {
            id: SourceId::new(),
            path: path.display().to_string(),
            file_name,
            sha256,
            size_bytes: pseudonymised_text.len() as u64,
            modified_ms: None,
            kind: InputKind::Text,
            page_count: None,
            duration_ms: None,
            split_spreads: false,
            even_out_volume: false,
            dense_pages: None,
            title: None,
            derived_from: None,
            pages: Vec::new(),
            prepared: Vec::new(),
            origin_sha256,
            origin_path: Some(original.original_path().to_string()),
            chosen_pages: Vec::new(),
            imported: None,
            imported_ocr: None,
            read_as: Some(kalamu_core::TextReading::Utf8),
        })
    }

    /// The corrected view of one source under a set-up as one text, as *Use this text* would
    /// freeze it, without freezing it or writing anything: a copy made each time it is asked
    /// for reads it (a pseudonymised copy, #214).
    pub fn corrected_text(
        &self,
        job_id: JobId,
        setup_id: SetupId,
        source_id: SourceId,
    ) -> Result<String, EngineError> {
        let job = self.store.job(job_id)?;
        if !job.setups.iter().any(|s| s.id == setup_id)
            || !job.sources.iter().any(|s| s.id == source_id)
        {
            return Err(EngineError::Store(kalamu_core::StoreError::NotFound));
        }
        Ok(self.frozen_text(&job, setup_id, source_id)?.text)
    }

    /// A document's own words, a text file's, as a job made of it now would read them: refused
    /// when the file changed since it was added, as a job is.
    pub fn own_text(&self, source: &SourceFile) -> Result<String, EngineError> {
        if source.kind != InputKind::Text {
            return Err(EngineError::NotText);
        }
        kalamu_media::check_unchanged(source)?;
        Ok(kalamu_media::TextSource::open(std::path::Path::new(&source.path))?.text()?)
    }

    /// Texts Kalamu wrote itself (a dictionary's rows, for a model to compare), kept by their
    /// content beside the snapshots, as sources a job reads. `texts` are file names with their
    /// text; the same text twice is one file, never rewritten.
    pub fn text_sources(&self, texts: &[(String, String)]) -> Result<Vec<SourceFile>, EngineError> {
        std::fs::create_dir_all(&self.config.snapshots)
            .map_err(|e| EngineError::written(&self.config.snapshots, e))?;
        let mut out = Vec::new();
        for (file_name, text) in texts {
            let sha256 = kalamu_core::fingerprint::sha256_hex(text.as_bytes());
            let path = self.config.snapshots.join(format!("{sha256}.txt"));
            write_frozen(&path, text, &sha256)?;
            out.push(SourceFile {
                id: SourceId::new(),
                path: path.display().to_string(),
                file_name: file_name.clone(),
                sha256,
                size_bytes: text.len() as u64,
                modified_ms: None,
                kind: InputKind::Text,
                page_count: None,
                duration_ms: None,
                split_spreads: false,
                even_out_volume: false,
                dense_pages: None,
                title: None,
                derived_from: None,
                pages: Vec::new(),
                prepared: Vec::new(),
                origin_sha256: None,
                origin_path: None,
                chosen_pages: Vec::new(),
                imported: None,
                imported_ocr: None,
                read_as: Some(kalamu_core::TextReading::Utf8),
            });
        }
        Ok(out)
    }

    /// The snapshot a source was read from, for provenance.
    pub(crate) fn snapshot_of(&self, source: &SourceFile) -> Option<Snapshot> {
        let from = source.derived_from.as_ref()?;
        self.store.snapshot(&from.snapshot_id).ok()
    }

    /// Writes again the frozen text a source reads when its file in the snapshots folder is
    /// missing or no longer holds it (cut short by a power cut, say), from the store: only when
    /// the result it was frozen from, as corrected now, still gives the very same text, so
    /// nothing else is ever read under its fingerprint. True when it was written.
    pub(crate) fn rewrite_frozen(&self, source: &SourceFile) -> Result<bool, EngineError> {
        let Some(from) = &source.derived_from else {
            return Ok(false);
        };
        let path = std::path::Path::new(&source.path);
        // A frozen text lies under its own fingerprint: a file of another name is another text's,
        // or not one of Kalamu's.
        let own = self.config.snapshots.join(format!("{}.txt", source.sha256));
        // A unit's pages are a PDF cut from the original, not a text the store can give.
        if from.unit.is_some() || path != own {
            return Ok(false);
        }
        let whole = std::fs::read(path)
            .is_ok_and(|bytes| kalamu_core::fingerprint::sha256_hex(&bytes) == source.sha256);
        if whole {
            return Ok(false);
        }
        let job = match self.store.job(from.job_id) {
            Ok(job) => job,
            Err(kalamu_core::StoreError::NotFound) => return Ok(false),
            Err(e) => return Err(e.into()),
        };
        let text = match self.frozen_text(&job, from.setup_id, from.source_id) {
            Ok(Frozen { text, .. }) => text,
            Err(EngineError::Store(kalamu_core::StoreError::NotFound)) => return Ok(false),
            Err(e) => return Err(e),
        };
        if kalamu_core::fingerprint::sha256_hex(text.as_bytes()) != source.sha256 {
            return Ok(false);
        }
        crate::output::write_atomic(path, text.as_bytes())?;
        Ok(true)
    }
}

/// Keeps a frozen text under its fingerprint at `path`: written unless the file there already
/// holds exactly it, so one cut short or emptied by a power cut is made whole the next time the
/// same text is frozen.
fn write_frozen(path: &std::path::Path, text: &str, sha256: &str) -> Result<(), EngineError> {
    let whole = std::fs::read(path)
        .is_ok_and(|bytes| kalamu_core::fingerprint::sha256_hex(&bytes) == sha256);
    if !whole {
        crate::output::write_atomic(path, text.as_bytes())?;
    }
    Ok(())
}
