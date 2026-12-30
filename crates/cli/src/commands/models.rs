//! `models`: the catalogue's models for new work.

use kalamu_core::Task;
use serde_json::json;

use crate::exit::{CliError, Code};
use crate::output::Out;
use crate::shell::Shell;

/// The models the catalogue offers for new work, the researcher's servers' among them, for one
/// task or all, with the reasoning levels each takes.
pub fn models(shell: &Shell, task: Option<&str>, out: Out) -> Result<Code, CliError> {
    let task: Option<Task> = task.map(crate::choose::task).transpose()?;
    // As Settings says under its list's date: the list kept from the last check is not used.
    if kalamu_shell::catalog::kept_refused(&shell.data.join("catalog.json")) {
        out.note(
            "The latest model list from Kalamu's repository failed Kalamu's checks, so it is not \
             used: the list bundled with Kalamu is.",
        );
    }
    let catalog = shell.engine.catalog();
    for model in catalog
        .models
        .iter()
        .filter(|m| m.is_offered() && task.is_none_or(|t| m.does(t)))
    {
        let tasks: Vec<&str> = model.listed_tasks().iter().map(|t| t.as_str()).collect();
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
        // What an offline model is good for, on a line of its own under it.
        let good_for = model
            .good_for
            .as_ref()
            .map_or_else(String::new, |g| format!("\n{:<12} good for: {g}", ""));
        // And what it is published under, with its publisher's page.
        let licence = model.licence.as_ref().map_or_else(String::new, |l| {
            format!("\n{:<12} licence: {} ({})", "", l.name, l.page)
        });
        out.say(
            format!(
                "{:<12} {:<36} {:<46} {}{good_for}{licence}",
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
                "tasks": model.listed_tasks(),
                "status": model.status,
                "good_for": model.good_for,
                "licence": model.licence,
                "reasoning": model.reasoning.as_ref().map(|r| &r.levels),
                "suggested_reasoning": suggested,
            }),
        );
    }
    Ok(Code::Done)
}
