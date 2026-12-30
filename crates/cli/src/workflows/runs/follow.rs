//! A run followed until nothing more runs on its own, each step's progress said.

use std::collections::{HashMap, HashSet};
use std::time::Duration;

use kalamu_core::{JobId, PieceStatus, ProgressEvent, RunId, RunStatus, StepState};
use kalamu_engine::RunView;
use serde_json::json;
use tokio::sync::broadcast::{Receiver, error::RecvError};

use super::{describe, run_words, steps_json};
use crate::exit::{CliError, Code};
use crate::jobs::status_words;
use crate::output::{Out, short, usd};
use crate::shell::Shell;

/// How often a run followed is looked at, to tell when nothing more runs on its own.
const LOOK: Duration = Duration::from_millis(300);

/// Writes a run's progress until nothing more runs on its own: every step finished, a step
/// waiting for the researcher (a review, pieces not read, a job paused at its ceiling or by
/// Ctrl+C), or the run stopped. Each step's job is started by the engine as the step before it
/// ends, so the program stays while they run; when this listener fell behind and may have missed
/// a start, the run says which steps have a job. Ctrl+C pauses the run's running jobs, as it
/// pauses a job `run` follows (Ctrl+C again stops them at once).
pub(crate) async fn follow(
    shell: &Shell,
    id: RunId,
    mut events: Receiver<ProgressEvent>,
    out: Out,
) -> Result<Code, CliError> {
    let engine = &shell.engine;
    // The run's jobs, by id: which step each is, and its files' names.
    let mut jobs: HashMap<JobId, (u32, HashMap<kalamu_core::SourceId, String>)> = HashMap::new();
    let know = |job: JobId, step: u32, jobs: &mut HashMap<_, _>| {
        let files = engine
            .job(job)
            .map(|j| {
                j.sources
                    .iter()
                    .map(|s| (s.id, s.file_name.clone()))
                    .collect()
            })
            .unwrap_or_default();
        jobs.insert(job, (step, files));
    };
    let view = engine.run_view(id)?;
    for (i, step) in view.steps.iter().enumerate() {
        if let Some(job) = &step.job {
            know(job.id, i as u32, &mut jobs);
        }
    }
    let names: Vec<String> = view.run.steps.iter().map(|s| s.name.clone()).collect();
    let name = |step: u32| names.get(step as usize).map_or("?", String::as_str);
    let mut told: HashSet<JobId> = HashSet::new();
    let mut started = |step: u32, job: JobId, jobs: &mut HashMap<_, _>| {
        know(job, step, jobs);
        if !told.insert(job) {
            return;
        }
        out.say(
            format!(
                "Step {} “{}” started: job {}",
                step + 1,
                name(step),
                short(job)
            ),
            json!({
                "event": "step_started",
                "run": id,
                "step": step + 1,
                "job": job,
            }),
        );
    };
    let mut look = tokio::time::interval(LOOK);
    let mut interrupted = false;
    let mut cancel = crate::session::cancel_handle();
    let mut cancel_open = true;
    // The run as last seen with nothing running, to tell a settled run from a step between
    // its input finishing and its job starting: twice the same, nothing heard between.
    let mut seen: Option<RunStatus> = None;
    let view = loop {
        tokio::select! {
            event = events.recv() => {
                let event = match event {
                    Ok(event) => event,
                    Err(RecvError::Lagged(_)) => {
                        // A step is recorded in its run before its start is said.
                        for (i, step) in engine.run_view(id)?.steps.iter().enumerate() {
                            if let Some(job) = &step.job
                                && !jobs.contains_key(&job.id)
                            {
                                started(i as u32, job.id, &mut jobs);
                            }
                        }
                        continue;
                    }
                    Err(RecvError::Closed) => break engine.run_view(id)?,
                };
                match &event {
                    ProgressEvent::StepStarted { run_id, step, job_id } if *run_id == id => {
                        seen = None;
                        started(*step, *job_id, &mut jobs);
                    }
                    ProgressEvent::RunChanged { run_id } if *run_id == id => seen = None,
                    _ => {
                        let Some(job) = job_of(&event) else { continue };
                        let Some((step, files)) = jobs.get(&job) else { continue };
                        seen = None;
                        said(&event, *step, name(*step), files, id, out);
                    }
                }
            }
            _ = look.tick() => {
                let view = engine.run_view(id)?;
                let running = view
                    .steps
                    .iter()
                    .filter_map(|s| s.job.as_ref())
                    .any(|j| engine.is_running(j.id));
                if view.status == RunStatus::Running || running {
                    seen = None;
                } else if seen == Some(view.status) {
                    break view;
                } else {
                    seen = Some(view.status);
                }
            }
            got = cancel.next(), if cancel_open => {
                if !got {
                    cancel_open = false;
                    continue;
                }
                out.note(if interrupted {
                    "Stopping now: a piece cut short is done again on resume…"
                } else {
                    "Pausing the run: the pieces in progress finish first, and are kept. \
                     Ctrl+C again stops now…"
                });
                interrupted = true;
                for job in jobs.keys() {
                    if engine.is_running(*job) {
                        engine.pause(*job);
                    }
                }
            }
        }
    };
    Ok(ended(&view, interrupted, out))
}

/// The job an event is about, if any.
fn job_of(event: &ProgressEvent) -> Option<JobId> {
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
        | ProgressEvent::ModelLoaded { job_id, .. } => Some(*job_id),
        ProgressEvent::StepStarted { .. }
        | ProgressEvent::RunChanged { .. }
        | ProgressEvent::AnswersAwaited { .. } => None,
    }
}

/// One event of a step's job: a JSON line with `--json`, a few words for a person when a piece
/// ends, a file is written or the job ends.
fn said(
    event: &ProgressEvent,
    step: u32,
    name: &str,
    files: &HashMap<kalamu_core::SourceId, String>,
    run: RunId,
    out: Out,
) {
    if out.json {
        out.say(
            "",
            json!({ "event": "progress", "run": run, "step": step + 1, "progress": event }),
        );
        return;
    }
    let file = |id: &kalamu_core::SourceId| files.get(id).map_or("?", String::as_str);
    match event {
        ProgressEvent::PieceUpdated {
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
            out.note(format!(
                "[step {}] {}{piece}: {what}",
                step + 1,
                file(source_id)
            ));
        }
        ProgressEvent::SourceExported { files: written, .. } => {
            for f in written {
                out.note(format!("  wrote {f}"));
            }
        }
        ProgressEvent::SourceFailed {
            source_id, error, ..
        } => out.note(format!("[step {}] {}: {error}", step + 1, file(source_id))),
        ProgressEvent::BatchWaiting {
            pieces, rest_waits, ..
        } => out.note(format!(
            "[step {}] {}",
            step + 1,
            crate::commands::batch_words(*pieces, *rest_waits)
        )),
        ProgressEvent::JobFinished { status, .. } => out.note(format!(
            "Step {} “{name}” ended: {}",
            step + 1,
            status_words(*status, None)
        )),
        _ => {}
    }
}

/// The run as it ended: each step's state, what the researcher can do next, and the exit code
/// a script reads: done, waiting for a review (9), unfinished (6), paused (7), or stopped with
/// Ctrl+C (130).
pub(super) fn ended(view: &RunView, interrupted: bool, out: Out) -> Code {
    let states: Vec<StepState> = view.steps.iter().map(|s| s.state).collect();
    let has = |state: StepState| states.contains(&state);
    let code = match view.status {
        _ if interrupted && has(StepState::Paused) => Code::Interrupted,
        RunStatus::NeedsYou if has(StepState::Paused) => Code::Paused,
        RunStatus::NeedsYou if has(StepState::Attention) => Code::Unfinished,
        RunStatus::NeedsYou => Code::Waiting,
        RunStatus::Finished if has(StepState::DoneWithErrors) => Code::Unfinished,
        RunStatus::Finished => Code::Done,
        RunStatus::Stopped => Code::Unfinished,
        RunStatus::Running => Code::Paused,
    };
    let cost: f64 = view
        .steps
        .iter()
        .filter_map(|s| s.job.as_ref()?.cost_usd)
        .sum();
    if !out.json {
        for line in describe(view).into_iter().skip(1) {
            out.note(line);
        }
        for (i, step) in view.steps.iter().enumerate() {
            let n = i + 1;
            let run = short(view.run.id);
            let hint = match step.state {
                StepState::Review => format!(
                    "Step {n} waits for your review: check its results in Kalamu (or with \
                     `kalamu-cli text`), then `kalamu-cli runs approve {run} {n}`."
                ),
                StepState::Attention => format!(
                    "Step {n} has pieces that could not be read: `kalamu-cli retry {}` reads \
                     them again, or `kalamu-cli runs approve {run} {n}` goes on with what was \
                     read.",
                    step.job.as_ref().map(|j| short(j.id)).unwrap_or_default()
                ),
                StepState::Paused => {
                    format!("Step {n} is paused: `kalamu-cli runs resume {run}` goes on.")
                }
                _ => continue,
            };
            out.note(hint);
        }
    }
    out.say(
        format!(
            "Run {} “{}” {}: cost {}",
            short(view.run.id),
            view.run.name,
            run_words(view.status),
            usd(Some(cost))
        ),
        json!({
            "event": "run_ended",
            "run": view.run.id,
            "name": view.run.name,
            "status": view.status,
            "cost_usd": cost,
            "steps": steps_json(view),
        }),
    );
    code
}
