//! Saved workflows: listed, shown, made from saved pipelines and changed step by step
//! ([`steps`]), saved from a file, copied, deleted, exported to cite or share and imported,
//! through the app's workflow library in the same folder (`workflows/`), so the app's Workflows
//! offers what is saved here and the other way round. Their runs are in [`runs`].

pub mod runs;
pub mod steps;

use std::path::{Path, PathBuf};

use clap::Subcommand;
use kalamu_core::{OutputDestination, StepInput};
use kalamu_prompts::{Workflow, WorkflowLibrary};
use serde_json::json;

use crate::exit::{CliError, Code};
use crate::output::Out;
use crate::pipelines::{read_file, write_record};
use crate::shell::Shell;

#[derive(Subcommand)]
pub enum WorkflowsAction {
    /// Show one workflow: each step's model, prompt, what it reads and whether it waits for a
    /// review.
    Show {
        /// The workflow, by name (any case) or id.
        workflow: String,
    },
    /// Make a workflow from saved pipelines (--step), prompts (--prompt), or a ready-made
    /// example (--example): each step reads the latest text before it that it can read, as
    /// Workflows' editor adds steps.
    New {
        /// The workflow's name (with --example, defaults to the example's name when omitted).
        name: Option<String>,
        /// A saved pipeline as the next step, by name (any case) or id; repeat for each step.
        #[arg(long = "step", value_name = "PIPELINE", conflicts_with = "example")]
        steps: Vec<String>,
        /// Start from one of Kalamu's ready-made examples: letters, interviews, library,
        /// translated, or ocr-keep-layout.
        #[arg(long, value_name = "EXAMPLE")]
        example: Option<steps::ExampleArg>,
        /// Explicit language code (such as fr or en) for --example ocr-keep-layout (Tesseract)
        /// or --example translated (target language).
        #[arg(long, value_name = "CODE", requires = "example")]
        language: Option<String>,
    },
    /// Add, move, remove or change a saved workflow's steps, as Workflows' editor does; each
    /// change is saved as the workflow's next version.
    Step {
        #[command(subcommand)]
        action: steps::StepAction,
    },
    /// Save a workflow from a JSON file: one `workflows show --json` wrote, changed, or written
    /// by hand. Saving under a workflow's name makes its next version.
    Save {
        /// The JSON file; - for the standard input.
        file: PathBuf,
        /// Save over the workflow already saved under its name or id, as its next version.
        #[arg(long)]
        replace: bool,
    },
    /// Make a copy of a workflow under a new name, as its own first version.
    Duplicate {
        /// The workflow, by name (any case) or id.
        workflow: String,
        /// The copy's name; a number is added when it is taken.
        #[arg(long)]
        name: String,
    },
    /// Delete a saved workflow; its runs, their jobs and results stay.
    Delete {
        /// The workflow, by name (any case) or id.
        workflow: String,
        /// Do not ask for confirmation first.
        #[arg(long, short = 'y')]
        yes: bool,
    },
    /// Write a workflow's record to cite or share: a JSON file another Kalamu imports, and the
    /// same as Markdown beside it, for a methods section.
    Export {
        /// The workflow, by name (any case) or id.
        workflow: String,
        /// The JSON file to write (.json is added); the Markdown goes beside it.
        file: PathBuf,
        /// Replace the JSON file when one is already there.
        #[arg(long)]
        replace: bool,
    },
    /// Add a workflow shared as a JSON file, with the prompts it brings.
    Import {
        /// The JSON file a Kalamu exported.
        file: PathBuf,
    },
}

/// `workflows` and its subcommands.
pub fn dispatch(
    shell: &Shell,
    action: Option<WorkflowsAction>,
    out: Out,
) -> Result<Code, CliError> {
    match action {
        None => list(shell, out),
        Some(WorkflowsAction::Show { workflow }) => show(shell, &workflow, out),
        Some(WorkflowsAction::New {
            name,
            steps,
            example,
            language,
        }) => match example {
            Some(kind) => steps::new_example(
                shell,
                name.as_deref(),
                kind.into(),
                language.as_deref(),
                out,
            ),
            None => {
                let name = name.ok_or_else(|| {
                    CliError::Usage("a workflow needs a name (or pass --example)".into())
                })?;
                if steps.is_empty() {
                    return Err(CliError::Usage(
                        "pass at least one --step PIPELINE, or --example EXAMPLE".into(),
                    ));
                }
                steps::new(shell, &name, &steps, out)
            }
        },
        Some(WorkflowsAction::Step { action }) => steps::dispatch(shell, action, out),
        Some(WorkflowsAction::Save { file, replace }) => save(shell, &file, replace, out),
        Some(WorkflowsAction::Duplicate { workflow, name }) => {
            duplicate(shell, &workflow, &name, out)
        }
        Some(WorkflowsAction::Delete { workflow, yes }) => delete(shell, &workflow, yes, out),
        Some(WorkflowsAction::Export {
            workflow,
            file,
            replace,
        }) => export(shell, &workflow, &file, replace, out),
        Some(WorkflowsAction::Import { file }) => import(shell, &file, out),
    }
}

/// The app's workflow library, in the data folder the command line holds: opened when a command
/// needs it, as nothing else writes the folder meanwhile.
pub(crate) fn library(shell: &Shell) -> Result<WorkflowLibrary, CliError> {
    WorkflowLibrary::open(&shell.data.join("workflows"))
        .map_err(|e| CliError::Other(format!("the saved workflows cannot be opened: {e}")))
}

/// The saved workflows, by name.
pub fn list(shell: &Shell, out: Out) -> Result<Code, CliError> {
    let workflows = library(shell)?.list();
    if workflows.is_empty() {
        out.note(
            "No saved workflows: make one in Kalamu's Workflows, or save one with \
             `kalamu-cli workflows save`.",
        );
    }
    for w in workflows {
        let steps: Vec<&str> = w.steps.iter().map(|s| s.pipeline.name.as_str()).collect();
        out.say(
            format!("{:<30} v{:<3} {}", w.name, w.version, steps.join(" → ")),
            json!({
                "event": "workflow",
                "id": w.id,
                "name": w.name,
                "version": w.version,
                "steps": steps,
            }),
        );
    }
    Ok(Code::Done)
}

/// One workflow in full: with `--json`, the workflow itself, which `workflows save` reads back.
pub fn show(shell: &Shell, asked: &str, out: Out) -> Result<Code, CliError> {
    let workflow = find(&library(shell)?, asked)?;
    if out.json {
        out.say("", json!({ "event": "workflow", "workflow": workflow }));
        return Ok(Code::Done);
    }
    for line in describe(shell, &workflow) {
        out.note(line);
    }
    Ok(Code::Done)
}

/// A workflow read from a JSON file and saved as the app's Workflows saves one: checked by the
/// library (a name, a model for each step, inputs that read an earlier step's text, a language
/// for a translation), its prompts and models checked here as the editor only offers those
/// there are. One already saved under its name or id is saved over, as its next version, only
/// with `replace`.
pub fn save(shell: &Shell, file: &Path, replace: bool, out: Out) -> Result<Code, CliError> {
    let text = if file.as_os_str() == "-" {
        crate::session::read_stdin_to_string()
            .map_err(|e| CliError::Other(format!("the standard input cannot be read: {e}")))?
    } else {
        read_file(file)?
    };
    let value: serde_json::Value = serde_json::from_str(&text)
        .map_err(|e| CliError::Usage(format!("{} is not JSON: {e}", file.display())))?;
    // What `workflows show --json` writes, or the workflow alone.
    let value = match value.get("workflow") {
        Some(inner) if inner.is_object() => inner.clone(),
        _ => value,
    };
    let mut workflow: Workflow = serde_json::from_value(value).map_err(|e| {
        CliError::Usage(format!(
            "{} does not hold a workflow as `workflows show --json` writes it: {e}",
            file.display()
        ))
    })?;
    let mut library = library(shell)?;
    let saved = library.list();
    let by_id = saved
        .iter()
        .find(|w| !workflow.id.is_empty() && w.id == workflow.id);
    // An id not given by this folder (a workflow from another computer) is a new workflow.
    if by_id.is_none() {
        workflow.id = String::new();
    }
    let name = workflow.name.trim().to_lowercase();
    let by_name = saved.iter().find(|w| w.name.to_lowercase() == name);
    if let (Some(a), Some(b)) = (by_id, by_name)
        && a.id != b.id
    {
        return Err(CliError::Usage(format!(
            "another workflow is already named “{}”: give this one another name",
            b.name
        )));
    }
    if let Some(existing) = by_id.or(by_name) {
        if !replace {
            return Err(CliError::Usage(format!(
                "a workflow “{}” is already saved: add --replace to save this as its next version",
                existing.name
            )));
        }
        workflow.id = existing.id.clone();
    }
    check_parts(shell, &workflow)?;
    let saved = library
        .save(workflow)
        .map_err(|e| CliError::Usage(format!("the workflow cannot be saved: {e}")))?;
    out.say(
        format!(
            "Saved workflow “{}”, version {}.",
            saved.name, saved.version
        ),
        json!({ "event": "workflow_saved", "workflow": saved }),
    );
    Ok(Code::Done)
}

/// A copy of a workflow under a name not yet taken, as its own first version, as Workflows'
/// *Duplicate* makes it.
pub fn duplicate(shell: &Shell, asked: &str, name: &str, out: Out) -> Result<Code, CliError> {
    let mut library = library(shell)?;
    let workflow = find(&library, asked)?;
    if name.trim().is_empty() {
        return Err(CliError::Usage("a workflow needs a name".into()));
    }
    let copy = library
        .duplicate(&workflow.id, name)
        .map_err(|e| CliError::Other(format!("the workflow cannot be copied: {e}")))?;
    out.say(
        format!("Copied “{}” as “{}”.", workflow.name, copy.name),
        json!({ "event": "workflow_saved", "workflow": copy, "copy_of": workflow.id }),
    );
    Ok(Code::Done)
}

/// A saved workflow deleted; the runs started from it keep their frozen copy, their jobs and
/// results. Asked first at a terminal; refused without `--yes` elsewhere.
pub fn delete(shell: &Shell, asked: &str, yes: bool, out: Out) -> Result<Code, CliError> {
    let mut library = library(shell)?;
    let workflow = find(&library, asked)?;
    let question = format!(
        "Delete the workflow “{}”? Its runs, their jobs and results stay. [y/N] ",
        workflow.name
    );
    if !yes && !crate::commands::confirmed(out, &question) {
        return Err(CliError::Usage(
            "nothing deleted: run again with --yes to delete without being asked".into(),
        ));
    }
    library
        .delete(&workflow.id)
        .map_err(|e| CliError::Other(format!("the workflow cannot be deleted: {e}")))?;
    out.say(
        format!("Deleted workflow “{}”.", workflow.name),
        json!({ "event": "workflow_deleted", "id": workflow.id, "name": workflow.name }),
    );
    Ok(Code::Done)
}

/// A workflow's record written as the app's *Export* writes it
/// ([`kalamu_engine::Engine::workflow_file`]): each step's pipeline record, prompts included,
/// as JSON another Kalamu imports, and the same as Markdown beside it.
pub fn export(
    shell: &Shell,
    asked: &str,
    file: &Path,
    replace: bool,
    out: Out,
) -> Result<Code, CliError> {
    let workflow = find(&library(shell)?, asked)?;
    let record = shell.engine.workflow_file(workflow.clone())?;
    let json = record
        .to_json()
        .map_err(|e| CliError::Other(format!("the workflow's record cannot be made: {e}")))?;
    let (json_path, markdown_path) = write_record(file, replace, &json, &record.to_markdown())?;
    out.say(
        format!(
            "Exported workflow “{}” to {} and {}.",
            workflow.name,
            json_path.display(),
            markdown_path.display()
        ),
        json!({
            "event": "workflow_exported",
            "id": workflow.id,
            "name": workflow.name,
            "json": json_path,
            "markdown": markdown_path,
        }),
    );
    Ok(Code::Done)
}

/// A workflow shared as a JSON file added, with its prompts, as the app's *Import* adds it:
/// under a name not yet taken, without the sharer's output folders, a prompt identical to one
/// here used as it is and any other a new prompt of the researcher's own.
pub fn import(shell: &Shell, file: &Path, out: Out) -> Result<Code, CliError> {
    let text = read_file(file)?;
    let mut library = library(shell)?;
    let saved = shell
        .engine
        .with_prompts(|prompts| library.import(&text, prompts))
        .map_err(|e| CliError::Other(format!("{} cannot be imported: {e}", file.display())))?;
    out.say(
        format!(
            "Imported workflow “{}” ({} step(s)).",
            saved.name,
            saved.steps.len()
        ),
        json!({ "event": "workflow_imported", "workflow": saved }),
    );
    Ok(Code::Done)
}

/// The saved workflow with the id `asked`, or named so, ignoring case.
pub(crate) fn find(library: &WorkflowLibrary, asked: &str) -> Result<Workflow, CliError> {
    let all = library.list();
    let wanted = asked.trim();
    all.iter()
        .find(|w| w.id == wanted)
        .or_else(|| {
            all.iter()
                .find(|w| w.name.to_lowercase() == wanted.to_lowercase())
        })
        .cloned()
        .ok_or_else(|| {
            CliError::NotFound(format!(
                "no saved workflow “{asked}”: `kalamu-cli workflows` lists them"
            ))
        })
}

/// Refuses a workflow from a file whose steps name a model the catalogue lacks or a prompt not
/// in the library: the editor only offers those there are, and a run would refuse it.
fn check_parts(shell: &Shell, workflow: &Workflow) -> Result<(), CliError> {
    let catalog = shell.engine.catalog();
    for (i, step) in workflow.steps.iter().enumerate() {
        for setup in &step.pipeline.setups {
            if catalog.model(&setup.provider, &setup.model).is_none() {
                return Err(CliError::Usage(format!(
                    "step {} names {}/{}, which Kalamu's model list does not have: \
                     `kalamu-cli models` lists them",
                    i + 1,
                    setup.provider.as_str(),
                    setup.model
                )));
            }
            if let Some(id) = &setup.preset_id
                && shell.engine.with_prompts(|p| p.get(id)).is_err()
            {
                return Err(CliError::Usage(format!(
                    "step {} names the prompt {id}, which is not saved: `kalamu-cli prompts` \
                     lists them",
                    i + 1
                )));
            }
        }
    }
    Ok(())
}

/// A workflow in lines: its name and version, then each step's task, model, prompt, what it
/// reads, whether it waits for a review, and where its results go.
fn describe(shell: &Shell, workflow: &Workflow) -> Vec<String> {
    let mut lines = vec![format!(
        "Workflow “{}” ({}), version {}",
        workflow.name, workflow.id, workflow.version
    )];
    for (i, step) in workflow.steps.iter().enumerate() {
        let p = &step.pipeline;
        lines.push(format!("  {}. {} ({})", i + 1, p.name, p.task.as_str()));
        for setup in &p.setups {
            let prompt = setup.preset_id.as_deref().map_or_else(
                || "the task's default".to_string(),
                |id| {
                    shell
                        .engine
                        .with_prompts(|l| l.get(id))
                        .map_or_else(|_| format!("{id} (no longer saved)"), |p| p.name)
                },
            );
            lines.push(format!(
                "     model    {}/{}, prompt {prompt}",
                setup.provider.as_str(),
                setup.model
            ));
        }
        lines.push(format!(
            "     reads    {}",
            match step.input {
                StepInput::Sources => "the files the run is started on".to_string(),
                StepInput::Step { step } => format!("the corrected text of step {}", step + 1),
            }
        ));
        if step.review {
            lines.push("     waits    for your review before the steps that read it".into());
        }
        lines.push(format!(
            "     results  {}",
            match &p.destination {
                OutputDestination::BesideSources => "beside the files read".to_string(),
                OutputDestination::Folder(folder) => folder.clone(),
            }
        ));
    }
    lines
}
