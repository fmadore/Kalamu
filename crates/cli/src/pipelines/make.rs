//! What a pipeline is made of, from what is typed: its task, one set-up per model (several to
//! compare them, as New job's *Compare with another model* adds them), each with its prompt and
//! reasoning, the languages, the pace and the formats, every choice checked against the
//! catalogue and the prompts. `pipelines new` saves it; `run` without `--pipeline` runs it at
//! once. Each set-up is the one New job opens for its model (`Catalog::choice_of`, then
//! `Catalog::request`), and the model New job starts with is chosen as it chooses it
//! (`Catalog::first_choice`) when none is named.

use std::path::PathBuf;

use clap::Args;
use kalamu_catalog::{Catalog, ModelInfo};
use kalamu_core::bibliography::is_bibliography;
use kalamu_core::{
    AnalysisSchema, ExportFormat, JobSettings, OutputDestination, Pace, SetupRequest, Task,
    Timestamp, records,
};
use kalamu_prompts::{Pipeline, Preset};
use serde_json::json;

use super::checks::{
    check_languages, check_task_options, collect_vocabulary, economy, ids, once_or_each,
    read_glossary,
};
use super::{Choices, describe, format_words, words};
use crate::choose;
use crate::exit::{CliError, Code};
use crate::output::Out;
use crate::shell::Shell;

/// What `pipelines new` takes; boxed in [`super::PipelinesAction`], which is otherwise small.
#[derive(Args)]
pub struct NewPipelineArgs {
    /// The pipeline's name, as `run --pipeline` takes it.
    #[arg(long)]
    name: String,
    #[command(flatten)]
    choices: Choices,
    /// Write the results into this folder; beside the files read otherwise.
    #[arg(long, value_name = "FOLDER")]
    out: Option<PathBuf>,
    /// Replace the pipeline already saved under this name.
    #[arg(long)]
    replace: bool,
}

impl From<NewPipelineArgs> for NewPipeline {
    fn from(a: NewPipelineArgs) -> Self {
        Self {
            name: a.name,
            choices: a.choices,
            out: a.out,
            replace: a.replace,
        }
    }
}

/// What `pipelines new` was asked.
#[derive(Debug, Default)]
pub struct NewPipeline {
    pub name: String,
    pub choices: Choices,
    /// The folder results go into; where New job puts them (beside the sources) when absent.
    pub out: Option<PathBuf>,
    /// Replace the pipeline already saved under this name.
    pub replace: bool,
}

/// A pipeline made of what was typed, each choice checked against the catalogue and the
/// prompts, and saved; one already saved under the name is replaced only when asked.
pub fn new(shell: &mut Shell, asked: NewPipeline, out: Out) -> Result<Code, CliError> {
    let name = asked.name.trim().to_string();
    if name.is_empty() {
        return Err(CliError::Usage("a pipeline needs a name".into()));
    }
    if !asked.replace && shell.pipelines.named(&name).is_some() {
        return Err(CliError::Usage(format!(
            "a pipeline “{name}” is already saved: add --replace to replace it"
        )));
    }
    let mut pipeline = made(shell, &asked.choices, &[])?;
    pipeline.name = name;
    if let Some(folder) = &asked.out {
        pipeline.destination = OutputDestination::Folder(crate::kept_path(folder)?);
    }
    let saved = shell
        .pipelines
        .replace(pipeline)
        .map_err(|e| CliError::Other(format!("the pipeline cannot be saved: {e}")))?;
    out.say(
        format!("Saved pipeline “{}”.", saved.name),
        json!({ "event": "pipeline_saved", "pipeline": saved }),
    );
    if !out.json {
        for line in describe(shell, &saved).into_iter().skip(1) {
            out.note(line);
        }
    }
    Ok(Code::Done)
}

/// The task the choices name: `--task`, else the prompt's, else the models' only one.
pub fn task_of(shell: &Shell, asked: &Choices) -> Result<Task, CliError> {
    let catalog = shell.engine.catalog();
    Ok(resolve(shell, &catalog, asked)?.0)
}

/// A pipeline of what was typed, not saved and with no name: its set-ups, settings, formats
/// and Settings' destination. `needs` are what the files to read ask of a model
/// (`kalamu_catalog::needs_of`), for the model New job starts with when none is named; none
/// for a pipeline saved before its files are known.
pub fn made(shell: &Shell, asked: &Choices, needs: &[String]) -> Result<Pipeline, CliError> {
    let catalog = shell.engine.catalog();
    let (task, mut models, prompts) = resolve(shell, &catalog, asked)?;
    let rules = shell
        .engine
        .task_rules()
        .into_iter()
        .find(|r| r.task == task)
        .ok_or_else(|| CliError::Other(format!("no rules for {}", task.as_str())))?;
    let languages = choose::languages(&asked.languages)?;
    if rules.answers_in_language && languages.codes().len() > 1 {
        return Err(CliError::Usage(format!(
            "{} answers in one language: name one with --language",
            task.as_str()
        )));
    }
    if rules.needs_language && languages.codes().is_empty() {
        return Err(CliError::Usage(format!(
            "{} needs the language to write in: name it with --language",
            task.as_str()
        )));
    }
    if models.is_empty() {
        let usable = |m: &ModelInfo| shell.engine.can_run(&m.provider, &m.id, &languages);
        let first = catalog
            .first_choice(task, needs, &usable, &[])
            .ok_or_else(|| {
                CliError::Usage(format!(
                    "no model does {} for these files: `kalamu-cli models --task {}` lists them",
                    task.as_str(),
                    task.as_str()
                ))
            })?;
        models.push(first);
    }
    for model in &models {
        check_languages(&catalog, task, model, &languages)?;
    }
    let questions = super::questions::asked(&shell.data, asked, task)?;
    let schemas: Vec<&AnalysisSchema> = prompts.iter().filter_map(|p| p.schema.as_ref()).collect();
    let formats = if asked.formats.is_empty() {
        default_formats(shell, task, &rules.formats, &schemas)
    } else {
        let mut formats = Vec::new();
        for f in &asked.formats {
            let format = choose::format(f)?;
            if !rules.formats.contains(&format) {
                return Err(CliError::Usage(format!(
                    "{} is not written for {}: {}",
                    f.trim(),
                    task.as_str(),
                    format_words(&rules.formats)
                )));
            }
            // Written when a set-up reports where its text sits, as New job offers it.
            if task == Task::TextExtraction
                && format.needs_layout()
                && !models.iter().any(|m| m.layout)
            {
                return Err(CliError::Usage(format!(
                    "{} does not report text positions, so it cannot write {}",
                    ids(&models),
                    f.trim()
                )));
            }
            if format.needs_references() && !schemas.iter().any(|s| is_bibliography(s)) {
                return Err(CliError::Usage(format!(
                    "{} is written only for the works a publication cites: read them with \
                     --prompt references",
                    f.trim()
                )));
            }
            if !formats.contains(&format) {
                formats.push(format);
            }
        }
        formats
    };
    let pace = match asked.pace.as_deref() {
        Some(p) => choose::pace(p)?,
        None => Pace::Fast,
    };
    let vocab = collect_vocabulary(asked, task, &models)?;
    check_task_options(asked, task, &models)?;
    let glossary = read_glossary(asked, task)?;
    let mut setups: Vec<SetupRequest> = Vec::new();
    for (i, model) in models.iter().enumerate() {
        let prompt = prompts
            .get(i)
            .or_else(|| prompts.first())
            .cloned()
            .unwrap_or_else(|| shell.engine.with_prompts(|p| p.default_for(task)));
        if pace == Pace::Economy {
            economy(shell, task, model, &prompt)?;
        }
        let reasoning = asked.reasoning.get(i).or_else(|| asked.reasoning.first());
        let mut choice = catalog.choice_of(task, &model.provider, &model.id, Some(&prompt.id));
        choice.reasoning = choose::reasoning(model, reasoning.map(String::as_str))?;
        choice.questions = questions.as_ref().map(|q| q.set.clone());
        choice.question_set = questions.as_ref().map(|q| q.name.clone());
        choice.resolution = super::questions::resolution(model, task, asked.resolution.as_deref())?;
        let mut setup = catalog.request(task, &choice);
        if let Some(label) = asked
            .labels
            .get(i)
            .or_else(|| asked.labels.first())
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
        {
            setup.label = Some(label.to_string());
        }
        if let Some(terms) = &vocab {
            setup.options.vocabulary = Some(terms.clone());
        }
        if asked.translate {
            setup.options.translate = true;
        }
        if asked.diarize {
            setup.options.diarize = true;
        } else if asked.no_diarize {
            setup.options.diarize = false;
        }
        if asked.no_timestamps {
            setup.options.timestamps = false;
        }
        if let Some(n) = asked.speakers {
            setup.options.speakers = Some(n);
        }
        if asked.page_before {
            setup.options.page_before = true;
        }
        if asked.with_page {
            setup.options.with_page = true;
        }
        setup.options.glossary = glossary.clone();
        if setups.contains(&setup) {
            return Err(CliError::Usage(format!(
                "{} is asked the same thing twice: give each --model a different prompt or \
                 reasoning, or name it once",
                model.id
            )));
        }
        setups.push(setup);
    }
    Ok(Pipeline {
        id: String::new(),
        name: String::new(),
        task,
        setups,
        settings: JobSettings {
            languages,
            pace,
            ..JobSettings::default()
        },
        formats,
        destination: shell.settings.destination.clone(),
        updated_at: Timestamp::now(),
    })
}

/// The task, the models named and their prompts, each checked: the models do the task, a
/// prompt is the task's, and `--prompt` and `--reasoning` come once or once per model.
fn resolve<'c>(
    shell: &Shell,
    catalog: &'c Catalog,
    asked: &Choices,
) -> Result<(Task, Vec<&'c ModelInfo>, Vec<Preset>), CliError> {
    let models = asked
        .models
        .iter()
        .map(|m| choose::model(catalog, m))
        .collect::<Result<Vec<_>, _>>()?;
    once_or_each(asked.prompts.len(), models.len(), "--prompt")?;
    once_or_each(asked.reasoning.len(), models.len(), "--reasoning")?;
    once_or_each(asked.labels.len(), models.len(), "--label")?;
    let does: Vec<Task> = Task::ALL
        .into_iter()
        .filter(|t| models.iter().all(|m| m.does(*t)))
        .collect();
    if does.is_empty() {
        return Err(CliError::Usage(format!(
            "{} do no task in common: compare models of one task",
            ids(&models)
        )));
    }
    let named = asked.task.as_deref().map(choose::task).transpose()?;
    if let Some(task) = named
        && let Some(model) = models.iter().find(|m| !m.does(task))
    {
        let its: Vec<Task> = Task::ALL.into_iter().filter(|t| model.does(*t)).collect();
        return Err(CliError::Usage(format!(
            "{} does not do {}: it does {}",
            model.id,
            task.as_str(),
            words(&its)
        )));
    }
    let all_prompts: Vec<Preset> = shell
        .engine
        .with_prompts(|p| p.list(None))
        .into_iter()
        .filter(|p| p.id != kalamu_prompts::DICTIONARY_MERGES)
        .collect();
    let within = named.as_ref().map_or(does.as_slice(), std::slice::from_ref);
    let prompts = asked
        .prompts
        .iter()
        .map(|p| choose::prompt(&all_prompts, p, within))
        .collect::<Result<Vec<_>, _>>()?;
    let task = match (named, prompts.first(), does.as_slice()) {
        (Some(task), _, _) => task,
        (None, Some(prompt), _) => prompt.task,
        (None, None, [only]) if !models.is_empty() => *only,
        (None, None, _) if models.is_empty() => {
            return Err(CliError::Usage(
                "name the task with --task (such as text_extraction), or a model with --model \
                 or a prompt with --prompt"
                    .into(),
            ));
        }
        (None, None, _) => {
            return Err(CliError::Usage(format!(
                "{} does {}: say which with --task, or name a prompt with --prompt",
                ids(&models),
                words(&does)
            )));
        }
    };
    if let Some(other) = prompts.iter().find(|p| p.task != task) {
        return Err(CliError::Usage(format!(
            "“{}” is a prompt for {}, not {}",
            other.name,
            other.task.as_str(),
            task.as_str()
        )));
    }
    Ok((task, models, prompts))
}

/// New job's formats for a task: a table of contents' document and spreadsheet, else the
/// settings' formats for text or for recordings, those the task writes, with what an analysis of
/// these fields starts with.
fn default_formats(
    shell: &Shell,
    task: Task,
    writes: &[ExportFormat],
    schemas: &[&AnalysisSchema],
) -> Vec<ExportFormat> {
    let usual = match task {
        Task::Contents => vec![ExportFormat::Markdown, ExportFormat::Xlsx],
        Task::AudioTranscription => shell.settings.audio_formats.clone(),
        // Its table as CSV and as a workbook, and each piece's probabilities as JSON.
        Task::QuickDecision => writes.to_vec(),
        _ => shell.settings.text_formats.clone(),
    };
    let usual = usual.into_iter().filter(|f| writes.contains(f)).collect();
    schemas.iter().fold(usual, |formats, schema| {
        records::starting_formats(schema, &formats)
    })
}
