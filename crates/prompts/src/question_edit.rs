//! A question set edited, as the app's editor and `kalamu-cli questions` edit it: a question
//! added, changed, given another kind, moved or removed; a choice's option or a scale's level
//! added, moved or removed. The rules live here so that both shells follow one: the interface
//! sends the edit and shows what comes back. Whether the set can be asked is `core`'s to say
//! ([`QuestionSet::validate`]); [`SavedQuestions::checked`] says it again after each edit,
//! naming the question and the option it concerns, so the editor puts the sentence beside them.
//!
//! A key left empty is given from the question's text when the set is saved
//! ([`QuestionSet::assign_keys`]), and kept afterwards whatever the text becomes, so the answers
//! exported before and after a reworded question stay comparable.

use kalamu_core::decision::{
    ChoiceOption, DecisionError, MAX_LEVELS, MAX_OPTION_CHARS, MAX_OPTIONS, MIN_LEVELS,
    MIN_OPTIONS, Question, QuestionKind, QuestionSet,
};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use ts_rs::TS;

use crate::SavedQuestions;

/// One change to a question set. Questions, options and levels are numbered from 0.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "edit", rename_all = "snake_case")]
#[ts(export)]
pub enum QuestionEdit {
    /// A question added after the others. A key left empty is given from its text when the set
    /// is saved.
    Add {
        question: Question,
    },
    /// What is named changed, the rest kept: the key too, unless one is named, so a reworded
    /// question keeps the name earlier exports gave it.
    Change {
        question: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        instructions: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        key: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        kind: Option<QuestionKind>,
    },
    /// The question given another kind of answer, keeping what the two share: a choice's
    /// options become a scale's levels and the other way round. What the new kind has no place
    /// for is held ([`SavedQuestions::edit_holding`]) and comes back with the kind.
    Kind {
        question: u32,
        kind: KindName,
    },
    /// A question moved to another place.
    Move {
        from: u32,
        to: u32,
    },
    Remove {
        question: u32,
    },
    /// An empty option added to a choice, or an empty level to a scale, after the others.
    AddOption {
        question: u32,
    },
    /// An option or a level moved to another place.
    MoveOption {
        question: u32,
        from: u32,
        to: u32,
    },
    RemoveOption {
        question: u32,
        option: u32,
    },
}

/// A kind of answer, without what it holds: what the editor's choice of kind sends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum KindName {
    YesNo,
    Choice,
    Scale,
}

impl KindName {
    pub fn of(kind: &QuestionKind) -> Self {
        match kind {
            QuestionKind::YesNo { .. } => Self::YesNo,
            QuestionKind::Choice { .. } => Self::Choice,
            QuestionKind::Scale { .. } => Self::Scale,
        }
    }
}

/// Why an edit cannot be made. Questions and options are numbered from 1, as the editor and
/// `kalamu-cli questions show` number them.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum QuestionEditError {
    #[error("there is no question {question}: the set has {count}")]
    NoQuestion { question: u32, count: usize },
    #[error("question {question} has no option or level {option}: it has {count}")]
    NoOption {
        question: u32,
        option: u32,
        count: usize,
    },
    #[error("question {0} is a yes or no question, which has no options or levels")]
    NoOptions(u32),
    #[error("question {0} has as many options or levels as a question can")]
    Full(u32),
}

/// What keeps a set from being saved, placed: the question and the option or level it
/// concerns, so the editor shows the sentence beside them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct QuestionProblem {
    /// What is wrong, for the interface's own sentence.
    pub reason: ProblemReason,
    /// The question it concerns, from 0; none for the set as a whole.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub question: Option<u32>,
    /// The option or level it concerns, from 0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub option: Option<u32>,
    /// The sentence in English, as `core` and the command line say it: what the interface
    /// shows when its catalog has no sentence for `reason`.
    pub sentence: String,
}

/// What can keep a question set from being saved, one per sentence of `core`'s
/// [`DecisionError`] that a set can fail, and the name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ProblemReason {
    Unnamed,
    NoQuestion,
    BadKey,
    DuplicateKey,
    NoInstructions,
    OptionCount,
    BadOption,
    DuplicateOption,
    LevelCount,
    EmptyLevel,
    /// Anything else `core` says: its sentence stands.
    Other,
}

/// A question set after an edit: the set, the keys saving it would give (those already given
/// kept, the others made from the text), and what keeps it from being saved, if anything.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EditedQuestions {
    pub saved: SavedQuestions,
    pub keys: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub problem: Option<QuestionProblem>,
    /// What each question held in the kinds of answer it had before its present one, for the
    /// editor to hand back with the next edit. Never saved with the set.
    #[serde(default)]
    pub held: Held,
}

/// What each question of a set held in the kinds of answer it had before its present one, one
/// of a kind at most, the last left at the end.
pub type Held = Vec<Vec<QuestionKind>>;

impl SavedQuestions {
    /// The set with one edit made.
    pub fn edit(self, edit: QuestionEdit) -> Result<Self, QuestionEditError> {
        self.edit_holding(edit, &mut Held::new())
    }

    /// The set with one edit made, `held` keeping what a question loses when it is given another
    /// kind, and giving it back when the kind it had is chosen again.
    pub fn edit_holding(
        mut self,
        edit: QuestionEdit,
        held: &mut Held,
    ) -> Result<Self, QuestionEditError> {
        let questions = &mut self.set.questions;
        held.resize(questions.len(), Vec::new());
        match edit {
            QuestionEdit::Add { question } => {
                questions.push(question);
                held.push(Vec::new());
            }
            QuestionEdit::Change {
                question,
                instructions,
                key,
                kind,
            } => {
                let q = at(questions, question)?;
                if let Some(text) = instructions {
                    q.instructions = text;
                }
                if let Some(key) = key {
                    q.key = key.trim().to_string();
                }
                if let Some(kind) = kind {
                    q.kind = kind;
                }
            }
            QuestionEdit::Kind { question, kind } => {
                let q = at(questions, question)?;
                q.kind = converted(&q.kind, kind, &mut held[question as usize]);
            }
            QuestionEdit::Move { from, to } => {
                let count = questions.len();
                if to as usize >= count {
                    return Err(no_question(to, count));
                }
                let moved = at(questions, from)?.clone();
                questions.remove(from as usize);
                questions.insert(to as usize, moved);
                let kinds = held.remove(from as usize);
                held.insert(to as usize, kinds);
            }
            QuestionEdit::Remove { question } => {
                at(questions, question)?;
                questions.remove(question as usize);
                held.remove(question as usize);
            }
            QuestionEdit::AddOption { question } => match &mut at(questions, question)?.kind {
                QuestionKind::YesNo { .. } => {
                    return Err(QuestionEditError::NoOptions(question.saturating_add(1)));
                }
                QuestionKind::Choice { options } if options.len() >= MAX_OPTIONS => {
                    return Err(QuestionEditError::Full(question.saturating_add(1)));
                }
                QuestionKind::Choice { options } => options.push(ChoiceOption {
                    id: String::new(),
                    description: String::new(),
                }),
                QuestionKind::Scale { levels } if levels.len() >= MAX_LEVELS => {
                    return Err(QuestionEditError::Full(question.saturating_add(1)));
                }
                QuestionKind::Scale { levels } => levels.push(String::new()),
            },
            QuestionEdit::MoveOption { question, from, to } => {
                match &mut at(questions, question)?.kind {
                    QuestionKind::YesNo { .. } => {
                        return Err(QuestionEditError::NoOptions(question.saturating_add(1)));
                    }
                    QuestionKind::Choice { options } => moved(options, question, from, to)?,
                    QuestionKind::Scale { levels } => moved(levels, question, from, to)?,
                }
            }
            QuestionEdit::RemoveOption { question, option } => {
                match &mut at(questions, question)?.kind {
                    QuestionKind::YesNo { .. } => {
                        return Err(QuestionEditError::NoOptions(question.saturating_add(1)));
                    }
                    QuestionKind::Choice { options } => removed(options, question, option)?,
                    QuestionKind::Scale { levels } => removed(levels, question, option)?,
                }
            }
        }
        Ok(self)
    }

    /// The set with the keys saving it would give, and what keeps it from being saved.
    pub fn checked(self) -> EditedQuestions {
        let mut keyed = self.set.clone();
        tidy(&mut keyed);
        keyed.assign_keys();
        let problem = problem(&self.name, &keyed);
        EditedQuestions {
            keys: keyed.questions.into_iter().map(|q| q.key).collect(),
            saved: self,
            problem,
            held: Held::new(),
        }
    }
}

/// The set with the spaces around its texts set aside, as saving keeps it: a question's text
/// and key, a choice's options, a scale's levels; a yes or no's description left empty is none.
pub(crate) fn tidy(set: &mut QuestionSet) {
    let trim = |s: &mut String| *s = s.trim().to_string();
    for q in &mut set.questions {
        trim(&mut q.instructions);
        trim(&mut q.key);
        match &mut q.kind {
            QuestionKind::YesNo { yes, no } => {
                for said in [yes, no] {
                    *said = said
                        .take()
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty());
                }
            }
            QuestionKind::Choice { options } => {
                for o in options {
                    trim(&mut o.id);
                    trim(&mut o.description);
                }
            }
            QuestionKind::Scale { levels } => levels.iter_mut().for_each(trim),
        }
    }
}

/// What keeps a set named `name`, its keys given, from being saved: the name first, then what
/// `core` finds.
fn problem(name: &str, set: &QuestionSet) -> Option<QuestionProblem> {
    if name.trim().is_empty() {
        return Some(QuestionProblem {
            reason: ProblemReason::Unnamed,
            question: None,
            option: None,
            sentence: crate::PromptError::IncompleteQuestions.to_string(),
        });
    }
    let error = set.validate().err()?;
    let (question, option) = place(set, &error);
    Some(QuestionProblem {
        reason: reason(&error),
        question,
        option,
        sentence: error.to_string(),
    })
}

/// What the interface's catalog calls `error`.
pub fn reason(error: &DecisionError) -> ProblemReason {
    match error {
        DecisionError::NoQuestion => ProblemReason::NoQuestion,
        DecisionError::BadKey(_) => ProblemReason::BadKey,
        DecisionError::DuplicateKey(_) => ProblemReason::DuplicateKey,
        DecisionError::NoInstructions(_) => ProblemReason::NoInstructions,
        DecisionError::OptionCount { .. } => ProblemReason::OptionCount,
        DecisionError::BadOption { .. } => ProblemReason::BadOption,
        DecisionError::DuplicateOption { .. } => ProblemReason::DuplicateOption,
        DecisionError::LevelCount { .. } => ProblemReason::LevelCount,
        DecisionError::EmptyLevel(_) => ProblemReason::EmptyLevel,
        _ => ProblemReason::Other,
    }
}

/// The question and the option or level `error` concerns in `set`, whose keys are given and
/// which `core` checks in order: the first question that has the key it names (the second for
/// a key used twice), and in it the first option or level at fault.
fn place(set: &QuestionSet, error: &DecisionError) -> (Option<u32>, Option<u32>) {
    let first = |key: &str| set.questions.iter().position(|q| q.key == key);
    let index = |i: usize| u32::try_from(i).ok();
    match error {
        DecisionError::BadKey(key)
        | DecisionError::NoInstructions(key)
        | DecisionError::EmptyLevel(key)
        | DecisionError::OptionCount { key, .. }
        | DecisionError::LevelCount { key, .. } => {
            let question = first(key);
            let option = match (error, question.map(|i| &set.questions[i].kind)) {
                (DecisionError::EmptyLevel(_), Some(QuestionKind::Scale { levels })) => {
                    levels.iter().position(|l| l.trim().is_empty())
                }
                _ => None,
            };
            (question.and_then(index), option.and_then(index))
        }
        DecisionError::DuplicateKey(key) => {
            let second = set
                .questions
                .iter()
                .enumerate()
                .filter(|(_, q)| &q.key == key)
                .nth(1)
                .map(|(i, _)| i);
            (second.and_then(index), None)
        }
        DecisionError::BadOption { key } | DecisionError::DuplicateOption { key, .. } => {
            let Some(question) = first(key) else {
                return (None, None);
            };
            let QuestionKind::Choice { options } = &set.questions[question].kind else {
                return (index(question), None);
            };
            let option = match error {
                DecisionError::DuplicateOption { option, .. } => options
                    .iter()
                    .enumerate()
                    .filter(|(_, o)| &o.id == option)
                    .nth(1)
                    .map(|(i, _)| i),
                _ => options.iter().position(|o| !option_id_fits(&o.id)),
            };
            (index(question), option.and_then(index))
        }
        _ => (None, None),
    }
}

/// Whether an option's id is one `core` takes, as [`QuestionSet::validate`] checks it: only to
/// say which option a [`DecisionError::BadOption`] is about.
fn option_id_fits(id: &str) -> bool {
    let chars = id.chars().count();
    chars > 0 && chars <= MAX_OPTION_CHARS && id.trim() == id && !id.chars().any(char::is_control)
}

/// `kind` as a question of kind `to`: unchanged when it is one already; a choice's option ids
/// as a scale's levels and the other way round, as many as fit; empty ones to the fewest a kind
/// takes. A yes or no has no list: the one last written before it is taken. What `to` has no
/// place for is kept in `held`, and what `held` has of `to` comes back: what yes and no mean, an
/// option's description, the options a scale had no room for.
fn converted(kind: &QuestionKind, to: KindName, held: &mut Vec<QuestionKind>) -> QuestionKind {
    if KindName::of(kind) == to {
        return kind.clone();
    }
    let before = held.iter().find(|k| KindName::of(k) == to).cloned();
    let listed = std::iter::once(kind)
        .chain(held.iter().rev())
        .find(|k| !matches!(k, QuestionKind::YesNo { .. }))
        .cloned();
    held.retain(|k| KindName::of(k) != to && KindName::of(k) != KindName::of(kind));
    held.push(kind.clone());

    let texts: Vec<String> = match &listed {
        Some(QuestionKind::Choice { options }) => options.iter().map(|o| o.id.clone()).collect(),
        Some(QuestionKind::Scale { levels }) => levels.clone(),
        _ => Vec::new(),
    };
    match (to, before) {
        (KindName::YesNo, Some(before)) => before,
        (KindName::YesNo, None) => QuestionKind::YesNo {
            yes: None,
            no: None,
        },
        (KindName::Choice, before) => {
            let before = match before {
                Some(QuestionKind::Choice { options }) => options,
                _ => Vec::new(),
            };
            let mut options: Vec<ChoiceOption> = (0..texts.len())
                .map(|i| ChoiceOption {
                    description: described(&before, &texts, i),
                    id: texts[i].clone(),
                })
                .collect();
            if matches!(listed, Some(QuestionKind::Scale { .. })) {
                let unshown = before.into_iter().skip(MAX_LEVELS);
                options.extend(unshown.filter(|o| !texts.contains(&o.id)));
            }
            options.truncate(MAX_OPTIONS);
            options.resize(
                options.len().max(MIN_OPTIONS),
                ChoiceOption {
                    id: String::new(),
                    description: String::new(),
                },
            );
            QuestionKind::Choice { options }
        }
        (KindName::Scale, _) => {
            let mut levels = texts;
            levels.truncate(MAX_LEVELS);
            levels.resize(levels.len().max(MIN_LEVELS), String::new());
            QuestionKind::Scale { levels }
        }
    }
}

/// The description text `i` of `texts` had as one of the options `before`: that of the option
/// with this text, the one in its place first; or, for a text reworded where it stood, that of
/// the option it replaced.
fn described(before: &[ChoiceOption], texts: &[String], i: usize) -> String {
    let text = &texts[i];
    let in_place = before.get(i);
    in_place
        .filter(|o| o.id == *text)
        .or_else(|| before.iter().find(|o| o.id == *text))
        .or_else(|| in_place.filter(|o| !texts.contains(&o.id)))
        .map(|o| o.description.clone())
        .unwrap_or_default()
}

fn no_question(question: u32, count: usize) -> QuestionEditError {
    QuestionEditError::NoQuestion {
        question: question.saturating_add(1),
        count,
    }
}

fn at(questions: &mut [Question], question: u32) -> Result<&mut Question, QuestionEditError> {
    let count = questions.len();
    questions
        .get_mut(question as usize)
        .ok_or_else(|| no_question(question, count))
}

fn no_option(question: u32, option: u32, count: usize) -> QuestionEditError {
    QuestionEditError::NoOption {
        question: question.saturating_add(1),
        option: option.saturating_add(1),
        count,
    }
}

fn moved<T>(
    items: &mut Vec<T>,
    question: u32,
    from: u32,
    to: u32,
) -> Result<(), QuestionEditError> {
    let count = items.len();
    for i in [from, to] {
        if i as usize >= count {
            return Err(no_option(question, i, count));
        }
    }
    let item = items.remove(from as usize);
    items.insert(to as usize, item);
    Ok(())
}

fn removed<T>(items: &mut Vec<T>, question: u32, option: u32) -> Result<(), QuestionEditError> {
    if option as usize >= items.len() {
        return Err(no_option(question, option, items.len()));
    }
    items.remove(option as usize);
    Ok(())
}
