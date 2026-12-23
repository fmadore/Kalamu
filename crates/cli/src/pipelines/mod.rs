//! Saved pipelines: listed, shown, made from what is typed, replaced and deleted, exported to
//! cite or share and imported. A pipeline made here is the file New job's **Save as a pipeline**
//! writes, in the same folder, so the app offers it too and `run` runs it by name; one exported
//! here is the record the app's *Export* writes, and the app imports it. What a pipeline is
//! made of, checked, is `make.rs`'s, which `run` also uses when no pipeline is named.

mod checks;
mod choices;
mod make;
mod questions;

pub use choices::Choices;
pub use make::{NewPipeline, NewPipelineArgs, made, new, task_of};

use std::path::{Path, PathBuf};

use clap::Subcommand;
use kalamu_core::{ExportFormat, OutputDestination, Pace, Task};
use kalamu_prompts::Pipeline;
use serde_json::json;

use crate::exit::{CliError, Code};
use crate::output::Out;
use crate::shell::Shell;

#[derive(Subcommand)]
pub enum PipelinesAction {
    /// Show one pipeline: its model, prompt, reasoning, languages, formats and folder.
    Show {
        /// The pipeline, by name (any case) or id.
        pipeline: String,
    },
    /// Save a pipeline made of one model or several (each a set-up, compared), a prompt and
    /// their settings, for `run`.
    New(Box<NewPipelineArgs>),
    /// Delete a saved pipeline; the jobs made with it keep what they ran.
    Delete {
        /// The pipeline, by name (any case) or id.
        pipeline: String,
    },
    /// Write a pipeline's record to cite or share: a JSON file another Kalamu imports, and the
    /// same as Markdown beside it, for a methods section.
    Export {
        /// The pipeline, by name (any case) or id.
        pipeline: String,
        /// The JSON file to write (.json is added); the Markdown goes beside it.
        file: PathBuf,
        /// Replace the JSON file when one is already there.
        #[arg(long)]
        replace: bool,
    },
    /// Add a pipeline shared as a JSON file, with the prompts it brings.
    Import {
        /// The JSON file a Kalamu exported.
        file: PathBuf,
    },
}

/// `pipelines` and its subcommands.
pub fn dispatch(
    shell: &mut Shell,
    action: Option<PipelinesAction>,
    out: Out,
) -> Result<Code, CliError> {
    match action {
        None => list(shell, out),
        Some(PipelinesAction::Show { pipeline }) => show(shell, &pipeline, out),
        Some(PipelinesAction::New(asked)) => new(shell, NewPipeline::from(*asked), out),
        Some(PipelinesAction::Delete { pipeline }) => delete(shell, &pipeline, out),
        Some(PipelinesAction::Export {
            pipeline,
            file,
            replace,
        }) => export(shell, &pipeline, &file, replace, out),
        Some(PipelinesAction::Import { file }) => import(shell, &file, out),
    }
}

/// The saved pipelines, by name.
pub fn list(shell: &Shell, out: Out) -> Result<Code, CliError> {
    let pipelines = shell.pipelines.list();
    if pipelines.is_empty() {
        out.note(
            "No saved pipelines: save one from New job in Kalamu, or with `kalamu-cli pipelines new`.",
        );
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

/// One pipeline in full: what `run` will send, to which model, with which prompt.
pub fn show(shell: &Shell, asked: &str, out: Out) -> Result<Code, CliError> {
    let pipeline = find(shell, asked)?;
    if out.json {
        out.say("", json!({ "event": "pipeline", "pipeline": pipeline }));
        return Ok(Code::Done);
    }
    for line in describe(shell, &pipeline) {
        out.note(line);
    }
    Ok(Code::Done)
}

/// A saved pipeline deleted; the jobs made with it keep what they ran.
pub fn delete(shell: &mut Shell, asked: &str, out: Out) -> Result<Code, CliError> {
    let pipeline = find(shell, asked)?;
    shell
        .pipelines
        .delete(&pipeline.id)
        .map_err(|e| CliError::Other(format!("the pipeline cannot be deleted: {e}")))?;
    out.say(
        format!("Deleted pipeline “{}”.", pipeline.name),
        json!({ "event": "pipeline_deleted", "id": pipeline.id, "name": pipeline.name }),
    );
    Ok(Code::Done)
}

/// A pipeline's record written as the app's *Export* writes it ([`Engine::pipeline_file`]): the
/// JSON another Kalamu imports at `file`, and the Markdown beside it for a methods section.
///
/// [`Engine::pipeline_file`]: kalamu_engine::Engine::pipeline_file
pub fn export(
    shell: &Shell,
    asked: &str,
    file: &Path,
    replace: bool,
    out: Out,
) -> Result<Code, CliError> {
    let pipeline = find(shell, asked)?;
    let record = shell.engine.pipeline_file(pipeline.clone())?;
    let json = record
        .to_json()
        .map_err(|e| CliError::Other(format!("the pipeline's record cannot be made: {e}")))?;
    let (json_path, markdown_path) = write_record(file, replace, &json, &record.to_markdown())?;
    out.say(
        format!(
            "Exported pipeline “{}” to {} and {}.",
            pipeline.name,
            json_path.display(),
            markdown_path.display()
        ),
        json!({
            "event": "pipeline_exported",
            "id": pipeline.id,
            "name": pipeline.name,
            "json": json_path,
            "markdown": markdown_path,
        }),
    );
    Ok(Code::Done)
}

/// A pipeline shared as a JSON file added, with the prompts it brings, as the app's *Import*
/// adds it: under a name not yet taken, a prompt identical to one here used as it is, any other
/// a new prompt of the researcher's own; never replacing a pipeline or a prompt.
pub fn import(shell: &mut Shell, file: &Path, out: Out) -> Result<Code, CliError> {
    let json = read_file(file)?;
    let pipelines = &mut shell.pipelines;
    let saved = shell
        .engine
        .with_prompts(|prompts| pipelines.import(&json, prompts))
        .map_err(|e| CliError::Other(format!("{} cannot be imported: {e}", file.display())))?;
    out.say(
        format!("Imported pipeline “{}”.", saved.name),
        json!({ "event": "pipeline_imported", "pipeline": saved }),
    );
    if !out.json {
        for line in describe(shell, &saved).into_iter().skip(1) {
            out.note(line);
        }
    }
    Ok(Code::Done)
}

/// A pipeline's or a workflow's record written at `file` (`.json` added) and beside it as
/// Markdown, through the app's code ([`kalamu_shell::exports::write_record`]). The JSON file
/// is the researcher's choice, replaced only with `replace` as the app's save dialog asks
/// first; the Markdown never replaces a file an export did not write.
pub(crate) fn write_record(
    file: &Path,
    replace: bool,
    json: &str,
    markdown: &str,
) -> Result<(PathBuf, PathBuf), CliError> {
    use kalamu_shell::exports::RecordNotWritten;
    let file = crate::session::resolve(file);
    let json_path = file.with_extension("json");
    if json_path.exists() && !replace {
        return Err(CliError::Usage(format!(
            "{} is already there: add --replace to replace it",
            json_path.display()
        )));
    }
    kalamu_shell::exports::write_record(&file, json, markdown).map_err(|e| match e {
        RecordNotWritten::NoName(path) => CliError::Other(format!(
            "no free name is left beside {} for the Markdown",
            path.display()
        )),
        RecordNotWritten::File(e) => {
            CliError::Other(format!("{} cannot be written: {e}", json_path.display()))
        }
    })
}

/// A file's text, for an import.
pub(crate) fn read_file(file: &Path) -> Result<String, CliError> {
    let file = crate::session::resolve(file);
    std::fs::read_to_string(&file).map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => {
            CliError::NotFound(format!("{} cannot be found", file.display()))
        }
        _ => CliError::Other(format!("{} cannot be read: {e}", file.display())),
    })
}

/// The saved pipeline named `asked`, ignoring case, or with that id.
pub fn find(shell: &Shell, asked: &str) -> Result<Pipeline, CliError> {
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

/// A pipeline in lines: its name, then each set-up's model, prompt and reasoning, its
/// languages, formats and where results go.
pub(crate) fn describe(shell: &Shell, pipeline: &Pipeline) -> Vec<String> {
    let mut lines = vec![
        format!("Pipeline “{}” ({})", pipeline.name, pipeline.id),
        format!("  task       {}", pipeline.task.as_str()),
    ];
    for setup in &pipeline.setups {
        let prompt = setup.preset_id.as_deref().map_or_else(
            || shell.engine.with_prompts(|p| p.default_for(pipeline.task)),
            |id| {
                shell
                    .engine
                    .with_prompts(|p| p.get(id))
                    .unwrap_or_else(|_| kalamu_prompts::Preset {
                        id: id.to_string(),
                        name: "(no longer saved)".into(),
                        ..shell.engine.with_prompts(|p| p.default_for(pipeline.task))
                    })
            },
        );
        lines.push(format!(
            "  model      {}/{}",
            setup.provider.as_str(),
            setup.model
        ));
        if pipeline.task == Task::QuickDecision {
            // A quick decision sends its questions, frozen in the pipeline, and no prompt.
            let count = setup
                .options
                .questions
                .as_ref()
                .map_or(0, |q| q.questions.len());
            lines.push(format!(
                "  questions  {} ({count} question{})",
                setup.question_set.as_deref().unwrap_or("unnamed"),
                if count == 1 { "" } else { "s" }
            ));
            if let Some(resolution) = &setup.options.resolution {
                lines.push(format!("  resolution {resolution}"));
            }
            continue;
        }
        lines.push(format!("  prompt     {} ({})", prompt.name, prompt.id));
        lines.push(format!(
            "  reasoning  {}",
            setup
                .options
                .reasoning
                .as_deref()
                .unwrap_or("the task's suggestion")
        ));
    }
    let codes: Vec<&str> = pipeline
        .settings
        .languages
        .codes()
        .iter()
        .map(|c| c.as_str())
        .collect();
    lines.push(format!(
        "  languages  {}",
        if codes.is_empty() {
            "detected".to_string()
        } else {
            codes.join(", ")
        }
    ));
    lines.push(format!(
        "  pace       {}",
        match pipeline.settings.pace {
            Pace::Fast => "fast",
            Pace::Economy => "economy (the provider's batch service, cheaper, up to a day)",
        }
    ));
    lines.push(format!("  formats    {}", format_words(&pipeline.formats)));
    lines.push(format!(
        "  results    {}",
        match &pipeline.destination {
            OutputDestination::BesideSources => "beside the files read".to_string(),
            OutputDestination::Folder(folder) => folder.clone(),
        }
    ));
    lines
}

pub(crate) fn words(tasks: &[Task]) -> String {
    tasks
        .iter()
        .map(|t| t.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

/// Formats as `--format` takes them (`page-xml`).
pub(crate) fn format_words(formats: &[ExportFormat]) -> String {
    formats
        .iter()
        .map(|f| {
            serde_json::to_value(f)
                .ok()
                .and_then(|v| v.as_str().map(|s| s.replace('_', "-")))
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(", ")
}
