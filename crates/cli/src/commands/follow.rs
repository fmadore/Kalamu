//! A job followed until it ends, its progress said; Ctrl+C pauses it.

use std::collections::HashMap;

use kalamu_core::{Job, JobId, JobStatus, PieceStatus, ProgressEvent};
use serde_json::json;
use tokio::sync::broadcast::error::RecvError;

use crate::exit::{CliError, Code};
use crate::jobs::{status_words, summary};
use crate::output::{Out, short, usd};
use crate::shell::Shell;

/// How a job followed to its end is set going.
#[derive(Clone, Copy)]
pub(crate) enum Begin {
    /// Started or resumed where it stopped.
    Start,
    /// Its failed pieces put back, then started.
    Retry,
}

/// What a batch waited for says: its size, and when the job's other pieces wait for it, that
/// they do.
pub(crate) fn batch_words(pieces: u32, rest_waits: bool) -> String {
    let others = if rest_waits {
        "; the job's other pieces wait until these are back: sent now, they could cost more than \
         it may spend"
    } else {
        ""
    };
    format!(
        "{pieces} piece(s) sent to the provider's batch service: waiting for its answer{others}"
    )
}

/// Starts the job (its failed pieces put back first, for [`Begin::Retry`]) and writes its
/// progress until it ends; Ctrl+C pauses it, waits for the pieces in flight to finish (Ctrl+C
/// again stops them at once), and ends with [`Code::Interrupted`].
pub(crate) async fn follow(
    shell: &Shell,
    job: &Job,
    begin: Begin,
    out: Out,
) -> Result<Code, CliError> {
    let engine = &shell.engine;
    // A resumed or retried step can start more jobs after its own JobFinished event.
    let step = engine.job_step(job.id)?;
    let mut events = engine.subscribe();
    match begin {
        Begin::Start => engine.start(job.id)?,
        Begin::Retry => engine.retry_failed(job.id)?,
    }
    let files: HashMap<_, _> = job
        .sources
        .iter()
        .map(|s| (s.id, s.file_name.clone()))
        .collect();
    let labels: HashMap<_, _> = job.setups.iter().map(|s| (s.id, s.label.clone())).collect();
    let mut interrupted = false;
    let mut cancel = crate::session::cancel_handle();
    let (mut total, mut finished) = (0u32, 0u32);
    let status = loop {
        let event = tokio::select! {
            event = events.recv() => event,
            _ = cancel.next() => {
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
            ProgressEvent::BatchWaiting {
                pieces, rest_waits, ..
            } => out.note(batch_words(pieces, rest_waits)),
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
    crate::jobs::print_warnings(engine, job, out)?;
    if let Some(left) = engine.unplaced(job) {
        crate::jobs::say_unplaced(job, &left, out);
    }
    // Keep the job's progress and job_finished contract, then follow any dependent steps.
    if let Some(step) = step
        && !step.view.run.cancelled
        && !interrupted
    {
        return crate::workflows::runs::follow(shell, step.view.run.id, events, out).await;
    }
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
        | ProgressEvent::JobHoldChanged { job_id }
        | ProgressEvent::JobFinished { job_id, .. }
        | ProgressEvent::ModelLoaded { job_id, .. } => *job_id == id,
        ProgressEvent::StepStarted { .. } | ProgressEvent::RunChanged { .. } => false,
    }
}
