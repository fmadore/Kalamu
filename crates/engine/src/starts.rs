//! The analyses started from somewhere other than New job, made into a job here once for both
//! shells: *Analyse this interview* (a transcript's frozen text, or a pseudonymised copy, read by
//! an interview prompt with the researcher's question and themes) and *Which of these speak of my
//! question?* (a project's chosen documents read by the screening prompt). What the researcher
//! chose comes in as it was chosen ([`SetupChoice`], the question typed); what the job is made
//! of (the set-up sent, its settings, the formats it writes, its name) is decided here, as the
//! interface decided it before (`interviewStart.svelte.ts`, `screeningStart.svelte.ts`).

use kalamu_catalog::{
    Catalog, IMAGES, ModelInfo, SetupChoice, TaskChoices, merge_needs, reads_input,
};
use kalamu_core::{
    ExportFormat, ExportOptions, JobSettings, LanguageChoice, LanguageCode, LineBreaks,
    OutputDestination, OutputSettings, Pace, ProviderError, ProviderId, SetupRequest, SourceFile,
    StepInput, Task, Timestamp,
};
use kalamu_prompts::{Pipeline, Workflow, WorkflowStep};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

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

/// The researcher's usual choices a start takes from Settings.
#[derive(Debug, Clone, Default)]
pub struct Usual {
    /// Settings' formats for text.
    pub text_formats: Vec<ExportFormat>,
    /// Settings' formats for audio.
    pub audio_formats: Vec<ExportFormat>,
    /// Settings › Export.
    pub export_options: ExportOptions,
}

impl Usual {
    /// The researcher's usual formats for `task`, restricted to what the task offers, falling back
    /// to the task's first offered format when none of the usual ones apply.
    pub fn formats_for(&self, task: Task) -> Vec<ExportFormat> {
        let offered = task.formats();
        let list = if task == Task::AudioTranscription {
            &self.audio_formats
        } else {
            &self.text_formats
        };
        let usual: Vec<ExportFormat> = list
            .iter()
            .copied()
            .filter(|f| offered.contains(f))
            .collect();
        if !usual.is_empty() {
            usual
        } else {
            offered.first().copied().into_iter().collect()
        }
    }
}

/// The offline model a job of a task was last started with (#379), sent to [`Engine::task_choices`]
/// so a new job starts from it again while it is still offered and downloaded.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LastOfflineChoice {
    pub provider: ProviderId,
    pub model: String,
}

/// What a form asks [`Engine::task_choices`] for when picking models for a task (#498).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TaskChoicesAsk {
    pub task: Task,
    #[serde(default)]
    pub sources: Vec<SourceFile>,
    #[serde(default)]
    pub needs: Vec<String>,
    #[serde(default)]
    pub kept_here: bool,
    #[serde(default)]
    pub used: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub preset_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub last_offline: Option<LastOfflineChoice>,
}

/// What a form sends to [`Engine::resolve_setups`] to turn chosen set-ups into requests, offered
/// formats, and (when `kept_here` or inputs changed) adjusted set-ups (#498).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ResolvedSetupsAsk {
    pub task: Task,
    pub setups: Vec<SetupChoice>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub sources: Option<Vec<SourceFile>>,
    #[serde(default)]
    pub needs: Vec<String>,
    #[serde(default)]
    pub kept_here: bool,
}

/// The result of [`Engine::resolve_setups`]: set-ups brought within the allowed catalogue and
/// input requirements, their [`SetupRequest`]s ready to send, and the formats they can write.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ResolvedSetups {
    pub setups: Vec<SetupChoice>,
    pub requests: Vec<SetupRequest>,
    pub offered_formats: Vec<ExportFormat>,
}

/// Ready-made workflows for colleagues new to them (#49, #262, #498).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum WorkflowExample {
    Letters,
    Interviews,
    Library,
    Translated,
    OcrKeepLayout,
}

/// What a shell asks [`Engine::preset_pipeline`] for when turning a prompt into a workflow step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PresetPipelineAsk {
    pub task: Task,
    pub preset_id: String,
    pub name: String,
    #[serde(default)]
    pub needs: Vec<String>,
}

/// What a shell asks [`Engine::example_workflow`] for when opening one of the ready-made examples.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ExampleWorkflowAsk {
    pub kind: WorkflowExample,
    pub name: String,
    #[serde(default)]
    pub steps: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub default_language: Option<String>,
}

struct ExampleStepSpec {
    task: Task,
    preset: &'static str,
    provider: Option<&'static str>,
    with_page: bool,
    extra_formats: &'static [ExportFormat],
}

impl WorkflowExample {
    fn specs(self) -> &'static [ExampleStepSpec] {
        use ExportFormat::{Alto, PageXml, SearchablePdf};
        match self {
            Self::Letters => &[
                ExampleStepSpec {
                    task: Task::TextExtraction,
                    preset: "text_extraction.printed",
                    provider: None,
                    with_page: false,
                    extra_formats: &[],
                },
                ExampleStepSpec {
                    task: Task::Analysis,
                    preset: "analysis.entities",
                    provider: None,
                    with_page: false,
                    extra_formats: &[],
                },
            ],
            Self::Interviews => &[
                ExampleStepSpec {
                    task: Task::AudioTranscription,
                    preset: "audio_transcription.interview",
                    provider: None,
                    with_page: false,
                    extra_formats: &[],
                },
                ExampleStepSpec {
                    task: Task::Analysis,
                    preset: "analysis.summary_research",
                    provider: None,
                    with_page: false,
                    extra_formats: &[],
                },
            ],
            Self::Library => &[
                ExampleStepSpec {
                    task: Task::TextCorrection,
                    preset: "text_correction.general",
                    provider: None,
                    with_page: false,
                    extra_formats: &[],
                },
                ExampleStepSpec {
                    task: Task::Analysis,
                    preset: "analysis.summary_research",
                    provider: None,
                    with_page: false,
                    extra_formats: &[],
                },
            ],
            Self::Translated => &[
                ExampleStepSpec {
                    task: Task::TextExtraction,
                    preset: "text_extraction.printed",
                    provider: None,
                    with_page: false,
                    extra_formats: &[],
                },
                ExampleStepSpec {
                    task: Task::Translation,
                    preset: "translation.research",
                    provider: None,
                    with_page: false,
                    extra_formats: &[],
                },
                ExampleStepSpec {
                    task: Task::Analysis,
                    preset: "analysis.summary_research",
                    provider: None,
                    with_page: false,
                    extra_formats: &[],
                },
            ],
            Self::OcrKeepLayout => &[
                ExampleStepSpec {
                    task: Task::TextExtraction,
                    preset: "text_extraction.printed",
                    provider: Some("tesseract"),
                    with_page: false,
                    extra_formats: &[],
                },
                ExampleStepSpec {
                    task: Task::TextCorrection,
                    preset: "text_correction.keep_layout",
                    provider: None,
                    with_page: true,
                    extra_formats: &[Alto, PageXml, SearchablePdf],
                },
            ],
        }
    }

    /// English default name and step titles for command-line callers that do not pass translated
    /// labels.
    pub fn default_labels(self) -> (&'static str, &'static [&'static str]) {
        match self {
            Self::Letters => (
                "Letters: read and extract names",
                &["Read pages", "People and places"],
            ),
            Self::Interviews => (
                "Interviews: transcribe and summarise",
                &["Transcribe interview", "Research summary"],
            ),
            Self::Library => (
                "Library OCR: clean and summarise",
                &["Clean OCR", "Research summary"],
            ),
            Self::Translated => (
                "Read, translate and summarise",
                &["Read pages", "Translate", "Research summary"],
            ),
            Self::OcrKeepLayout => (
                "OCR keeping layout: read and clean",
                &["Read pages", "Clean OCR keeping layout"],
            ),
        }
    }
}

/// A prompt turned into a workflow step's pipeline on the model New job would offer, reading the
/// languages itself, in the researcher's usual formats, its results beside the sources (#498).
pub fn preset_pipeline(
    catalog: &Catalog,
    ask: &PresetPipelineAsk,
    usable: &dyn Fn(&ModelInfo) -> bool,
    usual: &Usual,
) -> Pipeline {
    let choice = catalog.new_choice(ask.task, Some(&ask.preset_id), &ask.needs, usable, &[]);
    let mut request = catalog.request(ask.task, &choice);
    request.label = None;
    Pipeline {
        id: String::new(),
        name: ask.name.clone(),
        task: ask.task,
        setups: vec![request],
        settings: JobSettings {
            languages: LanguageChoice::Auto,
            sample_pages: None,
            sample_spread: false,
            line_breaks: ask
                .task
                .has_line_breaks()
                .then_some(LineBreaks::RunningText),
            pace: Pace::Fast,
            pages_per_call: None,
        },
        formats: usual.formats_for(ask.task),
        destination: OutputDestination::BesideSources,
        updated_at: Timestamp(0),
    }
}

/// One of the ready-made example workflows built on the models New job would offer, with the
/// first step marked for review before the second reads it (#498).
pub fn example_workflow(
    catalog: &Catalog,
    ask: &ExampleWorkflowAsk,
    usable: &dyn Fn(&ModelInfo) -> bool,
    usual: &Usual,
) -> Workflow {
    let steps = ask
        .kind
        .specs()
        .iter()
        .enumerate()
        .map(|(i, spec)| {
            let step_name = ask
                .steps
                .get(i)
                .filter(|s| !s.is_empty())
                .cloned()
                .unwrap_or_else(|| spec.preset.to_string());
            // When the step wants page images (*with the page*), prefer an image-capable model;
            // if none can run, fall back to any model for the task without forcing `with_page`.
            let needs = if spec.with_page {
                vec![IMAGES.to_string()]
            } else {
                Vec::new()
            };
            let mut pipeline = preset_pipeline(
                catalog,
                &PresetPipelineAsk {
                    task: spec.task,
                    preset_id: spec.preset.to_string(),
                    name: step_name.clone(),
                    needs,
                },
                usable,
                usual,
            );
            let step_usable = |p: &Pipeline| {
                p.setups.first().is_some_and(|s| {
                    !s.model.is_empty() && catalog.model(&s.provider, &s.model).is_some_and(usable)
                })
            };
            if spec.with_page && !step_usable(&pipeline) {
                let fallback = preset_pipeline(
                    catalog,
                    &PresetPipelineAsk {
                        task: spec.task,
                        preset_id: spec.preset.to_string(),
                        name: step_name,
                        needs: Vec::new(),
                    },
                    usable,
                    usual,
                );
                if step_usable(&fallback) {
                    pipeline = fallback;
                }
            }
            if let Some(provider_id) = spec.provider {
                let chosen = catalog
                    .offered_for(spec.task, &[])
                    .into_iter()
                    .find(|m| m.provider.as_str() == provider_id);
                if let Some(chosen) = chosen {
                    for setup in &mut pipeline.setups {
                        setup.provider = chosen.provider.clone();
                        setup.model = chosen.id.clone();
                        if !chosen.accepts_prompt {
                            setup.preset_id = None;
                        }
                    }
                    if !chosen.detects_language
                        && let Some(lang) = ask
                            .default_language
                            .as_deref()
                            .map(str::trim)
                            .filter(|s| !s.is_empty())
                    {
                        pipeline.settings.languages =
                            LanguageChoice::Explicit(vec![LanguageCode::new(lang)]);
                    }
                }
            }
            if spec.with_page {
                for setup in &mut pipeline.setups {
                    let reads_images = catalog
                        .model(&setup.provider, &setup.model)
                        .is_some_and(|m| reads_input(m, &[IMAGES.to_string()]));
                    if reads_images {
                        setup.options.with_page = true;
                    }
                }
            }
            for format in spec.extra_formats {
                if !pipeline.formats.contains(format) {
                    pipeline.formats.push(*format);
                }
            }
            WorkflowStep {
                pipeline,
                input: if i == 0 {
                    StepInput::Sources
                } else {
                    StepInput::Step {
                        step: (i - 1) as u32,
                    }
                },
                review: i == 0,
            }
        })
        .collect();
    Workflow {
        id: String::new(),
        name: ask.name.clone(),
        version: 0,
        steps,
        updated_at: Timestamp(0),
    }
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

impl crate::Engine {
    /// Whether a model can run now, as New job's `canRun` asks before choosing one: its provider
    /// known, its key there (none needed on this computer), and, offline, its model and the
    /// data for `languages` downloaded. A model of the researcher's own server is tried when it
    /// runs.
    pub fn can_run(
        &self,
        provider: &kalamu_core::ProviderId,
        model: &str,
        languages: &LanguageChoice,
    ) -> bool {
        self.provider(provider)
            .is_ok_and(|p| p.check_ready(model, languages).is_ok())
            && self.key_for(provider).is_ok()
    }
    /// Whether a model can be offered as runnable in a form (#498): its provider known, its key
    /// present, and offline models downloaded. Unlike [`Self::can_run`] (which checks a concrete
    /// language choice before starting), models that require explicit language selection
    /// (Tesseract) still count as chooseable here since languages are picked in a separate step.
    pub fn can_choose(&self, provider: &ProviderId, model: &str) -> bool {
        self.key_for(provider).is_ok()
            && self.provider(provider).is_ok_and(|p| {
                matches!(
                    p.check_ready(model, &LanguageChoice::Auto),
                    Ok(()) | Err(ProviderError::InvalidRequest(_))
                )
            })
    }

    /// Everything a form needs to pick models for a task and its files (#498).
    pub fn task_choices(&self, ask: &TaskChoicesAsk) -> TaskChoices {
        let full = self.catalog();
        let catalog = if ask.kept_here {
            full.on_this_computer()
        } else {
            full
        };
        let needs = merge_needs(ask.task, &ask.sources, &ask.needs);
        let usable = |m: &ModelInfo| self.can_choose(&m.provider, &m.id);
        let last_offline = ask
            .last_offline
            .as_ref()
            .map(|l| (&l.provider, l.model.as_str()));
        catalog.task_choices(
            ask.task,
            &needs,
            &usable,
            &ask.used,
            ask.preset_id.as_deref(),
            last_offline,
        )
    }

    /// Brings chosen set-ups within the allowed catalogue and input requirements, turns them into
    /// [`SetupRequest`]s ready to send, and lists the export formats they can write (#498).
    pub fn resolve_setups(&self, ask: &ResolvedSetupsAsk) -> ResolvedSetups {
        let full = self.catalog();
        let catalog = if ask.kept_here {
            full.on_this_computer()
        } else {
            full
        };
        let needs = merge_needs(ask.task, ask.sources.as_deref().unwrap_or(&[]), &ask.needs);
        let usable = |m: &ModelInfo| self.can_choose(&m.provider, &m.id);
        let mut setups = ask.setups.clone();
        if ask.kept_here {
            for i in 0..setups.len() {
                let used: Vec<String> = setups
                    .iter()
                    .enumerate()
                    .filter(|(j, _)| *j != i)
                    .map(|(_, s)| format!("{}/{}", s.provider.as_str(), s.model))
                    .collect();
                if let Some(moved) =
                    catalog.within_catalog(ask.task, &setups[i], &needs, &usable, &used)
                {
                    setups[i] = moved;
                }
            }
        }
        if !needs.is_empty() {
            for setup in &mut setups {
                if setup.model.is_empty() {
                    continue;
                }
                let ok = catalog
                    .model(&setup.provider, &setup.model)
                    .is_some_and(|m| reads_input(m, &needs));
                if !ok
                    && let Some(next) =
                        catalog.provider_choice(ask.task, &setup.provider, &needs, &usable)
                {
                    setup.model = next.id.clone();
                }
            }
        }
        let requests = setups
            .iter()
            .map(|choice| catalog.request(ask.task, choice))
            .collect();
        let offered_formats = catalog.offered_formats(ask.task, &setups, ask.sources.as_deref());
        ResolvedSetups {
            setups,
            requests,
            offered_formats,
        }
    }

    /// A prompt turned into a workflow step's pipeline on the model New job would offer (#498).
    pub fn preset_pipeline(&self, ask: &PresetPipelineAsk, usual: &Usual) -> Pipeline {
        let catalog = self.catalog();
        let usable = |m: &ModelInfo| self.can_choose(&m.provider, &m.id);
        preset_pipeline(&catalog, ask, &usable, usual)
    }

    /// One of the ready-made example workflows built on the models New job would offer (#498).
    pub fn example_workflow(&self, ask: &ExampleWorkflowAsk, usual: &Usual) -> Workflow {
        let catalog = self.catalog();
        let usable = |m: &ModelInfo| self.can_choose(&m.provider, &m.id);
        example_workflow(&catalog, ask, &usable, usual)
    }
}

/// The jobs the app made before they were built here: `fixtures/starts.json` was written by
/// `screeningStart.svelte.ts`'s, `research.ts`'s `suggestedName`) on the catalogue in
/// `crates/catalog/fixtures/choice_catalog.json`, so each case is what the app sent.
#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Deserialize)]
    struct Fixture {
        export_options: ExportOptions,
        /// The sources of the cases, which name them by their place here.
        sources: Vec<serde_json::Value>,
        interviews: Vec<serde_json::Value>,
        screenings: Vec<serde_json::Value>,
        names: Vec<Name>,
    }

    #[derive(Deserialize)]
    struct Case<A> {
        ask: A,
        usual: Vec<ExportFormat>,
        job: NewJob,
    }

    #[derive(Deserialize)]
    struct Name {
        description: String,
        project: Option<String>,
        name: String,
    }

    fn fixture() -> (Catalog, Fixture) {
        let catalog =
            Catalog::from_json(include_str!("../../catalog/fixtures/choice_catalog.json"));
        let fixture = serde_json::from_str(include_str!("../fixtures/starts.json"));
        match (catalog, fixture) {
            (Ok(c), Ok(f)) => (c, f),
            (c, f) => panic!("fixtures unreadable: {:?} {:?}", c.err(), f.err()),
        }
    }

    /// A case with its sources put back into what was asked and the job made.
    fn case<A: serde::de::DeserializeOwned>(f: &Fixture, value: &serde_json::Value) -> Case<A> {
        let mut value = value.clone();
        let sources = value["sources"]
            .as_u64()
            .and_then(|i| f.sources.get(i as usize))
            .cloned()
            .unwrap_or_default();
        value["ask"]["sources"] = sources.clone();
        value["job"]["sources"] = sources;
        match serde_json::from_value(value) {
            Ok(c) => c,
            Err(e) => panic!("{e}"),
        }
    }

    fn usual(f: &Fixture, formats: &[ExportFormat]) -> Usual {
        Usual {
            text_formats: formats.to_vec(),
            audio_formats: formats.to_vec(),
            export_options: f.export_options.clone(),
        }
    }

    #[test]
    fn an_interview_is_the_job_the_app_made() {
        let (catalog, f) = fixture();
        assert!(f.interviews.len() > 50);
        for case in f.interviews.iter().map(|v| case::<InterviewAsk>(&f, v)) {
            let made = interview_job(&catalog, &case.ask, &usual(&f, &case.usual));
            assert_eq!(made, case.job, "{:?}", case.ask.setup);
        }
    }

    #[test]
    fn a_screening_is_the_job_the_app_made() {
        let (catalog, f) = fixture();
        assert!(f.screenings.len() > 50);
        for case in f.screenings.iter().map(|v| case::<ScreeningAsk>(&f, v)) {
            let made = screening_job(&catalog, &case.ask, &usual(&f, &case.usual));
            assert_eq!(made, case.job, "{:?}", case.ask.question);
        }
    }

    #[test]
    fn a_name_is_made_from_a_question_as_the_app_made_it() {
        let (_, f) = fixture();
        for case in &f.names {
            assert_eq!(
                suggested_name(&case.description, case.project.as_deref()),
                case.name
            );
        }
    }

    #[test]
    fn the_question_and_the_themes_go_only_when_typed() {
        let catalog = Catalog::bundled();
        let setup = catalog.new_choice(
            Task::Analysis,
            Some(kalamu_core::INTERVIEW_PRESET),
            &[],
            &|_| true,
            &[],
        );
        let ask = InterviewAsk {
            sources: Vec::new(),
            setup: setup.clone(),
            prompt: "user-1".into(),
            question: "  Traders. ".into(),
            themes: " Savings groups\nFamily ".into(),
            counter_reading: true,
            languages: LanguageChoice::Auto,
            name: None,
        };
        let sent = interview_setup(&catalog, &ask);
        // A kept description's prompt in place of the ready-made one.
        assert_eq!(sent.preset_id.as_deref(), Some("user-1"));
        assert_eq!(sent.options.question.as_deref(), Some("Traders."));
        assert_eq!(
            sent.options.themes.as_deref(),
            Some("Savings groups\nFamily")
        );
        assert!(sent.options.counter_reading);
        let blank = InterviewAsk {
            question: "  ".into(),
            themes: " ".into(),
            counter_reading: false,
            ..ask
        };
        let sent = interview_setup(&catalog, &blank);
        assert!(sent.options.question.is_none() && sent.options.themes.is_none());
        let screening = |question: &str| {
            screening_setup(
                &catalog,
                &ScreeningAsk {
                    sources: Vec::new(),
                    setup: setup.clone(),
                    question: question.into(),
                    languages: LanguageChoice::Auto,
                },
            )
            .options
            .question
        };
        assert_eq!(
            screening("  Market women  ").as_deref(),
            Some("Market women")
        );
        assert!(screening("   ").is_none());
    }

    #[test]
    fn an_interview_writes_its_formats_then_the_usual_ones() {
        use ExportFormat::*;
        let analysis = [Txt, Markdown, Docx, Json, Csv, Xlsx];
        assert_eq!(
            interview_formats(&analysis, &[]),
            [Markdown, Json, Xlsx, Csv]
        );
        assert_eq!(interview_formats(&[Txt, Json], &[]), [Json]);
        assert_eq!(interview_formats(&[Txt, Docx], &[]), [Txt]);
        assert!(interview_formats(&[], &[]).is_empty());
        assert_eq!(
            interview_formats(&analysis, &[Txt, Docx, Json]),
            [Markdown, Json, Xlsx, Csv, Txt, Docx]
        );
    }

    #[test]
    fn example_workflows_check_first_step_and_wire_inputs() {
        let catalog = Catalog::bundled();
        let presets = kalamu_prompts::PromptLibrary::in_memory();
        let usual = Usual {
            text_formats: vec![ExportFormat::Txt],
            audio_formats: vec![ExportFormat::Txt],
            export_options: ExportOptions::default(),
        };
        let all = [
            WorkflowExample::Letters,
            WorkflowExample::Interviews,
            WorkflowExample::Library,
            WorkflowExample::Translated,
            WorkflowExample::OcrKeepLayout,
        ];
        for kind in all {
            let (name, step_labels) = kind.default_labels();
            let workflow = example_workflow(
                &catalog,
                &ExampleWorkflowAsk {
                    kind,
                    name: name.into(),
                    steps: step_labels.iter().map(|s| (*s).into()).collect(),
                    default_language: None,
                },
                &|_| true,
                &usual,
            );
            assert_eq!(workflow.name, name);
            assert_eq!(workflow.steps.len(), step_labels.len());
            for (i, step) in workflow.steps.iter().enumerate() {
                let expected_input = if i == 0 {
                    StepInput::Sources
                } else {
                    StepInput::Step {
                        step: (i - 1) as u32,
                    }
                };
                assert_eq!(step.input, expected_input);
                assert_eq!(step.review, i == 0);
                assert!(!step.pipeline.setups[0].model.is_empty());
                if let Some(preset_id) = &step.pipeline.setups[0].preset_id {
                    assert!(
                        presets.get(preset_id).is_ok(),
                        "unknown preset {preset_id} in {kind:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn ocr_keep_layout_uses_tesseract_and_falls_back_when_only_text_model_runs() {
        let mut catalog = Catalog::bundled();
        let usual = Usual {
            text_formats: vec![ExportFormat::Txt],
            audio_formats: vec![ExportFormat::Txt],
            export_options: ExportOptions::default(),
        };
        let (name, step_labels) = WorkflowExample::OcrKeepLayout.default_labels();
        let ocr_keep = example_workflow(
            &catalog,
            &ExampleWorkflowAsk {
                kind: WorkflowExample::OcrKeepLayout,
                name: name.into(),
                steps: step_labels.iter().map(|s| (*s).into()).collect(),
                default_language: Some("fr".into()),
            },
            &|_| true,
            &usual,
        );
        assert_eq!(ocr_keep.steps.len(), 2);
        assert_eq!(
            ocr_keep.steps[0].pipeline.setups[0].provider.as_str(),
            "tesseract"
        );
        assert_eq!(
            ocr_keep.steps[0].pipeline.settings.languages,
            LanguageChoice::Explicit(vec![LanguageCode::new("fr")])
        );
        assert_eq!(ocr_keep.steps[1].pipeline.task, Task::TextCorrection);
        assert_eq!(
            ocr_keep.steps[1].pipeline.setups[0].preset_id.as_deref(),
            Some("text_correction.keep_layout")
        );
        assert!(ocr_keep.steps[1].pipeline.setups[0].options.with_page);
        for fmt in [
            ExportFormat::Alto,
            ExportFormat::PageXml,
            ExportFormat::SearchablePdf,
        ] {
            assert!(ocr_keep.steps[1].pipeline.formats.contains(&fmt));
        }

        // When only a text-only own-server model is usable for text_correction, Step 2 falls
        // back to it without forcing `with_page: true`.
        let mut own_provider = catalog.providers[0].clone();
        own_provider.id = ProviderId::new("own-local");
        own_provider.name = "Ollama".into();
        let Some(mut own_model) = catalog
            .models
            .iter()
            .find(|m| catalog.offers(Task::TextCorrection, m))
            .cloned()
        else {
            panic!("bundled catalog has an offered text_correction model");
        };
        own_model.provider = ProviderId::new("own-local");
        own_model.id = "qwen3:4b".into();
        own_model.name = "qwen3:4b".into();
        own_model.tasks = vec![Task::Analysis];
        own_model.inputs = vec!["text/plain".into()];
        own_model.retired = false;
        own_model.recommended_for.clear();
        own_model.provider_default_for = vec![Task::TextCorrection];
        catalog.providers.push(own_provider);
        catalog.models.push(own_model);

        let fallback = example_workflow(
            &catalog,
            &ExampleWorkflowAsk {
                kind: WorkflowExample::OcrKeepLayout,
                name: name.into(),
                steps: step_labels.iter().map(|s| (*s).into()).collect(),
                default_language: Some("en".into()),
            },
            &|m| {
                m.provider.as_str() == "tesseract"
                    || (m.provider.as_str() == "own-local" && m.id == "qwen3:4b")
            },
            &usual,
        );
        assert_eq!(
            fallback.steps[1].pipeline.setups[0].provider.as_str(),
            "own-local"
        );
        assert_eq!(fallback.steps[1].pipeline.setups[0].model, "qwen3:4b");
        assert!(!fallback.steps[1].pipeline.setups[0].options.with_page);
    }

    #[test]
    fn preset_pipeline_picks_offered_model_and_usual_formats() {
        let catalog = Catalog::bundled();
        let usual = Usual {
            text_formats: vec![ExportFormat::Txt],
            audio_formats: vec![ExportFormat::Srt],
            export_options: ExportOptions::default(),
        };
        let p = preset_pipeline(
            &catalog,
            &PresetPipelineAsk {
                task: Task::Analysis,
                preset_id: "analysis.entities".into(),
                name: "People and places".into(),
                needs: Vec::new(),
            },
            &|_| true,
            &usual,
        );
        assert_eq!(p.name, "People and places");
        assert_eq!(p.setups.len(), 1);
        assert!(!p.setups[0].model.is_empty());
        assert_eq!(p.setups[0].preset_id.as_deref(), Some("analysis.entities"));
        assert_eq!(p.formats, vec![ExportFormat::Txt]);
    }
}
