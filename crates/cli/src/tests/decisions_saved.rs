//! `run --questions`: a question set saved in Kalamu (Prompts › Question sets, `kalamu-cli
//! questions`) asked by its name, its name kept in the job's record but not in its cache keys,
//! so the same questions saved under another name are read from the cache; an unknown name and
//! both ways of giving questions refused; the answers printed again by `text`.

use clap::Parser;
use kalamu_prompts::SavedQuestions;

use super::OUT;
use super::decisions::{Desk, QUESTIONS};
use crate::commands::{self, RunAsked};
use crate::exit::{CliError, Code};
use crate::jobs;

/// Saves the first set of [`QUESTIONS`] in the data folder's library under `name`.
fn save(d: &Desk, name: &str) {
    let sets = kalamu_prompts::read_questions_file(QUESTIONS).unwrap();
    let mut library = crate::headless::questions::open(&d.f.data()).unwrap();
    library
        .save(SavedQuestions {
            id: String::new(),
            name: name.into(),
            description: String::new(),
            set: sets[0].set.clone(),
        })
        .unwrap();
}

/// `run --task quick_decision --questions <set>` on the desk's three files.
fn run_saved(d: &Desk, set: &str) -> RunAsked {
    let mut asked = d.run();
    asked.choices.questions_file = None;
    asked.choices.questions = Some(set.into());
    asked
}

#[tokio::test(flavor = "multi_thread")]
async fn a_saved_set_is_asked_by_its_name_which_the_record_keeps_and_the_cache_does_not() {
    let d = Desk::new();
    save(&d, "Archive pages");
    let shell = d.shell();
    // Any case, as `questions` finds a set.
    let code = commands::run(&shell, run_saved(&d, "archive PAGES"), OUT)
        .await
        .unwrap();
    assert_eq!(code, Code::Done);
    assert_eq!(d.calls(), 5);
    let first = shell.engine.jobs().unwrap().remove(0).id;
    let job = shell.engine.job(first).unwrap();
    let setup = &job.setups[0];
    assert_eq!(setup.prompt.preset_name, "Archive pages");
    assert_eq!(setup.options.questions.as_ref().unwrap().questions.len(), 3);

    // The same questions saved under another name: read from the cache, nothing sent again,
    // and the new job's record names the set it was asked from.
    save(&d, "Pages again");
    let code = commands::run(&shell, run_saved(&d, "Pages again"), OUT)
        .await
        .unwrap();
    assert_eq!(code, Code::Done);
    assert_eq!(d.calls(), 5, "the same questions were sent again");
    let second = shell
        .engine
        .jobs()
        .unwrap()
        .into_iter()
        .find(|j| j.id != first)
        .unwrap()
        .id;
    assert_eq!(
        shell.engine.job(second).unwrap().setups[0]
            .prompt
            .preset_name,
        "Pages again"
    );

    // Questions from a file keep the name of the set chosen in it.
    let code = commands::run(&shell, d.run(), OUT).await.unwrap();
    assert_eq!(code, Code::Done);
    assert_eq!(d.calls(), 5);
    let third = shell.engine.jobs().unwrap().remove(0).id;
    assert_eq!(
        shell.engine.job(third).unwrap().setups[0]
            .prompt
            .preset_name,
        "Archive pages"
    );

    // The finished job's answers again, as `text` prints them: one file alone when named.
    let lines = commands::decision_lines_of(&shell, first, Some(job.sources[2].id), None).unwrap();
    assert_eq!(lines.len(), 1);
    assert!(
        lines[0]
            .0
            .starts_with("letter.pdf: handwritten: yes (yes 0.90, page 1)"),
        "{}",
        lines[0].0
    );
    assert_eq!(lines[0].1["question_set"], "Archive pages");
    let text = jobs::TextArgs {
        job: first.to_string()[..8].to_string(),
        source: Some("letter.pdf".into()),
        setup: None,
        original: false,
    };
    assert_eq!(jobs::text(&shell, text, OUT).unwrap(), Code::Done);
}

#[tokio::test(flavor = "multi_thread")]
async fn an_unknown_set_is_refused_before_anything_is_made() {
    let d = Desk::new();
    save(&d, "Archive pages");
    let shell = d.shell();
    let refused = commands::run(&shell, run_saved(&d, "Seals"), OUT).await;
    assert!(
        matches!(&refused, Err(CliError::NotFound(m)) if m.contains("“Seals”") && m.contains("kalamu-cli questions")),
        "{refused:?}"
    );
    // Given for another task.
    let mut asked = run_saved(&d, "Archive pages");
    asked.choices.task = Some("text_extraction".into());
    let refused = commands::run(&shell, asked, OUT).await;
    assert!(
        matches!(&refused, Err(CliError::Usage(m)) if m.contains("are for quick_decision")),
        "{refused:?}"
    );
    // No questions at all: both ways are named.
    let mut asked = d.run();
    asked.choices.questions_file = None;
    let refused = commands::run(&shell, asked, OUT).await;
    assert!(
        matches!(&refused, Err(CliError::Usage(m)) if m.contains("--questions ") && m.contains("--questions-file")),
        "{refused:?}"
    );
    assert!(shell.engine.jobs().unwrap().is_empty());
    assert_eq!(d.calls(), 0);
}

#[test]
fn a_saved_set_and_a_file_are_not_given_together() {
    let typed = [
        "kalamu-cli",
        "run",
        "--task",
        "quick_decision",
        "--questions",
        "Archive pages",
        "--questions-file",
        "questions.json",
        "page.png",
    ];
    let refused = crate::Cli::try_parse_from(typed);
    assert!(
        matches!(&refused, Err(e) if e.kind() == clap::error::ErrorKind::ArgumentConflict),
        "{:?}",
        refused.err()
    );
    // Nor with a saved pipeline, which holds its questions.
    let typed = [
        "kalamu-cli",
        "run",
        "--pipeline",
        "Stamps",
        "--questions",
        "Archive pages",
        "page.png",
    ];
    assert!(crate::Cli::try_parse_from(typed).is_err());
}
