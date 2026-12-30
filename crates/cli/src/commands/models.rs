//! `models`: the catalogue's models for new work.

use kalamu_core::Task;
use serde_json::json;

use crate::exit::{CliError, Code};
use crate::output::Out;
use crate::shell::Shell;

/// The models the catalogue offers for new work, the researcher's servers' and the decision
/// models among them, for one task or all, with the reasoning levels each takes or the
/// resolutions it reads pages at.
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
        .all_models()
        .filter(|m| m.is_offered() && task.is_none_or(|t| m.does(t)))
    {
        let tasks: Vec<&str> = model.listed_tasks().iter().map(|t| t.as_str()).collect();
        // The levels `pipelines new --reasoning` takes, the one a job of the task starts at
        // marked with a star when a task is named.
        let suggested = task.and_then(|t| model.reasoning.as_ref()?.suggested(t));
        let levels = model.reasoning.as_ref().map(|r| {
            let names = r.levels.iter().map(String::as_str);
            format!("reasoning: {}", starred(names, suggested))
        });
        // The resolutions `--resolution` takes, a decision model's only choice: it does one task,
        // so the one a job starts at is always starred.
        let resolution = model.resolution(None);
        let resolutions = (!model.resolutions.is_empty()).then(|| {
            let names = model.resolutions.iter().map(|r| r.name.as_str());
            format!("resolution: {}", starred(names, resolution.as_deref()))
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
                levels.or(resolutions).unwrap_or_default()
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
                "resolutions": model.resolutions,
                "suggested_resolution": resolution,
            }),
        );
    }
    Ok(Code::Done)
}

/// `names` on one line, the one a job starts at marked with a star.
fn starred<'a>(names: impl Iterator<Item = &'a str>, start: Option<&str>) -> String {
    names
        .map(|n| {
            if Some(n) == start {
                format!("{n}*")
            } else {
                n.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}
