//! Saved pipelines: listed, shown, made from what is typed, replaced and deleted, exported to
//! cite or share and imported. A pipeline made here is the file New job's **Save as a pipeline**
//! writes, in the same folder, so the app offers it too and `run` runs it by name; one exported
//! here is the record the app's *Export* writes, and the app imports it.

use std::path::{Path, PathBuf};

use clap::{Args, Subcommand};
use kalamu_core::{
    ExportFormat, JobSettings, OutputDestination, Pace, SetupOptions, SetupRequest, Task, Timestamp,
};
use kalamu_prompts::Pipeline;
use serde_json::json;

use crate::choose;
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
    /// Save a pipeline made of a model, a prompt and their settings, for `run`.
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

/// What `pipelines new` takes; boxed in [`PipelinesAction`], which is otherwise small.
#[derive(Args)]
pub struct NewPipelineArgs {
    /// The pipeline's name, as `run --pipeline` takes it.
    #[arg(long)]
    name: String,
    /// The model, as `models` lists it: its id, or provider/id.
    #[arg(long)]
    model: String,
    /// The task (text_extraction for OCR and HTR); the prompt's, or the model's only one,
    /// by default.
    #[arg(long)]
    task: Option<String>,
    /// The prompt, as `prompts` lists it: its id or name, or the end of a ready-made one's
    /// id (handwritten, printed, newspaper); the task's default otherwise.
    #[arg(long)]
    prompt: Option<String>,
    /// How much the model thinks, among the levels `models` lists for it; the task's
    /// suggestion otherwise.
    #[arg(long, value_name = "LEVEL")]
    reasoning: Option<String>,
    /// The document's languages (fr, ar…), repeated or separated by commas; detected
    /// otherwise.
    #[arg(long = "language", value_name = "CODE", value_delimiter = ',')]
    languages: Vec<String>,
    /// fast, or economy (batch) for the provider's batch service: about half the price,
    /// results within a day. Fast otherwise.
    #[arg(long, value_name = "PACE")]
    pace: Option<String>,
    /// The formats to write (txt, docx, alto, page-xml…), repeated or separated by commas;
    /// those New job ticks for the task otherwise.
    #[arg(long = "format", value_name = "FORMAT", value_delimiter = ',')]
    formats: Vec<String>,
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
            model: a.model,
            task: a.task,
            prompt: a.prompt,
            reasoning: a.reasoning,
            languages: a.languages,
            pace: a.pace,
            formats: a.formats,
            out: a.out,
            replace: a.replace,
        }
    }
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
        Some(PipelinesAction::New(asked)) => new(shell, (*asked).into(), out),
        Some(PipelinesAction::Delete { pipeline }) => delete(shell, &pipeline, out),
        Some(PipelinesAction::Export {
            pipeline,
            file,
            replace,
        }) => export(shell, &pipeline, &file, replace, out),
        Some(PipelinesAction::Import { file }) => import(shell, &file, out),
    }
}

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
/// Markdown, through the app's code ([`crate::headless::exports::write_record`]). The JSON file
/// is the researcher's choice, replaced only with `replace` as the app's save dialog asks
/// first; the Markdown never replaces a file an export did not write.
pub(crate) fn write_record(
    file: &Path,
    replace: bool,
    json: &str,
    markdown: &str,
) -> Result<(PathBuf, PathBuf), CliError> {
    use crate::headless::exports::RecordNotWritten;
    let json_path = file.with_extension("json");
    if json_path.exists() && !replace {
        return Err(CliError::Usage(format!(
            "{} is already there: add --replace to replace it",
            json_path.display()
        )));
    }
    crate::headless::exports::write_record(file, json, markdown).map_err(|e| match e {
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
    std::fs::read_to_string(file).map_err(|e| match e.kind() {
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
