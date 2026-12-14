//! The commands, each at the engine's level and through it alone: what the app's New job, job
//! list and Export do, with the same refusals, which live in the engine (a project kept on this
//! computer, a spending ceiling, a missing key) or are asked of it (consent to send).

use std::collections::HashMap;
use std::io::{BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use kalamu_core::{
    ExportFormat, Job, JobHold, JobId, JobStatus, JobSummary, OutputDestination, PieceStatus,
    ProgressEvent, ProviderId, SourceFile, Task,
};
use kalamu_engine::{Engine, EstimateRequest, NewJob};
use kalamu_prompts::Pipeline;
use serde_json::json;
use tokio::sync::broadcast::error::RecvError;

use crate::exit::{CliError, Code};
use crate::output::{Out, short, usd};
use crate::shell::Shell;

/// What `run` was asked.
pub struct RunAsked {
    /// The saved pipeline's name (any case) or id.
    pub pipeline: String,
    pub files: Vec<PathBuf>,
    /// The job's name; the pipeline's when absent.
    pub name: Option<String>,
    /// Results into this folder rather than where the pipeline says.
    pub out: Option<PathBuf>,
    /// The most the job may spend, in US dollars; Settings' default ceiling when absent.
    pub ceiling: Option<f64>,
    pub allow_send: bool,
}

/// What `resume` was asked.
pub struct ResumeAsked {
    pub job: String,
    pub ceiling: Option<f64>,
    pub allow_send: bool,
}

/// A saved pipeline run on `files`: a job made as New job makes one from a pipeline, refused as
/// the app refuses it, started, and followed until it ends.
pub async fn run(shell: &Shell, asked: RunAsked, out: Out) -> Result<Code, CliError> {
    let pipeline = find_pipeline(shell, &asked.pipeline)?;
    let sources = inspect(&shell.engine, &asked.files, out)?;
    let mut new = NewJob::from_pipeline(&pipeline, sources);
    // The export choices New job takes from Settings › Export.
    new.output.options = shell.settings.export_options.clone();
    if let Some(name) = asked.name.filter(|n| !n.trim().is_empty()) {
        new.name = name;
    }
    if let Some(folder) = &asked.out {
        let folder = std::path::absolute(folder).unwrap_or_else(|_| folder.clone());
        new.output.destination = OutputDestination::Folder(folder.display().to_string());
    }
    // A project kept on this computer first: its refusal says more than the consent's.
    shell.engine.check_kept_new(&new, None)?;
    agree(
        shell,
        NewJob::providers_of(&new.setups),
        asked.allow_send,
        out,
    )?;
    let estimate = shell.engine.estimate(&EstimateRequest {
        task: new.task,
        sources: new.sources.clone(),
        setups: new.setups.clone(),
        sample_pages: None,
        sample_spread: false,
    });
    let job = shell.engine.create_job_for(new, None)?;
    if asked.ceiling.is_some() {
        shell.engine.set_job_ceiling(job.id, asked.ceiling)?;
    }
    out.say(
        format!(
            "Job {} “{}”: {} file(s) with “{}”, estimated {}",
            short(job.id),
            job.name,
            job.sources.len(),
            pipeline.name,
            usd(estimate.total_usd)
        ),
        json!({
            "event": "job_created",
            "job": job.id,
            "name": job.name,
            "pipeline": pipeline.id,
            "files": job.sources.len(),
            "estimate_usd": estimate.total_usd,
        }),
    );
    follow(shell, &job, out).await
}

/// A paused, interrupted or unfinished job started again where it stopped: nothing done is sent
/// again, as from the app's Start.
pub async fn resume(shell: &Shell, asked: ResumeAsked, out: Out) -> Result<Code, CliError> {
    let id = find_job(&shell.engine, &asked.job)?;
    shell.engine.check_kept_job(id)?;
    agree(
        shell,
        shell.engine.providers_ahead(id)?,
        asked.allow_send,
        out,
    )?;
    if asked.ceiling.is_some() {
        shell.engine.set_job_ceiling(id, asked.ceiling)?;
    }
    let job = shell.engine.job(id)?;
    follow(shell, &job, out).await
}

/// Refuses work that would send files to a provider the researcher has not agreed to, unless
/// `allow_send` (`--allow-send`, `--yes`) or, at a terminal, their answer agrees for this run;
/// or that names a provider the engine does not know (a server since removed). Consent given in
/// the app's Settings counts here too; consent given here is for this run only, and never
/// written.
fn agree(
    shell: &Shell,
    providers: Vec<ProviderId>,
    allow_send: bool,
    out: Out,
) -> Result<(), CliError> {
    for provider in &providers {
        shell.engine.provider(provider)?;
    }
    let ask = shell
        .engine
        .unconsented(&shell.settings.ai_consent, providers);
    if ask.is_empty() || allow_send {
        return Ok(());
    }
    let names = provider_names(&shell.engine, &ask);
    if !out.json && std::io::stdin().is_terminal() && std::io::stderr().is_terminal() {
        eprint!("This job sends your files to {names}. Send them? [y/N] ");
        let _ = std::io::stderr().flush();
        let mut answer = String::new();
        let _ = std::io::stdin().lock().read_line(&mut answer);
        if matches!(answer.trim(), "y" | "Y" | "yes" | "Yes") {
            return Ok(());
        }
    }
    Err(CliError::Consent(names))
}

/// The providers' names as the catalogue gives them, a server of one's own by its name.
fn provider_names(engine: &Engine, ids: &[ProviderId]) -> String {
    let catalog = engine.catalog();
    ids.iter()
        .map(|id| {
            catalog
                .providers
                .iter()
                .find(|p| p.id == *id)
                .map_or_else(|| id.as_str().to_string(), |p| p.name.clone())
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// The files read as New job reads them; one that cannot be read stops the command before any
/// job is made. Each file's warnings (a page too small, a recording too quiet) are said.
fn inspect(engine: &Engine, files: &[PathBuf], out: Out) -> Result<Vec<SourceFile>, CliError> {
    if files.is_empty() {
        return Err(CliError::Usage("name at least one file to read".into()));
    }
    let mut sources = Vec::new();
    for (path, inspected) in files.iter().zip(engine.inspect(files)) {
        let (source, warnings) = inspected
            .map_err(|e| CliError::Other(format!("{} cannot be read: {e}", path.display())))?;
        for warning in warnings {
            // The interface words each warning in the researcher's language; here, its kind.
            let value = serde_json::to_value(&warning.kind).unwrap_or_default();
            let kind = value["kind"]
                .as_str()
                .unwrap_or("warning")
                .replace('_', " ");
            out.say(
                format!("{}: warning, {kind}", source.file_name),
                json!({ "event": "warning", "file": source.file_name, "warning": warning }),
            );
        }
        sources.push(source);
    }
    Ok(sources)
}

/// Starts the job and writes its progress until it ends; Ctrl+C pauses it, waits for the pieces
/// in flight to finish (Ctrl+C again stops them at once), and ends with [`Code::Interrupted`].
async fn follow(shell: &Shell, job: &Job, out: Out) -> Result<Code, CliError> {
    let engine = &shell.engine;
    let files: HashMap<_, _> = job
        .sources
        .iter()
        .map(|s| (s.id, s.file_name.clone()))
        .collect();
    let labels: HashMap<_, _> = job.setups.iter().map(|s| (s.id, s.label.clone())).collect();
    // Subscribed before the start, so that no event is missed.
    let mut events = engine.subscribe();
    engine.start(job.id)?;
    let mut interrupted = false;
    let (mut total, mut finished) = (0u32, 0u32);
    let status = loop {
        let event = tokio::select! {
            event = events.recv() => event,
            _ = tokio::signal::ctrl_c() => {
                // The engine's own rule (#388): a first pause lets the pieces in flight finish
                // and keeps them, a second stops work on this computer at once.
                out.note(if interrupted {
                    "Stopping now: a piece cut short is done again on resume…"
                } else {
                    "Pausing the job: the pieces in progress finish first, and are kept. \
                     Ctrl+C again stops now…"
                });
                interrupted = true;
                engine.pause(job.id);
                continue;
            }
        };
        let event = match event {
            Ok(event) => event,
            Err(RecvError::Lagged(_)) => {
                if !engine.is_running(job.id) {
                    break shell.engine.job(job.id)?.status;
                }
                continue;
            }
            Err(RecvError::Closed) => break shell.engine.job(job.id)?.status,
        };
        if !belongs(&event, job.id) {
            continue;
        }
        if out.json {
            out.say("", json!({ "event": "progress", "progress": event }));
        }
        match event {
            ProgressEvent::JobStarted {
                pieces_total,
                pieces_finished,
                ..
            } => {
                (total, finished) = (pieces_total, pieces_finished);
                out.note(format!(
                    "Started: {finished} of {total} pieces already done"
                ));
            }
            ProgressEvent::PieceUpdated {
                setup_id,
                source_id,
                piece,
                status,
                error,
                ..
            } if matches!(
                status,
                PieceStatus::Done | PieceStatus::Cached | PieceStatus::Failed
            ) =>
            {
                finished += 1;
                total = total.max(finished);
                let file = files.get(&source_id).map_or("?", String::as_str);
                let setup = if labels.len() > 1 {
                    format!(" ({})", labels.get(&setup_id).map_or("?", String::as_str))
                } else {
                    String::new()
                };
                let what = match (status, error) {
                    (PieceStatus::Failed, Some(e)) => format!("failed: {e}"),
                    (PieceStatus::Failed, None) => "failed".into(),
                    (PieceStatus::Cached, _) => "done (already read)".into(),
                    _ => "done".into(),
                };
                let piece = match piece.label() {
                    label if label.is_empty() => String::new(),
                    label => format!(" {label}"),
                };
                out.note(format!("[{finished}/{total}] {file}{piece}{setup}: {what}"));
            }
            ProgressEvent::SourceExported { files: written, .. } => {
                for file in written {
                    out.note(format!("  wrote {file}"));
                }
            }
            ProgressEvent::SourceFailed {
                source_id, error, ..
            } => {
                let file = files.get(&source_id).map_or("?", String::as_str);
                out.note(format!("{file}: {error}"));
            }
            ProgressEvent::BatchWaiting { pieces, .. } => out.note(format!(
                "{pieces} piece(s) sent to the provider's batch service: waiting for its answer"
            )),
            ProgressEvent::JobFinished { status, .. } => break status,
            _ => {}
        }
    };
    let summary = summary(engine, job.id)?;
    out.say(
        format!(
            "Job {} {}: {} of {} pieces done, {} failed, cost {}",
            short(job.id),
            status_words(summary.status, summary.hold.as_ref()),
            summary.pieces_finished,
            summary.pieces_total,
            summary.pieces_failed,
            usd(summary.cost_usd)
        ),
        json!({ "event": "job_finished", "job": summary }),
    );
    Ok(match status {
        JobStatus::Completed => Code::Done,
        JobStatus::Paused if interrupted => Code::Interrupted,
        JobStatus::Paused | JobStatus::Interrupted | JobStatus::Pending | JobStatus::Running => {
            Code::Paused
        }
        JobStatus::CompletedWithErrors | JobStatus::Cancelled => Code::Unfinished,
    })
}

/// Whether `event` is about job `id`.
fn belongs(event: &ProgressEvent, id: JobId) -> bool {
    match event {
        ProgressEvent::JobStarted { job_id, .. }
        | ProgressEvent::SourcePrepared { job_id, .. }
        | ProgressEvent::PieceUpdated { job_id, .. }
        | ProgressEvent::SourceExported { job_id, .. }
        | ProgressEvent::SourceFailed { job_id, .. }
        | ProgressEvent::CostUpdated { job_id, .. }
        | ProgressEvent::BatchWaiting { job_id, .. }
        | ProgressEvent::JobPausing { job_id }
        | ProgressEvent::JobFinished { job_id, .. }
        | ProgressEvent::ModelLoaded { job_id, .. } => *job_id == id,
        ProgressEvent::StepStarted { .. } | ProgressEvent::RunChanged { .. } => false,
    }
}

/// The jobs, newest first, as the app's list shows them.
pub fn jobs(shell: &Shell, out: Out) -> Result<Code, CliError> {
    let jobs = shell.engine.jobs()?;
    if jobs.is_empty() {
        out.note("No jobs yet.");
    }
    for job in jobs {
        out.say(
            format!(
                "{}  {:<22}  {:>5}/{:<5}  {:>9}  {}",
                short(job.id),
                status_words(job.status, job.hold.as_ref()),
                job.pieces_finished,
                job.pieces_total,
                usd(job.cost_usd),
                job.name
            ),
            json!({ "event": "job", "job": job }),
        );
    }
    Ok(Code::Done)
}

/// One job: where it stands, what it read with, what it cost.
pub fn status(shell: &Shell, job: &str, out: Out) -> Result<Code, CliError> {
    let id = find_job(&shell.engine, job)?;
    let summary = summary(&shell.engine, id)?;
    let job = shell.engine.job(id)?;
    let ceiling = shell.engine.job_ceiling(id)?;
    if out.json {
        out.say(
            "",
            json!({ "event": "job", "job": summary, "setups": job.setups.iter().map(|s| json!({
                "label": s.label, "provider": s.provider, "model": s.model,
            })).collect::<Vec<_>>(), "files": job.sources.iter().map(|s| &s.file_name).collect::<Vec<_>>() }),
        );
        return Ok(Code::Done);
    }
    out.note(format!("Job {} “{}”", job.id, job.name));
    out.note(format!("  task      {}", job.task.as_str()));
    out.note(format!(
        "  status    {}",
        status_words(summary.status, summary.hold.as_ref())
    ));
    out.note(format!(
        "  pieces    {} of {} done, {} failed",
        summary.pieces_finished, summary.pieces_total, summary.pieces_failed
    ));
    out.note(format!(
        "  cost      {} (ceiling {})",
        usd(summary.cost_usd),
        usd(ceiling)
    ));
    for setup in &job.setups {
        out.note(format!(
            "  model     {} ({}, {})",
            setup.label,
            setup.provider.as_str(),
            setup.model
        ));
    }
    for source in &job.sources {
        out.note(format!("  file      {}", source.file_name));
    }
    Ok(Code::Done)
}

/// A finished job's results written again in one format, into `to`, from what is stored: the
/// researcher's corrections applied, nothing sent.
pub fn export(
    shell: &Shell,
    job: &str,
    format: &str,
    to: &Path,
    out: Out,
) -> Result<Code, CliError> {
    let id = find_job(&shell.engine, job)?;
    let format: ExportFormat =
        serde_json::from_value(json!(format.replace('-', "_"))).map_err(|_| {
            CliError::NotFound(format!(
                "no format “{format}”: txt, markdown, docx, json, srt, vtt, csv, xlsx, \
                 searchable-pdf, alto or page-xml"
            ))
        })?;
    let exporter = kalamu_export::exporter(format)
        .ok_or_else(|| CliError::NotFound(format!("no exporter for {format:?}")))?;
    let job = shell.engine.job(id)?;
    if !exporter.supports(job.task) {
        return Err(CliError::Usage(format!(
            "a {} job has no {} files",
            job.task.as_str(),
            format.extension()
        )));
    }
    std::fs::create_dir_all(to)
        .map_err(|e| CliError::Other(format!("{} cannot be made: {e}", to.display())))?;
    let catalog = shell.engine.catalog();
    let mut folder_names = kalamu_core::file_names::FolderNames::new();
    let stems: Vec<String> = job
        .sources
        .iter()
        .map(|source| {
            let raw = source_stem_raw(&source.file_name, source.names_itself());
            folder_names.give(&sanitize_part(&raw), "")
        })
        .collect();
    let mut written = 0;
    for setup in &job.setups {
        let layout = catalog
            .model(&setup.provider, &setup.model)
            .is_none_or(|m| m.layout);
        if format.needs_layout() && !layout {
            continue;
        }
        let label = (job.setups.len() > 1).then_some(setup.label.as_str());
        for (source, stem) in job.sources.iter().zip(&stems) {
            let document = shell.engine.export_document(&job, setup.id, source.id)?;
            let files = match exporter.export_files(&document) {
                Ok(files) => files,
                Err(kalamu_core::ExportError::Unsupported(_)) => continue,
                Err(e) => return Err(CliError::Other(format!("{}: {e}", source.file_name))),
            };
            for file in files {
                let mut path = to.join(file_name_for_stem(stem, label, &file.suffix));
                if path == Path::new(&document.source.path) {
                    path = to.join(file_name_for_stem(
                        stem,
                        label,
                        &format!("kalamu.{}", file.suffix),
                    ));
                }
                std::fs::write(&path, &file.bytes)
                    .map_err(|e| CliError::Other(format!("{}: {e}", path.display())))?;
                written += 1;
                out.say(
                    format!("wrote {}", path.display()),
                    json!({ "event": "written", "file": path }),
                );
            }
        }
    }
    if written == 0 {
        out.note("Nothing to write: the job has no results yet.");
    }
    Ok(Code::Done)
}

/// The models the catalogue offers, the researcher's servers' among them, for one task or all.
pub fn models(shell: &Shell, task: Option<&str>, out: Out) -> Result<Code, CliError> {
    let task: Option<Task> = task
        .map(|t| {
            serde_json::from_value(json!(t.replace('-', "_"))).map_err(|_| {
                CliError::NotFound(format!(
                    "no task “{t}”: text_extraction, audio_transcription, analysis, translation…"
                ))
            })
        })
        .transpose()?;
    let catalog = shell.engine.catalog();
    for model in catalog
        .models
        .iter()
        .filter(|m| task.is_none_or(|t| m.tasks.contains(&t)))
    {
        let tasks: Vec<&str> = model.tasks.iter().map(|t| t.as_str()).collect();
        out.say(
            format!(
                "{:<12} {:<36} {}",
                model.provider.as_str(),
                model.id,
                tasks.join(", ")
            ),
            json!({
                "event": "model",
                "provider": model.provider,
                "id": model.id,
                "name": model.name,
                "tasks": model.tasks,
                "status": model.status,
            }),
        );
    }
    Ok(Code::Done)
}

/// The saved pipelines, by name.
pub fn pipelines(shell: &Shell, out: Out) -> Result<Code, CliError> {
    let pipelines = shell.pipelines.list();
    if pipelines.is_empty() {
        out.note("No saved pipelines: save one from New job in Kalamu.");
    }
    for p in pipelines {
        let models: Vec<String> = p.setups.iter().map(|s| s.model.clone()).collect();
        out.say(
            format!("{:<30} {:<20} {}", p.name, p.task.as_str(), models.join(", ")),
            json!({ "event": "pipeline", "id": p.id, "name": p.name, "task": p.task, "models": models }),
        );
    }
    Ok(Code::Done)
}

/// The saved pipeline named `asked`, ignoring case, or with that id.
fn find_pipeline(shell: &Shell, asked: &str) -> Result<Pipeline, CliError> {
    let all = shell.pipelines.list();
    let wanted = asked.trim();
    all.iter()
        .find(|p| p.id == wanted)
        .or_else(|| {
            all.iter()
                .find(|p| p.name.to_lowercase() == wanted.to_lowercase())
        })
        .cloned()
        .ok_or_else(|| {
            CliError::NotFound(format!(
                "no saved pipeline “{asked}”: `kalamu-cli pipelines` lists them"
            ))
        })
}

/// The job whose id starts with `asked` (as `jobs` shows it, or whole); refused when none or
/// several do.
pub fn find_job(engine: &Arc<Engine>, asked: &str) -> Result<JobId, CliError> {
    let asked = asked.trim().to_lowercase();
    if asked.is_empty() {
        return Err(CliError::Usage(
            "name a job: `kalamu-cli jobs` lists them".into(),
        ));
    }
    let found: Vec<JobId> = engine
        .jobs()?
        .into_iter()
        .map(|j| j.id)
        .filter(|id| id.to_string().starts_with(&asked))
        .collect();
    match found.as_slice() {
        [id] => Ok(*id),
        [] => Err(CliError::NotFound(format!(
            "no job “{asked}”: `kalamu-cli jobs` lists them"
        ))),
        _ => Err(CliError::Usage(format!(
            "several jobs start with “{asked}”: give more of the id"
        ))),
    }
}

/// The job as the list shows it, with Kalamu's reason when it paused the job itself.
fn summary(engine: &Engine, id: JobId) -> Result<JobSummary, CliError> {
    engine
        .jobs()?
        .into_iter()
        .find(|j| j.id == id)
        .ok_or_else(|| CliError::NotFound(format!("no job {id}")))
}

/// A job's state in a few words, with why Kalamu paused it.
fn status_words(status: JobStatus, hold: Option<&JobHold>) -> String {
    let why = match hold {
        Some(JobHold::Ceiling { limit_usd, .. }) => {
            format!(" (its ceiling of ${limit_usd:.2} reached)")
        }
        Some(JobHold::PastEstimate { estimate_usd, .. }) => {
            format!(" (past its estimate of ${estimate_usd:.2})")
        }
        Some(JobHold::Month { limit_usd, .. }) => {
            format!(" (the month's ceiling of ${limit_usd:.2} reached)")
        }
        Some(JobHold::Unreachable { provider }) => {
            format!(" ({} cannot be reached)", provider.as_str())
        }
        Some(JobHold::DiskFull { .. }) => " (the disk is full)".into(),
        Some(JobHold::NotDownloaded { model, .. }) => format!(" ({model} not downloaded)"),
        None => String::new(),
    };
    let words = match status {
        JobStatus::Pending => "not started",
        JobStatus::Running => "running",
        JobStatus::Paused => "paused",
        JobStatus::Interrupted => "interrupted",
        JobStatus::Completed => "completed",
        JobStatus::CompletedWithErrors => "completed with errors",
        JobStatus::Cancelled => "cancelled",
    };
    format!("{words}{why}")
}

fn source_stem_raw(source: &str, names_itself: bool) -> String {
    if names_itself {
        source.to_string()
    } else {
        Path::new(source)
            .file_stem()
            .map_or_else(|| "document".into(), |s| s.to_string_lossy().into_owned())
    }
}

fn sanitize_part(part: &str) -> String {
    let clean: String = part
        .chars()
        .map(|c| {
            if c.is_control() || "<>:\"/\\|?*".contains(c) {
                '-'
            } else {
                c
            }
        })
        .collect();
    clean.trim_end_matches(['.', ' ']).to_string()
}

fn file_name_for_stem(stem: &str, label: Option<&str>, suffix: &str) -> String {
    let name = match label {
        Some(label) => format!("{stem}.{label}.{suffix}"),
        None => format!("{stem}.{suffix}"),
    };
    sanitize_part(&name)
}

/// A file's name for an export: the source's name without its extension, the set-up's label
/// when the job compares several, and the format's suffix; with what Windows or macOS refuse in a
/// name (`<>:"/\|?*`, control characters, a trailing dot or space) replaced.
#[cfg(test)]
fn file_name(source: &str, label: Option<&str>, suffix: &str) -> String {
    let stem = sanitize_part(&source_stem_raw(source, false));
    file_name_for_stem(&stem, label, suffix)
}

#[cfg(test)]
mod tests {
    use super::{file_name, file_name_for_stem, sanitize_part, source_stem_raw};

    #[test]
    fn export_names_avoid_what_either_system_refuses() {
        assert_eq!(file_name("letter.pdf", None, "txt"), "letter.txt");
        assert_eq!(
            file_name("letter.pdf", Some("gemma3:12b"), "txt"),
            "letter.gemma3-12b.txt"
        );
        assert_eq!(
            file_name("a/b?.pdf", None, "p0001.page.xml"),
            "b-.p0001.page.xml"
        );
    }

    #[test]
    fn colliding_source_stems_are_disambiguated() {
        let mut names = kalamu_core::file_names::FolderNames::new();
        let stems: Vec<String> = ["a/scan.pdf", "b/Scan.pdf", "c/scan.png"]
            .into_iter()
            .map(|p| names.give(&sanitize_part(&source_stem_raw(p, false)), ""))
            .collect();
        assert_eq!(
            stems
                .iter()
                .map(|s| file_name_for_stem(s, None, "txt"))
                .collect::<Vec<_>>(),
            vec!["scan.txt", "Scan (2).txt", "scan (3).txt"]
        );
    }
}
