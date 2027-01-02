//! A quick decision's thresholds checked on a sample the researcher decided by hand: how many of
//! those files each threshold gets right, and the thresholds that would leave the fewest to
//! check. The values the engine, the projects, both shells and the interface share; the rules
//! that make them are the engine's (`decisions/calibrate_rule.rs`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// The files a sample takes when the researcher names no number.
pub const SAMPLE_SIZE: u32 = 50;
/// The share of wrong files, on each side, the suggested thresholds accept when none is named.
pub const MOST_WRONG: f64 = 0.05;

/// What a calibration asks: how many files to decide by hand, and how many wrong ones the
/// thresholds suggested may leave.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalibrationAsked {
    pub size: u32,
    /// A share from 0 to 1, of the files kept and of the files set aside alike.
    pub most_wrong: f64,
}

impl Default for CalibrationAsked {
    fn default() -> Self {
        Self {
            size: SAMPLE_SIZE,
            most_wrong: MOST_WRONG,
        }
    }
}

/// The sample's files on one side of a threshold, against what the researcher decided.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Judged {
    pub right: u32,
    pub wrong: u32,
    /// The share of wrong files there may be among all the job's files on this side, at most,
    /// at 95 % confidence; none when the sample has no file there.
    pub wrong_at_most: Option<f64>,
}

/// A sample's decided files at a pair of thresholds.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Measured {
    /// Files of the sample decided by hand, and the sample's size.
    pub decided: u32,
    pub sampled: u32,
    /// At or above the upper threshold: right when the researcher kept them.
    pub kept: Judged,
    /// Below the lower threshold: right when the researcher set them aside.
    pub set_aside: Judged,
    /// Between the two, left to check.
    pub check: u32,
}

/// One threshold used alone: the sample's files at or above it, and below it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ThresholdStep {
    pub at: f64,
    pub above: Judged,
    pub below: Judged,
}

/// Suggested thresholds for one criterion in the sort's order.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SuggestedThreshold {
    pub keep_at: f64,
    pub set_aside_below: f64,
}

/// The thresholds that leave the fewest of the sample's files to check without more wrong ones
/// than accepted: one pair for a sort by one question, or one pair per criterion in the sort's
/// order when several questions sort together.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Suggested {
    /// The first (or only) criterion's upper threshold; kept for one-question callers.
    pub keep_at: f64,
    /// The first (or only) criterion's lower threshold; kept for one-question callers.
    pub set_aside_below: f64,
    /// One suggested pair per criterion, in the sort's order.
    #[serde(default)]
    pub criteria: Vec<SuggestedThreshold>,
    pub measured: Measured,
}
