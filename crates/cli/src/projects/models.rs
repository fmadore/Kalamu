//! `kalamu-cli projects models`: which model read a project's documents with the fewest errors,
//! from the pages the researcher reviewed, as the project's *Models* section shows it. Nothing
//! is sent.

use std::path::PathBuf;

use clap::Args;
use kalamu_core::Task;
use kalamu_engine::{ModelScore, OnSamePages, SamePages, TaskScores};
use kalamu_shell::exports::Asked;
use serde_json::json;

use super::search::tag;
use super::{Ctx, files, find};
use crate::choose;
use crate::exit::{CliError, Code};
use crate::output::{Out, percent};

#[derive(Args)]
pub struct ModelsArgs {
    /// The project, by name (any case) or the first characters of its id.
    project: String,
    /// Only this collection's documents.
    #[arg(long)]
    collection: Option<String>,
    /// Only the documents with this tag.
    #[arg(long)]
    tag: Option<String>,
    /// Only the models used for this task (text_extraction, audio_transcription,
    /// text_correction).
    #[arg(long)]
    task: Option<String>,
    /// Write the table to this workbook (.xlsx), with a CSV beside it.
    #[arg(long, value_name = "FILE")]
    export: Option<PathBuf>,
}

/// Says, task by task, what each model's reading came to, then each two over the pages both
/// read.
pub fn models(ctx: &Ctx, args: ModelsArgs, out: Out) -> Result<Code, CliError> {
    let view = find::view(ctx, &args.project)?;
    let collection = args
        .collection
        .map(|c| find::collection(&view, &c))
        .transpose()?;
    let tag = args.tag.map(|t| tag(&view, &t)).transpose()?;
    let only = args.task.as_deref().map(choose::task).transpose()?;
    let mut scores = kalamu_shell::projects::model_scores(
        &ctx.projects,
        &ctx.shell.engine,
        view.project.id,
        collection,
        tag.as_deref(),
    )
    .map_err(files::not_read)?;
    scores
        .tasks
        .retain(|t| only.is_none_or(|task| t.task == task));
    if scores.tasks.is_empty() {
        out.note("No model has read text from these documents yet.");
    }
    for task in &scores.tasks {
        out.say(
            said(task, scores.enough_pages),
            json!({
                "event": "model_scores",
                "task": task.task,
                "models": task.models,
                "same_pages": task.same_pages,
                "enough_pages": scores.enough_pages,
            }),
        );
    }
    if let Some(file) = &args.export {
        files::table(ctx, file, Asked::Workbook, &scores.table(), out)?;
    }
    Ok(Code::Done)
}

fn said(of: &TaskScores, enough: u32) -> String {
    let mut lines = vec![format!("{}:", of.task.as_str())];
    lines.extend(of.models.iter().map(|m| row(of.task, m, enough)));
    if !of.same_pages.is_empty() {
        lines.push("On the pages both read:".into());
        lines.extend(of.same_pages.iter().map(|pair| beside(of, pair)));
    }
    lines.join("\n")
}

fn row(task: Task, m: &ModelScore, enough: u32) -> String {
    let mut line = format!("  {}\n    {} page(s) checked", named(m), m.checked);
    if m.checked > 0 {
        line.push_str(&format!("  CER {}  WER {}", percent(m.cer), percent(m.wer)));
        if m.checked < enough {
            line.push_str(" (few pages)");
        }
    }
    if m.unscored > 0 {
        line.push_str(&format!(", {} not scored", m.unscored));
    }
    if let Some(cost) = m.cost_usd {
        // A page can cost less than what is written with four figures.
        line.push_str(&match task {
            Task::AudioTranscription => format!("  ${cost:.4} an hour"),
            _ => format!("  ${cost:.6} a page"),
        });
    }
    line.push_str(&format!(
        "  last used {} in “{}”",
        m.last_used.utc_date(),
        m.last_job_name
    ));
    if m.reads_best {
        line.push_str("\n    None made fewer errors on the same pages");
    }
    line
}

/// A model with what it was asked: its prompt, that prompt's day when it was reworded since, and
/// its options.
fn named(m: &ModelScore) -> String {
    let since = m
        .prompt_since
        .map(|day| format!(" of {}", day.utc_date()))
        .unwrap_or_default();
    let with = match m.asked_with.said() {
        with if with.is_empty() => with,
        with => format!(" ({with})"),
    };
    format!("{}/{}, {}{since}{with}", m.provider, m.model, m.prompt)
}

fn beside(of: &TaskScores, pair: &SamePages) -> String {
    let side = |side: &OnSamePages| {
        let model = of.models.iter().find(|m| m.id == side.id);
        let named = model.map(named).unwrap_or_default();
        format!("{named}: CER {}", percent(Some(side.cer)))
    };
    format!(
        "  {} page(s)\n    {}\n    {}",
        pair.pages,
        side(&pair.fewer),
        side(&pair.more)
    )
}
