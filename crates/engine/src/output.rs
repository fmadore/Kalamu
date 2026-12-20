//! Writing results to disk: every chosen format plus `provenance.json`, next to the source or
//! into the chosen folder, from stored results with corrections applied; and one format copied
//! into another folder ([`Engine::export_to`]), through the same names and the same writes.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use kalamu_core::file_names::FolderNames;
use kalamu_core::{
    ExportError, ExportFormat, Job, JobId, OutputDestination, PieceRef, PieceState, PieceStatus,
    ProgressEvent, Setup, SetupId, SourceFile, SourceId, Task,
};

use crate::control::lock;
use crate::{Engine, EngineError};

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
                Ok(files) => written.extend(files.iter().map(|p| p.display().to_string())),
                Err(problem) => problems.push(problem),
            }
        }
        written.push(write_provenance(&dir, &base, &document)?);
        Ok((written, problems))
    }

    /// Whether a set-up's results say where their text sits, as a searchable PDF, ALTO and PAGE
    /// XML need: in a comparison they are chosen for the set-ups whose model does, and skipped
    /// for the others. A correction derived from a placed extraction keeps its frozen positions
    /// (#262).
    fn has_layout(&self, job: &Job, setup_id: SetupId, source: &SourceFile) -> bool {
        if job.task == Task::TextCorrection {
            return source.derived_from.as_ref().is_some_and(|d| d.placed);
        }
        let catalog = self.current_catalog();
        job.setups
            .iter()
            .find(|s| s.id == setup_id)
            .and_then(|s| catalog.model(&s.provider, &s.model))
            .is_none_or(|m| m.layout)
    }

    /// A finished job's results written again in one format into `folder`, from what is stored,
    /// the researcher's corrections applied, nothing sent: what `kalamu-cli export` does. Each
    /// file is named as the job's own writes name it ([`OutputNames::base`]), worked out as if
    /// the job wrote into `folder`, so sources whose names meet only there are numbered there;
    /// never the source itself, and written whole or not at all ([`write_atomic`]).
    ///
    /// A copy, not the job's output: no `provenance.json` is written beside it, and the job's
    /// marks (files out of date, formats left unwritten) are left as they are. A source and
    /// set-up with nothing done yet write nothing; a format the task does not have, or that
    /// needs positions the set-up's model does not give, writes nothing either. A file that
    /// cannot be made from its results is reported in [`Exported::problems`], the others written
    /// all the same; a file that cannot be written to the disk fails the call.
    ///
    /// `only` writes one source's files alone, as the app's export of one source does, named as
    /// they are when the whole job is written.
    pub fn export_to(
        &self,
        job_id: JobId,
        format: ExportFormat,
        folder: &Path,
        only: Option<SourceId>,
    ) -> Result<Exported, EngineError> {
        let mut job = self.store.job(job_id)?;
        if only.is_some_and(|id| !job.sources.iter().any(|s| s.id == id)) {
            return Err(EngineError::Store(kalamu_core::StoreError::NotFound));
        }
        job.output.destination = OutputDestination::Folder(folder.display().to_string());
        let names = OutputNames::of(&job);
        let mut exported = Exported::default();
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
                if !ready {
                    continue;
                }
                let document = self.export_document(&job, setup.id, source.id)?;
                let (dir, base) = names.base(&job, &document.source, &setup.label);
                let layout = self.has_layout(&job, setup.id, &document.source);
                match write_format(format, job.task, layout, &document, &dir, &base)? {
                    Ok(files) => exported.files.extend(files),
                    Err(problem) => exported
                        .problems
                        .push(format!("{}: {problem}", source.file_name)),
                }
            }
        }
        Ok(exported)
    }

    /// Writes again a source's `provenance.json`, and the `.json` result that holds it, under
    /// each set-up that wrote them: after something they record changed outside the job, such
    /// as the project documents the source is. The other files are left as they are, nothing is
    /// read again, and a running job is left to write its own.
    pub fn rewrite_provenance(
        &self,
        job_id: JobId,
        source_id: SourceId,
    ) -> Result<Vec<String>, EngineError> {
        // Read and written under the lock the job's own writes take, so whichever comes last
        // writes from what is stored then.
        let _writing = lock(&self.writing);
        if self.is_running(job_id) {
            return Ok(Vec::new());
        }
        let job = self.store.job(job_id)?;
        let Some(source) = job.sources.iter().find(|s| s.id == source_id) else {
            return Ok(Vec::new());
        };
        let names = OutputNames::of_source(&job, source_id);
        let mut written = Vec::new();
        for setup in &job.setups {
            let (dir, base) = names.base(&job, source, &setup.label);
            if existing_output(&dir, &base, "provenance.json", &source.path).is_none() {
                continue;
            }
            let document = self.export_document(&job, setup.id, source_id)?;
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
                written.push(path.display().to_string());
            }
            written.push(write_provenance(&dir, &base, &document)?);
        }
        Ok(written)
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
        let formats: Vec<ExportFormat> = job
            .output
            .formats
            .iter()
            .copied()
            .filter(|f| kalamu_export::exporter(*f).is_some_and(|e| e.supports(job.task)))
            .collect();
        let names = OutputNames::of(&job);
        let mut out = Vec::new();
        for source in &job.sources {
            for setup in &job.setups {
                let (dir, base) = names.base(&job, source, &setup.label);
                for format in &formats {
                    if format.per_page() {
                        out.extend(
                            existing_pages(&dir, &base, *format)
                                .iter()
                                .map(|p| p.display().to_string()),
                        );
                    } else if let Some(path) =
                        existing_output(&dir, &base, format.extension(), &source.path)
                    {
                        out.push(path.display().to_string());
                    }
                    // An analysis that cites the text writes its quotations beside its table.
                    if format.is_table()
                        && crate::cited::cites(setup)
                        && let Some(path) = existing_output(
                            &dir,
                            &base,
                            &format!("quotations.{}", format.extension()),
                            &source.path,
                        )
                    {
                        out.push(path.display().to_string());
                    }
                }
                if let Some(path) = existing_output(&dir, &base, "provenance.json", &source.path) {
                    out.push(path.display().to_string());
                }
            }
        }
        Ok(out)
    }
}

impl Engine {
    /// Settles, before a new job is recorded, whether its files carry its set-up's label
    /// ([`kalamu_core::OutputSettings::labelled`]): a job of one set-up whose plain names
    /// another job still kept writes, or will write, for one of its sources takes its label, as
    /// a comparison does, so the two never write over each other's files (a Tesseract job then
    /// a LightOnOCR-3 job on one PDF, in the 1.10.0 test pass). The first job keeps its plain
    /// names; jobs already recorded never change theirs.
    ///
    /// Who writes a name is read from the store, every kept job's names worked out as its own
    /// writes work them out, never from a file being there: that file may be the researcher's
    /// own. `continues` is the job this one carries on (the sample whose rest it reads), whose
    /// names it may take over.
    pub(crate) fn settle_labels(
        &self,
        job: &mut Job,
        continues: Option<JobId>,
    ) -> Result<(), EngineError> {
        job.output.labelled = false;
        job.output.numbered = None;
        let names = OutputNames::of(job);
        let mine = |job: &Job| -> std::collections::HashSet<(String, String)> {
            job.sources
                .iter()
                .flat_map(|source| job.setups.iter().map(|s| names.base(job, source, &s.label)))
                .map(|(dir, base)| name_key(&dir, &base))
                .collect()
        };
        let plain = mine(job);
        if plain.is_empty() {
            return Ok(());
        }
        let taken = self.names_taken(job.id, continues)?;
        let meets =
            |names: &std::collections::HashSet<(String, String)>| !names.is_disjoint(&taken);
        if !meets(&plain) {
            return Ok(());
        }
        // A job of one set-up first takes its label, as a comparison has.
        if !job.is_comparison() {
            job.output.labelled = true;
            if !meets(&mine(job)) {
                return Ok(());
            }
        }
        // Its labelled names are another job's too: the first number that frees them all
        // (#396: a comparison wrote over the files of an earlier one of the same models).
        for n in 2.. {
            job.output.numbered = Some(n);
            if !meets(&mine(job)) {
                break;
            }
        }
        Ok(())
    }

    /// The names every other kept job writes, or will write, worked out as its own writes work
    /// them out; `continues`, the job a new one carries on, is left out, as its names may be
    /// taken over.
    fn names_taken(
        &self,
        this: JobId,
        continues: Option<JobId>,
    ) -> Result<std::collections::HashSet<(String, String)>, EngineError> {
        let mut taken = std::collections::HashSet::new();
        for summary in self.store.list_jobs()? {
            if summary.id == this || Some(summary.id) == continues {
                continue;
            }
            let other = match self.store.job(summary.id) {
                Ok(other) => other,
                // Deleted meanwhile: it writes nothing.
                Err(kalamu_core::StoreError::NotFound) => continue,
                Err(e) => return Err(e.into()),
            };
            let theirs = OutputNames::of(&other);
            for source in &other.sources {
                for setup in &other.setups {
                    let (dir, base) = theirs.base(&other, source, &setup.label);
                    taken.insert(name_key(&dir, &base));
                }
            }
        }
        Ok(taken)
    }

    /// A job's files out of date, written before they are listed or read. One that cannot be
    /// written is reported as the job's `SourceFailed` and listed as it is on disk.
    fn write_outdated_before_reading(&self, job_id: JobId) {
        if let Err(e) = self.write_outdated_of(Some(job_id)) {
            tracing::warn!(job = %job_id, error = %e, "files out of date not written");
        }
    }
}

/// What [`Engine::export_to`] wrote, and why any file could not be made.
#[derive(Debug, Default)]
pub struct Exported {
    /// Every file written, in the job's order of sources and set-ups.
    pub files: Vec<PathBuf>,
    /// A file that could not be made from its results, with its source's name.
    pub problems: Vec<String>,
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
) -> Result<Result<Vec<PathBuf>, String>, EngineError> {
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
        let mut path = dir.join(format!("{base}.{}", file.suffix));
        // Never overwrite the source itself (a .txt or .csv input exported to the same name).
        if path == Path::new(&document.source.path) {
            path = dir.join(format!("{base}.kalamu.{}", file.suffix));
        }
        write_atomic(&path, &file.bytes)?;
        written.push(path);
    }
    Ok(Ok(written))
}

/// Writes `{base}.provenance.json`; returns its path.
fn write_provenance(
    dir: &Path,
    base: &str,
    document: &kalamu_core::ExportDocument,
) -> Result<String, EngineError> {
    let provenance = serde_json::to_vec_pretty(&document.provenance)
        .map_err(|e| EngineError::Output(e.to_string()))?;
    let path = dir.join(format!("{base}.provenance.json"));
    write_atomic(&path, &provenance)?;
    Ok(path.display().to_string())
}

/// Where each source of a job writes its results, and the name they start from: the source's
/// own, numbered when an earlier source of the job would write under the same name in the same
/// folder. Worked out in one pass over the job's sources, once for all the writes that need
/// them, so writing a job's files grows with its sources and not with their square.
///
/// Two sources that would share a name in one folder (`scan.pdf` and `scan.tif`, or two
/// `scan.pdf` from different folders sent to one) would write over each other's files: the later
/// ones in the job are numbered, `scan (2)`, as Windows names copies. The numbered name is kept
/// too, so a later source whose own name is `scan (2)` is numbered again, `scan (2) (2)` (#238).
/// Windows ignores case, so the comparison does too ([`FolderNames`]). The names follow the
/// job's order of sources alone, so a job resumed or exported again names its files as the run
/// that first wrote them.
pub(crate) struct OutputNames {
    stems: HashMap<SourceId, (PathBuf, String)>,
}

impl OutputNames {
    /// The names of every source of the job.
    pub(crate) fn of(job: &Job) -> Self {
        Self::through(job, None)
    }

    /// The names of the job's sources up to this one: enough for its own files.
    pub(crate) fn of_source(job: &Job, source: SourceId) -> Self {
        Self::through(job, Some(source))
    }

    fn through(job: &Job, last: Option<SourceId>) -> Self {
        Self {
            stems: given(job, last).0,
        }
    }

    /// Where a source's results go and the name they share: its name in the job, with the
    /// set-up's label in comparison mode, and `.analysis`, `.contents`, `.corrected`,
    /// `.decision` or `.translated.` and the language's code after it so they never replace the
    /// transcription or extraction they read, the text file corrected, or a translation of the
    /// same text into another language.
    pub(crate) fn base(
        &self,
        job: &Job,
        source: &SourceFile,
        setup_label: &str,
    ) -> (PathBuf, String) {
        let (dir, stem) = match self.stems.get(&source.id) {
            Some((dir, stem)) => (dir.clone(), stem.clone()),
            // A source the job does not list: given a name after every source of the job.
            None => {
                let (dir, stem) = place(job, source);
                let (_, mut folders) = given(job, None);
                let stem = folders.entry(folder_key(&dir)).or_default().give(&stem, "");
                (dir, stem)
            }
        };
        let mut base = match job.output.numbered {
            Some(n) => format!("{stem}.{setup_label} ({n})"),
            None if job.is_comparison() || job.output.labelled => {
                format!("{stem}.{setup_label}")
            }
            None => stem,
        };
        match job.task {
            Task::Analysis => base.push_str(".analysis"),
            Task::Contents => base.push_str(".contents"),
            Task::TextCorrection => base.push_str(".corrected"),
            Task::Translation => {
                base.push_str(".translated");
                // A code is letters and hyphens (`fr`, `zh-hans`); anything else is left out of
                // a file name.
                let code: String = job
                    .settings
                    .languages
                    .codes()
                    .first()
                    .map(|c| c.as_str())
                    .unwrap_or_default()
                    .chars()
                    .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
                    .collect();
                if !code.is_empty() {
                    base.push('.');
                    base.push_str(&code);
                }
            }
            // A quick decision's table and answers never replace another task's files.
            Task::QuickDecision => base.push_str(".decision"),
            Task::TextExtraction | Task::AudioTranscription => {}
        }
        (dir, base)
    }
}

/// The folder and name each of the job's sources takes, up to `last`, and the names given in
/// each folder. Every place of a source listed twice takes a name, as it always did, so the
/// names after it stay those the job first wrote; the source keeps the name of its first place.
fn given(
    job: &Job,
    last: Option<SourceId>,
) -> (
    HashMap<SourceId, (PathBuf, String)>,
    HashMap<String, FolderNames>,
) {
    let mut folders: HashMap<String, FolderNames> = HashMap::new();
    let mut stems = HashMap::with_capacity(job.sources.len());
    for source in &job.sources {
        let (dir, stem) = place(job, source);
        let stem = folders.entry(folder_key(&dir)).or_default().give(&stem, "");
        stems.entry(source.id).or_insert((dir, stem));
        if last == Some(source.id) {
            break;
        }
    }
    (stems, folders)
}

/// Two folders are one when they are the same but for case.
fn folder_key(dir: &Path) -> String {
    dir.to_string_lossy().to_lowercase()
}

/// Two names meet when their folder and name are the same but for case.
fn name_key(dir: &Path, stem: &str) -> (String, String) {
    (folder_key(dir), stem.to_lowercase())
}

/// The folder a source's results go to, and the name they start from: the source's own.
fn place(job: &Job, source: &SourceFile) -> (PathBuf, String) {
    // Text frozen from an earlier result is kept in the app's data folder: its results go
    // beside the original it was read from.
    let beside = source
        .derived_from
        .as_ref()
        .map_or(source.path.as_str(), |d| d.original_path.as_str());
    let dir = match &job.output.destination {
        OutputDestination::BesideSources => Path::new(beside)
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_default(),
        OutputDestination::Folder(folder) => PathBuf::from(folder),
    };
    // A video's name is its title, and a document of pages its name, whose dots are not an
    // extension.
    let stem = if source.names_itself() {
        source.file_name.clone()
    } else {
        crate::source_stem(&source.file_name, "result")
    };
    (dir, stem)
}

/// The result with this extension, if it is on disk: `{base}.{ext}`, or the renamed copy written
/// when that name was the source itself, never the source.
fn existing_output(dir: &Path, base: &str, ext: &str, source: &str) -> Option<PathBuf> {
    [
        format!("{base}.{ext}"),
        format!("{base}.kalamu.{ext}"),
        // Written before the app was renamed from Scriptorium.
        format!("{base}.scriptorium.{ext}"),
    ]
    .into_iter()
    .map(|name| dir.join(name))
    .find(|p| p.is_file() && p != Path::new(source))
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
