//! A workflow's steps edited, as Workflows' editor and `kalamu-cli workflows step` edit them:
//! which inputs a step may read given the steps before it, a step added reading the latest text
//! it can, steps moved and removed with what each reads kept pointing at the same step, and a
//! step's prompt changed. Whether the workflow can run is [`Workflow::check`]'s to say when it
//! is saved (`check_steps`, again when a run starts); this only offers what fits.

use std::collections::HashMap;

use kalamu_core::{InputKind, StepInput, Task};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use ts_rs::TS;

use crate::{Pipeline, Preset, PromptLibrary, Workflow, WorkflowStep};

/// One change to a workflow's steps. Steps are numbered from 0, as [`StepInput`] numbers them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum StepEdit {
    /// A saved pipeline (or a prompt made one) added as the last step.
    Add {
        pipeline: Pipeline,
    },
    /// What a step reads, among what [`input_choices`] offers it.
    Input {
        step: u32,
        input: StepInput,
    },
    /// A step moved to another place.
    Move {
        from: u32,
        to: u32,
    },
    Remove {
        step: u32,
    },
    /// Another prompt for a step of one set-up, of the step's task.
    Prompt {
        step: u32,
        preset_id: String,
    },
}

/// What the editor offers a step: what it may read, and whether a later step reads it, so a
/// review after it holds something.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StepOffer {
    pub inputs: Vec<StepInput>,
    pub read: bool,
}

/// A workflow after an edit, with what its steps are offered.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EditedWorkflow {
    pub workflow: Workflow,
    pub steps: Vec<StepOffer>,
}

/// Why an edit cannot be made. Steps are numbered from 1, as the editor shows them.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum StepEditError {
    #[error("there is no step {step}: the workflow has {count}")]
    NoStep { step: u32, count: usize },
    #[error("step {step} cannot read that: {offered}")]
    NotOffered { step: u32, offered: String },
    #[error("step {step} compares several set-ups, each with its own prompt")]
    Comparison { step: u32 },
    #[error("the prompt “{prompt}” is not for the task of step {step}")]
    OtherTask { step: u32, prompt: String },
    #[error("the prompt {0} is not saved")]
    NoPrompt(String),
}

/// The earlier steps whose text step `index` can read: none for a step whose task does not
/// read text, else every earlier step whose results are a text.
pub fn text_inputs(steps: &[WorkflowStep], index: usize) -> Vec<StepInput> {
    steps
        .get(index)
        .map(|step| readable(step.pipeline.task, &steps[..index]))
        .unwrap_or_default()
}

/// The steps of `earlier` whose text a step of `task` can read.
fn readable(task: Task, earlier: &[WorkflowStep]) -> Vec<StepInput> {
    if !task.reads_source(InputKind::Text) {
        return Vec::new();
    }
    earlier
        .iter()
        .enumerate()
        .filter(|(_, s)| s.pipeline.task.yields_text())
        .map(|(i, _)| StepInput::Step { step: i as u32 })
        .collect()
}

/// Every input step `index` can read: the files, then the earlier steps' text.
pub fn input_choices(steps: &[WorkflowStep], index: usize) -> Vec<StepInput> {
    let mut choices = vec![StepInput::Sources];
    choices.extend(text_inputs(steps, index));
    choices
}

/// Whether a later step reads step `index`, so a review after it holds something.
pub fn is_read(steps: &[WorkflowStep], index: usize) -> bool {
    steps
        .iter()
        .any(|s| s.input == StepInput::Step { step: index as u32 })
}

/// What each step is offered.
pub fn offers(steps: &[WorkflowStep]) -> Vec<StepOffer> {
    (0..steps.len())
        .map(|i| StepOffer {
            inputs: input_choices(steps, i),
            read: is_read(steps, i),
        })
        .collect()
}

/// A saved pipeline as a step after `steps`. One that can read text, added after a step that
/// yields it (an analysis after an extraction, a correction after a transcription), reads the
/// latest such step; any other reads the files.
pub fn step_from(pipeline: Pipeline, steps: &[WorkflowStep]) -> WorkflowStep {
    let input = readable(pipeline.task, steps)
        .last()
        .copied()
        .unwrap_or(StepInput::Sources);
    WorkflowStep {
        pipeline,
        input,
        review: false,
    }
}

/// The steps with one moved from `from` to `to`. What each step reads follows the step it read;
/// a step that would now read one after it reads the files instead. Unchanged when `from` and
/// `to` are the same or either is past the last step.
pub fn move_step(steps: &[WorkflowStep], from: usize, to: usize) -> Vec<WorkflowStep> {
    if from == to || from >= steps.len() || to >= steps.len() {
        return steps.to_vec();
    }
    let mut order: Vec<usize> = (0..steps.len()).collect();
    let moved = order.remove(from);
    order.insert(to, moved);
    let at: HashMap<u32, u32> = order
        .iter()
        .enumerate()
        .map(|(new, &old)| (old as u32, new as u32))
        .collect();
    order
        .iter()
        .enumerate()
        .map(|(i, &old)| remap(&steps[old], |read| at.get(&read).copied(), i))
        .collect()
}

/// The steps without step `index`; a step that read it reads the files instead.
pub fn remove_step(steps: &[WorkflowStep], index: usize) -> Vec<WorkflowStep> {
    let index = index as u32;
    steps
        .iter()
        .enumerate()
        .filter(|(i, _)| *i as u32 != index)
        .map(|(_, s)| s)
        .enumerate()
        .map(|(i, s)| {
            remap(
                s,
                |read| (read != index).then(|| read - u32::from(read > index)),
                i,
            )
        })
        .collect()
}

fn remap(step: &WorkflowStep, to: impl Fn(u32) -> Option<u32>, position: usize) -> WorkflowStep {
    let input = match step.input {
        StepInput::Sources => StepInput::Sources,
        StepInput::Step { step: read } => match to(read) {
            Some(read) if (read as usize) < position => StepInput::Step { step: read },
            _ => StepInput::Sources,
        },
    };
    WorkflowStep {
        input,
        ..step.clone()
    }
}

/// The step with another prompt. A step still named after its prompt (`previous`) takes the new
/// prompt's name; one the researcher renamed keeps theirs. Only a step of one set-up has a
/// prompt to change: a comparison's prompts are its own, and it is returned unchanged.
pub fn with_preset(
    step: &WorkflowStep,
    preset: &Preset,
    previous: Option<&Preset>,
) -> WorkflowStep {
    let mut step = step.clone();
    if step.pipeline.setups.len() != 1 {
        return step;
    }
    let name = &step.pipeline.name;
    let named = name.trim().is_empty() || previous.is_some_and(|p| &p.name == name);
    if named {
        step.pipeline.name = preset.name.clone();
    }
    if let Some(setup) = step.pipeline.setups.first_mut() {
        setup.preset_id = Some(preset.id.clone());
    }
    step
}

impl Workflow {
    /// The workflow with one edit made, as the editor makes it: a step added takes what
    /// [`step_from`] says it reads, and names a workflow not yet named. Refused when the step
    /// named is not there, an input is not among those offered, or a prompt does not fit.
    pub fn edit(
        mut self,
        edit: StepEdit,
        prompts: &PromptLibrary,
    ) -> Result<Workflow, StepEditError> {
        let count = self.steps.len();
        let index = |step: u32| {
            if (step as usize) < count {
                Ok(step as usize)
            } else {
                Err(StepEditError::NoStep {
                    step: step + 1,
                    count,
                })
            }
        };
        match edit {
            StepEdit::Add { pipeline } => {
                if self.name.trim().is_empty() {
                    self.name = pipeline.name.clone();
                }
                let step = step_from(pipeline, &self.steps);
                self.steps.push(step);
            }
            StepEdit::Input { step, input } => {
                let i = index(step)?;
                let offered = input_choices(&self.steps, i);
                if !offered.contains(&input) {
                    return Err(StepEditError::NotOffered {
                        step: step + 1,
                        offered: describe_inputs(&offered),
                    });
                }
                self.steps[i].input = input;
            }
            StepEdit::Move { from, to } => {
                let (from, to) = (index(from)?, index(to)?);
                self.steps = move_step(&self.steps, from, to);
            }
            StepEdit::Remove { step } => {
                let i = index(step)?;
                self.steps = remove_step(&self.steps, i);
            }
            StepEdit::Prompt { step, preset_id } => {
                let i = index(step)?;
                let current = &self.steps[i];
                if current.pipeline.setups.len() != 1 {
                    return Err(StepEditError::Comparison { step: step + 1 });
                }
                let preset = prompts
                    .get(&preset_id)
                    .map_err(|_| StepEditError::NoPrompt(preset_id.clone()))?;
                if preset.task != current.pipeline.task {
                    return Err(StepEditError::OtherTask {
                        step: step + 1,
                        prompt: preset.name,
                    });
                }
                let previous = current.pipeline.setups[0]
                    .preset_id
                    .as_deref()
                    .and_then(|id| prompts.get(id).ok());
                self.steps[i] = with_preset(current, &preset, previous.as_ref());
            }
        }
        Ok(self)
    }

    /// The workflow with what each of its steps is offered.
    pub fn offered(self) -> EditedWorkflow {
        let steps = offers(&self.steps);
        EditedWorkflow {
            workflow: self,
            steps,
        }
    }
}

/// Inputs as a researcher reads them, steps numbered from 1.
pub fn describe_inputs(inputs: &[StepInput]) -> String {
    inputs
        .iter()
        .map(|i| match i {
            StepInput::Sources => "the files".to_string(),
            StepInput::Step { step } => format!("step {}", step + 1),
        })
        .collect::<Vec<_>>()
        .join(", ")
}
