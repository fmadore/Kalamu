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
use kalamu_core::{
    ExportFormat, FieldKind, JobSettings, OutputDestination, Pace, SetupRequest, Task, Timestamp,
};
use kalamu_prompts::{Pipeline, Preset};
use serde_json::json;

use super::{describe, format_words, words};
use crate::choose;
use crate::exit::{CliError, Code};
use crate::output::Out;
use crate::shell::Shell;

/// The choices a set-up is made of, as `pipelines new` and `run` without `--pipeline` take
/// them.
#[derive(Args, Debug, Default, Clone)]
pub struct Choices {
    /// The task (text_extraction for OCR and HTR); the prompt's, or the model's only one, by
    /// default.
    #[arg(long)]
    pub task: Option<String>,
    /// The model, as `models` lists it: its id, or provider/id. Repeat it to compare models:
    /// each is a set-up of its own, run on the same files. The model Kalamu's New job starts
    /// with for the task otherwise.
    #[arg(long = "model", value_name = "MODEL")]
    pub models: Vec<String>,
    /// The prompt, as `prompts` lists it: its id or name, or the end of a ready-made one's id
    /// (handwritten, printed, newspaper); the task's default otherwise. Once for every model,
    /// or once per --model, in the same order.
    #[arg(long = "prompt", value_name = "PROMPT")]
    pub prompts: Vec<String>,
    /// How much the model thinks, among the levels `models` lists for it; the level `models
    /// --task` stars for the task otherwise. Once for every model, or once per --model, in the
    /// same order.
    #[arg(long = "reasoning", value_name = "LEVEL")]
    pub reasoning: Vec<String>,
    /// The documents' languages (fr, ar…), repeated or separated by commas; detected otherwise.
    #[arg(long = "language", value_name = "CODE", value_delimiter = ',')]
    pub languages: Vec<String>,
    /// fast, or economy (batch) for the provider's batch service: about half the price, results
    /// within a day. Fast otherwise.
    #[arg(long, value_name = "PACE")]
    pub pace: Option<String>,
    /// The formats to write (txt, docx, alto, page-xml…), repeated or separated by commas;
    /// those New job ticks for the task otherwise.
    #[arg(long = "format", value_name = "FORMAT", value_delimiter = ',')]
    pub formats: Vec<String>,
    /// For quick_decision: the questions to ask of each file, a question set saved in Kalamu
    /// (Prompts › Question sets, or `kalamu-cli questions`), by its name (any case) or id.
    #[arg(long, value_name = "SET", conflicts_with = "questions_file")]
    pub questions: Option<String>,
    /// For quick_decision: the questions to ask of each file, from a file of question sets as
    /// Kalamu exports it; its first set unless --question-set names another.
    #[arg(long, value_name = "FILE")]
    pub questions_file: Option<PathBuf>,
    /// With --questions-file: the set to ask, by its name (any case), when the file holds
    /// several.
    #[arg(long, value_name = "NAME", requires = "questions_file")]
    pub question_set: Option<String>,
    /// For quick_decision: how finely pictures and PDF pages are read (low, medium or high, as
    /// `models --task quick_decision` lists them); the model's default otherwise.
    #[arg(long, value_name = "LEVEL")]
    pub resolution: Option<String>,
    /// Label for each set-up (shown in comparisons and file names); once for a single model, or
    /// once per --model in the same order.
    #[arg(long = "label", value_name = "LABEL")]
    pub labels: Vec<String>,
    /// Names and words to spell for audio transcription (people, places, terms), repeated or
    /// separated by commas.
    #[arg(long = "vocabulary", value_name = "TERM", value_delimiter = ',')]
    pub vocabulary: Vec<String>,
    /// A file of names and words to spell for audio transcription (one term per line).
    #[arg(long, value_name = "FILE")]
    pub vocabulary_file: Option<PathBuf>,
    /// Translate speech into English instead of transcribing in the language spoken (models that
    /// support translation only, such as Whisper Large v3).
    #[arg(long)]
    pub translate: bool,
    /// Label speakers in audio transcription (overrides the model's default).
    #[arg(long, conflicts_with = "no_diarize")]
    pub diarize: bool,
    /// Do not label speakers in audio transcription (lets Gemini Transcribe 1 read hour-long
    /// pieces).
    #[arg(long, conflicts_with = "diarize")]
    pub no_diarize: bool,
    /// Omit timestamps in audio transcription.
    #[arg(long)]
    pub no_timestamps: bool,
    /// Expected number of speakers for audio transcription (offline diarisation and prompts).
    #[arg(long, value_name = "N")]
    pub speakers: Option<u32>,
    /// Read each page of a records analysis with the last entry read on the page before (#54).
    #[arg(long)]
    pub page_before: bool,
    /// Send each page's rendered image alongside its text when correcting text (#262).
    #[arg(long)]
    pub with_page: bool,
    /// For translation: a glossary (#167), a text file with one term a line and the translation
    /// to use, `medersa | médersa = madrasa`. Each page is sent only the terms it holds.
    /// `projects dictionary <PROJECT> glossary` writes one from a project's dictionary.
    #[arg(long, value_name = "FILE")]
    pub glossary: Option<PathBuf>,
}

impl Choices {
    /// Whether anything of a set-up was typed: `run` then makes one rather than reading a
    /// saved pipeline.
    pub fn any(&self) -> bool {
        self.task.is_some()
            || !self.models.is_empty()
            || !self.prompts.is_empty()
            || !self.reasoning.is_empty()
            || !self.languages.is_empty()
            || self.pace.is_some()
            || !self.formats.is_empty()
            || self.questions.is_some()
            || self.questions_file.is_some()
            || self.resolution.is_some()
            || !self.labels.is_empty()
            || !self.vocabulary.is_empty()
            || self.vocabulary_file.is_some()
            || self.translate
            || self.diarize
            || self.no_diarize
            || self.no_timestamps
            || self.speakers.is_some()
            || self.page_before
            || self.with_page
            || self.glossary.is_some()
    }
}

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
    let mut pipeline = made(shell, &asked.choices, &[])?;
    pipeline.id = existing.map(|p| p.id).unwrap_or_default();
    pipeline.name = name;
    if let Some(folder) = &asked.out {
        let folder = crate::session::resolve(folder);
        pipeline.destination = OutputDestination::Folder(folder.display().to_string());
    }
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
        check_languages(model, &languages)?;
    }
    let questions = super::questions::asked(&shell.data, asked, task)?;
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

/// `--prompt` or `--reasoning` given once for every model, or once per `--model`.
fn once_or_each(given: usize, models: usize, flag: &str) -> Result<(), CliError> {
    if given > 1 && given != models {
        return Err(CliError::Usage(format!(
            "give {flag} once for every model, or once per --model in the same order ({given} \
             given for {models} model(s))"
        )));
    }
    Ok(())
}

/// The languages named, checked against what a model reads and whether it detects them.
fn check_languages(
    model: &ModelInfo,
    languages: &kalamu_core::LanguageChoice,
) -> Result<(), CliError> {
    // A model that takes no language (a decision model) is never asked one, as New job asks
    // none of it.
    if !model.takes_language {
        return Ok(());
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
    Ok(())
}

/// Batch mode only where the provider batches the task with this model and the prompt is not
/// always sent at once (cited analyses, layout-preserving OCR correction).
fn economy(shell: &Shell, task: Task, model: &ModelInfo, prompt: &Preset) -> Result<(), CliError> {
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
        && prompt.id == kalamu_core::KEEP_LAYOUT_PRESET)
        || (task == Task::Analysis
            && prompt.schema.as_ref().is_some_and(|s| {
                s.fields
                    .iter()
                    .any(|f| matches!(f.kind, FieldKind::Cited { .. }))
            }));
    if always_at_once {
        return Err(CliError::Usage(format!(
            "“{}” is always sent at once and cannot use --pace economy",
            prompt.name
        )));
    }
    Ok(())
}

/// New job's formats for a task: a table of contents' document and spreadsheet, else the
/// settings' formats for text or for recordings, those the task writes.
fn default_formats(shell: &Shell, task: Task, writes: &[ExportFormat]) -> Vec<ExportFormat> {
    let usual = match task {
        Task::Contents => vec![ExportFormat::Markdown, ExportFormat::Xlsx],
        Task::AudioTranscription => shell.settings.audio_formats.clone(),
        // Its table as CSV and as a workbook, and each piece's probabilities as JSON.
        Task::QuickDecision => writes.to_vec(),
        _ => shell.settings.text_formats.clone(),
    };
    usual.into_iter().filter(|f| writes.contains(f)).collect()
}

/// The models' ids, joined.
fn ids(models: &[&ModelInfo]) -> String {
    models
        .iter()
        .map(|m| m.id.as_str())
        .collect::<Vec<_>>()
        .join(" and ")
}

/// Names and words to spell from `--vocabulary` and `--vocabulary-file`, deduplicated in order.
fn collect_vocabulary(
    asked: &Choices,
    task: Task,
    models: &[&ModelInfo],
) -> Result<Option<String>, CliError> {
    let mut terms: Vec<String> = Vec::new();
    let mut push = |raw: &str| {
        for part in raw.split(['\n', ',', ';']) {
            let trimmed = part.trim();
            if !trimmed.is_empty() && !terms.iter().any(|t| t.eq_ignore_ascii_case(trimmed)) {
                terms.push(trimmed.to_string());
            }
        }
    };
    for term in &asked.vocabulary {
        push(term);
    }
    if let Some(file) = &asked.vocabulary_file {
        let text = super::read_file(file)?;
        push(&text);
    }
    if terms.is_empty() {
        return Ok(None);
    }
    if task != Task::AudioTranscription {
        return Err(CliError::Usage(
            "--vocabulary and --vocabulary-file apply to audio_transcription only".into(),
        ));
    }
    if !models.iter().any(|m| m.vocabulary) {
        return Err(CliError::Usage(format!(
            "{} does not take names and words to spell (--vocabulary)",
            ids(models)
        )));
    }
    Ok(Some(terms.join("\n")))
}

/// The glossary of `--glossary`, its terms tidied; refused for another task, or when the file
/// gives no term.
fn read_glossary(asked: &Choices, task: Task) -> Result<Option<String>, CliError> {
    let Some(file) = &asked.glossary else {
        return Ok(None);
    };
    if task != Task::Translation {
        return Err(CliError::Usage(
            "--glossary applies to translation only".into(),
        ));
    }
    let text = super::read_file(file)?;
    match kalamu_core::glossary::settled(&text) {
        Some(terms) => Ok(Some(terms)),
        None => Err(CliError::Usage(format!(
            "{} gives no term: write one a line with its translation, as in “medersa = madrasa”",
            file.display()
        ))),
    }
}

/// Validates task-specific New job flags (`--translate`, `--diarize`, `--no-diarize`,
/// `--no-timestamps`, `--speakers`, `--page-before`, `--with-page`) against the chosen task and
/// models.
fn check_task_options(asked: &Choices, task: Task, models: &[&ModelInfo]) -> Result<(), CliError> {
    if asked.translate {
        if task != Task::AudioTranscription {
            return Err(CliError::Usage(
                "--translate applies to audio_transcription only".into(),
            ));
        }
        if !models.iter().any(|m| m.translates) {
            return Err(CliError::Usage(format!(
                "{} cannot translate speech into English (--translate)",
                ids(models)
            )));
        }
    }
    if (asked.diarize || asked.no_diarize || asked.no_timestamps || asked.speakers.is_some())
        && task != Task::AudioTranscription
    {
        return Err(CliError::Usage(
            "--diarize, --no-diarize, --no-timestamps and --speakers apply to audio_transcription \
             only"
                .into(),
        ));
    }
    if let Some(n) = asked.speakers
        && n == 0
    {
        return Err(CliError::Usage("--speakers must be at least 1".into()));
    }
    if asked.page_before && task != Task::Analysis {
        return Err(CliError::Usage(
            "--page-before applies to records analysis jobs only".into(),
        ));
    }
    if asked.with_page && task != Task::TextCorrection {
        return Err(CliError::Usage(
            "--with-page applies to text_correction only".into(),
        ));
    }
    Ok(())
}
