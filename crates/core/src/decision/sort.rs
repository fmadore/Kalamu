//! What a quick decision's files are sorted by at thresholds, one question or several together,
//! and where each falls: kept, set aside, or left to check by hand. The values the engine, the
//! projects, both shells and the interface share; the rule that places a file is the engine's
//! (`decisions/sort_rule.rs`).

use serde::{Deserialize, Serialize};
use thiserror::Error;
use ts_rs::TS;

/// The answer a yes or no is measured by unless told [`NO`].
pub const YES: &str = "yes";
/// A yes or no measured by its no: what it says yes to is what sets a file aside.
pub const NO: &str = "no";

/// What the files are sorted by.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SortAsked {
    /// At least one, the same answer of a question asked once only.
    pub criteria: Vec<Criterion>,
    /// What several say together; nothing with one.
    #[serde(default)]
    pub together: Together,
}

impl From<Criterion> for SortAsked {
    /// Sorted by one question alone.
    fn from(criterion: Criterion) -> Self {
        Self {
            criteria: vec![criterion],
            together: Together::default(),
        }
    }
}

/// What several questions say of a file together.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Together {
    /// Kept when every question keeps it, set aside as soon as one sets it aside.
    #[default]
    Every,
    /// Kept as soon as one question keeps it, set aside when every one sets it aside.
    Any,
}

/// A question the files are sorted by, and where.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Criterion {
    /// The question's key.
    pub question: String,
    /// The answer whose probability is measured: one of a choice's options; of a yes or no,
    /// [`YES`] when none is named, or [`NO`]. None for a scale.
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

/// Why a file is to check, from the least to the most serious: the one said when several
/// questions each have their own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum WhyCheck {
    /// Between the two thresholds.
    Uncertain,
    /// Some of its pieces were not read, and what was read does not decide it.
    Unread,
    /// No piece answered the question: refused, failed or not read yet.
    NoAnswer,
}

/// Where one question puts a file, and the value it was measured by.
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
    #[error("Say which question to sort by")]
    NoQuestion,
    #[error("The questions have no key {0:?}")]
    NoSuchQuestion(String),
    #[error("The question {0:?} is a choice: say which of its options to sort by")]
    OptionNeeded(String),
    #[error("The question {key:?} has no option {option:?}")]
    NoSuchOption { key: String, option: String },
    #[error("The question {0:?} is a scale: it is sorted by its mean level, not by an answer")]
    NoOptionHere(String),
    #[error("The question {0:?} is named twice for the same answer")]
    Twice(String),
    #[error("A threshold of the question {0:?} must be a number")]
    NotANumber(String),
    #[error("The thresholds of the question {key:?} must be between {low} and {high}")]
    OutOfRange { key: String, low: f64, high: f64 },
    #[error(
        "The question {key:?}'s threshold for setting aside ({set_aside_below}) is above the one \
         for keeping ({keep_at}): it must be at or below it"
    )]
    Crossed {
        key: String,
        set_aside_below: f64,
        keep_at: f64,
    },
}
