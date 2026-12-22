//! A quick decision's answers as they are shown and printed: for each file, each question's
//! answer combined from its pieces ([`super::source_answer`], the reading the exported table uses),
//! and each piece's own answers beside it. Every number a screen or the command line shows is
//! in them, computed by the engine (`decisions/read_rule.rs`); they only format it.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::Probabilities;
use crate::{FailureReason, PieceRef};

/// What the answer to one question says, read from its probabilities.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum Said {
    /// Yes when its probability is at least one half; `yes` is that probability, `sure` the
    /// larger of yes and no.
    YesNo { answer: bool, yes: f64, sure: f64 },
    /// The most probable option and its probability, and every option's, in the question's
    /// order.
    Choice {
        option: String,
        probability: f64,
        options: Vec<OptionLikely>,
    },
    /// The most probable level (from 1, the lowest first), its description and probability, the
    /// mean of the levels weighted by their probabilities, and every level's probability.
    Scale {
        level: u32,
        description: String,
        probability: f64,
        mean: f64,
        levels: Vec<f64>,
    },
}

/// An option of a choice and how probable it is.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OptionLikely {
    pub option: String,
    pub probability: f64,
}

/// One question's answer for a file or one of its pieces.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct QuestionRead {
    pub key: String,
    /// `None` when no piece answered it.
    pub said: Option<Said>,
    /// For a file's yes or no, the piece it is: the one most likely to say yes, which is not a
    /// probability for the whole file. `None` for a piece's own answer, a choice or a scale.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub piece: Option<PieceRef>,
}

/// Where a piece stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum PieceStanding {
    /// Answered.
    Read,
    /// Not read yet.
    Waiting,
    /// Failed after its retries.
    Failed,
    /// The provider refused to read it (Google's filters blocked the page): no setting changes
    /// that.
    Blocked,
}

/// One piece of a file (a page, a picture, a text) and its own answers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PieceRead {
    /// Its place among the file's pieces, from 0.
    pub index: u32,
    pub piece: PieceRef,
    pub standing: PieceStanding,
    /// Why it failed or was refused, in English, and its reason for the interface to word.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub error: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub reason: Option<FailureReason>,
    /// One per question, in the set's order; empty for a piece not read.
    pub answers: Vec<QuestionRead>,
}

/// A file's answers: one per question, combined from its pieces read, and its pieces.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SourceRead {
    pub answers: Vec<QuestionRead>,
    pub pieces: Vec<PieceRead>,
}

impl Said {
    /// The probabilities it was read from.
    pub fn probabilities(&self) -> Probabilities {
        match self {
            Self::YesNo { yes, .. } => Probabilities::YesNo { yes: *yes },
            Self::Choice { options, .. } => Probabilities::Choice {
                options: options
                    .iter()
                    .map(|o| (o.option.clone(), o.probability))
                    .collect(),
            },
            Self::Scale { levels, .. } => Probabilities::Scale {
                levels: levels.clone(),
            },
        }
    }

    /// The answer in a few English words, as the command line prints it: `yes (yes 0.93)`,
    /// `letter (0.81)`, `Hard to read (0.64; mean level 2.10 of 3)`. A yes or no names the piece
    /// it is when `at` says where (`, page 3`).
    pub fn words(&self, at: &str) -> String {
        match self {
            Self::YesNo { answer, yes, .. } => {
                format!("{} (yes {yes:.2}{at})", if *answer { "yes" } else { "no" })
            }
            Self::Choice {
                option,
                probability,
                ..
            } => format!("{option} ({probability:.2})"),
            Self::Scale {
                description,
                probability,
                mean,
                levels,
                ..
            } => format!(
                "{description} ({probability:.2}; mean level {mean:.2} of {})",
                levels.len()
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_name_the_page_of_a_yes_or_no() {
        let said = Said::YesNo {
            answer: true,
            yes: 0.93,
            sure: 0.93,
        };
        assert_eq!(said.words(", page 3"), "yes (yes 0.93, page 3)");
        assert_eq!(said.probabilities(), Probabilities::YesNo { yes: 0.93 });
    }
}
