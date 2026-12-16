//! The commands that make and run work, each at the engine's level and through it alone: what
//! the app's New job and Start do, with the same refusals, which live in the engine (a project kept on this
//! computer, a spending ceiling, a missing key) or are asked of it (consent to send).

use std::collections::HashMap;
use std::io::{BufRead, IsTerminal, Write};
use std::path::PathBuf;

use kalamu_core::{
    Job, JobId, JobStatus, OutputDestination, Pace, PieceStatus, ProgressEvent, ProviderId,
    SourceFile, Task,
};
use kalamu_engine::{Engine, EstimateRequest, NewJob};
use serde_json::json;
use tokio::sync::broadcast::error::RecvError;

use crate::exit::{CliError, Code};
use crate::jobs::{find_job, status_words, summary};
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
    let pipeline = crate::pipelines::find(shell, &asked.pipeline)?;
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
        sample_pages: new.settings.sample_pages,
        sample_spread: new.settings.sample_spread,
    });
    // The price at the job's pace: economy mode's batches cost less than the usual price.
    let estimate_usd = match new.settings.pace {
        Pace::Fast => estimate.total_usd,
        Pace::Economy => estimate.total_economy_usd,
    };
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
            usd(estimate_usd)
        ),
        json!({
            "event": "job_created",
            "job": job.id,
            "name": job.name,
            "pipeline": pipeline.id,
            "files": job.sources.len(),
            "estimate_usd": estimate_usd,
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

/// A YouTube link named among the files (`https://…`), read as New job reads a pasted link: the
/// video is not fetched, and its title is not asked of YouTube (#476).
fn youtube_link(file: &std::path::Path) -> Option<&str> {
    file.to_str()
        .map(str::trim)
        .filter(|s| s.starts_with("https://") || s.starts_with("http://"))
}

/// The files read as New job reads them, and YouTube links as its *Read a YouTube video* does,
/// the videos first; one that cannot be read stops the command before any job is made. Each
/// file's warnings (a page too small, a recording too quiet) are said.
fn inspect(engine: &Engine, files: &[PathBuf], out: Out) -> Result<Vec<SourceFile>, CliError> {
    if files.is_empty() {
        return Err(CliError::Usage("name at least one file to read".into()));
    }
    let (links, files): (Vec<&PathBuf>, Vec<&PathBuf>) =
        files.iter().partition(|f| youtube_link(f).is_some());
    let mut sources = Vec::new();
    for link in links.iter().filter_map(|l| youtube_link(l)) {
        let video = engine
            .inspect_links(&[link])
            .pop()
            .ok_or_else(|| CliError::Other(format!("{link} cannot be read")))?
            .map_err(|e| CliError::Other(format!("{link} cannot be read: {e}")))?;
        sources.push(video);
    }
    if files.is_empty() {
        return Ok(sources);
    }
    // Resolve relative paths to absolute before storing in SQLite so `resume` from another
    // working directory, `BesideSources`, and the desktop app always find the files.
    let absolute: Vec<PathBuf> = files
        .iter()
        .map(|p| std::path::absolute(p).unwrap_or_else(|_| (*p).clone()))
        .collect();
    for (path, inspected) in absolute.iter().zip(engine.inspect(&absolute)) {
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
        JobStatus::Paused | JobStatus::Pending | JobStatus::Running => Code::Paused,
        JobStatus::Interrupted => Code::Error,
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

/// The models the catalogue offers for new work, the researcher's servers' among them, for one
/// task or all, with the reasoning levels each takes.
pub fn models(shell: &Shell, task: Option<&str>, out: Out) -> Result<Code, CliError> {
    let task: Option<Task> = task.map(crate::choose::task).transpose()?;
    let catalog = shell.engine.catalog();
    for model in catalog
        .models
        .iter()
        .filter(|m| m.is_offered() && task.is_none_or(|t| m.does(t)))
    {
        let tasks: Vec<&str> = model.tasks.iter().map(|t| t.as_str()).collect();
        // The levels `pipelines new --reasoning` takes, the one a job of the task starts at
        // marked with a star when a task is named.
        let suggested = task.and_then(|t| model.reasoning.as_ref()?.suggested(t));
        let levels = model.reasoning.as_ref().map(|r| {
            r.levels
                .iter()
                .map(|l| {
                    if Some(l.as_str()) == suggested {
                        format!("{l}*")
                    } else {
                        l.clone()
                    }
                })
                .collect::<Vec<_>>()
                .join(" ")
        });
        out.say(
            format!(
                "{:<12} {:<36} {:<46} {}",
                model.provider.as_str(),
                model.id,
                tasks.join(", "),
                levels.map_or_else(String::new, |l| format!("reasoning: {l}"))
            ),
            json!({
                "event": "model",
                "provider": model.provider,
                "id": model.id,
                "name": model.name,
                "tasks": model.tasks,
                "status": model.status,
                "reasoning": model.reasoning.as_ref().map(|r| &r.levels),
                "suggested_reasoning": suggested,
            }),
        );
    }
    Ok(Code::Done)
}
