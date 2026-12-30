//! A quick decision's files sorted at thresholds: by one question or several, each file is kept,
//! set aside, or left to check by hand, from the answers [`super::read_rule::read_source`] gives
//! it. The one rule both shells apply; it reads and decides nothing else, and performs no I/O.
//!
//! What a question measures a file by: a yes or no by its probability of yes (for a file of
//! several pages, the page most likely to say yes, as [`kalamu_core::decision::combine`] gives
//! it), or of no when it is asked to be sorted by its no; a choice by the probability of the
//! option chosen, averaged over its pages; a scale by its mean level. The question keeps a file
//! at or above its `keep_at`, sets it aside below its `set_aside_below`, and between the two
//! leaves it to check. A file with no answer is always to check, never decided by a default; so
//! is a file some of whose pieces were not read, unless what was read already settles it (one
//! page said yes is enough for a yes or no: no page left unread can take that back).
//!
//! Several questions are taken together as [`Together`] says, each placing the file by its own
//! thresholds first: a question that leaves a file to check does so for all of them, unless
//! another settles it alone.

use std::cmp::Ordering;

use kalamu_core::decision::{
    Criterion, Group, GroupCounts, NO, Placed, Question, QuestionKind, Said, SortAsked, SortError,
    Together, WhyCheck, YES,
};

/// A file as the rule takes it: its answer to each question it is sorted by, in their order, and
/// whether every piece of it was read.
#[derive(Debug, Clone)]
pub(super) struct FileGiven<'a> {
    pub(super) said: Vec<Option<&'a Said>>,
    pub(super) complete: bool,
}

/// Where a file falls: by each question, and by all of them together.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Sorted {
    pub(super) by: Vec<Placed>,
    pub(super) group: Group,
    pub(super) why: Option<WhyCheck>,
    /// What the files are put in order by, the highest first; none for a file with no answer.
    order: Option<f64>,
}

impl Sorted {
    /// The highest first, a file with no answer last.
    pub(super) fn before(&self, other: &Self) -> Ordering {
        match (self.order, other.order) {
            (Some(a), Some(b)) => b.total_cmp(&a),
            (a, b) => b.is_some().cmp(&a.is_some()),
        }
    }
}

/// Every file sorted, in the order given, how many each question alone puts in each group, and
/// how many they do together.
#[derive(Debug)]
pub(super) struct SortedFiles {
    pub(super) files: Vec<Sorted>,
    pub(super) by: Vec<GroupCounts>,
    pub(super) counts: GroupCounts,
}

/// The thresholds a question takes: a probability from 0 to 1, or a scale's levels, from 1 to
/// its number of levels.
pub(super) fn threshold_range(question: &Question) -> (f64, f64) {
    match &question.kind {
        QuestionKind::Scale { levels } => (1.0, levels.len().max(1) as f64),
        QuestionKind::YesNo { .. } | QuestionKind::Choice { .. } => (0.0, 1.0),
    }
}

/// The questions `asked` names, each checked with its option and its thresholds.
pub(super) fn questions_asked<'a>(
    questions: &'a [Question],
    asked: &SortAsked,
) -> Result<Vec<&'a Question>, SortError> {
    if asked.criteria.is_empty() {
        return Err(SortError::NoQuestion);
    }
    let mut named: Vec<(&str, &str)> = Vec::new();
    asked
        .criteria
        .iter()
        .map(|criterion| {
            let question = question_asked(questions, criterion)?;
            let measured = match &question.kind {
                QuestionKind::YesNo { .. } => criterion.option.as_deref().unwrap_or(YES),
                _ => criterion.option.as_deref().unwrap_or_default(),
            };
            if named.contains(&(&question.key, measured)) {
                return Err(SortError::Twice(question.key.clone()));
            }
            named.push((&question.key, measured));
            Ok(question)
        })
        .collect()
}

/// The question `asked` names, checked with its option and its thresholds.
fn question_asked<'a>(
    questions: &'a [Question],
    asked: &Criterion,
) -> Result<&'a Question, SortError> {
    let question = questions
        .iter()
        .find(|q| q.key == asked.question)
        .ok_or_else(|| SortError::NoSuchQuestion(asked.question.clone()))?;
    let key = || question.key.clone();
    let none_such = |option: &str| SortError::NoSuchOption {
        key: key(),
        option: option.to_string(),
    };
    match (&question.kind, asked.option.as_deref()) {
        (QuestionKind::Choice { .. }, None) => return Err(SortError::OptionNeeded(key())),
        (QuestionKind::Choice { options }, Some(option)) => {
            if !options.iter().any(|o| o.id == option) {
                return Err(none_such(option));
            }
        }
        (QuestionKind::YesNo { .. }, Some(option)) => {
            if ![YES, NO].contains(&option) {
                return Err(none_such(option));
            }
        }
        (QuestionKind::Scale { .. }, Some(_)) => return Err(SortError::NoOptionHere(key())),
        (_, None) => {}
    }
    let (low, high) = threshold_range(question);
    for t in [asked.keep_at, asked.set_aside_below] {
        if !t.is_finite() {
            return Err(SortError::NotANumber(key()));
        }
        if t < low || t > high {
            return Err(SortError::OutOfRange {
                key: key(),
                low,
                high,
            });
        }
    }
    if asked.set_aside_below > asked.keep_at {
        return Err(SortError::Crossed {
            key: key(),
            set_aside_below: asked.set_aside_below,
            keep_at: asked.keep_at,
        });
    }
    Ok(question)
}

/// What a file's answer is measured by: a yes or no's probability of yes, or of no; the
/// probability of `option` for a choice; a scale's mean level. None when the answer is not of
/// that kind.
fn value_of(said: &Said, option: Option<&str>) -> Option<f64> {
    match said {
        Said::YesNo { yes, .. } if option == Some(NO) => Some(1.0 - yes),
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

/// Where two thresholds put a value.
pub(super) fn group_at(value: f64, keep_at: f64, set_aside_below: f64) -> Group {
    if value >= keep_at {
        Group::Kept
    } else if value < set_aside_below {
        Group::SetAside
    } else {
        Group::Check
    }
}

/// Where one question puts a file; `asked` already checked by [`question_asked`].
fn place(question: &Question, asked: &Criterion, said: Option<&Said>, complete: bool) -> Placed {
    let value = said.and_then(|s| value_of(s, asked.option.as_deref()));
    let Some(v) = value else {
        return Placed {
            value: None,
            group: Group::Check,
            why: Some(WhyCheck::NoAnswer),
        };
    };
    let group = group_at(v, asked.keep_at, asked.set_aside_below);
    // Pieces left unread may change a mean, or hold the page that says yes: only what a page
    // already said yes to stands, kept by it, or set aside when it is the no that keeps.
    let settled = if asked.option.as_deref() == Some(NO) {
        Group::SetAside
    } else {
        Group::Kept
    };
    let stands = matches!(question.kind, QuestionKind::YesNo { .. }) && group == settled;
    if !complete && !stands {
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

/// Where a file falls once each question has placed it, and why when that is to check.
fn taken_together(by: &[Placed], together: Together) -> (Group, Option<WhyCheck>) {
    // The group one question is enough for, and the one every question must agree on.
    let (alone, agreed) = match together {
        Together::Every => (Group::SetAside, Group::Kept),
        Together::Any => (Group::Kept, Group::SetAside),
    };
    if by.iter().any(|p| p.group == alone) {
        (alone, None)
    } else if by.iter().all(|p| p.group == agreed) {
        (agreed, None)
    } else {
        (Group::Check, by.iter().filter_map(|p| p.why).max())
    }
}

/// Where a value stands among its question's own thresholds, so that questions measured
/// differently can be put in one order: from 0 to 1 below the lower one, from 1 to 2 between
/// them, from 2 to 3 at or above the upper one.
fn standing(value: f64, asked: &Criterion, (low, high): (f64, f64)) -> f64 {
    let (from, start, end) = match group_at(value, asked.keep_at, asked.set_aside_below) {
        Group::SetAside => (0.0, low, asked.set_aside_below),
        Group::Check => (1.0, asked.set_aside_below, asked.keep_at),
        Group::Kept => (2.0, asked.keep_at, high),
    };
    let share = if end > start {
        ((value - start) / (end - start)).clamp(0.0, 1.0)
    } else {
        1.0
    };
    from + share
}

/// What a file is put in order by: the value of the only question, or, of several, where the one
/// that settles it stands: the lowest when every one must keep it, the highest when one is enough.
fn order(questions: &[&Question], asked: &SortAsked, by: &[Placed]) -> Option<f64> {
    if let [one] = by {
        return one.value;
    }
    let standings = asked.criteria.iter().zip(questions).zip(by).filter_map(
        |((criterion, question), placed)| {
            Some(standing(
                placed.value?,
                criterion,
                threshold_range(question),
            ))
        },
    );
    match asked.together {
        Together::Every => standings.min_by(f64::total_cmp),
        Together::Any => standings.max_by(f64::total_cmp),
    }
}

/// Every file placed, in the order given, and how many fall in each group; refused when
/// `asked` does not fit the questions.
pub(super) fn sort_files(
    questions: &[Question],
    asked: &SortAsked,
    files: &[FileGiven<'_>],
) -> Result<SortedFiles, SortError> {
    let questions = questions_asked(questions, asked)?;
    let mut alone = vec![GroupCounts::default(); questions.len()];
    let mut counts = GroupCounts::default();
    let files = files
        .iter()
        .map(|file| {
            let by: Vec<Placed> = asked
                .criteria
                .iter()
                .zip(&questions)
                .zip(&file.said)
                .map(|((criterion, question), said)| {
                    place(question, criterion, *said, file.complete)
                })
                .collect();
            for (counts, placed) in alone.iter_mut().zip(&by) {
                counts.add(placed.group);
            }
            let (group, why) = taken_together(&by, asked.together);
            counts.add(group);
            let order = match why {
                Some(WhyCheck::NoAnswer) => None,
                _ => order(&questions, asked, &by),
            };
            Sorted {
                by,
                group,
                why,
                order,
            }
        })
        .collect();
    Ok(SortedFiles {
        files,
        by: alone,
        counts,
    })
}

#[cfg(test)]
mod tests;
