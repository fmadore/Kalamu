//! A job made without a saved pipeline, and a pipeline of several models: the set-ups New job
//! opens, the model it starts with when none is named, refused for a project kept on this
//! computer and without consent before anything is made or sent.

use clap::Parser;

use super::*;
use crate::{Cli, Command};

/// The other Gemini model, compared with the stand-in's own.
const OTHER: &str = "gemini-4-carbon";

/// Runs the command line's words, as a script types them, on `shell`.
async fn cli(shell: &mut Shell, words: &[&str]) -> Result<Code, CliError> {
    let parsed = Cli::try_parse_from(std::iter::once("kalamu-cli").chain(words.iter().copied()))
        .unwrap_or_else(|e| panic!("{words:?} not understood: {e}"));
    match parsed.command {
        Command::Run(args) => commands::run(shell, (*args).asked()?, OUT).await,
        Command::Pipelines { action } => pipelines::dispatch(shell, action, OUT),
        _ => panic!("not a command these tests run"),
    }
}

fn path(p: &Path) -> String {
    p.display().to_string()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_job_without_a_pipeline_starts_with_the_model_new_job_would() {
    let f = Folder::new();
    let mut shell = f.shell();
    let (letter, results) = (path(&f.letter()), path(&f.results()));
    let words = [
        "run",
        "--task",
        "text_extraction",
        "--format",
        "txt",
        "--out",
        &results,
        "--allow-send",
        &letter,
    ];
    assert_eq!(cli(&mut shell, &words).await.unwrap(), Code::Done);
    let job = shell
        .engine
        .job(shell.engine.jobs().unwrap()[0].id)
        .unwrap();
    // The model New job starts with: of those that can run (the stand-in's provider alone has
    // a key here), the one the catalogue recommends for the task and a PDF.
    let catalog = shell.engine.catalog();
    let needs = kalamu_catalog::needs_of(Task::TextExtraction, &job.sources);
    let usable = |m: &kalamu_catalog::ModelInfo| m.provider.as_str() == "gemini";
    let expected = catalog
        .first_choice(Task::TextExtraction, &needs, &usable, &[])
        .unwrap();
    assert_eq!(job.setups.len(), 1);
    assert_eq!(job.setups[0].model, expected.id);
    assert_eq!(job.task, Task::TextExtraction);
    // Named after the file, as New job names it.
    assert_eq!(job.name, "letter.pdf");
    assert_eq!(f.calls(), 3, "each page read once");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_job_of_two_models_runs_both_with_one_consent() {
    let f = Folder::new();
    let mut shell = f.shell();
    let (letter, results) = (path(&f.letter()), path(&f.results()));
    let words = |send: bool| {
        let mut w = vec![
            "run", "--model", MODEL, "--model", OTHER, "--prompt", "printed", "--out", &results,
        ];
        if send {
            w.push("--allow-send");
        }
        w.push(&letter);
        w.into_iter().map(String::from).collect::<Vec<_>>()
    };
    let refused = cli(
        &mut shell,
        &words(false).iter().map(String::as_str).collect::<Vec<_>>(),
    )
    .await;
    assert!(matches!(refused, Err(CliError::Consent(_))), "{refused:?}");
    assert!(shell.engine.jobs().unwrap().is_empty() && f.calls() == 0);
    let done = cli(
        &mut shell,
        &words(true).iter().map(String::as_str).collect::<Vec<_>>(),
    )
    .await;
    assert_eq!(done.unwrap(), Code::Done);
    let job = shell
        .engine
        .job(shell.engine.jobs().unwrap()[0].id)
        .unwrap();
    let models: Vec<&str> = job.setups.iter().map(|s| s.model.as_str()).collect();
    assert_eq!(models, [MODEL, OTHER]);
    assert!(
        job.setups
            .iter()
            .all(|s| s.prompt.preset_id.as_deref() == Some("text_extraction.printed"))
    );
    assert_eq!(f.calls(), 6, "three pages, two models");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_job_without_a_pipeline_is_refused_for_a_project_kept_here() {
    let f = Folder::new();
    f.agree_in_settings();
    let mut shell = f.shell();
    let projects = kalamu_projects::Projects::new(shell.store.clone(), shell.store.clone());
    let project = projects.create("Entretiens", "").unwrap().id;
    let (source, _) = shell.engine.inspect(&[f.letter()]).pop().unwrap().unwrap();
    projects.add_documents(project, vec![source], None).unwrap();
    projects.set_kept_here(project, true).unwrap();
    let letter = path(&f.letter());
    let refused = cli(
        &mut shell,
        &[
            "run",
            "--model",
            MODEL,
            "--task",
            "text_extraction",
            "--allow-send",
            &letter,
        ],
    )
    .await;
    let Err(e) = refused else {
        panic!("not refused");
    };
    assert_eq!(e.code(), Code::KeptHere, "{e}");
    assert!(shell.engine.jobs().unwrap().is_empty());
    assert_eq!(f.calls(), 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_dry_run_without_a_pipeline_makes_and_sends_nothing() {
    let f = Folder::new();
    let mut shell = f.shell();
    let letter = path(&f.letter());
    let code = cli(
        &mut shell,
        &[
            "run",
            "--model",
            MODEL,
            "--prompt",
            "printed",
            "--dry-run",
            &letter,
        ],
    )
    .await;
    assert_eq!(code.unwrap(), Code::Done);
    assert!(shell.engine.jobs().unwrap().is_empty());
    assert_eq!(f.calls(), 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn run_needs_a_pipeline_or_a_set_up_and_never_both() {
    let f = Folder::new();
    let mut shell = f.shell();
    let letter = path(&f.letter());
    let refused = cli(&mut shell, &["run", &letter]).await;
    assert!(
        matches!(&refused, Err(CliError::Usage(why)) if why.contains("--pipeline")),
        "{refused:?}"
    );
    let both = Cli::try_parse_from([
        "kalamu-cli",
        "run",
        "--pipeline",
        "letters",
        "--model",
        MODEL,
        &letter,
    ]);
    assert!(both.is_err(), "a pipeline and a model at once");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_pipeline_of_several_models_saves_a_set_up_each() {
    let f = Folder::new();
    let mut shell = f.shell();
    let words = [
        "pipelines",
        "new",
        "--name",
        "Two hands",
        "--model",
        MODEL,
        "--model",
        OTHER,
        "--prompt",
        "printed",
        "--prompt",
        "handwritten",
    ];
    assert_eq!(cli(&mut shell, &words).await.unwrap(), Code::Done);
    let saved = pipelines::find(&shell, "two hands").unwrap();
    let setups: Vec<(&str, Option<&str>)> = saved
        .setups
        .iter()
        .map(|s| (s.model.as_str(), s.preset_id.as_deref()))
        .collect();
    assert_eq!(
        setups,
        [
            (MODEL, Some("text_extraction.printed")),
            (OTHER, Some("text_extraction.handwritten"))
        ]
    );
    // Three prompts for two models, or the same set-up twice, are refused, nothing saved.
    let three = [
        "pipelines",
        "new",
        "--name",
        "Three",
        "--model",
        MODEL,
        "--model",
        OTHER,
        "--prompt",
        "printed",
        "--prompt",
        "printed",
        "--prompt",
        "printed",
    ];
    let refused = cli(&mut shell, &three).await;
    assert!(
        matches!(&refused, Err(CliError::Usage(why)) if why.contains("once per --model")),
        "{refused:?}"
    );
    let twice = [
        "pipelines",
        "new",
        "--name",
        "Twice",
        "--model",
        MODEL,
        "--model",
        MODEL,
        "--prompt",
        "printed",
    ];
    let refused = cli(&mut shell, &twice).await;
    assert!(
        matches!(&refused, Err(CliError::Usage(why)) if why.contains("twice")),
        "{refused:?}"
    );
    assert!(pipelines::find(&shell, "Three").is_err() && pipelines::find(&shell, "Twice").is_err());
}

/// A name in use is refused until `--replace` is typed, and the pipeline replaced keeps its
/// place: what names it by its id still finds it.
#[tokio::test(flavor = "multi_thread")]
async fn a_pipeline_takes_the_place_of_another_only_when_asked() {
    let f = Folder::new();
    let mut shell = f.shell();
    let new = ["pipelines", "new", "--name"];
    let printed = ["--model", MODEL, "--prompt", "printed"];
    let words = [&new[..], &["Diaries"], &printed].concat();
    assert_eq!(cli(&mut shell, &words).await.unwrap(), Code::Done);
    let first = pipelines::find(&shell, "Diaries").unwrap();

    let handwritten = ["--model", MODEL, "--prompt", "handwritten"];
    let words = [&new[..], &["diaries"], &handwritten].concat();
    let refused = cli(&mut shell, &words).await;
    assert!(
        matches!(&refused, Err(CliError::Usage(why)) if why.contains("--replace")),
        "{refused:?}"
    );
    assert_eq!(pipelines::find(&shell, "Diaries").unwrap(), first);

    let words = [&words[..], &["--replace"]].concat();
    assert_eq!(cli(&mut shell, &words).await.unwrap(), Code::Done);
    let replaced = pipelines::find(&shell, "Diaries").unwrap();
    assert_eq!(replaced.id, first.id);
    assert_eq!(
        replaced.setups[0].preset_id.as_deref(),
        Some("text_extraction.handwritten")
    );
    assert_eq!(shell.pipelines.list().len(), 2, "beside *Letters*");
}

/// A saved pipeline is run as it was saved: every choice typed beside it is refused, never
/// passed over in silence.
#[test]
fn every_choice_is_refused_beside_a_saved_pipeline() {
    use clap::Args as _;
    let choices = crate::pipelines::Choices::augment_args(clap::Command::new("choices"));
    for arg in choices.get_arguments() {
        let long = format!("--{}", arg.get_long().unwrap_or_default());
        for pipeline in ["--pipeline", "--pipeline-file"] {
            let mut typed = vec!["kalamu-cli", "run", pipeline, "kept", &long];
            if arg.get_action().takes_values() {
                let possible = arg.get_possible_values();
                let value = possible.first().map_or("1", |v| v.get_name()).to_string();
                typed.push(Box::leak(value.into_boxed_str()));
            }
            typed.extend(["--", "letter.txt"]);
            let refused = Cli::try_parse_from(&typed).err().map(|e| e.kind());
            assert_eq!(
                refused,
                Some(clap::error::ErrorKind::ArgumentConflict),
                "{typed:?}"
            );
        }
    }
}
