//! A run and its steps in words, and as JSON.

use std::collections::HashSet;

use kalamu_core::{JobId, RunStatus, StepState};
use kalamu_engine::RunView;
use serde_json::json;

use crate::jobs::not_whole;
use crate::output::{short, usd};

/// Each step's number, name, state and job, for a JSON line.
pub(super) fn steps_json(view: &RunView) -> Vec<serde_json::Value> {
    view.steps
        .iter()
        .zip(&view.run.steps)
        .enumerate()
        .map(|(i, (s, step))| {
            json!({
                "step": i + 1,
                "name": step.name,
                "state": s.state,
                "needs_you": s.needs_you,
                "job": s.job.as_ref().map(|j| j.id),
                "error": step.progress.error,
            })
        })
        .collect()
}

/// A run in lines: its name and workflow, then each step's state and job.
pub(super) fn describe(view: &RunView) -> Vec<String> {
    let mut lines = vec![format!(
        "Run {} “{}” of “{}” v{}: {}",
        short(view.run.id),
        view.run.name,
        view.run.workflow_name,
        view.run.version,
        run_words(view.status)
    )];
    let mut seen: HashSet<JobId> = HashSet::new();
    for (i, (s, step)) in view.steps.iter().zip(&view.run.steps).enumerate() {
        let job = match &s.job {
            Some(j) if seen.insert(j.id) => {
                let not_whole = match j.pieces_failed + j.pieces_truncated {
                    0 => String::new(),
                    _ => format!(", {}", not_whole(j)),
                };
                format!(
                    ", job {} ({} of {} pieces{not_whole}, {})",
                    short(j.id),
                    j.pieces_finished,
                    j.pieces_total,
                    usd(j.cost_usd)
                )
            }
            _ => String::new(),
        };
        let error = step
            .progress
            .error
            .as_deref()
            .map_or_else(String::new, |e| format!(" ({e})"));
        lines.push(format!(
            "  {}. {}: {}{error}{job}",
            i + 1,
            step.name,
            step_words(s.state)
        ));
    }
    lines
}

pub(super) fn run_words(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Running => "running",
        RunStatus::NeedsYou => "waits for you",
        RunStatus::Finished => "finished",
        RunStatus::Stopped => "stopped",
    }
}

pub(super) fn step_words(state: StepState) -> &'static str {
    match state {
        StepState::Waiting => "waiting for the step it reads",
        StepState::Running => "running",
        StepState::Paused => "paused",
        StepState::Review => "finished, waiting for your review",
        StepState::Attention => "finished with pieces not read",
        StepState::Done => "done",
        StepState::DoneWithErrors => "done, some pieces not read",
        StepState::Cancelled => "cancelled",
        StepState::Blocked => "cannot start: the step it reads was cancelled or deleted",
        StepState::Failed => "could not start",
    }
}
