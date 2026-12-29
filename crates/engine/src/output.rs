//! Writing results to disk: every chosen format plus `provenance.json`, next to the source or
//! into the chosen folder, from stored results with corrections applied; and one format copied
//! into another folder ([`Engine::export_to`]), through the same names and the same writes.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use kalamu_core::file_names::folded;
use kalamu_core::provenance::ProvenanceFile;
use kalamu_core::{
    ExportError, ExportFormat, InputKind, Job, JobId, OutdatedFiles, PieceRef, PieceState,
    PieceStatus, ProgressEvent, Provenance, Setup, SetupId, SourceFile, SourceId, StoreError, Task,
};

use crate::control::lock;
use crate::{Engine, EngineError};

mod again;
mod names;
mod there;
mod unplaced;
mod untouched;
mod whole;
mod written;

pub use again::Exported;
pub(crate) use names::OutputNames;
use there::PROVENANCE;
pub use unplaced::Unplaced;
pub(crate) use untouched::Found;
pub(crate) use whole::write_atomic;
pub use whole::write_whole;
pub use written::{WrittenFrom, is_a_result, written_from};

impl Engine {
    /// Writes the outputs of each set-up whose pieces of a source are [`settled`]; true when one
    /// could not be written. Files that already say what the pieces hold, as the run `found` the
    /// job, are left as they are ([`Found::leaves`]). `names` are the job's, worked out once for
    /// every source it writes.
    pub(crate) fn export_finished(
        &self,
        job: &Job,
        names: &OutputNames,
        found: &Found,
        source_id: SourceId,
        setups: &[&Setup],
    ) -> Result<bool, EngineError> {
        let mut failed = false;
        for setup in setups {
            let mine = self.store.source_pieces(job.id, setup.id, source_id)?;
            let source = job.sources.iter().find(|s| s.id == source_id);
            if source.is_some_and(|source| found.leaves(job, names, source, setup, &mine))
                && self.outdated(job.id, setup.id, source_id)?.is_none()
            {
                continue;
            }
            if settled(job, &mine) {
                match self.write_each_output(job, names, setup.id, source_id) {
                    Ok((files, problems)) => {
                        self.emit(ProgressEvent::SourceExported {
                            job_id: job.id,
                            setup_id: setup.id,
                            source_id,
                            files,
                        });
                        // A format that could not be written, the others written all the same.
                        for error in problems {
                            failed = true;
                            self.emit(ProgressEvent::SourceFailed {
                                job_id: job.id,
                                source_id,
                                error,
                            });
                        }
                    }
                    // A full disk pauses the job: its files are written when it resumes.
                    Err(e) if e.is_disk_full() => return Err(e),
                    Err(e) => {
                        failed = true;
                        self.emit(ProgressEvent::SourceFailed {
                            job_id: job.id,
                            source_id,
                            error: e.to_string(),
                        });
                    }
                }
            }
        }
        Ok(failed)
    }

    /// [`Engine::export_finished`] for a running job, off the runtime's threads: the store is
    /// read, every format made and each file written and synced on a thread that may block, so
    /// the job's calls and the rest of the app go on meanwhile. `setups` are written in the
    /// job's order. The task is the caller's to wait for: a run ends only once it has.
    pub(crate) fn export_finished_apart(
        self: &Arc<Self>,
        job: &Arc<Job>,
        names: &Arc<OutputNames>,
        found: &Arc<Found>,
        source_id: SourceId,
        setups: Vec<SetupId>,
    ) -> tokio::task::JoinHandle<Result<bool, EngineError>> {
        let (engine, job, names, found) = (self.clone(), job.clone(), names.clone(), found.clone());
        tokio::task::spawn_blocking(move || {
            let setups: Vec<&Setup> = job
                .setups
                .iter()
                .filter(|s| setups.contains(&s.id))
                .collect();
            engine.export_finished(&job, &names, &found, source_id, &setups)
        })
    }

    /// Writes a source's outputs under one set-up and returns the files written; a format that
    /// could not be written fails the call, once the others are written.
    pub(crate) fn write_outputs(
        &self,
        job: &Job,
        setup_id: SetupId,
        source_id: SourceId,
    ) -> Result<Vec<String>, EngineError> {
        let names = OutputNames::of_source(job, source_id);
        let (files, problems) = self.write_each_output(job, &names, setup_id, source_id)?;
        if problems.is_empty() {
            Ok(files)
        } else {
            Err(EngineError::Output(problems.join("; ")))
        }
    }

    /// Writes every chosen format a task has and `provenance.json`, and returns the files
    /// written and why any format could not be. A format the task does not have is skipped.
    /// Files marked out of date are no longer so once every format is written.
    pub(crate) fn write_each_output(
        &self,
        job: &Job,
        names: &OutputNames,
        setup_id: SetupId,
        source_id: SourceId,
    ) -> Result<(Vec<String>, Vec<String>), EngineError> {
        let _writing = lock(&self.writing);
        // The mark is read under the lock every write takes, before what is written is read:
        // a save after this raises it, and clearing this generation leaves that save's mark.
        let outdated = self.outdated(job.id, setup_id, source_id)?;
        let (written, problems) = self.write_files(job, names, setup_id, source_id)?;
        if problems.is_empty()
            && let Some(mark) = outdated
        {
            self.store.clear_outdated(&mark)?;
        }
        // Kept for the job's page, which would otherwise end with errors and say none; cleared
        // once every format is written.
        let unwritten = (!problems.is_empty()).then(|| problems.join("; "));
        self.store
            .set_unwritten(job.id, setup_id, source_id, unwritten.as_deref())?;
        Ok((written, problems))
    }

    /// The mark that says a source's files under a set-up are out of date, when there is one.
    fn outdated(
        &self,
        job: JobId,
        setup: SetupId,
        source: SourceId,
    ) -> Result<Option<OutdatedFiles>, StoreError> {
        let mut marks = self.store.outdated_files(Some(job))?.into_iter();
        Ok(marks.find(|m| m.setup_id == setup && m.source_id == source))
    }

    /// [`Engine::write_each_output`]'s files, with the lock held.
    fn write_files(
        &self,
        job: &Job,
        names: &OutputNames,
        setup_id: SetupId,
        source_id: SourceId,
    ) -> Result<(Vec<String>, Vec<String>), EngineError> {
        let document = self.export_document(job, setup_id, source_id)?;
        // The folder is made by the first file written into it (`write_atomic`).
        let (dir, base) = names.base(job, &document.source, &document.setup.label);
        let layout = self.has_layout(job, setup_id, &document.source);

        let mut written = Vec::new();
        let mut problems = Vec::new();
        for format in &job.output.formats {
            match write_format(*format, job.task, layout, &document, &dir, &base)? {
                Ok(files) => written.extend(files),
                Err(problem) => problems.push(problem),
            }
        }
        // Last, once every file it lists is on the disk.
        let mut paths: Vec<String> = written
            .iter()
            .map(|w| w.path.display().to_string())
            .collect();
        let listed = written.into_iter().map(|w| w.listed).collect();
        paths.push(write_provenance(&dir, &base, &document, listed)?);
        Ok((paths, problems))
    }

    /// Whether a set-up's results say where their text sits, as a searchable PDF, ALTO and PAGE
    /// XML need: in a comparison they are chosen for the set-ups whose model does, and skipped
    /// for the others, which [`Engine::unplaced`] names. A correction derived from a placed
    /// extraction keeps its frozen positions (#262). Pages read in blocks have their places
    /// whatever a later trial of their model showed, and pages it read before have none.
    pub(super) fn has_layout(&self, job: &Job, setup_id: SetupId, source: &SourceFile) -> bool {
        if job.task == Task::TextCorrection {
            return source.derived_from.as_ref().is_some_and(|d| d.placed);
        }
        let catalog = self.current_catalog();
        job.setups
            .iter()
            .find(|s| s.id == setup_id)
            .is_none_or(|s| {
                s.options.page_blocks
                    || catalog
                        .model(&s.provider, &s.model)
                        .is_none_or(|m| m.layout && !m.page_blocks)
            })
    }

    /// The plain-text results a finished job wrote, for summarising them in a new job.
    pub fn text_outputs(&self, job_id: JobId) -> Result<Vec<String>, EngineError> {
        self.write_outdated_before_reading(job_id);
        let job = self.store.job(job_id)?;
        let names = OutputNames::of(&job);
        let mut out = Vec::new();
        for source in &job.sources {
            for setup in &job.setups {
                let (dir, base) = names.base(&job, source, &setup.label);
                let path = ["txt", "md"]
                    .into_iter()
                    .find_map(|ext| existing_output(&dir, &base, ext, &source.path));
                if let Some(path) = path {
                    out.push(path.display().to_string());
                }
            }
        }
        Ok(out)
    }

    /// Every file a job has written that is still there: each chosen format, then
    /// `provenance.json`, for every source and set-up. Read from disk, so the list outlives the
    /// run that wrote it and leaves out files moved or deleted since. Files out of date are
    /// written first, so what is opened from the list holds the last corrections.
    pub fn outputs(&self, job_id: JobId) -> Result<Vec<String>, EngineError> {
        self.write_outdated_before_reading(job_id);
        let job = self.store.job(job_id)?;
        let formats: Vec<ExportFormat> = there::formats(&job).collect();
        let names = OutputNames::of(&job);
        let mut out = Vec::new();
        for source in &job.sources {
            for setup in &job.setups {
                let (dir, base) = names.base(&job, source, &setup.label);
                for format in &formats {
                    let there = if format.per_page() {
                        existing_pages(&dir, &base, *format)
                    } else {
                        there::ends(*format, setup)
                            .iter()
                            .filter_map(|end| existing_output(&dir, &base, end, &source.path))
                            .collect()
                    };
                    out.extend(there.iter().map(|p| p.display().to_string()));
                }
                if let Some(path) = existing_output(&dir, &base, PROVENANCE, &source.path) {
                    out.push(path.display().to_string());
                }
            }
        }
        Ok(out)
    }
}

impl Engine {
    /// A job's files out of date, written before they are listed or read. One that cannot be
    /// written is reported as the job's `SourceFailed` and listed as it is on disk.
    fn write_outdated_before_reading(&self, job_id: JobId) {
        if let Err(e) = self.write_outdated_of(Some(job_id)) {
            tracing::warn!(job = %job_id, error = %e, "files out of date not written");
        }
    }
}

/// Whether a source's pieces under one set-up give files to write: each done, or failed after its
/// retries, with at least one done. A table of contents waits for all of them, since it has
/// nothing to write without its combined entries, and a text read in parts for what brings them
/// together.
fn settled(job: &Job, pieces: &[PieceState]) -> bool {
    let done = |p: &PieceState| p.status.is_finished();
    let failed = |p: &PieceState| p.status == PieceStatus::Failed && job.task != Task::Contents;
    let together = !pieces.iter().any(|p| p.piece.is_window())
        || pieces.iter().any(|p| p.piece == PieceRef::Whole && done(p));
    together && pieces.iter().all(|p| done(p) || failed(p)) && pieces.iter().any(done)
}

/// A file written: where, and as the record beside it lists it.
#[derive(Debug)]
pub(crate) struct Written {
    pub path: PathBuf,
    pub listed: ProvenanceFile,
}

/// Where a result whose name ends so goes: `{base}.{end}`, or `{base}.kalamu.{end}` when that is
/// the source itself, never written over (a .txt or .csv input exported to the same name).
fn result_path(dir: &Path, base: &str, end: &str, source: &str) -> PathBuf {
    let path = dir.join(format!("{base}.{end}"));
    if there::key(&path) == folded(source) {
        return dir.join(format!("{base}.kalamu.{end}"));
    }
    path
}

/// Writes one format of one source's results under one set-up into `dir`, each file named
/// `{base}.{suffix}` (one for most formats, one per page for PAGE XML), and returns the files
/// written. A format the task does not have, or that needs positions the results lack
/// (`layout`), writes nothing. The inner error is a file that could not be made from the
/// results, which leaves the other formats to be written; the outer one, a file that could not
/// be written.
pub(crate) fn write_format(
    format: ExportFormat,
    task: Task,
    layout: bool,
    document: &kalamu_core::ExportDocument,
    dir: &Path,
    base: &str,
) -> Result<Result<Vec<Written>, String>, EngineError> {
    if format.needs_layout() && !layout {
        return Ok(Ok(Vec::new()));
    }
    let Some(exporter) = kalamu_export::exporter(format) else {
        return Ok(Ok(Vec::new()));
    };
    if !exporter.supports(task) {
        return Ok(Ok(Vec::new()));
    }
    let files = match exporter.export_files(document) {
        Ok(files) => files,
        Err(ExportError::Unsupported(_)) => return Ok(Ok(Vec::new())),
        Err(e) => {
            tracing::warn!(?format, error = %e, "export failed");
            return Ok(Err(e.to_string()));
        }
    };
    let mut written = Vec::with_capacity(files.len());
    for file in files {
        let path = result_path(dir, base, &file.suffix, &document.source.path);
        if file.only_over && !path.is_file() {
            continue;
        }
        write_atomic(&path, &file.bytes)?;
        let listed = listed(&path, &file.bytes);
        written.push(Written { path, listed });
    }
    Ok(Ok(written))
}

/// A file as the record beside it lists it.
pub(super) fn listed(path: &Path, bytes: &[u8]) -> ProvenanceFile {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    ProvenanceFile::of(&name, bytes)
}

/// Writes `{base}.provenance.json`, the record of these files; returns its path.
pub(super) fn write_provenance(
    dir: &Path,
    base: &str,
    document: &kalamu_core::ExportDocument,
    files: Vec<ProvenanceFile>,
) -> Result<String, EngineError> {
    let record = Provenance {
        files,
        ..document.provenance.clone()
    };
    let provenance =
        serde_json::to_vec_pretty(&record).map_err(|e| EngineError::Output(e.to_string()))?;
    let path = dir.join(format!("{base}.{PROVENANCE}"));
    write_atomic(&path, &provenance)?;
    Ok(path.display().to_string())
}

/// The result with this extension, if it is on disk: `{base}.{ext}`, or the renamed copy written
/// when that name was the source itself, never the source.
pub(super) fn existing_output(dir: &Path, base: &str, ext: &str, source: &str) -> Option<PathBuf> {
    [
        format!("{base}.{ext}"),
        format!("{base}.kalamu.{ext}"),
        // Written before the app was renamed from Scriptorium.
        format!("{base}.scriptorium.{ext}"),
    ]
    .into_iter()
    .map(|name| dir.join(name))
    .find(|p| p.is_file() && there::key(p) != folded(source))
}

/// The files a per-page format wrote for one source under one set-up, in the order of their
/// pages: `{base}.p0001.page.xml` and on ([`ExportFormat::page_suffix`]).
fn existing_pages(dir: &Path, base: &str, format: ExportFormat) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let prefix = format!("{base}.");
    let mut pages: Vec<(u32, PathBuf)> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name();
            let page = format.page_of_suffix(name.to_str()?.strip_prefix(&prefix)?)?;
            let path = entry.path();
            path.is_file().then_some((page, path))
        })
        .collect();
    pages.sort();
    pages.into_iter().map(|(_, path)| path).collect()
}

/// Fixes applied to a source's working copies, for provenance and the cache key. How the text of
/// a PDF is read counts only where the model is sent that `text`: what it answers from the pages
/// themselves stays its answer.
pub(crate) fn preprocessing(source: &SourceFile, text: bool) -> Vec<String> {
    let mut out = Vec::new();
    if source.split_spreads {
        out.push("split_spreads".to_string());
    }
    if source.even_out_volume {
        out.push("even_out_volume".to_string());
    }
    let read = source
        .read_as
        .filter(|_| text || source.kind != InputKind::Pdf);
    if let Some(step) = read.and_then(kalamu_core::TextReading::step) {
        out.push(step.to_string());
    }
    out
}
