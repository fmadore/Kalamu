//! *Analyse this interview* and *Which of these speak of my question?*: what each was asked,
//! and the job it is made into (its set-up, its settings, its formats, its name).

use kalamu_catalog::{Catalog, SetupChoice};
use kalamu_core::{
    ExportFormat, JobSettings, LanguageChoice, OutputDestination, OutputSettings, Pace,
    SetupRequest, SourceFile, Task,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::Usual;
use crate::setup::NewJob;

/// What an interview's analysis writes beside the transcript, whatever the usual formats: a memo
/// to read (Markdown, each quotation with its speaker and time), the JSON file, and a table with
/// one row per quotation as a workbook and a CSV.
pub const INTERVIEW_FORMATS: [ExportFormat; 4] = [
    ExportFormat::Markdown,
    ExportFormat::Json,
    ExportFormat::Xlsx,
    ExportFormat::Csv,
];

/// An interview's job name when the shell gives none, `{file}` standing for the recording's.
pub const INTERVIEW_NAME: &str = "Interview analysis: {file}";

/// The longest a name made from a question is, in characters, before it is cut at a word.
const NAME_LENGTH: usize = 40;

/// What *Analyse this interview* was asked.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct InterviewAsk {
    /// The transcript's text, frozen.
    pub sources: Vec<SourceFile>,
    /// The model chosen, as New job's set-up holds it.
    pub setup: SetupChoice,
    /// The prompt: one of the ready-made interview prompts, or a description the researcher
    /// kept as a prompt of their own.
    pub prompt: String,
    /// What the research is about, as typed; empty for none, and for a kept description, whose
    /// prompt holds its own.
    pub question: String,
    /// The researcher's own themes or interview guide, one per line; empty for none.
    pub themes: String,
    /// A second reading for tensions, counter-examples and silences against each theme.
    pub counter_reading: bool,
    /// The language of the answers; detected when automatic.
    pub languages: LanguageChoice,
    /// The job's name in the interface's words, `{file}` standing for the recording's name;
    /// [`INTERVIEW_NAME`] when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub name: Option<String>,
}

/// What *Which of these speak of my question?* was asked.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ScreeningAsk {
    /// The documents' texts, frozen, those too long for the model left out.
    pub sources: Vec<SourceFile>,
    /// The model chosen, as New job's set-up holds it, on the screening prompt.
    pub setup: SetupChoice,
    /// The researcher's question, as typed.
    pub question: String,
    /// The language of the answers; detected when automatic.
    pub languages: LanguageChoice,
}

/// The interview's formats the task can write, then the researcher's usual ones it can write
/// too, once each; its first format should none be.
pub fn interview_formats(offered: &[ExportFormat], usual: &[ExportFormat]) -> Vec<ExportFormat> {
    let mut formats = Vec::new();
    for f in INTERVIEW_FORMATS.iter().chain(usual) {
        if offered.contains(f) && !formats.contains(f) {
            formats.push(*f);
        }
    }
    if formats.is_empty() {
        formats.extend(offered.first().copied());
    }
    formats
}

/// A name made from what the researcher typed: the project's when given, else the description's
/// first words, cut at a word with an ellipsis when long.
pub fn suggested_name(description: &str, project: Option<&str>) -> String {
    if let Some(project) = project.map(str::trim).filter(|p| !p.is_empty()) {
        return project.to_string();
    }
    let words = description.split_whitespace().collect::<Vec<_>>().join(" ");
    if words.chars().count() <= NAME_LENGTH {
        return words;
    }
    let cut: String = words.chars().take(NAME_LENGTH).collect();
    let kept = match cut.rfind(' ') {
        Some(space) if cut[..space].chars().count() > NAME_LENGTH / 2 => &cut[..space],
        _ => cut.as_str(),
    };
    format!(
        "{}…",
        kept.trim_end_matches(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | ':' | '.'))
    )
}

/// The set-up an interview is analysed with: the model's, on the prompt chosen (unless the model
/// takes none), with the counter-reading, the question and the themes when given (each left out
/// when empty, as the engine's cache keys expect).
pub fn interview_setup(catalog: &Catalog, ask: &InterviewAsk) -> SetupRequest {
    let mut request = catalog.request(Task::Analysis, &ask.setup);
    if request.preset_id.is_some() {
        request.preset_id = Some(ask.prompt.clone());
    }
    request.options.counter_reading |= ask.counter_reading;
    let question = ask.question.trim();
    if !question.is_empty() {
        request.options.question = Some(question.to_string());
    }
    let themes = ask.themes.trim();
    if !themes.is_empty() {
        request.options.themes = Some(themes.to_string());
    }
    request
}

/// The set-up a screening runs with: the model's, with the question typed (left out when empty).
pub fn screening_setup(catalog: &Catalog, ask: &ScreeningAsk) -> SetupRequest {
    let mut request = catalog.request(Task::Analysis, &ask.setup);
    let question = ask.question.trim();
    if !question.is_empty() {
        request.options.question = Some(question.to_string());
    }
    request
}

/// An analysis's settings when started from a dialog: the languages chosen when the model takes
/// them, nothing sampled, the fast pace.
fn analysis_settings(
    catalog: &Catalog,
    setup: &SetupChoice,
    languages: &LanguageChoice,
) -> JobSettings {
    let taken = catalog
        .model(&setup.provider, &setup.model)
        .is_none_or(|m| m.takes_language);
    JobSettings {
        languages: if taken && !languages.codes().is_empty() {
            languages.clone()
        } else {
            LanguageChoice::Auto
        },
        sample_pages: None,
        sample_spread: false,
        line_breaks: None,
        pace: Pace::Fast,
        pages_per_call: None,
        pipeline: None,
        answers_of: None,
    }
}

/// *Analyse this interview* as a job: named after the recording (not the frozen transcript's
/// `.txt`), the interview's set-up, its formats, written beside the sources.
pub fn interview_job(catalog: &Catalog, ask: &InterviewAsk, usual: &Usual) -> NewJob {
    let file = ask.sources.first().map_or("", |s| {
        s.file_name.strip_suffix(".txt").unwrap_or(&s.file_name)
    });
    let offered = catalog.offered_formats(
        Task::Analysis,
        std::slice::from_ref(&ask.setup),
        Some(&ask.sources),
    );
    NewJob {
        name: ask
            .name
            .as_deref()
            .unwrap_or(INTERVIEW_NAME)
            .replace("{file}", file),
        task: Task::Analysis,
        sources: ask.sources.clone(),
        setups: vec![interview_setup(catalog, ask)],
        settings: analysis_settings(catalog, &ask.setup, &ask.languages),
        output: OutputSettings {
            formats: interview_formats(&offered, &usual.text_formats),
            destination: OutputDestination::BesideSources,
            options: usual.export_options.clone(),
            ..Default::default()
        },
    }
}

/// *Which of these speak of my question?* as a job: named in the question's own words, the
/// screening's set-up, the usual formats for text it can write, beside the sources.
pub fn screening_job(catalog: &Catalog, ask: &ScreeningAsk, usual: &Usual) -> NewJob {
    let offered = catalog.offered_formats(
        Task::Analysis,
        std::slice::from_ref(&ask.setup),
        Some(&ask.sources),
    );
    NewJob {
        name: suggested_name(&ask.question, None),
        task: Task::Analysis,
        sources: ask.sources.clone(),
        setups: vec![screening_setup(catalog, ask)],
        settings: analysis_settings(catalog, &ask.setup, &ask.languages),
        output: OutputSettings {
            formats: usual
                .text_formats
                .iter()
                .copied()
                .filter(|f| offered.contains(f))
                .collect(),
            destination: OutputDestination::BesideSources,
            options: usual.export_options.clone(),
            ..Default::default()
        },
    }
}
