//! The ready-made example workflows, and a prompt turned into a workflow step: built on the
//! models New job would offer, for both shells (#498).

use kalamu_catalog::{Catalog, IMAGES, ModelInfo};
use kalamu_core::{
    ExportFormat, JobSettings, LanguageChoice, LanguageCode, LineBreaks, OutputDestination, Pace,
    StepInput, Task, Timestamp, records,
};
use kalamu_prompts::{Pipeline, Workflow, WorkflowStep};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::Usual;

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
            pipeline: None,
            answers_of: None,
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
                        .is_some_and(|m| m.reads_images_for(Task::TextCorrection));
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

impl crate::Engine {
    /// A prompt turned into a workflow step's pipeline on the model New job would offer (#498).
    pub fn preset_pipeline(&self, ask: &PresetPipelineAsk, usual: &Usual) -> Pipeline {
        let catalog = self.catalog();
        let usable = |m: &ModelInfo| self.can_choose(&m.provider, &m.id);
        let mut pipeline = preset_pipeline(&catalog, ask, &usable, usual);
        let prompt = self.with_prompts(|p| p.get(&ask.preset_id)).ok();
        if let Some(schema) = prompt.and_then(|p| p.schema) {
            pipeline.formats = records::starting_formats(&schema, &pipeline.formats);
        }
        pipeline
    }

    /// One of the ready-made example workflows built on the models New job would offer (#498).
    pub fn example_workflow(&self, ask: &ExampleWorkflowAsk, usual: &Usual) -> Workflow {
        let catalog = self.catalog();
        let usable = |m: &ModelInfo| self.can_choose(&m.provider, &m.id);
        example_workflow(&catalog, ask, &usable, usual)
    }
}
