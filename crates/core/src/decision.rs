//! Quick decision: a fixed set of closed questions asked of each file (yes or no, one choice
//! among options, a level on a scale), answered by a decision model with probabilities rather
//! than text ([decision](../../../docs/decisions/2026-12-16-quick-decision-types.md)).
//!
//! A question set is frozen into a job's set-up ([`crate::SetupOptions::questions`]) and is part
//! of its cache keys, so a changed question is asked again. What a model answers is kept as
//! probabilities only ([`Decision`]); the winning option, a scale's mean and the confidence are
//! derived when read ([`Probabilities::answer`], [`Probabilities::confidence`]), the same way
//! whichever provider answered, and so is the answer for a whole source read in several pieces
//! ([`combine`]). This module performs no I/O. The dialects' JSON belongs to each provider,
//! except llama.cpp's System One ([`system_one`]), which Kalamu's own decision model and a
//! server of the researcher's own both speak.

use serde::{Deserialize, Serialize};
use thiserror::Error;
use ts_rs::TS;

mod answer;
mod calibrate;
mod combine;
mod keys;
mod read;
mod sample_sheet;
mod sort;
pub mod system_one;

pub use answer::{Answer, Decision, Probabilities};
pub use calibrate::{
    CalibrationAsked, Judged, MOST_WRONG, Measured, SAMPLE_SIZE, Suggested, SuggestedThreshold,
    ThresholdStep,
};
pub use combine::{Combined, SourceAnswer, Weighted, combine, source_answer, weight};
pub use keys::{is_key, key_from};
pub use read::{OptionLikely, PieceRead, PieceStanding, QuestionRead, Said, SourceRead};
pub use sample_sheet::{
    SampleAgreement, SampleDisagreement, SampleEntry, SampleSheetError, compare_sample_sheet,
    format_sample_sheet,
};
pub use sort::{
    Criterion, Group, GroupCounts, NO, Placed, SortAsked, SortError, Together, WhyCheck, YES,
};

/// The longest key, in characters.
pub const MAX_KEY_CHARS: usize = 64;
/// The fewest options a choice offers.
pub const MIN_OPTIONS: usize = 2;
/// The most options a choice offers, as every dialect takes.
pub const MAX_OPTIONS: usize = 255;
/// The longest option id, in characters.
pub const MAX_OPTION_CHARS: usize = 128;
/// The fewest levels a scale has.
pub const MIN_LEVELS: usize = 2;
/// The most levels a scale has: llama.cpp's server and Ollama take at most 10. Google's
/// Decisions API takes more; Kalamu does not, so a question set runs on every provider.
pub const MAX_LEVELS: usize = 10;

/// The questions asked of each file, in the order they are shown.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct QuestionSet {
    pub questions: Vec<Question>,
}

/// One closed question.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Question {
    /// The question's name in answers and exported data (`handwritten`): letters, digits, `-`
    /// and `_`, 1 to 64 of them, unique in its set. Never shown to the model, so renaming the
    /// question's text keeps it and earlier exports stay comparable.
    pub key: String,
    /// The question as the model reads it: `Is this page handwritten?`.
    pub instructions: String,
    pub kind: QuestionKind,
}

/// What kind of answer a question takes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum QuestionKind {
    /// Yes or no, with what each means where the question alone does not say.
    YesNo {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        yes: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        no: Option<String>,
    },
    /// One option among 2 to 255.
    Choice { options: Vec<ChoiceOption> },
    /// A level among 2 to 10, each described, the lowest first.
    Scale { levels: Vec<String> },
}

/// One option of a choice. The model reads both its id and its description.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ChoiceOption {
    /// 1 to 128 characters, unique in its question, spaces allowed inside: `typed`,
    /// `printed form`.
    pub id: String,
    /// What the option means, empty when its id says it all.
    #[serde(default)]
    pub description: String,
}

/// What a model can take in one request, as its catalogue entry says. Only the number of
/// questions so far: Google's Decisions API takes 1,000, Ollama 64.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DecisionLimits {
    pub max_questions: Option<u32>,
}

/// Why a question set, or an answer to it, cannot be used: a sentence a researcher can read.
#[derive(Debug, Clone, PartialEq, Error)]
pub enum DecisionError {
    #[error("A question set needs at least one question")]
    NoQuestion,
    #[error(
        "The key {0:?} cannot be used: a key is 1 to 64 letters, digits, '-' or '_', without \
         spaces or accents"
    )]
    BadKey(String),
    #[error("Two questions have the key {0:?}; each needs its own")]
    DuplicateKey(String),
    #[error("The question {0:?} has no text")]
    NoInstructions(String),
    #[error("The question {key:?} has {count} options; a choice needs 2 to 255")]
    OptionCount { key: String, count: usize },
    #[error(
        "An option of the question {key:?} cannot be used: an option is 1 to 128 characters, \
         without spaces at either end"
    )]
    BadOption { key: String },
    #[error("The question {key:?} offers the option {option:?} twice")]
    DuplicateOption { key: String, option: String },
    #[error("The question {key:?} has {count} levels; a scale needs 2 to 10")]
    LevelCount { key: String, count: usize },
    #[error("A level of the question {0:?} has no description")]
    EmptyLevel(String),
    #[error("This model takes at most {most} questions in one request; the set has {count}")]
    TooManyQuestions { count: usize, most: u32 },
    #[error("The answer left out the question {0:?}")]
    Unanswered(String),
    #[error("The answer holds {0:?}, which was not asked, or answers it twice")]
    NotAsked(String),
    #[error("The answer to {0:?} is not of the question's kind")]
    WrongKind(String),
    #[error("The answer to {0:?} does not give a probability for each of its options")]
    WrongOptions(String),
    #[error("The answer to {key:?} gives {got} levels; the question has {expected}")]
    WrongLevels {
        key: String,
        expected: usize,
        got: usize,
    },
    #[error("The answer to {0:?} holds a probability that is not between 0 and 1")]
    BadProbability(String),
}

impl QuestionSet {
    /// Whether the set can be asked: at least one question; keys valid and unique; every
    /// question with a text; a choice's options valid, unique and 2 to 255 of them; a scale's
    /// levels described and 2 to 10 of them. Nothing about a model: see
    /// [`QuestionSet::check_limits`].
    pub fn validate(&self) -> Result<(), DecisionError> {
        if self.questions.is_empty() {
            return Err(DecisionError::NoQuestion);
        }
        let mut keys: Vec<&str> = Vec::new();
        for question in &self.questions {
            let key = question.key.as_str();
            if !is_key(key) {
                return Err(DecisionError::BadKey(key.to_string()));
            }
            if keys.contains(&key) {
                return Err(DecisionError::DuplicateKey(key.to_string()));
            }
            keys.push(key);
            if question.instructions.trim().is_empty() {
                return Err(DecisionError::NoInstructions(key.to_string()));
            }
            question.kind.validate(key)?;
        }
        Ok(())
    }

    /// Whether the set fits what one request to a model takes, as its catalogue entry says.
    pub fn check_limits(&self, limits: DecisionLimits) -> Result<(), DecisionError> {
        match limits.max_questions {
            Some(most) if self.questions.len() > most as usize => {
                Err(DecisionError::TooManyQuestions {
                    count: self.questions.len(),
                    most,
                })
            }
            _ => Ok(()),
        }
    }

    /// The question of this key.
    pub fn question(&self, key: &str) -> Option<&Question> {
        self.questions.iter().find(|q| q.key == key)
    }

    /// Gives a key to every question that has none, made from its text ([`key_from`]) and
    /// unique in the set; keys already given are kept.
    pub fn assign_keys(&mut self) {
        let mut taken: Vec<String> = self
            .questions
            .iter()
            .filter(|q| !q.key.is_empty())
            .map(|q| q.key.clone())
            .collect();
        for question in &mut self.questions {
            if question.key.is_empty() {
                question.key = key_from(&question.instructions, &taken);
                taken.push(question.key.clone());
            }
        }
    }

    /// Whether `decisions` answer this set: each question once, in its kind, with
    /// probabilities between 0 and 1 ([`Probabilities::fits`]), and nothing else. A provider's
    /// answer that fails is an error for its piece, never a stored result.
    pub fn check_answers(&self, decisions: &[Decision]) -> Result<(), DecisionError> {
        for (i, decision) in decisions.iter().enumerate() {
            if self.question(&decision.key).is_none()
                || decisions[..i].iter().any(|d| d.key == decision.key)
            {
                return Err(DecisionError::NotAsked(decision.key.clone()));
            }
        }
        for question in &self.questions {
            let decision = decisions
                .iter()
                .find(|d| d.key == question.key)
                .ok_or_else(|| DecisionError::Unanswered(question.key.clone()))?;
            decision.answer.fits(question)?;
        }
        Ok(())
    }
}

impl QuestionKind {
    fn validate(&self, key: &str) -> Result<(), DecisionError> {
        match self {
            Self::YesNo { .. } => Ok(()),
            Self::Choice { options } => {
                if !(MIN_OPTIONS..=MAX_OPTIONS).contains(&options.len()) {
                    return Err(DecisionError::OptionCount {
                        key: key.to_string(),
                        count: options.len(),
                    });
                }
                for (i, option) in options.iter().enumerate() {
                    let id = option.id.as_str();
                    let chars = id.chars().count();
                    if chars == 0
                        || chars > MAX_OPTION_CHARS
                        || id.trim() != id
                        || id.chars().any(char::is_control)
                    {
                        return Err(DecisionError::BadOption {
                            key: key.to_string(),
                        });
                    }
                    if options[..i].iter().any(|o| o.id == id) {
                        return Err(DecisionError::DuplicateOption {
                            key: key.to_string(),
                            option: id.to_string(),
                        });
                    }
                }
                Ok(())
            }
            Self::Scale { levels } => {
                if !(MIN_LEVELS..=MAX_LEVELS).contains(&levels.len()) {
                    return Err(DecisionError::LevelCount {
                        key: key.to_string(),
                        count: levels.len(),
                    });
                }
                if levels.iter().any(|l| l.trim().is_empty()) {
                    return Err(DecisionError::EmptyLevel(key.to_string()));
                }
                Ok(())
            }
        }
    }
}

#[cfg(test)]
mod tests;
