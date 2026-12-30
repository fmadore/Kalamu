//! The rule that places a file: one question at a time, then several together.

use super::*;
use kalamu_core::decision::OptionLikely;

fn questions() -> Vec<Question> {
    serde_json::from_value(serde_json::json!([
        { "key": "handwritten", "instructions": "Is this page handwritten?",
          "kind": { "type": "yes_no" } },
        { "key": "kind", "instructions": "What kind of document is this page?",
          "kind": { "type": "choice", "options": [
              { "id": "letter", "description": "" }, { "id": "register", "description": "" }] } },
        { "key": "legible", "instructions": "How legible is this page?",
          "kind": { "type": "scale", "levels": ["Illegible", "Hard to read", "Easy to read"] } }
    ]))
    .unwrap_or_else(|e| panic!("{e}"))
}

fn yes(p: f64) -> Said {
    Said::YesNo {
        answer: p >= 0.5,
        yes: p,
        sure: p.max(1.0 - p),
    }
}

fn letter(p: f64) -> Said {
    Said::Choice {
        option: if p >= 0.5 { "letter" } else { "register" }.into(),
        probability: p.max(1.0 - p),
        options: vec![
            OptionLikely {
                option: "letter".into(),
                probability: p,
            },
            OptionLikely {
                option: "register".into(),
                probability: 1.0 - p,
            },
        ],
    }
}

fn mean(m: f64) -> Said {
    Said::Scale {
        level: m.round() as u32,
        description: String::new(),
        probability: 0.5,
        mean: m,
        levels: vec![0.2, 0.3, 0.5],
    }
}

fn asked(question: &str, option: Option<&str>, set_aside_below: f64, keep_at: f64) -> Criterion {
    Criterion {
        question: question.into(),
        option: option.map(str::to_string),
        keep_at,
        set_aside_below,
    }
}

fn sorted(asked: &SortAsked, files: &[(Vec<Option<Said>>, bool)]) -> SortedFiles {
    let given: Vec<FileGiven<'_>> = files
        .iter()
        .map(|(said, complete)| FileGiven {
            said: said.iter().map(Option::as_ref).collect(),
            complete: *complete,
        })
        .collect();
    sort_files(&questions(), asked, &given).unwrap_or_else(|e| panic!("{e}"))
}

fn groups(asked: Criterion, said: &[Option<Said>]) -> (Vec<Group>, GroupCounts) {
    let files: Vec<_> = said.iter().map(|s| (vec![s.clone()], true)).collect();
    let sorted = sorted(&asked.into(), &files);
    // One question alone is what all of them say.
    assert_eq!(sorted.by, [sorted.counts]);
    (
        sorted.files.iter().map(|f| f.group).collect(),
        sorted.counts,
    )
}

#[test]
fn a_yes_or_no_is_kept_at_its_upper_threshold_and_set_aside_below_its_lower() {
    let (g, counts) = groups(
        asked("handwritten", None, 0.3, 0.8),
        &[
            Some(yes(0.8)),
            Some(yes(0.79)),
            Some(yes(0.3)),
            Some(yes(0.29)),
        ],
    );
    assert_eq!(
        g,
        [Group::Kept, Group::Check, Group::Check, Group::SetAside]
    );
    assert_eq!(
        counts,
        GroupCounts {
            kept: 1,
            check: 2,
            set_aside: 1
        }
    );
    assert_eq!(counts.words(), "Kept: 1 · To check: 2 · Set aside: 1");
}

#[test]
fn a_choice_is_measured_by_the_option_chosen() {
    let (g, _) = groups(
        asked("kind", Some("register"), 0.4, 0.6),
        &[Some(letter(0.9)), Some(letter(0.5)), Some(letter(0.1))],
    );
    assert_eq!(g, [Group::SetAside, Group::Check, Group::Kept]);
}

#[test]
fn a_scale_is_measured_by_its_mean_level_in_levels() {
    let (g, _) = groups(
        asked("legible", None, 1.5, 2.5),
        &[Some(mean(2.9)), Some(mean(2.0)), Some(mean(1.2))],
    );
    assert_eq!(g, [Group::Kept, Group::Check, Group::SetAside]);
    // A probability is not a level.
    let q = questions();
    let refused = question_asked(&q, &asked("legible", None, 0.2, 0.8));
    assert_eq!(
        refused.map(|_| ()),
        Err(SortError::OutOfRange {
            key: "legible".into(),
            low: 1.0,
            high: 3.0
        })
    );
}

#[test]
fn a_file_with_no_answer_is_always_to_check() {
    let asked = asked("handwritten", None, 0.0, 0.0);
    let q = questions();
    let placed = place(&q[0], &asked, None, true);
    assert_eq!(placed.group, Group::Check);
    assert_eq!(placed.why, Some(WhyCheck::NoAnswer));
    assert_eq!(placed.value, None);
}

#[test]
fn equal_thresholds_leave_nothing_to_check() {
    let (g, counts) = groups(
        asked("handwritten", None, 0.5, 0.5),
        &[
            Some(yes(0.5)),
            Some(yes(0.49)),
            Some(yes(0.99)),
            Some(yes(0.0)),
        ],
    );
    assert_eq!(
        g,
        [Group::Kept, Group::SetAside, Group::Kept, Group::SetAside]
    );
    assert_eq!(counts.check, 0);
}

#[test]
fn a_file_partly_unread_is_to_check_unless_a_page_already_keeps_it() {
    let q = questions();
    let unread = |said: &Said, asked: &Criterion, question: &Question| {
        place(question, asked, Some(said), false)
    };
    let a = asked("handwritten", None, 0.3, 0.8);
    assert_eq!(unread(&yes(0.9), &a, &q[0]).group, Group::Kept);
    let low = unread(&yes(0.1), &a, &q[0]);
    assert_eq!((low.group, low.why), (Group::Check, Some(WhyCheck::Unread)));
    // Kept by its no: the page said yes to sets it aside whatever the others hold, and
    // those may still take away what keeps it.
    let a = asked("handwritten", Some(NO), 0.3, 0.8);
    assert_eq!(unread(&yes(0.9), &a, &q[0]).group, Group::SetAside);
    assert_eq!(unread(&yes(0.1), &a, &q[0]).why, Some(WhyCheck::Unread));
    // A mean is never taken from part of a file.
    let a = asked("kind", Some("letter"), 0.3, 0.8);
    assert_eq!(unread(&letter(0.95), &a, &q[1]).group, Group::Check);
}

#[test]
fn thresholds_and_options_are_checked_with_readable_errors() {
    let q = questions();
    assert_eq!(
        question_asked(&q, &asked("handwritten", None, 0.8, 0.3)),
        Err(SortError::Crossed {
            key: "handwritten".into(),
            set_aside_below: 0.8,
            keep_at: 0.3
        })
    );
    assert_eq!(
        question_asked(&q, &asked("handwritten", None, -0.1, 0.3)),
        Err(SortError::OutOfRange {
            key: "handwritten".into(),
            low: 0.0,
            high: 1.0
        })
    );
    assert_eq!(
        question_asked(&q, &asked("handwritten", None, f64::NAN, 0.3)),
        Err(SortError::NotANumber("handwritten".into()))
    );
    assert_eq!(
        question_asked(&q, &asked("stamped", None, 0.3, 0.8)),
        Err(SortError::NoSuchQuestion("stamped".into()))
    );
    assert_eq!(
        question_asked(&q, &asked("kind", None, 0.3, 0.8)),
        Err(SortError::OptionNeeded("kind".into()))
    );
    assert!(matches!(
        question_asked(&q, &asked("kind", Some("ledger"), 0.3, 0.8)),
        Err(SortError::NoSuchOption { .. })
    ));
    assert_eq!(
        question_asked(&q, &asked("legible", Some("yes"), 1.0, 2.0)),
        Err(SortError::NoOptionHere("legible".into()))
    );
    assert!(question_asked(&q, &asked("handwritten", Some("yes"), 0.3, 0.8)).is_ok());
    assert!(matches!(
        question_asked(&q, &asked("handwritten", Some("perhaps"), 0.3, 0.8)),
        Err(SortError::NoSuchOption { .. })
    ));
    let crossed = SortError::Crossed {
        key: "handwritten".into(),
        set_aside_below: 0.8,
        keep_at: 0.3,
    };
    assert!(crossed.to_string().contains("at or below"));
    // Several: at least one, each answer once.
    let several = |criteria: Vec<Criterion>| {
        let asked = SortAsked {
            criteria,
            together: Together::Every,
        };
        questions_asked(&q, &asked).map(|found| found.len())
    };
    let by = |question: &str, option| asked(question, option, 0.3, 0.8);
    assert_eq!(several(vec![]), Err(SortError::NoQuestion));
    assert_eq!(
        several(vec![
            by("handwritten", None),
            by("handwritten", Some("yes"))
        ]),
        Err(SortError::Twice("handwritten".into()))
    );
    assert_eq!(
        several(vec![
            by("kind", Some("letter")),
            by("kind", Some("register"))
        ]),
        Ok(2)
    );
}

/// Handwritten and a letter, at the same thresholds.
fn both(together: Together) -> SortAsked {
    SortAsked {
        criteria: vec![
            asked("handwritten", None, 0.3, 0.8),
            asked("kind", Some("letter"), 0.3, 0.8),
        ],
        together,
    }
}

#[test]
fn several_questions_all_keep_a_file_and_one_sets_it_aside() {
    let files = [
        (vec![Some(yes(0.9)), Some(letter(0.9))], true),
        (vec![Some(yes(0.9)), Some(letter(0.5))], true),
        (vec![Some(yes(0.9)), Some(letter(0.1))], true),
        // One set aside settles it, whatever the other did not answer.
        (vec![None, Some(letter(0.1))], true),
        (vec![None, Some(letter(0.9))], true),
        (vec![Some(yes(0.5)), Some(letter(0.9))], false),
    ];
    let every = sorted(&both(Together::Every), &files);
    let said: Vec<_> = every.files.iter().map(|f| (f.group, f.why)).collect();
    assert_eq!(
        said,
        [
            (Group::Kept, None),
            (Group::Check, Some(WhyCheck::Uncertain)),
            (Group::SetAside, None),
            (Group::SetAside, None),
            (Group::Check, Some(WhyCheck::NoAnswer)),
            (Group::Check, Some(WhyCheck::Unread)),
        ]
    );
    assert_eq!(every.counts.words(), "Kept: 1 · To check: 3 · Set aside: 2");
    // What each says alone.
    assert_eq!(every.by[0].words(), "Kept: 3 · To check: 3 · Set aside: 0");
    assert_eq!(every.by[1].words(), "Kept: 2 · To check: 2 · Set aside: 2");
    assert_eq!(every.files[2].by[0].value, Some(0.9));
}

#[test]
fn any_of_several_questions_keeps_a_file_and_all_set_it_aside() {
    let files = [
        (vec![Some(yes(0.1)), Some(letter(0.9))], true),
        (vec![None, Some(letter(0.9))], true),
        (vec![Some(yes(0.1)), Some(letter(0.1))], true),
        (vec![Some(yes(0.5)), Some(letter(0.1))], true),
        (vec![None, Some(letter(0.1))], true),
    ];
    let any = sorted(&both(Together::Any), &files);
    let said: Vec<_> = any.files.iter().map(|f| (f.group, f.why)).collect();
    assert_eq!(
        said,
        [
            (Group::Kept, None),
            (Group::Kept, None),
            (Group::SetAside, None),
            (Group::Check, Some(WhyCheck::Uncertain)),
            (Group::Check, Some(WhyCheck::NoAnswer)),
        ]
    );
}

/// The files kept come first, then those to check, then those set aside, whatever each
/// question is measured by; a file with no answer is last.
#[test]
fn files_are_put_in_order_by_the_question_that_settles_them() {
    let asked = |together| SortAsked {
        criteria: vec![
            asked("handwritten", None, 0.3, 0.8),
            asked("legible", None, 1.5, 2.5),
        ],
        together,
    };
    let files = [
        (vec![Some(yes(0.99)), Some(mean(1.2))], true),
        (vec![Some(yes(0.85)), Some(mean(3.0))], true),
        (vec![None, Some(mean(2.0))], true),
        (vec![Some(yes(0.99)), Some(mean(2.9))], true),
        (vec![Some(yes(0.4)), Some(mean(3.0))], true),
    ];
    let order = |together| {
        let sorted = sorted(&asked(together), &files);
        let mut places: Vec<usize> = (0..files.len()).collect();
        places.sort_by(|a, b| sorted.files[*a].before(&sorted.files[*b]).then(a.cmp(b)));
        places
    };
    assert_eq!(order(Together::Every), [3, 1, 4, 0, 2]);
    assert_eq!(order(Together::Any), [1, 4, 0, 3, 2]);
}

#[test]
fn a_yes_or_no_is_sorted_by_its_no_when_asked() {
    let (g, _) = groups(
        asked("handwritten", Some(NO), 0.3, 0.8),
        &[Some(yes(0.1)), Some(yes(0.5)), Some(yes(0.9)), None],
    );
    assert_eq!(
        g,
        [Group::Kept, Group::Check, Group::SetAside, Group::Check]
    );
}

#[test]
fn a_value_stands_in_the_third_its_group_is() {
    let at =
        |value, below, keep| standing(value, &asked("handwritten", None, below, keep), (0.0, 1.0));
    assert_eq!(at(0.0, 0.3, 0.8), 0.0);
    assert_eq!(at(0.3, 0.3, 0.8), 1.0);
    assert_eq!(at(0.8, 0.3, 0.8), 2.0);
    assert_eq!(at(1.0, 0.3, 0.8), 3.0);
    // Thresholds at an end, or together, leave no room within a group.
    assert_eq!((at(1.0, 1.0, 1.0), at(0.0, 0.0, 0.0)), (3.0, 2.0));
    assert_eq!(at(0.5, 0.5, 0.5), 2.0);
}
