//! A job's files written again outside its run: one format copied into a chosen folder
//! ([`Engine::export_to`]), and a source's `provenance.json` after something it records changed
//! ([`Engine::rewrite_provenance`]), through the names and the writes of the job's own files.

use std::path::{Path, PathBuf};

use kalamu_core::file_names::folded;
use kalamu_core::{ExportFormat, JobId, OutputDestination, PieceRef, SourceId, Task};

use super::there::{PROVENANCE, There, key, sources_of};
use super::written::Record;
use super::{
    OutputNames, Unplaced, existing_output, listed, settled, write_atomic, write_format,
    write_provenance,
};
use crate::control::lock;
use crate::{Engine, EngineError};

/// What [`Engine::export_to`] wrote, and why any file could not be made.
#[derive(Debug, Default)]
pub struct Exported {
    /// The files already in the folder under the names the copies would take: when there are
    /// any, nothing was written, for the researcher to say first whether to replace them.
    pub there: Vec<PathBuf>,
    /// Every file written, in the job's order of sources and set-ups.
    pub files: Vec<PathBuf>,
    /// A file that could not be made from its results, with its source's name.
    pub problems: Vec<String>,
    /// The set-ups or files the format is not written for, when it needs to know where the text
    /// sits on the page and they do not report it.
    pub unplaced: Option<Unplaced>,
}

impl Engine {
    /// A finished job's results written again in one format into `folder`, from what is stored,
    /// the researcher's corrections applied, nothing sent: what `kalamu-cli export` does. Each
    /// file is named as the job's own writes name it ([`OutputNames::base`]), worked out as if
    /// the job wrote into `folder`, so sources whose names meet only there are numbered there;
    /// never the source itself, and written whole or not at all ([`write_atomic`]).
    ///
    /// A copy, not the job's output: no `provenance.json` is written beside it, and the job's
    /// marks (files out of date, formats left unwritten) are left as they are. A source and
    /// set-up with nothing done yet write nothing; a format the task does not have writes
    /// nothing either, nor one that needs positions the set-up's model does not give, which
    /// [`Exported::unplaced`] says. A file that
    /// cannot be made from its results is reported in [`Exported::problems`], the others written
    /// all the same; a file that cannot be written to the disk fails the call.
    ///
    /// `only` writes one source's files alone, as the app's export of one source does, named as
    /// they are when the whole job is written.
    ///
    /// The researcher chose the folder, not the names in it: unless `replace` says to, nothing
    /// is written when a file has one already ([`Exported::there`]). Another file the job read
    /// is never replaced, whatever `replace` says.
    pub fn export_to(
        &self,
        job_id: JobId,
        format: ExportFormat,
        folder: &Path,
        only: Option<SourceId>,
        replace: bool,
    ) -> Result<Exported, EngineError> {
        let mut job = self.store.job(job_id)?;
        if only.is_some_and(|id| !job.sources.iter().any(|s| s.id == id)) {
            return Err(EngineError::Store(kalamu_core::StoreError::NotFound));
        }
        job.output.destination = OutputDestination::Folder(folder.display().to_string());
        // Named among the job's own formats too, so a source's copies take one name whichever
        // is asked for.
        if !job.output.formats.contains(&format) {
            job.output.formats.push(format);
        }
        let names = OutputNames::of(&job);
        job.output.formats = vec![format];
        let mut copies = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for source in &job.sources {
            // A source listed twice is written once.
            if only.is_some_and(|id| id != source.id) || !seen.insert(source.id) {
                continue;
            }
            for setup in &job.setups {
                let pieces = self.store.source_pieces(job.id, setup.id, source.id)?;
                let stepped =
                    job.task == Task::Contents || pieces.iter().any(|p| p.piece.is_window());
                let ready = if stepped {
                    pieces
                        .iter()
                        .any(|p| p.piece == PieceRef::Whole && p.status.is_finished())
                } else {
                    pieces.iter().any(|p| p.status.is_finished())
                };
                if ready {
                    copies.push((source, setup, self.has_layout(&job, setup.id, source)));
                }
            }
        }
        let mut files = There::default();
        let there: Vec<PathBuf> = copies
            .iter()
            .filter(|(.., layout)| *layout || !format.needs_layout())
            .flat_map(|(source, setup, _)| files.standing(&job, &names, source, setup))
            .collect();
        let sources = sources_of(&job);
        if let Some(read) = there.iter().find(|path| sources.contains(&key(path))) {
            return Err(EngineError::Output(format!(
                "{} is a file this job read, which is never replaced: choose another folder",
                read.display()
            )));
        }
        if !replace && !there.is_empty() {
            return Ok(Exported {
                there,
                ..Exported::default()
            });
        }
        let mut asked = job.clone();
        asked.sources.retain(|s| only.is_none_or(|id| id == s.id));
        let mut exported = Exported {
            unplaced: self.unplaced_in(&asked, &[format]),
            ..Exported::default()
        };
        for (source, setup, layout) in copies {
            let document = self.export_document(&job, setup.id, source.id)?;
            let (dir, base) = names.base(&job, &document.source, &setup.label);
            match write_format(format, job.task, layout, &document, &dir, &base)? {
                Ok(files) => exported.files.extend(files.into_iter().map(|w| w.path)),
                Err(problem) => exported
                    .problems
                    .push(format!("{}: {problem}", source.file_name)),
            }
        }
        Ok(exported)
    }

    /// Writes again a source's `provenance.json`, and the `.json` result that holds it, under
    /// each set-up that wrote them: after something they record changed outside the job, such
    /// as the project documents the source is. The other files are left as they are, and nothing
    /// is read again. A source its running job is still reading is left to it: it writes all its
    /// files once it has read it.
    pub fn rewrite_provenance(
        &self,
        job_id: JobId,
        source_id: SourceId,
    ) -> Result<Vec<String>, EngineError> {
        // Read and written under the lock the job's own writes take, so whichever comes last
        // writes from what is stored then.
        let _writing = lock(&self.writing);
        let running = self.is_running(job_id);
        let job = self.store.job(job_id)?;
        let Some(source) = job.sources.iter().find(|s| s.id == source_id) else {
            return Ok(Vec::new());
        };
        let names = OutputNames::of_source(&job, source_id);
        let mut written = Vec::new();
        for setup in &job.setups {
            let (dir, base) = names.base(&job, source, &setup.label);
            let Some(record) = existing_output(&dir, &base, PROVENANCE, &source.path) else {
                continue;
            };
            let pieces = self.store.source_pieces(job.id, setup.id, source_id)?;
            if running && !settled(&job, &pieces) {
                continue;
            }
            let before = Record::read(&record);
            let mut document = self.export_document(&job, setup.id, source_id)?;
            // Pages read since these files were written, which the job was stopped before it
            // wrote: the record goes on saying when they were, so that its next run writes them
            // ([`super::Found::leaves`]).
            let behind = before.as_ref().filter(|b| !b.follows(&pieces));
            if let Some(written) = behind.and_then(|b| b.created_at) {
                document.provenance.created_at = written;
            }
            // The files it lists are still those the job wrote. A record written before 2.3.0
            // lists none, and what it was written with is not known any more.
            let mut files = before.map(|r| r.files).unwrap_or_default();
            // Only a `.json` the job wrote: a file of the same name it did not choose is not
            // its own.
            let json = job
                .output
                .formats
                .contains(&ExportFormat::Json)
                .then(|| existing_output(&dir, &base, "json", &source.path))
                .flatten();
            if let (Some(path), Some(exporter)) =
                (json, kalamu_export::exporter(ExportFormat::Json))
            {
                let bytes = exporter
                    .export(&document)
                    .map_err(|e| EngineError::Output(e.to_string()))?;
                write_atomic(&path, &bytes)?;
                let json = listed(&path, &bytes);
                if let Some(before) = files
                    .iter_mut()
                    .find(|f| folded(&f.file_name) == folded(&json.file_name))
                {
                    *before = json;
                }
                written.push(path.display().to_string());
            }
            written.push(write_provenance(&dir, &base, &document, files)?);
        }
        Ok(written)
    }
}
