//! What a quick decision's files are sorted by at a threshold, and where each falls: kept, set
//! aside, or left to check by hand. The values the engine, the projects, both shells and the
//! interface share; the rule that places a file is the engine's (`decisions/sort_rule.rs`).

use serde::{Deserialize, Serialize};
use thiserror::Error;
use ts_rs::TS;

/// What the files are sorted by, and where.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SortAsked {
    /// The question's key.
    pub question: String,
    /// For a choice, the option whose probability is measured; none for another question.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub option: Option<String>,
    /// Kept at or above this: a probability from 0 to 1, or for a scale a level.
    pub keep_at: f64,
    /// Set aside below this; between the two, a file is to check by hand. Equal to `keep_at`,
    /// there is nothing to check.
    pub set_aside_below: f64,
}

/// Where a file falls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Group {
    Kept,
    /// To check by hand.
    Check,
    SetAside,
}

impl Group {
    /// As the command line names it (`--list kept|check|set-aside`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Kept => "kept",
            Self::Check => "check",
            Self::SetAside => "set-aside",
        }
    }
}

/// Why a file is to check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum WhyCheck {
    /// Between the two thresholds.
    Uncertain,
    /// No piece answered the question: refused, failed or not read yet.
    NoAnswer,
    /// Some of its pieces were not read, and what was read does not keep it.
    Unread,
}

/// Where one file falls, and the value it was measured by.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Placed {
    /// The probability, or a scale's mean level; none without an answer.
    pub value: Option<f64>,
    pub group: Group,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub why: Option<WhyCheck>,
}

/// How many files fall in each group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GroupCounts {
    pub kept: u32,
    pub check: u32,
    pub set_aside: u32,
}

impl GroupCounts {
    /// Counts `group` once more.
    pub fn add(&mut self, group: Group) {
        match group {
            Group::Kept => self.kept += 1,
            Group::Check => self.check += 1,
            Group::SetAside => self.set_aside += 1,
        }
    }

    /// `Kept: 812 · To check: 97 · Set aside: 3104`, as the command line says them.
    pub fn words(&self) -> String {
        format!(
            "Kept: {} · To check: {} · Set aside: {}",
            self.kept, self.check, self.set_aside
        )
    }
}

/// Why files cannot be sorted as asked: a sentence a researcher can read.
#[derive(Debug, Clone, PartialEq, Error)]
pub enum SortError {
    #[error("The questions have no key {0:?}")]
    NoSuchQuestion(String),
    #[error("The question {0:?} is a choice: say which of its options to sort by")]
    OptionNeeded(String),
    #[error("The question {key:?} has no option {option:?}")]
    NoSuchOption { key: String, option: String },
    #[error("The question {0:?} is not a choice: it has no option to sort by")]
    NoOptionHere(String),
    #[error("A threshold must be a number")]
    NotANumber,
    #[error("The thresholds must be between {low} and {high}")]
    OutOfRange { low: f64, high: f64 },
    #[error(
        "The threshold for setting aside ({set_aside_below}) is above the one for keeping \
         ({keep_at}): it must be at or below it"
    )]
    Crossed { set_aside_below: f64, keep_at: f64 },
}
