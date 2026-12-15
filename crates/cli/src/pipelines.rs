//! Saved pipelines: listed, shown, made from what is typed, replaced and deleted. A pipeline
//! made here is the file New job's **Save as a pipeline** writes, in the same folder, so the app
//! offers it too and `run` runs it by name.

use std::path::PathBuf;

use kalamu_core::{
    ExportFormat, JobSettings, OutputDestination, Pace, SetupOptions, SetupRequest, Task, Timestamp,
};
use kalamu_prompts::Pipeline;
use serde_json::json;

use crate::choose;
use crate::exit::{CliError, Code};
use crate::output::Out;
use crate::shell::Shell;

/// What `pipelines new` was asked.
#[derive(Debug, Default)]
pub struct NewPipeline {
    pub name: String,
    /// `provider/model`, or the model's id alone.
    pub model: String,
    /// The task; the prompt's when absent, or the model's when it does only one.
    pub task: Option<String>,
    /// A prompt's id, name or, for a ready-made one, the end of its id; the task's default
    /// when absent.
    pub prompt: Option<String>,
    /// A reasoning level the model takes; the task's suggestion when absent.
    pub reasoning: Option<String>,
    /// Language codes; none for the model to detect them.
    pub languages: Vec<String>,
    /// `fast`, or `economy` for the provider's batch service; fast when absent.
    pub pace: Option<String>,
    /// The formats to write; those New job ticks for the task when none.
    pub formats: Vec<String>,
    /// The folder results go into; where New job puts them (beside the sources) when absent.
    pub out: Option<PathBuf>,
    /// Replace the pipeline already saved under this name.
    pub replace: bool,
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

/// A pipeline made of what was typed, each choice checked against the catalogue and the
/// prompts, and saved; one already saved under the name is replaced only when asked.
pub fn new(shell: &mut Shell, asked: NewPipeline, out: Out) -> Result<Code, CliError> {
    let name = asked.name.trim().to_string();
    if name.is_empty() {
        return Err(CliError::Usage("a pipeline needs a name".into()));
    }
    let existing = shell
        .pipelines
        .list()
        .into_iter()
        .find(|p| p.name.to_lowercase() == name.to_lowercase());
    if existing.is_some() && !asked.replace {
        return Err(CliError::Usage(format!(
            "a pipeline “{name}” is already saved: add --replace to replace it"
        )));
    }
    let catalog = shell.engine.catalog();
    let model = choose::model(&catalog, &asked.model)?;
    let prompts: Vec<_> = shell
        .engine
        .with_prompts(|p| p.list(None))
        .into_iter()
        .filter(|p| p.id != kalamu_prompts::DICTIONARY_MERGES)
        .collect();
    let does: Vec<Task> = Task::ALL.into_iter().filter(|t| model.does(*t)).collect();
    let task = match asked.task.as_deref() {
        Some(t) => {
            let task = choose::task(t)?;
            if !does.contains(&task) {
                return Err(CliError::Usage(format!(
                    "{} does not do {}: it does {}",
                    model.id,
                    task.as_str(),
                    words(&does)
                )));
            }
            Some(task)
        }
        None => None,
    };
    let prompt = match asked.prompt.as_deref() {
        Some(p) => Some(choose::prompt(
            &prompts,
            p,
            task.as_ref().map_or(does.as_slice(), std::slice::from_ref),
        )?),
        None => None,
    };
    let task = match (task, &prompt, does.as_slice()) {
        (Some(task), _, _) => task,
        (None, Some(prompt), _) => prompt.task,
        (None, None, [only]) => *only,
        (None, None, _) => {
            return Err(CliError::Usage(format!(
                "{} does {}: say which with --task, or name a prompt with --prompt",
                model.id,
                words(&does)
            )));
        }
    };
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
    if !model.detects_language && languages.codes().is_empty() {
        return Err(CliError::Usage(format!(
            "{} does not detect the language: name the document's language with --language (such as fr or en)",
            model.id
        )));
    }
    if let kalamu_catalog::LanguageSupport::List(supported) = &model.languages
        && !languages.codes().is_empty()
    {
        let bad: Vec<&str> = languages
            .codes()
            .iter()
            .map(|c| c.as_str())
            .filter(|code| !supported.iter().any(|s| s.as_str() == *code))
            .collect();
        if (!model.detects_language && !bad.is_empty())
            || (model.detects_language && bad.len() == languages.codes().len())
        {
            return Err(CliError::Usage(format!(
                "{} does not read {}: use ISO 639-1 codes it supports (such as fr, en)",
                model.id,
                bad.join(", ")
            )));
        }
    }
    let formats = if asked.formats.is_empty() {
        default_formats(shell, task, &rules.formats)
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
            if task == Task::TextExtraction && format.needs_layout() && !model.layout {
                return Err(CliError::Usage(format!(
                    "{} does not report text positions, so it cannot write {}",
                    model.id,
                    f.trim()
                )));
            }
            if !formats.contains(&format) {
                formats.push(format);
            }
        }
        formats
    };
    let chosen_prompt =
        prompt.unwrap_or_else(|| shell.engine.with_prompts(|p| p.default_for(task)));
    let pace = match asked.pace.as_deref() {
        Some(p) => choose::pace(p)?,
        None => Pace::Fast,
    };
    // Batch mode only where the provider batches the task with this model and the prompt is not
    // always sent at once (cited analyses, layout-preserving OCR correction).
    if pace == Pace::Economy {
        if !shell
            .engine
            .provider(&model.provider)?
            .batches(task, &model.id)
        {
            return Err(CliError::Usage(format!(
                "{} has no batch service for {}: leave out --pace economy",
                model.id,
                task.as_str()
            )));
        }
        let always_at_once = (task == Task::TextCorrection
            && chosen_prompt.id == kalamu_core::placed::KEEP_LAYOUT_PRESET)
            || (task == Task::Analysis
                && chosen_prompt.schema.as_ref().is_some_and(|s| {
                    s.fields
                        .iter()
                        .any(|f| matches!(f.kind, kalamu_core::FieldKind::Cited { .. }))
                }));
        if always_at_once {
            return Err(CliError::Usage(format!(
                "“{}” is always sent at once and cannot use --pace economy",
                chosen_prompt.name
            )));
        }
    }
    let destination = match &asked.out {
        Some(folder) => {
            let folder = std::path::absolute(folder).unwrap_or_else(|_| folder.clone());
            OutputDestination::Folder(folder.display().to_string())
        }
        None => shell.settings.destination.clone(),
    };
    let pipeline = Pipeline {
        id: existing.map(|p| p.id).unwrap_or_default(),
        name,
        task,
        setups: vec![SetupRequest {
            provider: model.provider.clone(),
            model: model.id.clone(),
            preset_id: Some(chosen_prompt.id),
            label: None,
            options: SetupOptions {
                reasoning: choose::reasoning(model, asked.reasoning.as_deref())?,
                ..SetupOptions::default()
            },
            merge: None,
        }],
        settings: JobSettings {
            languages,
            pace,
            ..JobSettings::default()
        },
        formats,
        destination,
        updated_at: Timestamp::now(),
    };
    let saved = shell
        .pipelines
        .save(pipeline)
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

/// New job's formats for a task: a table of contents' document and spreadsheet, else the
/// settings' formats for text or for recordings, those the task writes.
fn default_formats(shell: &Shell, task: Task, writes: &[ExportFormat]) -> Vec<ExportFormat> {
    let usual = match task {
        Task::Contents => vec![ExportFormat::Markdown, ExportFormat::Xlsx],
        Task::AudioTranscription => shell.settings.audio_formats.clone(),
        _ => shell.settings.text_formats.clone(),
    };
    usual.into_iter().filter(|f| writes.contains(f)).collect()
}

/// A pipeline in lines: its name, then each set-up's model, prompt and reasoning, its
/// languages, formats and where results go.
fn describe(shell: &Shell, pipeline: &Pipeline) -> Vec<String> {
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

fn words(tasks: &[Task]) -> String {
    tasks
        .iter()
        .map(|t| t.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

/// Formats as `--format` takes them (`page-xml`).
fn format_words(formats: &[ExportFormat]) -> String {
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
