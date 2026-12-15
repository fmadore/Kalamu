//! The jobs already made: listed, looked at, and exported again, each through the engine alone.

use std::path::Path;
use std::sync::Arc;

use kalamu_core::{JobHold, JobId, JobStatus, JobSummary};
use kalamu_engine::Engine;
use serde_json::json;

use crate::exit::{CliError, Code};
use crate::output::{Out, short, usd};
use crate::shell::Shell;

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
/// researcher's corrections applied, nothing sent. The engine names and writes the files, as
/// the app's own writes do ([`Engine::export_to`]).
pub fn export(
    shell: &Shell,
    job: &str,
    format: &str,
    to: &Path,
    out: Out,
) -> Result<Code, CliError> {
    let id = find_job(&shell.engine, job)?;
    let format = crate::choose::format(format)?;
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
    // Absolute, as `run --out` makes it, so that a file is never written over its source.
    let to = std::path::absolute(to).unwrap_or_else(|_| to.to_path_buf());
    let exported = shell.engine.export_to(id, format, &to)?;
    for path in &exported.files {
        out.say(
            format!("wrote {}", path.display()),
            json!({ "event": "written", "file": path }),
        );
    }
    if !exported.problems.is_empty() {
        return Err(CliError::Other(exported.problems.join("; ")));
    }
    if exported.files.is_empty() {
        let state = summary(&shell.engine, id)?;
        if matches!(
            state.status,
            JobStatus::Completed | JobStatus::CompletedWithErrors
        ) && state.pieces_finished > 0
        {
            return Err(CliError::Usage(format!(
                "this job has no {} files (its model or sources do not produce them)",
                format.extension()
            )));
        }
        out.note("Nothing to write: the job has no results yet.");
    }
    Ok(Code::Done)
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
pub(crate) fn summary(engine: &Engine, id: JobId) -> Result<JobSummary, CliError> {
    engine
        .jobs()?
        .into_iter()
        .find(|j| j.id == id)
        .ok_or_else(|| CliError::NotFound(format!("no job {id}")))
}

/// A job's state in a few words, with why Kalamu paused it.
pub(crate) fn status_words(status: JobStatus, hold: Option<&JobHold>) -> String {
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
