//! The analyses both shells start from somewhere other than New job: *Analyse this interview*
//! and *Which of these speak of my question?*. The engine makes the job of what was chosen
//! ([`kalamu_engine::interview_job`], [`kalamu_engine::screening_job`]); this file gives it the
//! researcher's usual formats and export choices from Settings, and freezes the chosen documents
//! of a project into the texts a screening reads. And a workflow run started from a project:
//! each step's job tied to its documents as it starts.

use kalamu_core::{DocumentId, JobId, ProjectId, RunId, SourceFile};
use kalamu_engine::{
    Engine, ExampleWorkflowAsk, InterviewAsk, NewJob, PresetPipelineAsk, ScreeningAsk, Usual,
};
use kalamu_projects::{Projects, TextOf};
use kalamu_prompts::{Pipeline, Workflow};
use serde::Serialize;
use ts_rs::TS;

use super::projects::NotRead;
use super::settings::Settings;

/// What a start takes from Settings: the formats for text and audio and Settings › Export.
pub fn usual(settings: &Settings) -> Usual {
    Usual {
        text_formats: settings.text_formats.clone(),
        audio_formats: settings.audio_formats.clone(),
        export_options: settings.export_options.clone(),
    }
}

/// *Analyse this interview* as a job, as the app's dialog and `kalamu-cli interview` make it.
pub fn interview_job(engine: &Engine, settings: &Settings, ask: &InterviewAsk) -> NewJob {
    kalamu_engine::interview_job(&engine.catalog(), ask, &usual(settings))
}

/// *Which of these speak of my question?* as a job, as the app's dialog and `kalamu-cli projects
/// screen` make it.
pub fn screening_job(engine: &Engine, settings: &Settings, ask: &ScreeningAsk) -> NewJob {
    kalamu_engine::screening_job(&engine.catalog(), ask, &usual(settings))
}

/// A prompt turned into a workflow step's pipeline on the model New job would offer, as the
/// workflow editor and `kalamu-cli workflows step add --prompt` build it (#498).
pub fn preset_pipeline(engine: &Engine, settings: &Settings, ask: &PresetPipelineAsk) -> Pipeline {
    engine.preset_pipeline(ask, &usual(settings))
}

/// One of the ready-made example workflows built on the models New job would offer, as the
/// workflow editor and `kalamu-cli workflows new --example` build it (#498).
pub fn example_workflow(
    engine: &Engine,
    settings: &Settings,
    ask: &ExampleWorkflowAsk,
) -> Workflow {
    engine.example_workflow(ask, &usual(settings))
}

/// The text each chosen document of a project is read in, frozen as sources a new analysis
/// reads (the screening of #51), and the documents left out, by title.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct DocumentSources {
    pub sources: Vec<SourceFile>,
    /// Nothing has been read into text from them yet.
    pub no_text: Vec<String>,
    /// Read more than once, with no reading preferred: the researcher chooses one first.
    pub undecided: Vec<String>,
}

/// Freezes the text of each chosen document: its preferred (or only) reading's corrected text,
/// as *Use this text* freezes it, or its own words when it is a text file nothing has read.
/// The project chooses, the engine freezes; nothing is sent.
pub fn document_sources(
    projects: &Projects,
    engine: &Engine,
    project: ProjectId,
    documents: &[DocumentId],
) -> Result<DocumentSources, NotRead> {
    let mut out = DocumentSources {
        sources: Vec::new(),
        no_text: Vec::new(),
        undecided: Vec::new(),
    };
    for text in projects.document_texts(project, documents)? {
        match text.text {
            TextOf::Result {
                job_id,
                setup_id,
                source_id,
            } => {
                let frozen = engine.snapshot_sources(job_id, setup_id, Some(source_id))?;
                if frozen.is_empty() {
                    out.no_text.push(text.title);
                }
                out.sources.extend(frozen);
            }
            TextOf::Own(source) => out.sources.push(*source),
            TextOf::Undecided => out.undecided.push(text.title),
            TextOf::Nothing => out.no_text.push(text.title),
        }
    }
    Ok(out)
}

/// Ties a workflow step's job to the documents of the project its run was started from, as a
/// job started from the project is tied; nothing for a run started on files. Both shells call
/// it when a step starts ([`kalamu_core::ProgressEvent::StepStarted`]): the app for every run,
/// `kalamu-cli` for the runs it follows. A failure is logged, and the step runs all the same.
pub fn link_step(engine: &Engine, projects: &Projects, run: RunId, job: JobId) {
    let Ok(view) = engine.run_view(run) else {
        return;
    };
    if let Some(project) = view.run.project
        && let Err(e) = projects.link_job(project, job, view.run.collection)
    {
        tracing::warn!(run = %run, job = %job, error = %e, "workflow step not tied to its project");
    }
}
