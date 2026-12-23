//! A sort's thresholds checked on a sample decided by hand: the files to decide, drawn from the
//! sort itself, and what the decisions given say of its thresholds. What the researcher decided
//! is given by the shell, which reads the project's documents; nothing is stored here.

use kalamu_core::SourceId;
use kalamu_core::decision::{CalibrationAsked, Measured, Suggested, ThresholdStep};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::calibrate_rule::{Decided, measure, sample_places, steps, suggest};
use super::sort_rule::threshold_range;
use super::sorted::DecisionSort;

/// The sample of a sort's files, and what it says of the thresholds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Calibration {
    /// The files to decide by hand, by name: an order that says nothing of what the model
    /// answered.
    pub files: Vec<SourceId>,
    /// How many files the sample was drawn from: those read whole, with an answer, that can be
    /// decided.
    pub drawn_from: u32,
    /// The files decided so far at the sort's own thresholds.
    pub measured: Measured,
    /// Each threshold used alone, from the lowest to the highest.
    pub steps: Vec<ThresholdStep>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub suggested: Option<Suggested>,
}

impl DecisionSort {
    /// The sample `asked` for, drawn from the files `decided` knows (`None`: a file nobody can
    /// decide, as no project's document; `Some(None)`: not decided by hand yet; otherwise
    /// whether it was kept), and what the decisions say.
    pub fn calibrate(
        &self,
        asked: &CalibrationAsked,
        decided: impl Fn(SourceId) -> Option<Option<bool>>,
    ) -> Calibration {
        let from: Vec<_> = self
            .files
            .iter()
            .filter(|f| f.complete)
            .filter_map(|f| Some((f, f.placed.value?, decided(f.source_id)?)))
            .collect();
        let mut sample: Vec<_> = sample_places(from.len(), asked.size as usize)
            .into_iter()
            .map(|place| from[place])
            .collect();
        let given: Vec<Decided> = sample
            .iter()
            .filter_map(|(_, value, keep)| {
                Some(Decided {
                    value: *value,
                    keep: (*keep)?,
                })
            })
            .collect();
        sample.sort_by(|(a, ..), (b, ..)| {
            (&a.file_name, a.source_id.to_string()).cmp(&(&b.file_name, b.source_id.to_string()))
        });
        let range = threshold_range(&self.question);
        Calibration {
            files: sample.iter().map(|(f, ..)| f.source_id).collect(),
            drawn_from: from.len() as u32,
            measured: measure(&given, sample.len(), self.keep_at, self.set_aside_below),
            steps: steps(&given, range),
            suggested: suggest(&given, sample.len(), range, asked.most_wrong),
        }
    }
}
