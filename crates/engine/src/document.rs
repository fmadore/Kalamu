//! The document exporters read: a source's stored results under one set-up, in reading order,
//! with the researcher's corrections and speaker names applied, and its `provenance.json`.

use kalamu_core::bibliography::ProvenanceReferences;
use kalamu_core::{
    CacheKey, ExportCited, ExportDocument, ExportPart, Job, PieceRef, PieceStatus, Setup, SetupId,
    Snapshot, SourceFile, SourceId, Task,
};

use crate::{Engine, EngineError};

mod parts;
mod provenance;
mod rows;
mod timed;

use provenance::Told;
pub(crate) use rows::Rows;

/// What a document's parts and its provenance are made from, read once for all its pieces.
#[derive(Clone, Copy)]
struct Read<'a> {
    job: &'a Job,
    setup: &'a Setup,
    source: &'a SourceFile,
    /// Its pieces, corrections and speakers' names.
    rows: &'a Rows,
    /// The snapshot the source was frozen in, when it derives from an earlier result.
    snapshot: Option<&'a Snapshot>,
    /// A correction of an extraction whose pages kept their regions (#262).
    placed_correction: bool,
    /// A long text read in parts, then brought together.
    windowed: bool,
}

impl Engine {
    /// The document exporters read: stored results in reading order, corrections applied.
    pub fn export_document(
        &self,
        job: &Job,
        setup_id: SetupId,
        source_id: SourceId,
    ) -> Result<ExportDocument, EngineError> {
        let rows = Rows::of(self.store.as_ref(), job.id, setup_id, source_id)?;
        self.document_from(job, &rows)
    }

    /// [`Engine::export_document`] of the source and set-up `rows` were read for.
    pub(crate) fn document_from(
        &self,
        job: &Job,
        rows: &Rows,
    ) -> Result<ExportDocument, EngineError> {
        let (setup_id, source_id) = (rows.setup, rows.source);
        let setup = job
            .setup(setup_id)
            .cloned()
            .ok_or(EngineError::Store(kalamu_core::StoreError::NotFound))?;
        let source = job
            .source(source_id)
            .cloned()
            .ok_or(EngineError::Store(kalamu_core::StoreError::NotFound))?;
        let states = &rows.states;
        // The researcher's regions this set-up's files carry, handed to each page's part.
        let mut drawn = self.export_regions(job, source_id, states)?;
        // A snapshot from an earlier placed extraction carries frozen page regions and its
        // original scan/PDF so a correction can still write ALTO, PAGE XML and searchable PDF (#262).
        let source_snapshot = self.snapshot_of(&source);
        let placed_correction = job.task == Task::TextCorrection
            && source_snapshot
                .as_ref()
                .is_some_and(|s| !s.page_regions.is_empty());
        // Keep the original scan/PDF across chained TextCorrection steps even when the initial
        // extraction was unplaced (e.g. Gemini OCR), so a downstream `with_page` step still has
        // page images to read; for an imported PAGE/ALTO XML extraction (#699), use its paired
        // scan/PDF when present.
        let layout_source = if job.task == Task::TextCorrection {
            source_snapshot
                .as_ref()
                .and_then(|s| s.original_source.clone())
        } else {
            source.scan().cloned()
        };

        let windowed = states.iter().any(|s| s.piece.is_window());
        let read = Read {
            job,
            setup: &setup,
            source: &source,
            rows,
            snapshot: source_snapshot.as_ref(),
            placed_correction,
            windowed,
        };

        let cites = crate::cited::cites(&setup);
        let mut parts: Vec<ExportPart> = Vec::new();
        let mut told = Told::default();
        let mut cited = ExportCited::default();
        // A long text read in parts writes what brought them together, and names the parts
        // that could not be read after it.
        let mut unread = Vec::new();
        for state in states {
            if state.piece.is_window() && state.status == PieceStatus::Failed {
                told.failed.push(state.index + 1);
                unread.push(state);
                continue;
            }
            // A piece that failed after its retries is marked in its place, so the rest of the
            // document still reaches the researcher (a table of contents has only its entries).
            if state.status == PieceStatus::Failed && job.task != Task::Contents {
                told.failed.push(state.index + 1);
                parts.push(self.failed_part(&source, state, &mut drawn));
                continue;
            }
            let Some(key) = &state.cache_key else {
                continue;
            };
            if !state.status.is_finished() {
                continue;
            }
            let Some(result) = self.store.cached_result(&CacheKey(key.clone()))? else {
                continue;
            };
            // A table of contents exports its combined entries; its pages count in the usage,
            // the cost and the model versions, as the reading they are.
            let stepped = job.task == Task::Contents || windowed;
            let combined = stepped && state.piece == PieceRef::Whole;
            told.count(&setup, state, &result, combined);
            if stepped && !combined {
                continue;
            }
            let part = self.read_part(
                &read,
                state,
                key,
                &result,
                parts.last(),
                &mut drawn,
                &mut told,
            );
            if cites && part.corrected {
                cited.model.extend(result.output.fields.iter().cloned());
            }
            parts.push(part);
        }
        if !unread.is_empty() {
            self.unread_parts(&source, unread, &mut parts);
        }

        if cites {
            let answers = parts.iter().map(|part| part.fields.as_slice());
            cited.changed = self.changed_passages(&source, answers)?;
        }

        let references = self.references_from(job, &setup, &source, rows)?;
        let register_checks = self.document_register_checks(job, &setup, source_id)?;
        let mut provenance = self.provenance(&read, told)?;
        provenance.references = references.as_ref().map(ProvenanceReferences::of);
        Ok(ExportDocument {
            task: job.task,
            source,
            setup,
            parts,
            provenance,
            options: job.output.options.clone(),
            layout_source,
            cited,
            references,
            register_checks,
        })
    }
}
