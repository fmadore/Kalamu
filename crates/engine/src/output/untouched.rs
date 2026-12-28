//! What a run leaves as it is. A run goes over every source of its job, and in a retry or a
//! resume most have nothing left to read: they are not opened, and their files, written from the
//! same pieces by an earlier run, stay as they are, with what the researcher changed in them
//! since (#584).

use std::collections::HashSet;

use kalamu_core::{Job, JobStore, PieceState, Setup, SetupId, SourceFile, SourceId, StoreError};

use super::OutputNames;
use super::there::PROVENANCE;
use super::written::Record;
use crate::plan::{Existing, read_whole};

/// A job as a run of it found it.
#[derive(Default)]
pub(crate) struct Found {
    pub(crate) pieces: Existing,
    /// The sources with nothing left to read.
    pub(crate) read: HashSet<SourceId>,
    /// Whose files could not all be written by then.
    unwritten: HashSet<(SetupId, SourceId)>,
}

impl Found {
    pub(crate) fn of(store: &dyn JobStore, job: &Job) -> Result<Self, StoreError> {
        let pieces = store.pieces(job.id)?;
        let unwritten = store.job_progress(job.id, &[])?.unwritten;
        Ok(Self {
            read: read_whole(job, &pieces),
            pieces: pieces
                .into_iter()
                .map(|p| ((p.setup_id, p.source_id, p.index), p))
                .collect(),
            unwritten: unwritten
                .iter()
                .map(|f| (f.setup_id, f.source_id))
                .collect(),
        })
    }

    /// Whether the files of a source under a set-up already say what `pieces`, all it has, hold:
    /// none of them changed since the run began, every format could be written, and the record
    /// beside the files is no older than the pieces and lists only files that are still there.
    /// The record's age tells the files a crash kept from being written; the pieces the run
    /// found, those of a computer whose clock was put back.
    pub(super) fn leaves(
        &self,
        job: &Job,
        names: &OutputNames,
        source: &SourceFile,
        setup: &Setup,
        pieces: &[PieceState],
    ) -> bool {
        let found = |p: &PieceState| self.pieces.get(&(p.setup_id, p.source_id, p.index));
        if self.unwritten.contains(&(setup.id, source.id))
            || pieces.iter().any(|p| found(p) != Some(p))
        {
            return false;
        }
        let (dir, base) = names.base(job, source, &setup.label);
        Record::read(&dir.join(format!("{base}.{PROVENANCE}")))
            .is_some_and(|record| record.follows(pieces) && record.lists_what_stands(&dir))
    }
}
