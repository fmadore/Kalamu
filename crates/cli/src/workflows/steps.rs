//! A workflow built and changed step by step, as Workflows' editor builds it: `workflows new`
//! from saved pipelines, then `workflows step add|move|remove|set`. Each change is made by the
//! app's own rules ([`Workflow::edit`], in `prompts`: what a step may read, a step added
//! reading the latest text it can, steps moved and removed with what each reads kept pointing at
//! the same step, a step's prompt) and saved by the library as the editor's *Save* saves, checked
//! by the same `check_steps`: one command, one new version.

use clap::{Subcommand, ValueEnum};
use kalamu_core::{LanguageChoice, StepInput, Task};
use kalamu_engine::{ExampleWorkflowAsk, PresetPipelineAsk, WorkflowExample};
use kalamu_prompts::{StepEdit, Workflow, describe_inputs, input_choices, is_read, offers};
use serde_json::json;

use crate::choose;
use crate::exit::{CliError, Code};
use crate::output::Out;
use crate::shell::Shell;

/// Ready-made examples accepted by `workflows new --example`.
#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum ExampleArg {
    Letters,
    Interviews,
    Library,
    Translated,
    #[value(name = "ocr-keep-layout")]
    OcrKeepLayout,
}

impl From<ExampleArg> for WorkflowExample {
    fn from(arg: ExampleArg) -> Self {
        match arg {
            ExampleArg::Letters => Self::Letters,
            ExampleArg::Interviews => Self::Interviews,
            ExampleArg::Library => Self::Library,
            ExampleArg::Translated => Self::Translated,
            ExampleArg::OcrKeepLayout => Self::OcrKeepLayout,
        }
    }
}

#[derive(Subcommand)]
pub enum StepAction {
    /// Add a saved pipeline (or a prompt on New job's offered model via --prompt) as the last
    /// step: it reads the latest text before it that it can read, else the files.
    Add {
        /// The workflow, by name (any case) or id.
        workflow: String,
        /// The saved pipeline, by name (any case) or id.
        #[arg(conflicts_with = "prompt")]
        pipeline: Option<String>,
        /// A prompt (by id or name), turned into a step on the model New job would offer.
        #[arg(long, value_name = "PRESET")]
        prompt: Option<String>,
    },
    /// Move a step: what each step reads follows the step it read, and a step that would then
    /// read one after it reads the files.
    Move {
        /// The workflow, by name (any case) or id.
        workflow: String,
        /// The step, numbered from 1 as `workflows show` numbers them.
        step: u32,
        /// Its new place, numbered from 1 as `workflows show` numbers the steps.
        #[arg(long, value_name = "PLACE")]
        to: u32,
    },
    /// Remove a step: a step that read it reads the files instead.
    Remove {
        /// The workflow, by name (any case) or id.
        workflow: String,
        /// The step, numbered from 1 as `workflows show` numbers them.
        step: u32,
    },
    /// Change a step: what it reads, whether the steps that read it wait for your review, its
    /// prompt, or the language it translates into or reads.
    Set(SetArgs),
}

#[derive(clap::Args)]
pub struct SetArgs {
    /// The workflow, by name (any case) or id.
    workflow: String,
    /// The step, numbered from 1 as `workflows show` numbers them.
    step: u32,
    /// What it reads: `files`, or the number of an earlier step whose text it reads.
    #[arg(long, value_name = "files|STEP")]
    reads: Option<String>,
    /// The steps that read this one wait until you have reviewed its results.
    #[arg(long, conflicts_with = "no_review")]
    review: bool,
    /// The steps that read this one start as soon as it finishes.
    #[arg(long)]
    no_review: bool,
    /// Another prompt of the step's task, by id or name, for a step of one model.
    #[arg(long)]
    prompt: Option<String>,
    /// The language to translate into, or the documents' language for a model that does not
    /// detect it (such as fr or en).
    #[arg(long, value_name = "CODE")]
    language: Option<String>,
}

/// `workflows step` and its subcommands.
pub fn dispatch(shell: &Shell, action: StepAction, out: Out) -> Result<Code, CliError> {
    let mut library = super::library(shell)?;
    let workflow = match &action {
        StepAction::Add { workflow, .. }
        | StepAction::Move { workflow, .. }
        | StepAction::Remove { workflow, .. } => super::find(&library, workflow)?,
        StepAction::Set(a) => super::find(&library, &a.workflow)?,
    };
    let changed = match action {
        StepAction::Add {
            pipeline, prompt, ..
        } => {
            let pipeline = match (pipeline, prompt) {
                (Some(name), None) => crate::pipelines::find(shell, &name)?,
                (None, Some(asked)) => {
                    let tasks = [
                        Task::TextExtraction,
                        Task::TextCorrection,
                        Task::Translation,
                        Task::Analysis,
                        Task::Contents,
                        Task::AudioTranscription,
                    ];
                    let presets = shell.engine.with_prompts(|p| p.list(None));
                    let preset = choose::prompt(&presets, &asked, &tasks)?;
                    crate::headless::starts::preset_pipeline(
                        &shell.engine,
                        &shell.settings,
                        &PresetPipelineAsk {
                            task: preset.task,
                            preset_id: preset.id,
                            name: preset.name,
                            needs: Vec::new(),
                        },
                    )
                }
                _ => {
                    return Err(CliError::Usage(
                        "pass a saved PIPELINE name or --prompt PRESET".into(),
                    ));
                }
            };
            edit(shell, workflow, StepEdit::Add { pipeline })?
        }
        StepAction::Move { step, to, .. } => {
            let (from, to) = (index(step)?, index(to)?);
            edit(shell, workflow, StepEdit::Move { from, to })?
        }
        StepAction::Remove { step, .. } => {
            if workflow.steps.len() == 1 && step == 1 {
                return Err(CliError::Usage(format!(
                    "“{}” has one step: a workflow needs at least one, so delete it with \
                     `kalamu-cli workflows delete`",
                    workflow.name
                )));
            }
            edit(shell, workflow, StepEdit::Remove { step: index(step)? })?
        }
        StepAction::Set(a) => set(shell, workflow, a)?,
    };
    let saved = library
        .save(changed)
        .map_err(|e| CliError::Usage(format!("the workflow cannot be saved: {e}")))?;
    said(shell, &saved, out);
    Ok(Code::Done)
}

/// A workflow made of saved pipelines, each added as Workflows' editor adds a step, saved as its
/// first version. A name already used is refused: `workflows step` changes that workflow.
pub fn new(shell: &Shell, name: &str, pipelines: &[String], out: Out) -> Result<Code, CliError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(CliError::Usage("a workflow needs a name".into()));
    }
    let mut library = super::library(shell)?;
    if let Some(taken) = library
        .list()
        .into_iter()
        .find(|w| w.name.to_lowercase() == name.to_lowercase())
    {
        return Err(CliError::Usage(format!(
            "a workflow “{}” is already saved: change its steps with `kalamu-cli workflows \
             step`, or choose another name",
            taken.name
        )));
    }
    let mut workflow = Workflow {
        id: String::new(),
        name: name.to_string(),
        version: 0,
        steps: Vec::new(),
        updated_at: kalamu_core::Timestamp(0),
    };
    for asked in pipelines {
        let pipeline = crate::pipelines::find(shell, asked)?;
        workflow = edit(shell, workflow, StepEdit::Add { pipeline })?;
    }
    let saved = library
        .save(workflow)
        .map_err(|e| CliError::Usage(format!("the workflow cannot be saved: {e}")))?;
    said(shell, &saved, out);
    Ok(Code::Done)
}

/// A workflow started from one of Kalamu's ready-made examples, built on the models New job
/// would offer (`headless::starts::example_workflow`) and saved as its first version (#498).
pub fn new_example(
    shell: &Shell,
    asked_name: Option<&str>,
    kind: WorkflowExample,
    language: Option<&str>,
    out: Out,
) -> Result<Code, CliError> {
    let (default_name, default_steps) = kind.default_labels();
    let name = asked_name
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(default_name);
    let mut library = super::library(shell)?;
    if let Some(taken) = library
        .list()
        .into_iter()
        .find(|w| w.name.to_lowercase() == name.to_lowercase())
    {
        return Err(CliError::Usage(format!(
            "a workflow “{}” is already saved: change its steps with `kalamu-cli workflows \
             step`, or choose another name",
            taken.name
        )));
    }
    let validated_lang = match language {
        Some(code) => {
            let LanguageChoice::Explicit(codes) =
                choose::languages(std::slice::from_ref(&code.to_string()))?
            else {
                return Err(CliError::Usage(
                    "a language is a code such as fr, en or ar".into(),
                ));
            };
            Some(codes)
        }
        None => None,
    };
    let mut workflow = crate::headless::starts::example_workflow(
        &shell.engine,
        &shell.settings,
        &ExampleWorkflowAsk {
            kind,
            name: name.to_string(),
            steps: default_steps.iter().map(|s| (*s).to_string()).collect(),
            default_language: validated_lang
                .as_ref()
                .and_then(|codes| codes.first())
                .map(|c| c.as_str().to_string()),
        },
    );
    // For `--example translated --language fr`, apply the target language to the translation step
    // so the workflow saves cleanly in one command.
    if kind == WorkflowExample::Translated
        && let Some(codes) = validated_lang
        && let Some(step) = workflow
            .steps
            .iter_mut()
            .find(|s| s.pipeline.task.needs_language())
    {
        step.pipeline.settings.languages = LanguageChoice::Explicit(codes);
    }
    let saved = library
        .save(workflow)
        .map_err(|e| CliError::Usage(format!("the workflow cannot be saved: {e}")))?;
    said(shell, &saved, out);
    Ok(Code::Done)
}

/// One edit made by the app's rules, refused in words a researcher reads.
fn edit(shell: &Shell, workflow: Workflow, edit: StepEdit) -> Result<Workflow, CliError> {
    shell
        .engine
        .with_prompts(|prompts| workflow.edit(edit, prompts))
        .map_err(|e| CliError::Usage(e.to_string()))
}

/// A step numbered from 1, as the editor and `workflows show` number them, from 0 as the rules do.
fn index(step: u32) -> Result<u32, CliError> {
    step.checked_sub(1)
        .ok_or_else(|| CliError::Usage("steps are numbered from 1".into()))
}

/// A step changed as the editor's controls change it: what it reads among what it is offered,
/// its prompt, its language where it needs one, and its review where a later step reads it.
fn set(shell: &Shell, mut workflow: Workflow, a: SetArgs) -> Result<Workflow, CliError> {
    let at = index(a.step)?;
    let i = at as usize;
    if i >= workflow.steps.len() {
        return Err(CliError::Usage(format!(
            "there is no step {}: “{}” has {}",
            a.step,
            workflow.name,
            workflow.steps.len()
        )));
    }
    if a.reads.is_none() && a.prompt.is_none() && a.language.is_none() && !a.review && !a.no_review
    {
        return Err(CliError::Usage(
            "say what to change: --reads, --review or --no-review, --prompt or --language".into(),
        ));
    }
    if let Some(reads) = &a.reads {
        let input = match reads.trim() {
            "files" => StepInput::Sources,
            number => match number.parse::<u32>().ok().and_then(|n| n.checked_sub(1)) {
                Some(step) => StepInput::Step { step },
                None => {
                    return Err(CliError::Usage(format!(
                        "--reads takes `files` or a step's number; step {} may read {}",
                        a.step,
                        describe_inputs(&input_choices(&workflow.steps, i))
                    )));
                }
            },
        };
        workflow = edit(shell, workflow, StepEdit::Input { step: at, input })?;
    }
    if let Some(asked) = &a.prompt {
        let step = &workflow.steps[i];
        let catalog = shell.engine.catalog();
        let takes_none = step.pipeline.setups.iter().any(|s| {
            catalog
                .model(&s.provider, &s.model)
                .is_some_and(|m| !m.accepts_prompt)
        });
        if takes_none {
            return Err(CliError::Usage(format!(
                "the model of step {} takes no prompt",
                a.step
            )));
        }
        let presets = shell
            .engine
            .with_prompts(|p| p.list(Some(step.pipeline.task)));
        let preset = choose::prompt(&presets, asked, &[step.pipeline.task])?;
        workflow = edit(
            shell,
            workflow,
            StepEdit::Prompt {
                step: at,
                preset_id: preset.id,
            },
        )?;
    }
    if let Some(code) = &a.language {
        let step = &workflow.steps[i];
        let catalog = shell.engine.catalog();
        let needs = step.pipeline.task.needs_language()
            || step.pipeline.setups.iter().any(|s| {
                catalog
                    .model(&s.provider, &s.model)
                    .is_some_and(|m| !m.detects_language)
            });
        if !needs {
            return Err(CliError::Usage(format!(
                "step {} detects the documents' language itself: only a translation, or a \
                 model that does not detect it, takes --language",
                a.step
            )));
        }
        let LanguageChoice::Explicit(codes) = choose::languages(std::slice::from_ref(code))? else {
            return Err(CliError::Usage(
                "a language is a code such as fr, en or ar".into(),
            ));
        };
        workflow.steps[i].pipeline.settings.languages = LanguageChoice::Explicit(codes);
    }
    if a.review || a.no_review {
        if a.review && !is_read(&workflow.steps, i) {
            return Err(CliError::Usage(format!(
                "no later step reads step {}, so nothing would wait for your review",
                a.step
            )));
        }
        workflow.steps[i].review = a.review;
    }
    Ok(workflow)
}

/// The workflow saved, in lines as `workflows show` writes it; with `--json`, the workflow and
/// what each of its steps may read.
fn said(shell: &Shell, saved: &Workflow, out: Out) {
    if !out.json {
        for line in super::describe(shell, saved) {
            out.note(line);
        }
    }
    out.say(
        format!(
            "Saved workflow “{}”, version {}.",
            saved.name, saved.version
        ),
        json!({
            "event": "workflow_saved",
            "workflow": saved,
            "steps": offers(&saved.steps),
        }),
    );
}
