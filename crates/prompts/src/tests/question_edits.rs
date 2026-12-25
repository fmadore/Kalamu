//! A question set edited as the app's editor and `kalamu-cli questions` edit it: questions
//! added, changed with their key kept, given another kind, moved and removed; options and levels
//! added, moved and removed within their limits; what keeps the set from being saved placed on
//! its question and option; and the questions a file holds, to make a set from.

#![allow(clippy::unwrap_used)]

use kalamu_core::decision::{ChoiceOption, Question, QuestionKind, QuestionSet};

use super::*;

fn yes_no(key: &str, text: &str) -> Question {
    Question {
        key: key.into(),
        instructions: text.into(),
        kind: QuestionKind::YesNo {
            yes: None,
            no: None,
        },
    }
}

fn choice(ids: &[&str]) -> QuestionKind {
    QuestionKind::Choice {
        options: ids
            .iter()
            .map(|id| ChoiceOption {
                id: (*id).into(),
                description: String::new(),
            })
            .collect(),
    }
}

fn set(questions: Vec<Question>) -> SavedQuestions {
    SavedQuestions {
        id: String::new(),
        name: "Sorting pages".into(),
        description: String::new(),
        set: QuestionSet { questions },
    }
}

fn texts(saved: &SavedQuestions) -> Vec<&str> {
    saved
        .set
        .questions
        .iter()
        .map(|q| q.instructions.as_str())
        .collect()
}

#[test]
fn a_question_added_gets_its_key_from_its_text_when_saved_and_keeps_it_when_reworded() {
    let saved = set(Vec::new())
        .edit(QuestionEdit::Add {
            question: yes_no("", "Is this page handwritten?"),
        })
        .unwrap();
    // Not given yet: the editor shows the key saving would give.
    assert_eq!(saved.set.questions[0].key, "");
    let checked = saved.clone().checked();
    assert_eq!(checked.keys, ["is_this_page_handwritten"]);
    assert_eq!(checked.problem, None);

    let mut library = QuestionLibrary::in_memory();
    let stored = library.save(saved).unwrap();
    assert_eq!(stored.set.questions[0].key, "is_this_page_handwritten");

    let reworded = stored
        .edit(QuestionEdit::Change {
            question: 0,
            instructions: Some("Is most of this page written by hand?".into()),
            key: None,
            kind: None,
        })
        .unwrap();
    assert_eq!(reworded.set.questions[0].key, "is_this_page_handwritten");
    assert_eq!(
        reworded.set.questions[0].instructions,
        "Is most of this page written by hand?"
    );
    let renamed = reworded
        .edit(QuestionEdit::Change {
            question: 0,
            instructions: None,
            key: Some("  handwritten ".into()),
            kind: None,
        })
        .unwrap();
    assert_eq!(renamed.set.questions[0].key, "handwritten");
}

#[test]
fn another_kind_keeps_what_the_two_share() {
    let saved = set(vec![Question {
        key: "kind".into(),
        instructions: "What kind of document is this?".into(),
        kind: choice(&["letter", "report", "form"]),
    }]);
    let scale = saved
        .edit(QuestionEdit::Kind {
            question: 0,
            kind: KindName::Scale,
        })
        .unwrap();
    assert_eq!(
        scale.set.questions[0].kind,
        QuestionKind::Scale {
            levels: vec!["letter".into(), "report".into(), "form".into()]
        }
    );
    let back = scale
        .clone()
        .edit(QuestionEdit::Kind {
            question: 0,
            kind: KindName::Choice,
        })
        .unwrap();
    assert_eq!(
        back.set.questions[0].kind,
        choice(&["letter", "report", "form"])
    );
    // The same kind changes nothing; a yes or no keeps no options, and a choice made from one
    // starts with the two empty options it needs at least.
    let same = scale
        .clone()
        .edit(QuestionEdit::Kind {
            question: 0,
            kind: KindName::Scale,
        })
        .unwrap();
    assert_eq!(same, scale);
    let yes_no = scale
        .edit(QuestionEdit::Kind {
            question: 0,
            kind: KindName::YesNo,
        })
        .unwrap();
    let again = yes_no
        .edit(QuestionEdit::Kind {
            question: 0,
            kind: KindName::Choice,
        })
        .unwrap();
    assert_eq!(again.set.questions[0].kind, choice(&["", ""]));
}

/// Twelve options, each with a description, and the question that asks among them.
fn twelve() -> (QuestionKind, SavedQuestions) {
    let options = (1..=12)
        .map(|n| ChoiceOption {
            id: format!("option {n}"),
            description: format!("What option {n} is"),
        })
        .collect();
    let kind = QuestionKind::Choice { options };
    let saved = set(vec![Question {
        key: "many".into(),
        instructions: "Which one?".into(),
        kind: kind.clone(),
    }]);
    (kind, saved)
}

/// The set after question `question` is given each of `kinds` in turn, `held` carried along as
/// the editor carries it.
fn turned(
    mut saved: SavedQuestions,
    question: u32,
    kinds: &[KindName],
    held: &mut Held,
) -> SavedQuestions {
    for kind in kinds {
        let edit = QuestionEdit::Kind {
            question,
            kind: *kind,
        };
        saved = saved.edit_holding(edit, held).unwrap();
    }
    saved
}

#[test]
fn a_kind_chosen_again_gives_back_what_it_held() {
    use KindName::{Choice, Scale, YesNo};
    let (kind, saved) = twelve();
    for way in [
        &[Scale, Choice][..],
        &[YesNo, Choice],
        &[YesNo, Scale, Choice],
        &[Scale, YesNo, Choice],
        &[Scale, YesNo, Scale, Choice],
    ] {
        let back = turned(saved.clone(), 0, way, &mut Held::new());
        assert_eq!(back.set.questions[0].kind, kind, "{way:?}");
    }

    // What yes and no mean is given back too.
    let asked = QuestionKind::YesNo {
        yes: Some("Most of it".into()),
        no: None,
    };
    let yes_no = set(vec![Question {
        kind: asked.clone(),
        ..yes_no("hand", "Handwritten?")
    }]);
    let back = turned(yes_no, 0, &[Choice, Scale, YesNo], &mut Held::new());
    assert_eq!(back.set.questions[0].kind, asked);

    // Without the memory, as one edit is made alone, only what the kinds share stays.
    let alone = saved
        .edit(QuestionEdit::Kind {
            question: 0,
            kind: Scale,
        })
        .unwrap();
    assert_eq!(alone.checked().held, Held::new());
}

#[test]
fn what_was_changed_in_the_other_kind_stays_changed_when_the_first_comes_back() {
    let (_, saved) = twelve();
    let mut held = Held::new();
    let mut saved = turned(saved, 0, &[KindName::Scale], &mut held);
    let QuestionKind::Scale { levels } = &mut saved.set.questions[0].kind else {
        panic!("a scale");
    };
    // One reworded where it stands, one removed, one added.
    levels[1] = "the second".into();
    levels.remove(4);
    levels.push("a new one".into());
    // Another question before it, and the two exchanged: the memory follows its question.
    for edit in [
        QuestionEdit::Add {
            question: yes_no("hand", "Handwritten?"),
        },
        QuestionEdit::Move { from: 1, to: 0 },
    ] {
        saved = saved.edit_holding(edit, &mut held).unwrap();
    }
    let back = turned(saved, 1, &[KindName::Choice], &mut held);
    let QuestionKind::Choice { options } = &back.set.questions[1].kind else {
        panic!("a choice");
    };
    let told: Vec<(&str, &str)> = options
        .iter()
        .map(|o| (o.id.as_str(), o.description.as_str()))
        .collect();
    assert_eq!(told[0], ("option 1", "What option 1 is"));
    assert_eq!(told[1], ("the second", "What option 2 is"));
    assert_eq!(told[4], ("option 6", "What option 6 is"));
    assert_eq!(told[9], ("a new one", ""));
    // Those a scale had no room for come after, as they were.
    assert_eq!(told[10], ("option 11", "What option 11 is"));
    assert_eq!(told[11], ("option 12", "What option 12 is"));
    assert_eq!(told.len(), 12);
    assert!(!told.iter().any(|(id, _)| *id == "option 5"));

    let gone = back
        .edit_holding(QuestionEdit::Remove { question: 1 }, &mut held)
        .unwrap();
    assert_eq!((gone.set.questions.len(), held.len()), (1, 1));
}

#[test]
fn a_choice_of_many_options_keeps_ten_as_a_scale() {
    let ids: Vec<String> = (1..=12).map(|n| format!("option {n}")).collect();
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let saved = set(vec![Question {
        key: "many".into(),
        instructions: "Which one?".into(),
        kind: choice(&refs),
    }]);
    let scale = saved
        .edit(QuestionEdit::Kind {
            question: 0,
            kind: KindName::Scale,
        })
        .unwrap();
    let QuestionKind::Scale { levels } = &scale.set.questions[0].kind else {
        panic!("a scale");
    };
    assert_eq!(levels.len(), 10);
    assert_eq!(levels[9], "option 10");
}

#[test]
fn questions_move_and_go() {
    let saved = set(vec![
        yes_no("a", "First?"),
        yes_no("b", "Second?"),
        yes_no("c", "Third?"),
    ]);
    let moved = saved.edit(QuestionEdit::Move { from: 2, to: 0 }).unwrap();
    assert_eq!(texts(&moved), ["Third?", "First?", "Second?"]);
    let moved = moved.edit(QuestionEdit::Move { from: 0, to: 2 }).unwrap();
    assert_eq!(texts(&moved), ["First?", "Second?", "Third?"]);
    let removed = moved.edit(QuestionEdit::Remove { question: 1 }).unwrap();
    assert_eq!(texts(&removed), ["First?", "Third?"]);

    assert_eq!(
        removed
            .clone()
            .edit(QuestionEdit::Move { from: 0, to: 2 })
            .unwrap_err(),
        QuestionEditError::NoQuestion {
            question: 3,
            count: 2
        }
    );
    assert_eq!(
        removed
            .edit(QuestionEdit::Remove { question: 5 })
            .unwrap_err()
            .to_string(),
        "there is no question 6: the set has 2"
    );
}

#[test]
fn options_and_levels_are_added_moved_and_removed_within_their_limits() {
    let saved = set(vec![
        Question {
            key: "kind".into(),
            instructions: "What kind of document is this?".into(),
            kind: choice(&["letter", "report"]),
        },
        Question {
            key: "legible".into(),
            instructions: "How legible is it?".into(),
            kind: QuestionKind::Scale {
                levels: vec!["hard".into(), "easy".into()],
            },
        },
        yes_no("hand", "Handwritten?"),
    ]);
    let edited = saved
        .edit(QuestionEdit::AddOption { question: 0 })
        .unwrap()
        .edit(QuestionEdit::MoveOption {
            question: 0,
            from: 2,
            to: 0,
        })
        .unwrap()
        .edit(QuestionEdit::RemoveOption {
            question: 0,
            option: 1,
        })
        .unwrap()
        .edit(QuestionEdit::AddOption { question: 1 })
        .unwrap()
        .edit(QuestionEdit::MoveOption {
            question: 1,
            from: 0,
            to: 2,
        })
        .unwrap();
    assert_eq!(edited.set.questions[0].kind, choice(&["", "report"]));
    assert_eq!(
        edited.set.questions[1].kind,
        QuestionKind::Scale {
            levels: vec!["easy".into(), "".into(), "hard".into()]
        }
    );

    assert_eq!(
        edited
            .clone()
            .edit(QuestionEdit::AddOption { question: 2 })
            .unwrap_err(),
        QuestionEditError::NoOptions(3)
    );
    assert_eq!(
        edited
            .clone()
            .edit(QuestionEdit::RemoveOption {
                question: 1,
                option: 3
            })
            .unwrap_err()
            .to_string(),
        "question 2 has no option or level 4: it has 3"
    );
    let mut full = edited;
    for _ in 3..10 {
        full = full.edit(QuestionEdit::AddOption { question: 1 }).unwrap();
    }
    assert_eq!(
        full.edit(QuestionEdit::AddOption { question: 1 })
            .unwrap_err(),
        QuestionEditError::Full(2)
    );
}

#[test]
fn what_keeps_a_set_from_being_saved_is_placed_on_its_question_and_option() {
    let problem = |saved: SavedQuestions| saved.checked().problem.unwrap();

    let mut unnamed = set(vec![yes_no("", "Handwritten?")]);
    unnamed.name = "  ".into();
    let p = problem(unnamed);
    assert_eq!(
        (p.reason, p.question, p.option),
        (ProblemReason::Unnamed, None, None)
    );
    assert_eq!(p.sentence, "A question set needs a name");

    let p = problem(set(Vec::new()));
    assert_eq!(p.reason, ProblemReason::NoQuestion);

    let p = problem(set(vec![yes_no("", "Handwritten?"), yes_no("", " ")]));
    assert_eq!(
        (p.reason, p.question),
        (ProblemReason::NoInstructions, Some(1))
    );

    let p = problem(set(vec![yes_no("same", "One?"), yes_no("same", "Two?")]));
    assert_eq!(
        (p.reason, p.question),
        (ProblemReason::DuplicateKey, Some(1))
    );

    let p = problem(set(vec![yes_no("with space", "One?")]));
    assert_eq!((p.reason, p.question), (ProblemReason::BadKey, Some(0)));

    let options = |ids: &[&str]| {
        set(vec![
            yes_no("", "Handwritten?"),
            Question {
                key: String::new(),
                instructions: "What kind?".into(),
                kind: choice(ids),
            },
        ])
    };
    let p = problem(options(&["letter", "report", "letter"]));
    assert_eq!(
        (p.reason, p.question, p.option),
        (ProblemReason::DuplicateOption, Some(1), Some(2))
    );
    assert_eq!(
        p.sentence,
        "The question \"what_kind\" offers the option \"letter\" twice"
    );
    let long = "a".repeat(129);
    let p = problem(options(&["letter", &long]));
    assert_eq!(
        (p.reason, p.question, p.option),
        (ProblemReason::BadOption, Some(1), Some(1))
    );
    let p = problem(options(&["letter"]));
    assert_eq!(
        (p.reason, p.question, p.option),
        (ProblemReason::OptionCount, Some(1), None)
    );

    let p = problem(set(vec![Question {
        key: String::new(),
        instructions: "How legible?".into(),
        kind: QuestionKind::Scale {
            levels: vec!["hard".into(), "".into(), "easy".into()],
        },
    }]));
    assert_eq!(
        (p.reason, p.question, p.option),
        (ProblemReason::EmptyLevel, Some(0), Some(1))
    );
}

#[test]
fn the_spaces_around_texts_are_set_aside_when_saved() {
    let mut library = QuestionLibrary::in_memory();
    let saved = library
        .save(set(vec![
            Question {
                key: String::new(),
                instructions: "  What kind? ".into(),
                kind: choice(&["letter ", " report"]),
            },
            Question {
                key: " legible ".into(),
                instructions: "How legible?".into(),
                kind: QuestionKind::Scale {
                    levels: vec![" hard".into(), "easy ".into()],
                },
            },
            Question {
                key: String::new(),
                instructions: "Typed?".into(),
                kind: QuestionKind::YesNo {
                    yes: Some(" by machine ".into()),
                    no: Some("  ".into()),
                },
            },
        ]))
        .unwrap();
    let q = &saved.set.questions;
    assert_eq!(
        (q[0].key.as_str(), q[0].instructions.as_str()),
        ("what_kind", "What kind?")
    );
    assert_eq!(q[0].kind, choice(&["letter", "report"]));
    assert_eq!(q[1].key, "legible");
    assert_eq!(
        q[1].kind,
        QuestionKind::Scale {
            levels: vec!["hard".into(), "easy".into()]
        }
    );
    assert_eq!(
        q[2].kind,
        QuestionKind::YesNo {
            yes: Some("by machine".into()),
            no: None
        }
    );
}

#[test]
fn the_questions_a_file_holds_make_a_set() {
    let mut library = QuestionLibrary::in_memory();
    let one = library.save(set(vec![yes_no("", "Handwritten?")])).unwrap();
    let file = library.export(std::slice::from_ref(&one.id)).unwrap();
    assert_eq!(questions_in(&file).unwrap(), one.set);

    let mut other = set(vec![yes_no("", "Typed?")]);
    other.name = "Other".into();
    let two = library.save(other).unwrap();
    let both = library.export(&[one.id.clone(), two.id]).unwrap();
    assert_eq!(
        questions_in(&both).unwrap_err().to_string(),
        "This is not a Kalamu question sets file: it holds 2 question sets, which are imported \
         rather than made one"
    );

    // The questions alone, or a saved set's own JSON.
    let bare =
        r#"{"questions": [{"key": "", "instructions": "Typed?", "kind": {"type": "yes_no"}}]}"#;
    assert_eq!(
        questions_in(bare).unwrap().questions[0].instructions,
        "Typed?"
    );
    let own = serde_json::to_string(&one).unwrap();
    assert_eq!(questions_in(&own).unwrap(), one.set);

    let prompts = r#"{"format": "kalamu-prompts", "version": 1, "presets": []}"#;
    assert!(
        questions_in(prompts)
            .unwrap_err()
            .to_string()
            .contains("it holds prompts")
    );
    assert!(questions_in("not json").is_err());

    // Found by id, or by name ignoring case.
    assert_eq!(library.find(&one.id).unwrap().name, "Sorting pages");
    assert_eq!(library.find(" sorting PAGES ").unwrap().id, one.id);
    assert!(library.find("nothing").is_none());
}
