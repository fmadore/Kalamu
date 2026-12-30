//! A sort's thresholds checked on a sample decided by hand: the files to decide, drawn from the
//! sort itself, and what the decisions given say of its thresholds. What the researcher decided
//! is given by the shell, which reads the project's documents; nothing is stored here.

use kalamu_core::SourceId;
use kalamu_core::decision::{CalibrationAsked, Group, Measured, Suggested, ThresholdStep};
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
    /// The files decided so far at the sort's own thresholds, all its questions together.
    pub measured: Measured,
    /// Each threshold used alone, from the lowest to the highest; none for a sort by several
    /// questions, whose thresholds are looked for one question at a time.
    pub steps: Vec<ThresholdStep>,
    /// The two thresholds suggested, for a sort by one question.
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
            .filter(|f| f.complete && f.by.iter().all(|placed| placed.value.is_some()))
            .filter_map(|f| Some((f, decided(f.source_id)?)))
            .collect();
        let mut sample: Vec<_> = sample_places(from.len(), asked.size as usize)
            .into_iter()
            .map(|place| from[place])
            .collect();
        let placed: Vec<(Group, bool)> = sample
            .iter()
            .filter_map(|(f, keep)| Some((f.group, (*keep)?)))
            .collect();
        // By one question, each threshold can be tried.
        let one = match self.criteria.as_slice() {
            [one] => {
                let given: Vec<Decided> = sample
                    .iter()
                    .filter_map(|(f, keep)| {
                        Some(Decided {
                            value: f.by.first()?.value?,
                            keep: (*keep)?,
                        })
                    })
                    .collect();
                Some((given, threshold_range(&one.question)))
            }
            _ => None,
        };
        sample.sort_by(|(a, _), (b, _)| {
            (&a.file_name, a.source_id.to_string()).cmp(&(&b.file_name, b.source_id.to_string()))
        });
        Calibration {
            files: sample.iter().map(|(f, _)| f.source_id).collect(),
            drawn_from: from.len() as u32,
            measured: measure(&placed, sample.len()),
            steps: one
                .as_ref()
                .map(|(given, range)| steps(given, *range))
                .unwrap_or_default(),
            suggested: one
                .and_then(|(given, range)| suggest(&given, sample.len(), range, asked.most_wrong)),
        }
    }
}
