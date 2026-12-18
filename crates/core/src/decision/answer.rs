//! A decision model's answer to one question, kept as its probabilities alone, and what is
//! derived from them when read.
//!
//! Providers also send a `confidence`, and some a `score`, but they do not mean the same thing:
//! Google gives a confidence for a yes or no and llama.cpp and Ollama none; a choice's
//! confidence is the winning probability at Google and an entropy measure at the other two; a
//! scale's score is the mean at Google and the median by default on llama.cpp's newer builds.
//! Kalamu keeps none of them. It stores the probabilities and computes the rest itself, the same
//! way for every provider, so two providers' answers can be compared and a threshold means one
//! thing.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{DecisionError, Question, QuestionKind};

/// The answer to the question of `key`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Decision {
    pub key: String,
    pub answer: Probabilities,
}

/// What a model answered, as probabilities between 0 and 1: the only part of an answer stored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum Probabilities {
    /// The probability of yes.
    YesNo { yes: f64 },
    /// A probability for each option, by its id.
    Choice { options: BTreeMap<String, f64> },
    /// A probability for each level, in the question's order, the lowest first.
    Scale { levels: Vec<f64> },
}

/// What an answer says, derived from its probabilities and never stored.
#[derive(Debug, Clone, PartialEq)]
pub enum Answer {
    /// Yes when its probability is at least one half.
    YesNo(bool),
    /// The most probable option; of several equally probable, the first the question lists.
    Choice(String),
    /// The most probable level, numbered from 1 (the lowest first; of several equally
    /// probable, the lowest), and the mean of the levels' numbers weighted by their
    /// probabilities.
    Scale { level: usize, mean: f64 },
}

impl Probabilities {
    /// Whether this answers `question`: of its kind, a probability for exactly its options or
    /// its number of levels, each finite and between 0 and 1.
    pub fn fits(&self, question: &Question) -> Result<(), DecisionError> {
        let key = || question.key.clone();
        let valid = |p: f64| p.is_finite() && (0.0..=1.0).contains(&p);
        match (self, &question.kind) {
            (Self::YesNo { yes }, QuestionKind::YesNo { .. }) => {
                if !valid(*yes) {
                    return Err(DecisionError::BadProbability(key()));
                }
            }
            (Self::Choice { options }, QuestionKind::Choice { options: asked }) => {
                if options.len() != asked.len()
                    || asked.iter().any(|o| !options.contains_key(&o.id))
                {
                    return Err(DecisionError::WrongOptions(key()));
                }
                if options.values().any(|p| !valid(*p)) || options.values().all(|p| *p == 0.0) {
                    return Err(DecisionError::BadProbability(key()));
                }
            }
            (Self::Scale { levels }, QuestionKind::Scale { levels: asked }) => {
                if levels.len() != asked.len() {
                    return Err(DecisionError::WrongLevels {
                        key: key(),
                        expected: asked.len(),
                        got: levels.len(),
                    });
                }
                if levels.iter().any(|p| !valid(*p)) || levels.iter().all(|p| *p == 0.0) {
                    return Err(DecisionError::BadProbability(key()));
                }
            }
            _ => return Err(DecisionError::WrongKind(key())),
        }
        Ok(())
    }

    /// What the answer says to `question`. `None` when it does not fit it
    /// ([`Probabilities::fits`]).
    pub fn answer(&self, question: &Question) -> Option<Answer> {
        self.fits(question).ok()?;
        Some(match (self, &question.kind) {
            (Self::YesNo { yes }, _) => Answer::YesNo(*yes >= 0.5),
            (Self::Choice { options }, QuestionKind::Choice { options: asked }) => {
                let mut best: Option<(&str, f64)> = None;
                for option in asked {
                    let p = options.get(&option.id).copied().unwrap_or_default();
                    if best.is_none_or(|(_, b)| p > b) {
                        best = Some((&option.id, p));
                    }
                }
                Answer::Choice(best.map(|(id, _)| id.to_string()).unwrap_or_default())
            }
            (Self::Scale { levels }, _) => Answer::Scale {
                level: most_probable(levels) + 1,
                mean: scale_mean(levels),
            },
            _ => return None,
        })
    }

    /// How sure the answer is, computed by Kalamu the same way for every provider: for a yes or
    /// no the larger of the two probabilities, `max(p, 1 - p)`; for a choice or a scale the
    /// winning probability. Never a provider's own `confidence`, which differs between them.
    pub fn confidence(&self) -> f64 {
        match self {
            Self::YesNo { yes } => yes.max(1.0 - yes),
            Self::Choice { options } => options.values().copied().fold(0.0, f64::max),
            Self::Scale { levels } => levels.iter().copied().fold(0.0, f64::max),
        }
    }
}

/// The index of the most probable level, the lowest of several equal.
fn most_probable(levels: &[f64]) -> usize {
    let mut best = 0;
    for (i, p) in levels.iter().enumerate() {
        if *p > levels[best] {
            best = i;
        }
    }
    best
}

/// The levels' numbers, from 1, weighted by their probabilities, divided by their sum so that
/// probabilities that do not add up to exactly 1 still give a level within the scale. 0 when
/// every probability is 0.
fn scale_mean(levels: &[f64]) -> f64 {
    let total: f64 = levels.iter().sum();
    if total <= 0.0 {
        return 0.0;
    }
    levels
        .iter()
        .enumerate()
        .map(|(i, p)| (i + 1) as f64 * p)
        .sum::<f64>()
        / total
}
