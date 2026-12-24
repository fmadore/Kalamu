//! A quick decision's question sets kept as prompts are: saved once checked, listed, renamed,
//! copied, deleted, kept through a restart, shared in a file and imported under a free name; a
//! file of question sets refused by the prompts' import and a file of prompts by theirs.

use kalamu_core::decision::{ChoiceOption, Question, QuestionKind, QuestionSet};

use super::*;

fn archive_set(name: &str) -> SavedQuestions {
    SavedQuestions {
        id: String::new(),
        name: name.into(),
        description: "Sorting a box of scanned pages".into(),
        set: QuestionSet {
            questions: vec![
                Question {
                    key: String::new(),
                    instructions: "Is this page handwritten?".into(),
                    kind: QuestionKind::YesNo {
                        yes: Some("Most of the text is written by hand".into()),
                        no: None,
                    },
                },
                Question {
                    key: "kind".into(),
                    instructions: "What kind of document is this page?".into(),
                    kind: QuestionKind::Choice {
                        options: ["letter", "report", "form"]
                            .map(|id| ChoiceOption {
                                id: id.into(),
                                description: String::new(),
                            })
                            .to_vec(),
                    },
                },
            ],
        },
    }
}

#[test]
fn a_new_set_replaces_no_other_of_the_same_name() -> Result<(), PromptError> {
    let mut library = QuestionLibrary::in_memory();
    // Every new set starts under the same name in the editor.
    let first = library.save(archive_set("My questions"))?;
    let second = library.save(archive_set("my questions"))?;
    assert_ne!(second.id, first.id);
    assert_eq!(second.name, "my questions (2)");
    assert_eq!(library.get(&first.id)?, first, "the first is untouched");

    // Saved again under its own id, a set keeps its name, even with other capitals.
    let mut edited = first.clone();
    edited.name = "MY QUESTIONS".into();
    edited.description = "Sorted again".into();
    let edited = library.save(edited)?;
    assert_eq!(
        (&edited.id, edited.name.as_str()),
        (&first.id, "MY QUESTIONS")
    );

    // Given another's name in the editor, it takes a free one, as *Rename* does.
    let mut renamed = second;
    renamed.name = "My questions".into();
    assert_eq!(library.save(renamed)?.name, "My questions (2)");
    assert_eq!(library.list().len(), 2);
    Ok(())
}

#[test]
fn question_sets_are_saved_listed_renamed_and_deleted() -> Result<(), PromptError> {
    let dir = tempfile::tempdir().map_err(io)?;
    let mut library = QuestionLibrary::open(dir.path())?;
    let saved = library.save(archive_set(" Pages "))?;
    assert!(saved.id.starts_with("questions-"));
    assert_eq!(saved.name, "Pages");
    // A question without a key is given one from its text; a key given is kept.
    let keys: Vec<&str> = saved.set.questions.iter().map(|q| q.key.as_str()).collect();
    assert_eq!(keys, ["is_this_page_handwritten", "kind"]);

    let other = library.save(archive_set("Letters"))?;
    let names: Vec<String> = library.list().into_iter().map(|s| s.name).collect();
    assert_eq!(names, ["Letters", "Pages"]);
    // Renamed to a name another set has: given a free one.
    assert_eq!(library.rename(&other.id, "pages")?.name, "pages (2)");
    assert_eq!(library.rename(&other.id, "Pages (2)")?.name, "Pages (2)");
    assert!(matches!(
        library.rename(&other.id, " "),
        Err(PromptError::IncompleteQuestions)
    ));
    let copy = library.duplicate(&saved.id, "Pages")?;
    assert_eq!(copy.name, "Pages (3)");
    assert_eq!(copy.set, saved.set);

    // Kept through a restart.
    let reopened = QuestionLibrary::open(dir.path())?;
    assert_eq!(reopened.list().len(), 3);
    assert_eq!(reopened.get(&saved.id)?, saved);
    library.delete(&copy.id)?;
    assert!(matches!(
        library.get(&copy.id),
        Err(PromptError::NotFound(_))
    ));
    assert_eq!(QuestionLibrary::open(dir.path())?.list().len(), 2);
    assert!(library.delete("../settings").is_err());
    Ok(())
}

#[test]
fn a_question_set_that_cannot_be_asked_is_not_saved() {
    let mut library = QuestionLibrary::in_memory();
    let mut empty = archive_set("Empty");
    empty.set.questions.clear();
    assert!(matches!(
        library.save(empty),
        Err(PromptError::Decision(DecisionError::NoQuestion))
    ));
    let mut one_option = archive_set("One option");
    one_option.set.questions[1].kind = QuestionKind::Choice {
        options: vec![ChoiceOption {
            id: "letter".into(),
            description: String::new(),
        }],
    };
    let refused = library.save(one_option);
    assert!(matches!(
        refused,
        Err(PromptError::Decision(DecisionError::OptionCount { .. }))
    ));
    assert_eq!(
        refused.map(|_| ()).map_err(|e| e.code()),
        Err("questions.invalid")
    );
    assert!(matches!(
        library.save(archive_set("  ")),
        Err(PromptError::IncompleteQuestions)
    ));
    let mut forged = archive_set("Forged");
    forged.id = "../settings".into();
    assert!(library.save(forged).is_err());
    assert!(library.list().is_empty());
}

#[test]
fn question_sets_are_shared_and_imported_under_a_free_name() -> Result<(), PromptError> {
    let mut library = QuestionLibrary::in_memory();
    let saved = library.save(archive_set("Pages"))?;
    let shared = library.export(std::slice::from_ref(&saved.id))?;
    assert!(shared.contains("\"kalamu-questions\""));
    assert!(!shared.contains(&saved.id), "the id stays on this computer");
    let imported = library.import(&shared)?;
    assert_eq!(imported.len(), 1);
    assert_eq!(imported[0].name, "Pages (2)");
    assert_ne!(imported[0].id, saved.id);
    assert_eq!(imported[0].set, saved.set);

    // Each library refuses the other's file, saying what it holds.
    let prompts = PromptLibrary::in_memory();
    let prompt_file = prompts.export(&["text_extraction.newspaper".to_string()])?;
    match library.import(&prompt_file) {
        Err(PromptError::NotQuestions(why)) => assert!(why.contains("prompts"), "{why}"),
        other => panic!("not refused: {other:?}"),
    }
    let mut prompts = PromptLibrary::in_memory();
    match prompts.import(&shared) {
        Err(e @ PromptError::InvalidImport(_)) => {
            assert!(e.to_string().contains("question sets"), "{e}");
        }
        other => panic!("not refused: {other:?}"),
    }
    assert!(matches!(
        library.import("{\"format\":\"kalamu-workflow\"}"),
        Err(PromptError::NotQuestions(_))
    ));
    assert!(matches!(
        library.import("not json"),
        Err(PromptError::NotQuestions(_))
    ));
    // A file of a newer version, and one whose set cannot be asked, add nothing.
    let newer = shared.replace("\"version\": 1", "\"version\": 2");
    assert!(matches!(
        library.import(&newer),
        Err(PromptError::NotQuestions(_))
    ));
    let broken = shared.replace("\"letter\"", "\"report\"");
    assert!(matches!(
        library.import(&broken),
        Err(PromptError::Decision(DecisionError::DuplicateOption { .. }))
    ));
    assert_eq!(library.list().len(), 2);
    Ok(())
}

/// No question set ships, and no prompt is a quick decision's: a prompt saved for one keeps no
/// fields.
#[test]
fn nothing_ships_for_a_quick_decision() {
    assert!(QuestionLibrary::in_memory().list().is_empty());
    let library = PromptLibrary::in_memory();
    assert!(library.list(Some(Task::QuickDecision)).is_empty());
}
