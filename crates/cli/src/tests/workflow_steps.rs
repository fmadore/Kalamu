//! A workflow built and changed step by step from the command line, by the rules Workflows'
//! editor follows (`kalamu_prompts::Workflow::edit`): each step added reads the latest text it
//! can, a move or a removal keeps what each step reads pointing at the same step, and what the
//! editor would not offer is refused in words, nothing saved.

use kalamu_core::{LanguageChoice, StepInput};

use super::*;
use crate::workflows::{self, steps};

/// The folder's *Letters* (a text extraction), and three more saved pipelines: a correction, a
/// list of people and places, a translation into French.
fn folder() -> Folder {
    let f = Folder::new();
    let mut library = PipelineLibrary::open(&f.data().join("pipelines")).unwrap();
    let letters = library.list().remove(0);
    let more = [
        ("Corrected", Task::TextCorrection, None, None),
        (
            "People and places",
            Task::Analysis,
            Some("analysis.entities"),
            None,
        ),
        (
            "In French",
            Task::Translation,
            None,
            Some(LanguageChoice::Explicit(vec![
                kalamu_core::LanguageCode::new("fr"),
            ])),
        ),
    ];
    for (name, task, preset, languages) in more {
        let mut p = letters.clone();
        p.id = String::new();
        p.name = name.into();
        p.task = task;
        p.setups[0].preset_id = preset.map(String::from);
        p.formats = vec![ExportFormat::Txt];
        if let Some(languages) = languages {
            p.settings.languages = languages;
        }
        library.save(p).unwrap();
    }
    f
}

fn saved(shell: &Shell, name: &str) -> kalamu_prompts::Workflow {
    workflows::find(&workflows::library(shell).unwrap(), name).unwrap()
}

fn reads(w: &kalamu_prompts::Workflow) -> Vec<(String, StepInput)> {
    w.steps
        .iter()
        .map(|s| (s.pipeline.name.clone(), s.input))
        .collect()
}

fn step(n: usize) -> StepInput {
    StepInput::Step { step: n as u32 }
}

fn set(workflow: &str, step: u32, args: &[&str]) -> steps::StepAction {
    use clap::Parser;
    #[derive(Parser)]
    struct Line {
        #[command(subcommand)]
        action: steps::StepAction,
    }
    let mut line = vec!["step", "set", workflow];
    let number = step.to_string();
    line.push(&number);
    line.extend(args);
    Line::try_parse_from(line).unwrap().action
}

#[test]
fn a_workflow_is_built_step_by_step_reading_what_the_editor_would_offer() {
    let f = folder();
    let shell = f.shell();
    let names = |n: &[&str]| n.iter().map(|s| s.to_string()).collect::<Vec<_>>();

    // Each step reads the latest text it can: the correction the extraction, the list the
    // correction.
    steps::new(
        &shell,
        "Letters, corrected and listed",
        &names(&["letters", "Corrected", "people and places"]),
        OUT,
    )
    .unwrap();
    let w = saved(&shell, "letters, corrected and listed");
    assert_eq!(w.version, 1);
    assert_eq!(
        reads(&w),
        [
            ("Letters".into(), StepInput::Sources),
            ("Corrected".into(), step(0)),
            ("People and places".into(), step(1)),
        ]
    );
    // A name taken, or a pipeline not saved, is refused.
    assert!(matches!(
        steps::new(
            &shell,
            "LETTERS, corrected and listed",
            &names(&["letters"]),
            OUT
        ),
        Err(CliError::Usage(_))
    ));
    assert!(matches!(
        steps::new(&shell, "Other", &names(&["no such pipeline"]), OUT),
        Err(CliError::NotFound(_))
    ));

    // The list made to read the extraction itself, and asked to wait for a review after it.
    let name = "letters, corrected and listed";
    steps::dispatch(&shell, set(name, 3, &["--reads", "1"]), OUT).unwrap();
    steps::dispatch(&shell, set(name, 1, &["--review"]), OUT).unwrap();
    let w = saved(&shell, name);
    assert_eq!(w.version, 3);
    assert_eq!(w.steps[2].input, step(0));
    assert!(w.steps[0].review);
    // What the editor would not offer: a list's fields as text to read, a review after a step
    // nothing reads, a language for a step that detects it, a prompt of another task.
    for refused in [
        set(name, 2, &["--reads", "3"]),
        set(name, 1, &["--reads", "2"]),
        set(name, 3, &["--review"]),
        set(name, 2, &["--language", "fr"]),
        set(name, 2, &["--prompt", "analysis.summary_research"]),
        set(name, 4, &["--review"]),
        set(name, 2, &[]),
    ] {
        let result = steps::dispatch(&shell, refused, OUT);
        assert!(
            matches!(result, Err(CliError::Usage(_) | CliError::NotFound(_))),
            "{result:?}"
        );
    }
    assert_eq!(saved(&shell, name).version, 3);

    // The list's prompt changed.
    steps::dispatch(
        &shell,
        set(name, 3, &["--prompt", "analysis.summary_research"]),
        OUT,
    )
    .unwrap();
    let w = saved(&shell, name);
    assert_eq!(
        w.steps[2].pipeline.setups[0].preset_id.as_deref(),
        Some("analysis.summary_research")
    );
    // Renamed by the researcher (not the prompt's name), it keeps its name.
    assert_eq!(w.steps[2].pipeline.name, "People and places");

    // Moved first, the list reads the files; the others keep reading the same steps.
    steps::dispatch(
        &shell,
        steps::StepAction::Move {
            workflow: name.into(),
            step: 3,
            to: 1,
        },
        OUT,
    )
    .unwrap();
    assert_eq!(
        reads(&saved(&shell, name)),
        [
            ("People and places".into(), StepInput::Sources),
            ("Letters".into(), StepInput::Sources),
            ("Corrected".into(), step(1)),
        ]
    );
    // The extraction removed: the correction it fed reads the files, which a correction can.
    steps::dispatch(
        &shell,
        steps::StepAction::Remove {
            workflow: name.into(),
            step: 2,
        },
        OUT,
    )
    .unwrap();
    // A translation added after the correction reads it, its language kept.
    steps::dispatch(
        &shell,
        steps::StepAction::Add {
            workflow: name.into(),
            pipeline: Some("in french".into()),
            prompt: None,
        },
        OUT,
    )
    .unwrap();
    let w = saved(&shell, name);
    assert_eq!(
        reads(&w),
        [
            ("People and places".into(), StepInput::Sources),
            ("Corrected".into(), StepInput::Sources),
            ("In French".into(), step(1)),
        ]
    );
    // Its language changed.
    steps::dispatch(&shell, set(name, 3, &["--language", "de"]), OUT).unwrap();
    assert_eq!(
        saved(&shell, name).steps[2].pipeline.settings.languages,
        LanguageChoice::Explicit(vec![kalamu_core::LanguageCode::new("de")])
    );
    // Out of range, from 0, or the last step removed: refused.
    for refused in [
        steps::StepAction::Move {
            workflow: name.into(),
            step: 1,
            to: 4,
        },
        steps::StepAction::Remove {
            workflow: name.into(),
            step: 0,
        },
    ] {
        assert!(matches!(
            steps::dispatch(&shell, refused, OUT),
            Err(CliError::Usage(_))
        ));
    }
    steps::new(&shell, "Only letters", &names(&["letters"]), OUT).unwrap();
    assert!(matches!(
        steps::dispatch(
            &shell,
            steps::StepAction::Remove {
                workflow: "only letters".into(),
                step: 1,
            },
            OUT
        ),
        Err(CliError::Usage(_))
    ));
}

#[test]
fn workflows_new_example_and_step_add_prompt_use_shared_rules() {
    let f = folder();
    let shell = f.shell();

    // Ready-made example built through the shared Rust rules (#498).
    steps::new_example(
        &shell,
        Some("My letters"),
        kalamu_engine::WorkflowExample::Letters,
        None,
        OUT,
    )
    .unwrap();
    let w = saved(&shell, "My letters");
    assert_eq!(w.steps.len(), 2);
    assert_eq!(w.steps[0].input, StepInput::Sources);
    assert_eq!(w.steps[1].input, step(0));
    assert!(w.steps[0].review);
    assert!(!w.steps[1].review);

    // Add a step directly from a prompt preset on New job's offered model.
    steps::dispatch(
        &shell,
        steps::StepAction::Add {
            workflow: "My letters".into(),
            pipeline: None,
            prompt: Some("analysis.summary_research".into()),
        },
        OUT,
    )
    .unwrap();
    let updated = saved(&shell, "My letters");
    assert_eq!(updated.steps.len(), 3);
    assert_eq!(
        updated.steps[2].pipeline.setups[0].preset_id.as_deref(),
        Some("analysis.summary_research")
    );
    // Reads the latest text step (step 1 = text extraction, since step 2 is an analysis).
    assert_eq!(updated.steps[2].input, step(0));

    // Translated example with --language sets the translation step's target language.
    steps::new_example(
        &shell,
        Some("French translation"),
        kalamu_engine::WorkflowExample::Translated,
        Some("fr"),
        OUT,
    )
    .unwrap();
    let tr = saved(&shell, "French translation");
    assert_eq!(tr.steps.len(), 3);
    assert_eq!(
        tr.steps[1].pipeline.settings.languages,
        LanguageChoice::Explicit(vec![kalamu_core::LanguageCode::new("fr")])
    );
}
