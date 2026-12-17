//! A workflow's steps edited in Rust as Workflows' editor edited them in TypeScript before the
//! rules moved here: `fixtures/workflow_edits.json` holds what that TypeScript (run in Node)
//! made of each edit, and these tests hold [`Workflow::edit`] and [`offers`] to it.
//!
//! `shapes` holds one case a line: the workflow before, the edit, the workflow after (`x` when
//! the editor offered no such edit) and what each step is then offered. A workflow is its name,
//! then each step as its pipeline's name (`s<n>` as its digit, `added <task>` as `+`), its
//! task's letter, what it reads (`-` the files, else the step's number) and `*` for a review.
//! An offer is the inputs, then `r` when a later step reads the step. `whole` holds the
//! ready-made workflows in full with each kind of edit; `prompts`, a step's prompt changed.

#![allow(clippy::unwrap_used)]

use kalamu_core::{
    ExportFormat, JobSettings, OutputDestination, ProviderId, SetupOptions, SetupRequest,
    StepInput, Timestamp,
};
use serde::Deserialize;

use super::*;

#[derive(Deserialize)]
struct Fixture {
    shapes: Vec<String>,
    whole: Vec<Whole>,
    prompts: Vec<PromptCase>,
}

#[derive(Deserialize)]
struct Whole {
    before: Workflow,
    edit: Option<StepEdit>,
    after: Workflow,
    offers: Vec<StepOffer>,
}

#[derive(Deserialize)]
struct Named {
    id: String,
    name: String,
}

#[derive(Deserialize)]
struct PromptCase {
    what: String,
    before: Workflow,
    preset: Named,
    previous: Option<Named>,
    after: Workflow,
}

fn fixture() -> Fixture {
    serde_json::from_str(include_str!("fixtures/workflow_edits.json")).unwrap()
}

const LETTERS: [(char, Task); 6] = [
    ('E', Task::TextExtraction),
    ('S', Task::AudioTranscription),
    ('N', Task::Analysis),
    ('T', Task::Contents),
    ('C', Task::TextCorrection),
    ('L', Task::Translation),
];

fn task(letter: char) -> Task {
    LETTERS.iter().find(|(l, _)| *l == letter).unwrap().1
}

fn letter(task: Task) -> char {
    LETTERS.iter().find(|(_, t)| *t == task).unwrap().0
}

fn pipeline(name: &str, task: Task) -> Pipeline {
    Pipeline {
        id: format!("pipeline-{name}"),
        name: name.into(),
        task,
        setups: vec![SetupRequest {
            question_set: None,
            provider: ProviderId::new("gemini"),
            model: "gemini-3.8-flash".into(),
            preset_id: None,
            label: None,
            options: SetupOptions::default(),
            merge: None,
        }],
        settings: JobSettings::default(),
        formats: vec![ExportFormat::Txt],
        destination: OutputDestination::BesideSources,
        updated_at: Timestamp(0),
    }
}

fn added(task: Task) -> String {
    format!("added {}", task.as_str())
}

fn read(c: char) -> StepInput {
    c.to_digit(10)
        .map_or(StepInput::Sources, |step| StepInput::Step { step })
}

fn parse(line: &str) -> Workflow {
    let (name, steps) = line.split_once(':').unwrap();
    let steps = steps
        .split(',')
        .filter(|s| !s.is_empty())
        .map(|token| {
            let c: Vec<char> = token.chars().collect();
            let task = task(c[1]);
            let name = match c[0] {
                '+' => added(task),
                d => format!("s{d}"),
            };
            WorkflowStep {
                pipeline: pipeline(&name, task),
                input: read(c[2]),
                review: c.get(3) == Some(&'*'),
            }
        })
        .collect();
    Workflow {
        id: String::new(),
        name: name.into(),
        version: 0,
        steps,
        updated_at: Timestamp(0),
    }
}

fn shape(w: &Workflow) -> String {
    let steps: Vec<String> = w
        .steps
        .iter()
        .map(|s| {
            let name = s.pipeline.name.strip_prefix('s').unwrap_or("+").to_string();
            let input = match s.input {
                StepInput::Sources => "-".to_string(),
                StepInput::Step { step } => step.to_string(),
            };
            let review = if s.review { "*" } else { "" };
            format!("{name}{}{input}{review}", letter(s.pipeline.task))
        })
        .collect();
    format!("{}:{}", w.name, steps.join(","))
}

fn offered(steps: &[WorkflowStep]) -> String {
    offers(steps)
        .iter()
        .map(|o| {
            let inputs: String = o
                .inputs
                .iter()
                .map(|i| match i {
                    StepInput::Sources => '-',
                    StepInput::Step { step } => char::from_digit(*step, 10).unwrap(),
                })
                .collect();
            format!("{inputs}{}", if o.read { "r" } else { "" })
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn edit(line: &str) -> StepEdit {
    let (kind, rest) = line.split_at(1);
    let number = |s: &str| s.parse::<u32>().unwrap();
    match kind {
        "a" => {
            let task = task(rest.chars().next().unwrap());
            StepEdit::Add {
                pipeline: pipeline(&added(task), task),
            }
        }
        "i" => {
            let (step, input) = rest.split_once('=').unwrap();
            StepEdit::Input {
                step: number(step),
                input: read(input.chars().next().unwrap()),
            }
        }
        "m" => {
            let (from, to) = rest.split_once('>').unwrap();
            StepEdit::Move {
                from: number(from),
                to: number(to),
            }
        }
        _ => StepEdit::Remove { step: number(rest) },
    }
}

#[test]
fn each_edit_makes_the_workflow_the_editor_made() {
    let prompts = PromptLibrary::in_memory();
    let cases = fixture().shapes;
    assert!(cases.len() > 4000);
    for case in &cases {
        let parts: Vec<&str> = case.split('|').collect();
        let [before, change, after, offers] = parts[..] else {
            panic!("{case}");
        };
        let workflow = parse(before);
        assert_eq!(shape(&workflow), before, "{case}");
        match workflow.clone().edit(edit(change), &prompts) {
            Ok(edited) => {
                assert_ne!(
                    after, "x",
                    "{case}: offered where the editor offered nothing"
                );
                assert_eq!(shape(&edited), after, "{case}");
                assert_eq!(offered(&edited.steps), offers, "{case}");
            }
            // Refused only where the editor offered no such edit or left the steps as they
            // were (a step moved past the last).
            Err(_) => assert!(after == "x" || after == before, "{case}"),
        }
    }
}

#[test]
fn the_ready_made_workflows_are_kept_whole_through_each_edit() {
    let prompts = PromptLibrary::in_memory();
    for case in fixture().whole {
        let edited = match case.edit {
            Some(edit) => case.before.clone().edit(edit, &prompts).unwrap(),
            None => case.before.clone(),
        };
        // Compared as the app sends them to be saved, every field.
        assert_eq!(
            serde_json::to_value(&edited).unwrap(),
            serde_json::to_value(&case.after).unwrap(),
            "{}",
            case.before.name
        );
        assert_eq!(edited.clone().offered().steps, case.offers);
    }
}

#[test]
fn a_step_takes_another_prompt_and_its_name_while_it_names_the_prompt() {
    let preset = |p: &Named| -> Preset {
        serde_json::from_value(serde_json::json!({
            "id": p.id,
            "task": "analysis",
            "name": p.name,
            "instructions": "",
            "user_prompt": "",
            "builtin": true,
        }))
        .unwrap()
    };
    let cases = fixture().prompts;
    assert_eq!(cases.len(), 12);
    for case in cases {
        let previous = case.previous.as_ref().map(preset);
        let step = with_preset(
            &case.before.steps[1],
            &preset(&case.preset),
            previous.as_ref(),
        );
        assert_eq!(
            serde_json::to_value(&step).unwrap(),
            serde_json::to_value(&case.after.steps[1]).unwrap(),
            "{}",
            case.what
        );
    }
}

#[test]
fn a_prompt_is_changed_through_the_library_and_refused_where_it_does_not_fit() {
    let prompts = PromptLibrary::in_memory();
    let mut workflow = parse("W:0E-,1N0");
    workflow.steps[1].pipeline.name = prompts.get("analysis.entities").unwrap().name;
    workflow.steps[1].pipeline.setups[0].preset_id = Some("analysis.entities".into());
    let summary = prompts.get("analysis.summary_research").unwrap();
    let changed = workflow
        .clone()
        .edit(
            StepEdit::Prompt {
                step: 1,
                preset_id: summary.id.clone(),
            },
            &prompts,
        )
        .unwrap();
    assert_eq!(changed.steps[1].pipeline.name, summary.name);
    assert_eq!(
        changed.steps[1].pipeline.setups[0].preset_id.as_deref(),
        Some("analysis.summary_research")
    );
    let refused = |step, id: &str| {
        workflow.clone().edit(
            StepEdit::Prompt {
                step,
                preset_id: id.into(),
            },
            &prompts,
        )
    };
    assert!(matches!(
        refused(0, "analysis.summary_research"),
        Err(StepEditError::OtherTask { step: 1, .. })
    ));
    assert!(matches!(
        refused(1, "no.such"),
        Err(StepEditError::NoPrompt(_))
    ));
    assert!(matches!(
        refused(2, "analysis.summary_research"),
        Err(StepEditError::NoStep { step: 3, count: 2 })
    ));
    let mut compared = workflow.clone();
    let setup = compared.steps[1].pipeline.setups[0].clone();
    compared.steps[1].pipeline.setups.push(setup);
    assert!(matches!(
        compared.edit(
            StepEdit::Prompt {
                step: 1,
                preset_id: summary.id
            },
            &prompts
        ),
        Err(StepEditError::Comparison { step: 2 })
    ));
}
