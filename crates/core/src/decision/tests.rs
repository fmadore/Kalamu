use std::collections::BTreeMap;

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

fn choice(key: &str, ids: &[&str]) -> Question {
    Question {
        key: key.into(),
        instructions: "How was this page written?".into(),
        kind: QuestionKind::Choice {
            options: ids
                .iter()
                .map(|id| ChoiceOption {
                    id: (*id).into(),
                    description: String::new(),
                })
                .collect(),
        },
    }
}

fn scale(key: &str, levels: usize) -> Question {
    Question {
        key: key.into(),
        instructions: "How damaged is this page?".into(),
        kind: QuestionKind::Scale {
            levels: (1..=levels).map(|n| format!("level {n}")).collect(),
        },
    }
}

/// The three kinds, as an archive's pages would be asked.
fn archive_questions() -> QuestionSet {
    QuestionSet {
        questions: vec![
            yes_no("handwritten", "Is this page handwritten?"),
            choice("writing", &["typed", "printed", "handwritten"]),
            scale("damage", 5),
        ],
    }
}

fn options(pairs: &[(&str, f64)]) -> Probabilities {
    Probabilities::Choice {
        options: pairs.iter().map(|(k, p)| ((*k).to_string(), *p)).collect(),
    }
}

#[test]
fn a_set_of_the_three_kinds_is_valid_and_reads_as_it_was_written() {
    let set = archive_questions();
    assert_eq!(set.validate(), Ok(()));
    let json = serde_json::to_value(&set).unwrap_or_default();
    assert_eq!(json["questions"][0]["kind"]["type"], "yes_no");
    // Descriptions left out are not written.
    assert!(json["questions"][0]["kind"].get("yes").is_none());
    assert_eq!(
        json["questions"][1]["kind"]["options"][2]["id"],
        "handwritten"
    );
    let read: QuestionSet = serde_json::from_value(json).unwrap_or_default();
    assert_eq!(read, set);
}

#[test]
fn a_set_is_refused_for_each_thing_a_provider_would_refuse() {
    assert_eq!(
        QuestionSet::default().validate(),
        Err(DecisionError::NoQuestion)
    );
    let refused = |edit: &dyn Fn(&mut QuestionSet)| {
        let mut set = archive_questions();
        edit(&mut set);
        set.validate().err()
    };
    assert!(matches!(
        refused(&|s| s.questions[0].key = "hand written".into()),
        Some(DecisionError::BadKey(_))
    ));
    assert!(matches!(
        refused(&|s| s.questions[0].key = "é".into()),
        Some(DecisionError::BadKey(_))
    ));
    assert!(matches!(
        refused(&|s| s.questions[0].key = "a".repeat(65)),
        Some(DecisionError::BadKey(_))
    ));
    assert!(matches!(
        refused(&|s| s.questions[1].key = "handwritten".into()),
        Some(DecisionError::DuplicateKey(k)) if k == "handwritten"
    ));
    assert!(matches!(
        refused(&|s| s.questions[0].instructions = "  ".into()),
        Some(DecisionError::NoInstructions(_))
    ));
    assert!(matches!(
        refused(&|s| s.questions[1] = choice("writing", &["typed"])),
        Some(DecisionError::OptionCount { count: 1, .. })
    ));
    let many: Vec<String> = (0..256).map(|n| format!("o{n}")).collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    assert!(matches!(
        refused(&|s| s.questions[1] = choice("writing", &many)),
        Some(DecisionError::OptionCount { count: 256, .. })
    ));
    assert!(matches!(
        refused(&|s| s.questions[1] = choice("writing", &["typed", " printed"])),
        Some(DecisionError::BadOption { .. })
    ));
    let long = "x".repeat(129);
    assert!(matches!(
        refused(&|s| s.questions[1] = choice("writing", &["typed", &long])),
        Some(DecisionError::BadOption { .. })
    ));
    assert!(matches!(
        refused(&|s| s.questions[1] = choice("writing", &["typed", "typed"])),
        Some(DecisionError::DuplicateOption { .. })
    ));
    assert!(matches!(
        refused(&|s| s.questions[2] = scale("damage", 1)),
        Some(DecisionError::LevelCount { count: 1, .. })
    ));
    assert!(matches!(
        refused(&|s| s.questions[2] = scale("damage", 11)),
        Some(DecisionError::LevelCount { count: 11, .. })
    ));
    assert!(matches!(
        refused(
            &|s| if let QuestionKind::Scale { levels } = &mut s.questions[2].kind {
                levels[1] = " ".into();
            }
        ),
        Some(DecisionError::EmptyLevel(_))
    ));
    // Spaces inside an option, and 128 characters, are fine; so are 10 levels.
    let mut set = archive_questions();
    set.questions[1] = choice("writing", &["typed", "printed form", &"x".repeat(128)]);
    set.questions[2] = scale("damage", 10);
    assert_eq!(set.validate(), Ok(()));
    // Every refusal is a sentence a researcher can read.
    let sentence = DecisionError::LevelCount {
        key: "damage".into(),
        count: 11,
    }
    .to_string();
    assert!(sentence.contains("2 to 10"), "{sentence}");
}

#[test]
fn a_set_is_checked_against_the_models_limit_given_as_a_value() {
    let set = archive_questions();
    assert_eq!(set.check_limits(DecisionLimits::default()), Ok(()));
    let three = DecisionLimits {
        max_questions: Some(3),
    };
    assert_eq!(set.check_limits(three), Ok(()));
    let two = DecisionLimits {
        max_questions: Some(2),
    };
    assert_eq!(
        set.check_limits(two),
        Err(DecisionError::TooManyQuestions { count: 3, most: 2 })
    );
}

#[test]
fn keys_are_made_from_a_label_folded_and_unique() {
    assert_eq!(
        key_from("Is this page handwritten?", &[]),
        "is_this_page_handwritten"
    );
    assert_eq!(key_from("Écrit à la main ?", &[]), "ecrit_a_la_main");
    assert_eq!(key_from("Straße — œuvre", &[]), "strase_ouvre");
    assert_eq!(key_from("???", &[]), "question");
    let taken = vec!["date".to_string(), "date_2".to_string()];
    assert_eq!(key_from("Date", &taken), "date_3");
    let long = key_from(&"a".repeat(100), &["a".repeat(64)]);
    assert_eq!(long.len(), 64);
    assert!(long.ends_with("_2") && is_key(&long));
    assert!(is_key("A-b_9") && !is_key("") && !is_key("a b") && !is_key("a.b"));

    let mut set = archive_questions();
    set.questions[1].key = String::new();
    set.questions[2].key = String::new();
    set.questions[2].instructions = "Handwritten".into();
    set.assign_keys();
    let keys: Vec<&str> = set.questions.iter().map(|q| q.key.as_str()).collect();
    assert_eq!(
        keys,
        ["handwritten", "how_was_this_page_written", "handwritten_2"]
    );
    assert_eq!(set.validate(), Ok(()));
}

#[test]
fn an_answer_fits_its_question_or_says_why_not() {
    let set = archive_questions();
    let (yn, ch, sc) = (&set.questions[0], &set.questions[1], &set.questions[2]);
    assert_eq!(Probabilities::YesNo { yes: 0.8 }.fits(yn), Ok(()));
    assert!(matches!(
        Probabilities::YesNo { yes: 1.2 }.fits(yn),
        Err(DecisionError::BadProbability(_))
    ));
    assert!(matches!(
        Probabilities::YesNo { yes: f64::NAN }.fits(yn),
        Err(DecisionError::BadProbability(_))
    ));
    assert!(matches!(
        Probabilities::YesNo { yes: 0.8 }.fits(ch),
        Err(DecisionError::WrongKind(_))
    ));
    let good = options(&[("typed", 0.1), ("printed", 0.2), ("handwritten", 0.7)]);
    assert_eq!(good.fits(ch), Ok(()));
    let missing = options(&[("typed", 0.3), ("printed", 0.7)]);
    assert!(matches!(
        missing.fits(ch),
        Err(DecisionError::WrongOptions(_))
    ));
    let other = options(&[("typed", 0.1), ("printed", 0.2), ("drawn", 0.7)]);
    assert!(matches!(
        other.fits(ch),
        Err(DecisionError::WrongOptions(_))
    ));
    let negative = options(&[("typed", -0.1), ("printed", 0.4), ("handwritten", 0.7)]);
    assert!(matches!(
        negative.fits(ch),
        Err(DecisionError::BadProbability(_))
    ));
    let levels = Probabilities::Scale {
        levels: vec![0.1, 0.2, 0.3, 0.4],
    };
    assert!(matches!(
        levels.fits(sc),
        Err(DecisionError::WrongLevels {
            expected: 5,
            got: 4,
            ..
        })
    ));
}

#[test]
fn a_set_of_answers_answers_each_question_once_and_nothing_else() {
    let set = archive_questions();
    let answers = vec![
        Decision {
            key: "damage".into(),
            answer: Probabilities::Scale {
                levels: vec![0.5, 0.2, 0.1, 0.1, 0.1],
            },
        },
        Decision {
            key: "handwritten".into(),
            answer: Probabilities::YesNo { yes: 0.9 },
        },
        Decision {
            key: "writing".into(),
            answer: options(&[("typed", 0.1), ("printed", 0.1), ("handwritten", 0.8)]),
        },
    ];
    assert_eq!(set.check_answers(&answers), Ok(()));
    assert_eq!(
        set.check_answers(&answers[1..]),
        Err(DecisionError::Unanswered("damage".into()))
    );
    let mut twice = answers.clone();
    twice.push(answers[1].clone());
    assert!(
        matches!(set.check_answers(&twice), Err(DecisionError::NotAsked(k)) if k == "handwritten")
    );
    let mut extra = answers.clone();
    extra.push(Decision {
        key: "colour".into(),
        answer: Probabilities::YesNo { yes: 0.1 },
    });
    assert!(matches!(set.check_answers(&extra), Err(DecisionError::NotAsked(k)) if k == "colour"));
    // Stored as probabilities alone.
    let json = serde_json::to_string(&answers[1]).unwrap_or_default();
    assert_eq!(
        json,
        r#"{"key":"handwritten","answer":{"type":"yes_no","yes":0.9}}"#
    );
}

#[test]
fn the_answer_and_its_confidence_are_derived_the_same_way_for_every_provider() {
    let set = archive_questions();
    let (yn, ch, sc) = (&set.questions[0], &set.questions[1], &set.questions[2]);
    let low = Probabilities::YesNo { yes: 0.2 };
    assert_eq!(low.answer(yn), Some(Answer::YesNo(false)));
    assert!((low.confidence() - 0.8).abs() < 1e-9);
    assert_eq!(
        Probabilities::YesNo { yes: 0.5 }.answer(yn),
        Some(Answer::YesNo(true))
    );

    let picked = options(&[("typed", 0.2), ("printed", 0.5), ("handwritten", 0.3)]);
    assert_eq!(picked.answer(ch), Some(Answer::Choice("printed".into())));
    assert!((picked.confidence() - 0.5).abs() < 1e-9);
    // A tie goes to the first option the question lists, not the first by name.
    let tie = options(&[("typed", 0.1), ("printed", 0.45), ("handwritten", 0.45)]);
    assert_eq!(tie.answer(ch), Some(Answer::Choice("printed".into())));

    let levels = Probabilities::Scale {
        levels: vec![0.0, 0.5, 0.0, 0.5, 0.0],
    };
    match levels.answer(sc) {
        Some(Answer::Scale { level, mean }) => {
            assert_eq!(level, 2, "the lower of two equal levels");
            assert!((mean - 3.0).abs() < 1e-9);
        }
        other => panic!("{other:?}"),
    }
    assert!((levels.confidence() - 0.5).abs() < 1e-9);
    // Probabilities that do not add up to 1 still give a mean within the scale.
    let loose = Probabilities::Scale {
        levels: vec![0.0, 0.0, 0.0, 0.0, 0.4],
    };
    assert!(
        matches!(loose.answer(sc), Some(Answer::Scale { level: 5, mean }) if (mean - 5.0).abs() < 1e-9)
    );
    // An answer that does not fit says nothing.
    assert_eq!(low.answer(ch), None);
    let empty = options(&[("typed", 0.0), ("printed", 0.0), ("handwritten", 0.0)]);
    assert_eq!(empty.answer(ch), None);
    assert_eq!(
        Probabilities::Scale {
            levels: vec![0.0; 5]
        }
        .answer(sc),
        None
    );
    assert_eq!(
        Probabilities::YesNo { yes: 0.0 }.answer(yn),
        Some(Answer::YesNo(false))
    );
}

#[test]
fn pieces_combine_to_the_highest_yes_or_a_weighted_mean() {
    let pages = [
        Probabilities::YesNo { yes: 0.1 },
        Probabilities::YesNo { yes: 0.9 },
        Probabilities::YesNo { yes: 0.4 },
    ];
    let weighted: Vec<Weighted<'_>> = pages
        .iter()
        .map(|answer| Weighted {
            answer,
            weight: 1.0,
        })
        .collect();
    assert_eq!(
        combine(&weighted),
        Some(Combined {
            answer: Probabilities::YesNo { yes: 0.9 },
            piece: Some(1),
        })
    );

    // Windows of a recording, weighted by their duration.
    let windows = [
        options(&[("typed", 1.0), ("printed", 0.0)]),
        options(&[("typed", 0.0), ("printed", 1.0)]),
    ];
    let combined = combine(&[
        Weighted {
            answer: &windows[0],
            weight: 30.0,
        },
        Weighted {
            answer: &windows[1],
            weight: 10.0,
        },
    ]);
    let expected: BTreeMap<String, f64> =
        [("typed".to_string(), 0.75), ("printed".to_string(), 0.25)].into();
    assert_eq!(
        combined,
        Some(Combined {
            answer: Probabilities::Choice { options: expected },
            piece: None,
        })
    );

    let scales = [
        Probabilities::Scale {
            levels: vec![1.0, 0.0],
        },
        Probabilities::Scale {
            levels: vec![0.0, 1.0],
        },
    ];
    let combined = combine(&[
        Weighted {
            answer: &scales[0],
            weight: 1.0,
        },
        Weighted {
            answer: &scales[1],
            weight: f64::NAN,
        },
    ]);
    assert_eq!(
        combined.map(|c| c.answer),
        Some(Probabilities::Scale {
            levels: vec![1.0, 0.0]
        }),
        "a weight that is not a number counts for nothing"
    );

    // Nothing to combine, or answers that do not go together.
    assert_eq!(combine(&[]), None);
    assert_eq!(
        combine(&[
            Weighted {
                answer: &pages[0],
                weight: 1.0
            },
            Weighted {
                answer: &scales[0],
                weight: 1.0
            },
        ]),
        None
    );
    assert_eq!(
        combine(&[Weighted {
            answer: &scales[0],
            weight: 0.0
        }]),
        None
    );
}
