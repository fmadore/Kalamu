//! The analyses started from somewhere other than New job, made into a job here once for both
//! shells: *Analyse this interview* (a transcript's frozen text, or a pseudonymised copy, read by
//! an interview prompt with the researcher's question and themes) and *Which of these speak of my
//! question?* (a project's chosen documents read by the screening prompt). What the researcher
//! chose comes in as it was chosen ([`SetupChoice`], the question typed); what the job is made
//! of (the set-up sent, its settings, the formats it writes, its name) is decided here, as the
//! interface decided it before (`interviewStart.svelte.ts`, `screeningStart.svelte.ts`).
//!
//! Three parts: the interview's and the screening's jobs ([`interview`]), the example workflows
//! and a prompt made a workflow step ([`examples`]), and model choice for a form ([`choices`]).

use kalamu_core::{ExportFormat, ExportOptions, Task};

mod choices;
mod examples;
mod interview;
#[cfg(test)]
mod tests;

pub use examples::{
    ExampleWorkflowAsk, PresetPipelineAsk, WorkflowExample, example_workflow, preset_pipeline,
};
pub use interview::{
    INTERVIEW_FORMATS, INTERVIEW_NAME, InterviewAsk, ScreeningAsk, interview_formats,
    interview_job, interview_setup, screening_job, screening_setup, suggested_name,
};
pub use kalamu_catalog::{LastOfflineChoice, ResolvedSetups, ResolvedSetupsAsk, TaskChoicesAsk};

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
