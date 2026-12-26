//! Writing results to disk: every chosen format plus `provenance.json`, next to the source or
//! into the chosen folder, from stored results with corrections applied; and one format copied
//! into another folder ([`Engine::export_to`]), through the same names and the same writes.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use kalamu_core::file_names::folded;
use kalamu_core::provenance::ProvenanceFile;
use kalamu_core::{
    ExportError, ExportFormat, Job, JobId, PieceRef, PieceState, PieceStatus, ProgressEvent,
    Provenance, Setup, SetupId, SourceFile, SourceId, Task,
};

use crate::control::lock;
use crate::{Engine, EngineError};

mod again;
mod names;
mod there;
mod unplaced;
mod written;

pub use again::Exported;
pub(crate) use names::OutputNames;
use there::PROVENANCE;
pub use unplaced::Unplaced;
pub use written::{WrittenFrom, written_from};

impl Engine {
    /// Writes the outputs of each set-up whose pieces of a source are all settled, done or failed
    /// after their retries, with at least one done; true when one could not be written. A table
    /// of contents waits for all of them: without its combined entries it has nothing to write.
    /// `names` are the job's, worked out once for every source it writes.
    pub(crate) fn export_finished(
        &self,
        job: &Job,
        names: &OutputNames,
        source_id: SourceId,
        setups: &[&Setup],
    ) -> Result<bool, EngineError> {
        let mut failed = false;
        for setup in setups {
            let mine = self.store.source_pieces(job.id, setup.id, source_id)?;
            let settled = |p: &PieceState| {
                p.status.is_finished()
                    || (p.status == PieceStatus::Failed && job.task != Task::Contents)
            };
            // A text read in parts has nothing to write until they are brought together.
            let together = !mine.iter().any(|p| p.piece.is_window())
                || mine
                    .iter()
                    .any(|p| p.piece == PieceRef::Whole && p.status.is_finished());
            if together && mine.iter().all(settled) && mine.iter().any(|p| p.status.is_finished()) {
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
        source_id: SourceId,
        setups: Vec<SetupId>,
    ) -> tokio::task::JoinHandle<Result<bool, EngineError>> {
        let (engine, job, names) = (self.clone(), job.clone(), names.clone());
        tokio::task::spawn_blocking(move || {
            let setups: Vec<&Setup> = job
                .setups
                .iter()
                .filter(|s| setups.contains(&s.id))
                .collect();
            engine.export_finished(&job, &names, source_id, &setups)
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
        let outdated = self
            .store
            .outdated_files(Some(job.id))?
            .into_iter()
            .find(|m| m.setup_id == setup_id && m.source_id == source_id);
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

/// Fixes applied to a source's working copies, for provenance and the cache key.
pub(crate) fn preprocessing(source: &SourceFile) -> Vec<String> {
    let mut out = Vec::new();
    if source.split_spreads {
        out.push("split_spreads".to_string());
    }
    if source.even_out_volume {
        out.push("even_out_volume".to_string());
    }
    if let Some(step) = source.read_as.and_then(kalamu_core::TextReading::step) {
        out.push(step.to_string());
    }
    out
}

/// Write to a temporary file, then rename, so a crash never leaves half a file. The folder is
/// made when it is missing, not asked after for every file: on Windows that question cost a
/// quarter of a millisecond a file.
///
/// The temporary file is flushed to the disk (`sync_all`) before the rename: otherwise a power
/// cut soon after can leave the new name on a file whose contents never reached the disk, empty
/// or cut short, in place of the old one that was whole.
pub(crate) fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), EngineError> {
    let tmp = path.with_extension(format!(
        "{}.pending",
        path.extension().and_then(|e| e.to_str()).unwrap_or("out")
    ));
    let failed = |e: std::io::Error| EngineError::written(path, e);
    match write_synced(&tmp, bytes) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir).map_err(failed)?;
            }
            write_synced(&tmp, bytes).map_err(failed)?;
        }
        written => written.map_err(failed)?,
    }
    std::fs::rename(&tmp, path).map_err(failed)
}

/// Writes `bytes` to a new file at `path` and waits until the disk holds them.
fn write_synced(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let mut file = std::fs::File::create(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}
