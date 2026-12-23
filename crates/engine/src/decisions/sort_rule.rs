//! A quick decision's files sorted at a threshold: for one question (and, for a choice, one of
//! its options), each file is kept, set aside, or left to check by hand, from the answer
//! [`super::read_rule::read_source`] gives it. The one rule both shells apply; it reads and decides nothing
//! else, and performs no I/O.
//!
//! What a file is measured by: a yes or no by its probability of yes (for a file of several
//! pages, the page most likely to say yes, as [`kalamu_core::decision::combine`] gives it); a choice by the
//! probability of the option chosen, averaged over its pages; a scale by its mean level. A file
//! is kept at or above `keep_at`, set aside below `set_aside_below`, and between the two it is
//! to check. A file with no answer is always to check, never decided by a default; so is a file
//! some of whose pieces were not read, unless what was read already keeps it (one page said yes
//! is enough for a yes or no: no page left unread can take that back).

use kalamu_core::decision::{
    Group, GroupCounts, Placed, Question, QuestionKind, Said, SortAsked, SortError, WhyCheck,
};

/// A file as the rule takes it: its answer to the question, and whether every piece of it was
/// read.
#[derive(Debug, Clone, Copy)]
pub(super) struct FileGiven<'a> {
    pub(super) said: Option<&'a Said>,
    pub(super) complete: bool,
}

/// The thresholds a question takes: a probability from 0 to 1, or a scale's levels, from 1 to
/// its number of levels.
pub(super) fn threshold_range(question: &Question) -> (f64, f64) {
    match &question.kind {
        QuestionKind::Scale { levels } => (1.0, levels.len().max(1) as f64),
        QuestionKind::YesNo { .. } | QuestionKind::Choice { .. } => (0.0, 1.0),
    }
}

/// The question `asked` names, checked with its option and its thresholds.
pub(super) fn question_asked<'a>(
    questions: &'a [Question],
    asked: &SortAsked,
) -> Result<&'a Question, SortError> {
    let question = questions
        .iter()
        .find(|q| q.key == asked.question)
        .ok_or_else(|| SortError::NoSuchQuestion(asked.question.clone()))?;
    match (&question.kind, asked.option.as_deref()) {
        (QuestionKind::Choice { .. }, None) => {
            return Err(SortError::OptionNeeded(question.key.clone()));
        }
        (QuestionKind::Choice { options }, Some(option)) => {
            if !options.iter().any(|o| o.id == option) {
                return Err(SortError::NoSuchOption {
                    key: question.key.clone(),
                    option: option.to_string(),
                });
            }
        }
        (_, Some(_)) => return Err(SortError::NoOptionHere(question.key.clone())),
        (_, None) => {}
    }
    let (low, high) = threshold_range(question);
    for t in [asked.keep_at, asked.set_aside_below] {
        if !t.is_finite() {
            return Err(SortError::NotANumber);
        }
        if t < low || t > high {
            return Err(SortError::OutOfRange { low, high });
        }
    }
    if asked.set_aside_below > asked.keep_at {
        return Err(SortError::Crossed {
            set_aside_below: asked.set_aside_below,
            keep_at: asked.keep_at,
        });
    }
    Ok(question)
}

/// What a file's answer is measured by: a yes or no's probability of yes, the probability of
/// `option` for a choice, a scale's mean level. None when the answer is not of that kind.
fn value_of(said: &Said, option: Option<&str>) -> Option<f64> {
    match said {
        Said::YesNo { yes, .. } => Some(*yes),
        Said::Choice { options, .. } => {
            let option = option?;
            options
                .iter()
                .find(|o| o.option == option)
                .map(|o| o.probability)
        }
        Said::Scale { mean, .. } => Some(*mean),
    }
}

/// Where one file falls; `asked` already checked by [`question_asked`].
fn place(question: &Question, asked: &SortAsked, file: FileGiven<'_>) -> Placed {
    let value = file.said.and_then(|s| value_of(s, asked.option.as_deref()));
    let Some(v) = value else {
        return Placed {
            value: None,
            group: Group::Check,
            why: Some(WhyCheck::NoAnswer),
        };
    };
    let group = if v >= asked.keep_at {
        Group::Kept
    } else if v < asked.set_aside_below {
        Group::SetAside
    } else {
        Group::Check
    };
    // Pieces left unread may change a mean, or hold the page that says yes: only a yes or no
    // already kept stands.
    let stands = matches!(question.kind, QuestionKind::YesNo { .. }) && group == Group::Kept;
    if !file.complete && !stands {
        return Placed {
            value,
            group: Group::Check,
            why: Some(WhyCheck::Unread),
        };
    }
    Placed {
        value,
        group,
        why: (group == Group::Check).then_some(WhyCheck::Uncertain),
    }
}

/// Every file placed, in the order given, and how many fall in each group; refused when
/// `asked` does not fit the questions.
pub(super) fn sort_files(
    questions: &[Question],
    asked: &SortAsked,
    files: &[FileGiven<'_>],
) -> Result<(Vec<Placed>, GroupCounts), SortError> {
    let question = question_asked(questions, asked)?;
    let mut counts = GroupCounts::default();
    let placed = files
        .iter()
        .map(|file| {
            let p = place(question, asked, *file);
            counts.add(p.group);
            p
        })
        .collect();
    Ok((placed, counts))
}

#[cfg(test)]
mod tests {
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

    fn asked(
        question: &str,
        option: Option<&str>,
        set_aside_below: f64,
        keep_at: f64,
    ) -> SortAsked {
        SortAsked {
            question: question.into(),
            option: option.map(str::to_string),
            keep_at,
            set_aside_below,
        }
    }

    fn groups(asked: &SortAsked, said: &[Option<Said>]) -> (Vec<Group>, GroupCounts) {
        let files: Vec<FileGiven<'_>> = said
            .iter()
            .map(|s| FileGiven {
                said: s.as_ref(),
                complete: true,
            })
            .collect();
        let (placed, counts) =
            sort_files(&questions(), asked, &files).unwrap_or_else(|e| panic!("{e}"));
        (placed.iter().map(|p| p.group).collect(), counts)
    }

    #[test]
    fn a_yes_or_no_is_kept_at_its_upper_threshold_and_set_aside_below_its_lower() {
        let (g, counts) = groups(
            &asked("handwritten", None, 0.3, 0.8),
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
            &asked("kind", Some("register"), 0.4, 0.6),
            &[Some(letter(0.9)), Some(letter(0.5)), Some(letter(0.1))],
        );
        assert_eq!(g, [Group::SetAside, Group::Check, Group::Kept]);
    }

    #[test]
    fn a_scale_is_measured_by_its_mean_level_in_levels() {
        let (g, _) = groups(
            &asked("legible", None, 1.5, 2.5),
            &[Some(mean(2.9)), Some(mean(2.0)), Some(mean(1.2))],
        );
        assert_eq!(g, [Group::Kept, Group::Check, Group::SetAside]);
        // A probability is not a level.
        let q = questions();
        let refused = question_asked(&q, &asked("legible", None, 0.2, 0.8));
        assert_eq!(
            refused.map(|_| ()),
            Err(SortError::OutOfRange {
                low: 1.0,
                high: 3.0
            })
        );
    }

    #[test]
    fn a_file_with_no_answer_is_always_to_check() {
        let asked = asked("handwritten", None, 0.0, 0.0);
        let q = questions();
        let placed = place(
            &q[0],
            &asked,
            FileGiven {
                said: None,
                complete: true,
            },
        );
        assert_eq!(placed.group, Group::Check);
        assert_eq!(placed.why, Some(WhyCheck::NoAnswer));
        assert_eq!(placed.value, None);
    }

    #[test]
    fn equal_thresholds_leave_nothing_to_check() {
        let (g, counts) = groups(
            &asked("handwritten", None, 0.5, 0.5),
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
        let unread = |said: &Said, asked: &SortAsked, question: &Question| {
            place(
                question,
                asked,
                FileGiven {
                    said: Some(said),
                    complete: false,
                },
            )
        };
        let a = asked("handwritten", None, 0.3, 0.8);
        assert_eq!(unread(&yes(0.9), &a, &q[0]).group, Group::Kept);
        let low = unread(&yes(0.1), &a, &q[0]);
        assert_eq!((low.group, low.why), (Group::Check, Some(WhyCheck::Unread)));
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
                set_aside_below: 0.8,
                keep_at: 0.3
            })
        );
        assert_eq!(
            question_asked(&q, &asked("handwritten", None, -0.1, 0.3)),
            Err(SortError::OutOfRange {
                low: 0.0,
                high: 1.0
            })
        );
        assert_eq!(
            question_asked(&q, &asked("handwritten", None, f64::NAN, 0.3)),
            Err(SortError::NotANumber)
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
            question_asked(&q, &asked("handwritten", Some("yes"), 0.3, 0.8)),
            Err(SortError::NoOptionHere("handwritten".into()))
        );
        let crossed = SortError::Crossed {
            set_aside_below: 0.8,
            keep_at: 0.3,
        };
        assert!(crossed.to_string().contains("at or below"));
    }
}
