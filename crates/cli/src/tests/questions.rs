//! `questions`: a quick decision's question set made, edited question by question by the app's
//! editor rules, renamed, copied, exported, imported and deleted, in the folder the app keeps
//! them in; a bad file and a bad edit refused in words with nothing saved; what `--json` writes;
//! and a saved set found by its name for a run.

use kalamu_core::decision::QuestionKind;
use kalamu_prompts::SavedQuestions;

use super::*;
use crate::headless::questions as shared;
use crate::questions::{self, QuestionsAction};

/// `questions <words>` as typed.
fn questions(shell: &Shell, words: &[&str]) -> Result<Code, CliError> {
    use clap::Parser;
    #[derive(Parser)]
    struct Line {
        #[command(subcommand)]
        action: QuestionsAction,
    }
    let line = Line::try_parse_from(std::iter::once("questions").chain(words.iter().copied()))
        .unwrap_or_else(|e| panic!("{words:?} not understood: {e}"));
    questions::dispatch(shell, Some(line.action), OUT)
}

fn saved(f: &Folder, name: &str) -> SavedQuestions {
    let library = shared::open(&f.data()).unwrap();
    shared::find(&library, name).unwrap()
}

fn keys(s: &SavedQuestions) -> Vec<&str> {
    s.set.questions.iter().map(|q| q.key.as_str()).collect()
}

#[test]
fn a_question_set_lives_its_whole_life_from_the_command_line() {
    let f = Folder::new();
    let shell = f.shell();
    assert_eq!(questions::dispatch(&shell, None, OUT).unwrap(), Code::Done);

    questions(
        &shell,
        &[
            "new",
            "--name",
            "Sorting pages",
            "--description",
            "A box of scans",
            "--text",
            "Is this page handwritten?",
            "--yes-means",
            "Most of the text is written by hand",
        ],
    )
    .unwrap();
    questions(
        &shell,
        &[
            "add",
            "sorting pages",
            "--text",
            "What kind of document is this?",
            "--key",
            "kind",
            "--option",
            "letter",
            "--option",
            "printed form=A form printed, then filled in",
        ],
    )
    .unwrap();
    questions(
        &shell,
        &[
            "add",
            "Sorting pages",
            "--text",
            "How legible is it?",
            "--level",
            "Illegible",
            "--level",
            "Hard to read",
            "--level",
            "Easy to read",
        ],
    )
    .unwrap();
    let s = saved(&f, "Sorting pages");
    assert_eq!(s.description, "A box of scans");
    assert_eq!(
        keys(&s),
        ["is_this_page_handwritten", "kind", "how_legible_is_it"]
    );
    assert_eq!(
        s.set.questions[0].kind,
        QuestionKind::YesNo {
            yes: Some("Most of the text is written by hand".into()),
            no: None
        }
    );
    let QuestionKind::Choice { options } = &s.set.questions[1].kind else {
        panic!("a choice");
    };
    assert_eq!(options[1].id, "printed form");
    assert_eq!(options[1].description, "A form printed, then filled in");
    assert_eq!(
        questions::described(&s)[..3],
        [
            "1. Is this page handwritten?  [is_this_page_handwritten]",
            "   yes or no",
            "   yes: Most of the text is written by hand",
        ]
    );

    // Reworded, the question keeps its key; its kind changes when asked, by number or key.
    questions(
        &shell,
        &[
            "change",
            "Sorting pages",
            "1",
            "--text",
            "Is most of this page written by hand?",
            "--no-means",
            "Typed or printed",
        ],
    )
    .unwrap();
    questions(
        &shell,
        &[
            "change",
            "Sorting pages",
            "how_legible_is_it",
            "--key",
            "legible",
        ],
    )
    .unwrap();
    let s = saved(&f, "Sorting pages");
    assert_eq!(keys(&s), ["is_this_page_handwritten", "kind", "legible"]);
    assert_eq!(
        s.set.questions[0].instructions,
        "Is most of this page written by hand?"
    );
    assert_eq!(
        s.set.questions[0].kind,
        QuestionKind::YesNo {
            yes: Some("Most of the text is written by hand".into()),
            no: Some("Typed or printed".into())
        }
    );

    questions(&shell, &["move", "Sorting pages", "legible", "--to", "1"]).unwrap();
    assert_eq!(
        keys(&saved(&f, "Sorting pages")),
        ["legible", "is_this_page_handwritten", "kind"]
    );
    questions(&shell, &["remove", "Sorting pages", "3"]).unwrap();
    assert_eq!(
        keys(&saved(&f, "Sorting pages")),
        ["legible", "is_this_page_handwritten"]
    );

    questions(&shell, &["rename", "Sorting pages", "Scans"]).unwrap();
    questions(
        &shell,
        &["duplicate", "Scans", "--name", "Scans, second box"],
    )
    .unwrap();
    let copy = saved(&f, "scans, second box");
    assert_ne!(copy.id, saved(&f, "Scans").id);
    assert_eq!(copy.set, saved(&f, "Scans").set);

    // Shared, then imported beside the set it came from, under a name not yet taken.
    let file = f.dir.path().join("scans.json");
    let path = file.to_str().unwrap();
    questions(&shell, &["export", "Scans", "--to", path]).unwrap();
    assert!(matches!(
        questions(&shell, &["export", "Scans", "--to", path]),
        Err(CliError::Usage(_))
    ));
    questions(&shell, &["import", path]).unwrap();
    assert_eq!(saved(&f, "Scans (2)").set, saved(&f, "Scans").set);

    // A set made from the shared file of one set.
    questions(&shell, &["new", "--name", "From the file", "--from", path]).unwrap();
    assert_eq!(saved(&f, "From the file").set, saved(&f, "Scans").set);

    // What a run asks: the questions of a set saved under a name.
    assert_eq!(
        shared::saved_set(&f.data(), "SCANS").unwrap(),
        saved(&f, "Scans").set
    );
    assert_eq!(
        shared::saved_set(&f.data(), "nothing")
            .unwrap_err()
            .to_string(),
        "no saved question set is called “nothing”"
    );

    questions(&shell, &["delete", "Scans", "--yes"]).unwrap();
    assert!(matches!(
        questions(&shell, &["show", "Scans"]),
        Err(CliError::NotFound(_))
    ));
    let library = shared::open(&f.data()).unwrap();
    let names: Vec<String> = library.list().into_iter().map(|s| s.name).collect();
    assert_eq!(names, ["From the file", "Scans (2)", "Scans, second box"]);
}

#[test]
fn what_cannot_be_saved_is_refused_in_words_and_nothing_changes() {
    let f = Folder::new();
    let shell = f.shell();
    questions(
        &shell,
        &["new", "--name", "Pages", "--text", "Handwritten?"],
    )
    .unwrap();
    let before = saved(&f, "Pages");

    // A choice of one option, a scale of eleven levels, a key with a space.
    let refused = |words: &[&str]| match questions(&shell, words) {
        Err(CliError::Usage(e)) => e,
        other => panic!("{words:?}: {other:?}"),
    };
    assert_eq!(
        refused(&["add", "Pages", "--text", "Which?", "--option", "one"]),
        "the question set cannot be saved: The question \"which\" has 1 options; a choice \
         needs 2 to 255"
    );
    let eleven: Vec<String> = (1..=11).map(|n| format!("--level=level {n}")).collect();
    let mut words = vec!["add", "Pages", "--text", "How much?"];
    words.extend(eleven.iter().map(String::as_str));
    assert!(refused(&words).contains("a scale needs 2 to 10"));
    assert!(
        refused(&["change", "Pages", "1", "--key", "with space"])
            .contains("The key \"with space\"")
    );
    assert_eq!(
        refused(&["move", "Pages", "1", "--to", "4"]),
        "there is no question 4: the set has 1"
    );
    assert!(refused(&["change", "Pages", "1"]).starts_with("say what to change"));
    assert!(refused(&["new", "--name", "Pages", "--text", "Again?"]).contains("--replace"));
    assert!(matches!(
        questions(&shell, &["remove", "Pages", "2"]),
        Err(CliError::NotFound(_))
    ));
    assert_eq!(saved(&f, "Pages"), before);

    // A file that is not one of question sets, and one that is not there.
    let prompts = f.dir.path().join("prompts.json");
    std::fs::write(
        &prompts,
        r#"{"format": "kalamu-prompts", "version": 1, "presets": []}"#,
    )
    .unwrap();
    let prompts = prompts.to_str().unwrap();
    assert!(refused(&["import", prompts]).contains("it holds prompts"));
    assert!(refused(&["new", "--name", "Other", "--from", prompts]).contains("it holds prompts"));
    let missing = f.dir.path().join("missing.json");
    assert!(matches!(
        questions(&shell, &["import", missing.to_str().unwrap()]),
        Err(CliError::NotFound(_))
    ));
    let library = shared::open(&f.data()).unwrap();
    assert_eq!(library.list().len(), 1);
}

#[test]
fn json_lines_name_each_set_and_hold_it_whole() {
    let f = Folder::new();
    let shell = f.shell();
    questions(
        &shell,
        &[
            "new",
            "--name",
            "Pages",
            "--text",
            "Which hand?",
            "--option",
            "scribe A",
            "--option",
            "scribe B",
        ],
    )
    .unwrap();
    let s = saved(&f, "Pages");
    assert_eq!(
        questions::listed(&s),
        serde_json::json!({
            "event": "question_set",
            "id": s.id,
            "name": "Pages",
            "description": "",
            "questions": 1,
        })
    );
    assert_eq!(
        questions::shown(&s),
        serde_json::json!({
            "event": "question_set",
            "question_set": {
                "id": s.id,
                "name": "Pages",
                "description": "",
                "questions": [{
                    "key": "which_hand",
                    "instructions": "Which hand?",
                    "kind": {
                        "type": "choice",
                        "options": [
                            { "id": "scribe A", "description": "" },
                            { "id": "scribe B", "description": "" },
                        ],
                    },
                }],
            },
        })
    );
    // What `show --json` writes, saved as a file, makes a set again.
    let file = f.dir.path().join("shown.json");
    std::fs::write(
        &file,
        serde_json::to_string(&questions::shown(&s)["question_set"]).unwrap(),
    )
    .unwrap();
    questions(
        &shell,
        &["new", "--name", "Again", "--from", file.to_str().unwrap()],
    )
    .unwrap();
    assert_eq!(saved(&f, "Again").set, s.set);
}
