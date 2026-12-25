//! Comparisons and samples from the command line, through the engine as the app makes them: a
//! pipeline of two set-ups run, a sample of pages and then the rest without paying for them
//! again, another model on a sample or on a finished job, a project's selection compared, the
//! scores, agreement and differences read; each way of making work refused for a project kept
//! on this computer and without consent, before any job is made or any page sent.

use clap::Parser;
use kalamu_engine::NewJob;

use super::*;
use crate::{Cli, Command, compare, projects, sample};

/// The other Gemini model compared with the stand-in's own.
const OTHER: &str = "gemini-4-carbon";

/// Runs the command line's words, as a script types them, on `shell`.
async fn cli(shell: &Shell, words: &[&str]) -> Result<Code, CliError> {
    let parsed = Cli::try_parse_from(std::iter::once("kalamu-cli").chain(words.iter().copied()))
        .unwrap_or_else(|e| panic!("{words:?} not understood: {e}"));
    match parsed.command {
        Command::Compare(asked) => compare::dispatch(shell, asked, OUT).await,
        Command::Sample(asked) => sample::dispatch(shell, asked, OUT).await,
        Command::Projects(asked) => projects::dispatch(shell, asked, OUT),
        _ => panic!("not a command these tests run"),
    }
}

/// The letter read whole by *Letters*, the job returned.
async fn letters(f: &Folder, shell: &Shell, sample: Option<(u32, bool)>) -> kalamu_core::Job {
    let code = commands::run(
        shell,
        RunAsked {
            sample,
            ..f.run(false, None)
        },
        OUT,
    )
    .await
    .unwrap();
    assert_eq!(code, Code::Done);
    let id = shell.engine.jobs().unwrap()[0].id;
    shell.engine.job(id).unwrap()
}

fn short(job: &kalamu_core::Job) -> String {
    job.id.to_string()[..8].to_string()
}

/// The job's first page corrected, as the review saves it.
fn correct_first_page(shell: &Shell, job: &kalamu_core::Job) {
    shell
        .engine
        .save_correction(kalamu_core::Correction {
            job_id: job.id,
            setup_id: job.setups[0].id,
            source_id: job.sources[0].id,
            index: 0,
            text: Some("gemini-helium read the page".into()),
            fields: None,
            reviewed: true,
            updated_at: Timestamp::now(),
        })
        .unwrap();
}

/// The letter's job made a document of a project, kept on this computer when `kept`.
fn in_a_project(shell: &Shell, job: &kalamu_core::Job, kept: bool) -> kalamu_core::ProjectId {
    let projects = kalamu_projects::Projects::new(shell.store.clone(), shell.store.clone());
    let project = projects.create("Entretiens", "").unwrap().id;
    projects.link_job(project, job.id, None).unwrap();
    if kept {
        projects.set_kept_here(project, true).unwrap();
    }
    project
}

#[tokio::test(flavor = "multi_thread")]
async fn a_saved_pipeline_of_two_set_ups_runs_both_with_one_consent_and_one_estimate() {
    let f = Folder::new();
    let mut pipelines = PipelineLibrary::open(&f.data().join("pipelines")).unwrap();
    let setup = |model: &str| SetupRequest {
        question_set: None,
        provider: ProviderId::new("gemini"),
        model: model.into(),
        preset_id: None,
        label: None,
        options: Default::default(),
        merge: None,
    };
    pipelines
        .save(Pipeline {
            id: String::new(),
            name: "Two models".into(),
            task: Task::TextExtraction,
            setups: vec![setup(MODEL), setup(OTHER)],
            settings: Default::default(),
            formats: vec![ExportFormat::Txt],
            destination: OutputDestination::BesideSources,
            updated_at: Timestamp::now(),
        })
        .unwrap();
    let shell = f.shell();
    let asked = |allow_send, dry_run| RunAsked {
        pipeline: "two models".into(),
        files: vec![f.letter()],
        out: Some(f.results()),
        allow_send,
        dry_run,
        ..RunAsked::default()
    };
    // The estimate prices both, and sends nothing; without consent nothing is made.
    assert_eq!(
        commands::run(&shell, asked(false, true), OUT)
            .await
            .unwrap(),
        Code::Done
    );
    let refused = commands::run(&shell, asked(false, false), OUT).await;
    assert!(matches!(refused, Err(CliError::Consent(_))), "{refused:?}");
    assert!(shell.engine.jobs().unwrap().is_empty());
    assert_eq!(f.calls(), 0);

    let code = commands::run(&shell, asked(true, false), OUT)
        .await
        .unwrap();
    assert_eq!(code, Code::Done);
    let job = shell
        .engine
        .job(shell.engine.jobs().unwrap()[0].id)
        .unwrap();
    let models: Vec<&str> = job.setups.iter().map(|s| s.model.as_str()).collect();
    assert_eq!(models, [MODEL, OTHER]);
    assert_eq!(f.calls(), 6, "three pages, each read by both models");
    // Where the two read differently, word by word.
    let labels: Vec<String> = job.setups.iter().map(|s| s.label.clone()).collect();
    let id = short(&job);
    let code = cli(
        &shell,
        &[
            "compare", "diff", &id, "--setup", &labels[0], "--with", &labels[1],
        ],
    )
    .await
    .unwrap();
    assert_eq!(code, Code::Done);
    let refused = cli(
        &shell,
        &[
            "compare", "diff", &id, "--setup", &labels[0], "--with", &labels[0],
        ],
    )
    .await;
    assert!(matches!(refused, Err(CliError::Usage(_))), "{refused:?}");
    // An analysis's agreement only counts analyses: nothing for a text, said, not refused.
    assert_eq!(
        cli(&shell, &["compare", "agreement", &id]).await.unwrap(),
        Code::Done
    );
    assert_eq!(
        shell.engine.job_agreement(job.id).unwrap(),
        kalamu_core::JobAgreement::default()
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_sample_first_then_the_rest_without_paying_again_for_its_page() {
    let f = Folder::new();
    f.agree_in_settings();
    let shell = f.shell();
    let sample = letters(&f, &shell, Some((1, false))).await;
    assert_eq!(sample.settings.sample_pages, Some(1));
    assert_eq!(f.calls(), 1, "only the sample's page");
    let id = short(&sample);

    // The estimate makes nothing.
    let code = cli(&shell, &["sample", "rest", &id, "--estimate"])
        .await
        .unwrap();
    assert_eq!(code, Code::Done);
    assert_eq!(shell.engine.jobs().unwrap().len(), 1);
    assert_eq!(
        shell
            .engine
            .rest_estimate(sample.id, sample.setups[0].id)
            .unwrap()
            .cached_pages,
        1
    );

    let code = cli(&shell, &["sample", "rest", &id]).await.unwrap();
    assert_eq!(code, Code::Done);
    assert_eq!(f.calls(), 3, "the two pages left, the first from the cache");
    let rest = &shell.engine.jobs().unwrap()[0];
    assert_eq!(rest.name, format!("{} (every page)", sample.name));
    let rest = shell.engine.job(rest.id).unwrap();
    assert_eq!(rest.settings.sample_pages, None);

    // Another model on the sample's page, beside its set-up: only that page, only that model.
    let code = cli(&shell, &["sample", "compare", &id, "--model", OTHER])
        .await
        .unwrap();
    assert_eq!(code, Code::Done);
    assert_eq!(f.calls(), 4);
    let compared = shell
        .engine
        .job(shell.engine.jobs().unwrap()[0].id)
        .unwrap();
    assert_eq!(compared.setups.len(), 2);
    assert_eq!(compared.name, format!("{} (compared)", sample.name));

    // A job read whole is no sample.
    let refused = cli(&shell, &["sample", "rest", &short(&rest)]).await;
    assert!(
        matches!(&refused, Err(CliError::Usage(why)) if why.contains("not a sample")),
        "{refused:?}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_sample_is_refused_for_a_task_that_does_not_read_page_by_page() {
    let f = Folder::new();
    let shell = f.shell();
    let mut new = NewJob::from_pipeline(&pipelines::find(&shell, "letters").unwrap(), Vec::new());
    new.task = Task::AudioTranscription;
    let refused = sample::apply(&shell, &mut new, Some((2, true)));
    assert!(matches!(refused, Err(CliError::Usage(_))), "{refused:?}");
    assert!(matches!(
        sample::pages(Some(0), false),
        Err(CliError::Usage(_))
    ));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_finished_job_is_compared_and_scored_against_its_corrections() {
    let f = Folder::new();
    f.agree_in_settings();
    let shell = f.shell();
    let earlier = letters(&f, &shell, None).await;
    correct_first_page(&shell, &earlier);
    let id = short(&earlier);
    assert_eq!(
        cli(&shell, &["compare", "reviewed", &id]).await.unwrap(),
        Code::Done
    );
    let reviewed = shell.engine.reviewed_sources(earlier.id).unwrap();
    assert_eq!(reviewed.len(), 1);

    // The same model asked the same way is the same set-up: refused, nothing made, and no
    // price given for a comparison that cannot be.
    let again = ["compare", "with", &id, "--model", MODEL, "--estimate"];
    for words in [&again[..5], &again[..]] {
        let refused = cli(&shell, words).await;
        assert!(
            matches!(
                refused,
                Err(CliError::Engine(kalamu_engine::EngineError::SameSetup(_)))
            ),
            "{refused:?}"
        );
    }
    assert_eq!(shell.engine.jobs().unwrap().len(), 1);

    // A model that does not do the task is refused before anything is made.
    let refused = cli(
        &shell,
        &["compare", "with", &id, "--model", "gemini-transcribe-1"],
    )
    .await;
    assert!(matches!(refused, Err(CliError::Usage(_))), "{refused:?}");

    let code = cli(
        &shell,
        &[
            "compare",
            "with",
            &id,
            "--model",
            OTHER,
            "--reasoning",
            "low",
        ],
    )
    .await
    .unwrap();
    assert_eq!(code, Code::Done);
    assert_eq!(
        f.calls(),
        6,
        "the other model on the three pages; the earlier ones from the cache"
    );
    let compared = shell
        .engine
        .job(shell.engine.jobs().unwrap()[0].id)
        .unwrap();
    assert_eq!(compared.setups.len(), 2);
    assert_eq!(compared.setups[1].model, OTHER);
    assert_eq!(compared.setups[1].options.reasoning.as_deref(), Some("low"));

    // Scored against the correction frozen when it was made.
    let scores = shell.engine.job_scores(compared.id).unwrap();
    assert!(scores.against.is_some());
    assert_eq!(scores.total.len(), 2);
    assert!(
        scores.total.iter().all(|s| s.scored_pages == 1),
        "{scores:?}"
    );
    let cid = short(&compared);
    assert_eq!(
        cli(&shell, &["compare", "scores", &cid]).await.unwrap(),
        Code::Done
    );
    assert_eq!(
        cli(&shell, &["compare", "scores", &cid, "--file", "letter.pdf"])
            .await
            .unwrap(),
        Code::Done
    );

    // Two text files of one's own, word by word.
    let (left, right) = (f.dir.path().join("a.txt"), f.dir.path().join("b.txt"));
    std::fs::write(&left, "Le gouverneur est venu").unwrap();
    std::fs::write(&right, "Le gouverneur est parti").unwrap();
    let words = [
        "compare",
        "diff-files",
        left.to_str().unwrap(),
        right.to_str().unwrap(),
    ];
    assert_eq!(cli(&shell, &words).await.unwrap(), Code::Done);
}

/// What was typed makes the request the app's dialog makes of the same choices, through the
/// engine's one builder: the files corrected or reviewed first, every one with `--all`, the
/// earlier prompt sent as none, the name the earlier job's with what it is.
#[tokio::test(flavor = "multi_thread")]
async fn a_comparison_is_asked_as_the_apps_dialog_asks_it() {
    let f = Folder::new();
    f.agree_in_settings();
    let shell = f.shell();
    let earlier = letters(&f, &shell, None).await;
    let choice = |prompt: Option<&str>| compare::Choice {
        model: OTHER.into(),
        prompt: prompt.map(String::from),
        reasoning: None,
    };
    let asked = |all: bool, prompt: Option<&str>, name: Option<&str>| {
        compare::request(
            &shell,
            &earlier,
            &choice(prompt),
            compare::scope(all),
            name,
            OUT,
        )
        .unwrap()
    };

    // Nothing corrected: every file, as the dialog offers then.
    let first = asked(false, None, Some("  "));
    assert_eq!(first.sources, None);
    assert_eq!(first.name, format!("{} (compared)", earlier.name));
    assert_eq!(
        (first.preset_id.as_ref(), first.options.as_ref()),
        (None, None)
    );

    correct_first_page(&shell, &earlier);
    assert_eq!(
        asked(false, None, None).sources,
        Some(vec![earlier.sources[0].id])
    );
    assert_eq!(asked(true, None, Some("Deux")).sources, None);
    assert_eq!(asked(true, None, Some("Deux")).name, "Deux");

    // The earlier job's own prompt is no other prompt.
    if let Some(own) = earlier.setups[0].prompt.preset_id.as_deref() {
        assert_eq!(asked(true, Some(own), None).preset_id, None);
    }

    // `sample compare --all` is understood, and only says the price with --estimate.
    let sample = letters(&f, &shell, Some((1, false))).await;
    let words = [
        "sample",
        "compare",
        &short(&sample),
        "--model",
        OTHER,
        "--all",
        "--estimate",
    ];
    assert_eq!(cli(&shell, &words).await.unwrap(), Code::Done);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_comparison_or_the_rest_is_not_sent_without_consent() {
    let f = Folder::new();
    let shell = f.shell();
    commands::run(&shell, f.run(true, None), OUT).await.unwrap();
    let earlier = shell
        .engine
        .job(shell.engine.jobs().unwrap()[0].id)
        .unwrap();
    let read = f.calls();
    let refused = cli(
        &shell,
        &["compare", "with", &short(&earlier), "--model", OTHER],
    )
    .await;
    assert!(matches!(refused, Err(CliError::Consent(_))), "{refused:?}");
    // The estimate is not refused: it sends nothing.
    let code = cli(
        &shell,
        &[
            "compare",
            "with",
            &short(&earlier),
            "--model",
            OTHER,
            "--estimate",
        ],
    )
    .await
    .unwrap();
    assert_eq!(code, Code::Done);
    assert_eq!(shell.engine.jobs().unwrap().len(), 1);
    assert_eq!(f.calls(), read);
}

#[tokio::test(flavor = "multi_thread")]
async fn every_way_of_making_work_from_finished_work_is_refused_for_a_kept_project() {
    let f = Folder::new();
    f.agree_in_settings();
    let shell = f.shell();
    let sample = letters(&f, &shell, Some((1, false))).await;
    in_a_project(&shell, &sample, true);
    let read = f.calls();
    let id = short(&sample);
    for words in [
        vec!["compare", "with", &id, "--model", OTHER, "--allow-send"],
        vec!["compare", "with", &id, "--model", OTHER, "--estimate"],
        vec!["sample", "rest", &id, "--allow-send"],
        vec!["sample", "compare", &id, "--model", OTHER, "--allow-send"],
        vec![
            "projects",
            "compare",
            "Entretiens",
            "letter.pdf",
            "--model",
            OTHER,
            "--allow-send",
        ],
    ] {
        let refused = cli(&shell, &words).await;
        let Err(e) = refused else {
            panic!("{words:?} not refused");
        };
        assert_eq!(e.code(), Code::KeptHere, "{words:?}: {e}");
    }
    assert_eq!(shell.engine.jobs().unwrap().len(), 1, "nothing made");
    assert_eq!(f.calls(), read, "nothing sent");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_projects_selection_is_compared_from_the_job_that_read_it_and_joins_the_project() {
    let f = Folder::new();
    f.agree_in_settings();
    let shell = f.shell();
    let earlier = letters(&f, &shell, None).await;
    let project = in_a_project(&shell, &earlier, false);
    // Without a model, only whether it can be.
    let code = cli(&shell, &["projects", "compare", "Entretiens", "letter.pdf"])
        .await
        .unwrap();
    assert_eq!(code, Code::Done);
    assert_eq!(shell.engine.jobs().unwrap().len(), 1);
    let code = cli(
        &shell,
        &[
            "projects",
            "compare",
            "Entretiens",
            "letter.pdf",
            "--model",
            OTHER,
        ],
    )
    .await
    .unwrap();
    assert_eq!(code, Code::Done);
    let compared = shell.engine.jobs().unwrap()[0].id;
    assert_ne!(compared, earlier.id);
    // The comparison reads the same documents, so it joins their project as the app joins it.
    let projects = kalamu_projects::Projects::new(shell.store.clone(), shell.store.clone());
    let view = projects.view(project).unwrap();
    assert!(
        view.jobs.contains(&compared),
        "the comparison is tied to the project's document"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_review_sample_is_drawn_with_its_seed_and_removed() {
    let f = Folder::new();
    f.agree_in_settings();
    let shell = f.shell();
    let earlier = letters(&f, &shell, None).await;
    let project = in_a_project(&shell, &earlier, false);
    let code = cli(
        &shell,
        &[
            "sample",
            "review",
            "Entretiens",
            "--size",
            "2",
            "--seed",
            "4242",
        ],
    )
    .await
    .unwrap();
    assert_eq!(code, Code::Done);
    let projects = kalamu_projects::Projects::new(shell.store.clone(), shell.store.clone());
    let (_, queue) = kalamu_shell::projects::review_queue(
        &projects,
        &shell.engine,
        project,
        &kalamu_projects::QueueSelection::Project,
    )
    .unwrap();
    let drawn = queue.sample.expect("a sample kept with the project");
    assert_eq!((drawn.seed, drawn.size), (4242, 2));
    // A seed of more than six digits is refused, as the app refuses it.
    let refused = cli(
        &shell,
        &[
            "sample",
            "review",
            "Entretiens",
            "--size",
            "2",
            "--seed",
            "12345678",
        ],
    )
    .await;
    assert!(matches!(refused, Err(CliError::Usage(_))), "{refused:?}");
    let code = cli(&shell, &["sample", "review", "Entretiens", "--remove"])
        .await
        .unwrap();
    assert_eq!(code, Code::Done);
    let (_, queue) = kalamu_shell::projects::review_queue(
        &projects,
        &shell.engine,
        project,
        &kalamu_projects::QueueSelection::Project,
    )
    .unwrap();
    assert!(queue.sample.is_none());
}
