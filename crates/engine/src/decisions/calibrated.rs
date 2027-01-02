//! A sort's thresholds checked on a sample decided by hand: the files to decide, drawn from the
//! sort itself, and what the decisions given say of its thresholds. What the researcher decided
//! is given by the shell, which reads the project's documents; nothing is stored here.

use kalamu_core::SourceId;
use kalamu_core::decision::{
    CalibrationAsked, Group, Measured, Suggested, ThresholdStep, Together,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::calibrate_multi::{MultiDecided, suggest_together};
use super::calibrate_rule::{Decided, measure, sample_places, steps};
use super::sort_rule::threshold_range;
use super::sorted::{DecisionSort, SortedFile};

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
    /// questions: a file is decided for what they ask together, which one of them cannot tell.
    pub steps: Vec<ThresholdStep>,
    /// The thresholds suggested: one pair for a sort by one question, or one pair per criterion
    /// when several questions sort together.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub suggested: Option<Suggested>,
}

impl DecisionSort {
    /// What a sample is drawn along when several questions sort: the answer that counts, as a
    /// share of what its question can say, the lowest of them when every one must keep the file
    /// and the highest when one is enough. The thresholds have no part in it, unlike in the
    /// files' own order: moving one would otherwise draw other files than those decided.
    fn drawn_along(&self, file: &SortedFile) -> f64 {
        let shares = self
            .criteria
            .iter()
            .zip(&file.by)
            .filter_map(|(by, placed)| {
                let (low, high) = threshold_range(&by.question);
                Some((placed.value? - low) / (high - low).max(f64::EPSILON))
            });
        match self.together {
            Together::Every => shares.min_by(f64::total_cmp),
            Together::Any => shares.max_by(f64::total_cmp),
        }
        .unwrap_or_default()
    }

    /// The sample `asked` for, drawn from the files `decided` knows (`None`: a file nobody can
    /// decide, as no project's document; `Some(None)`: not decided by hand yet; otherwise
    /// whether it was kept), and what the decisions say.
    pub fn calibrate(
        &self,
        asked: &CalibrationAsked,
        decided: impl Fn(SourceId) -> Option<Option<bool>>,
    ) -> Calibration {
        let mut from: Vec<_> = self
            .files
            .iter()
            .filter(|f| f.complete && f.by.iter().all(|placed| placed.value.is_some()))
            .filter_map(|f| Some((f, decided(f.source_id)?)))
            .collect();
        // By one question, the files are in the order of its values already.
        if self.criteria.len() > 1 {
            from.sort_by(|(a, _), (b, _)| {
                let by_answer = self.drawn_along(b).total_cmp(&self.drawn_along(a));
                by_answer.then(a.source_id.cmp(&b.source_id))
            });
        }
        let mut sample: Vec<_> = sample_places(from.len(), asked.size as usize)
            .into_iter()
            .map(|place| from[place])
            .collect();
        let placed: Vec<(Group, bool)> = sample
            .iter()
            .filter_map(|(f, keep)| Some((f.group, (*keep)?)))
            .collect();
        // By one question, each threshold can be shown in the step table; suggested thresholds
        // are computed for one question or several together.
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
        let ranges: Vec<(f64, f64)> = self
            .criteria
            .iter()
            .map(|c| threshold_range(&c.question))
            .collect();
        let multi: Vec<MultiDecided> = sample
            .iter()
            .filter_map(|(f, keep)| {
                let keep = (*keep)?;
                let values: Option<Vec<f64>> = f.by.iter().map(|p| p.value).collect();
                Some(MultiDecided {
                    values: values?,
                    keep,
                })
            })
            .collect();
        let suggested = suggest_together(
            &multi,
            sample.len(),
            &ranges,
            self.together,
            asked.most_wrong,
        );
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
            suggested,
        }
    }
}

#[cfg(test)]
mod tests {
    use kalamu_core::decision::{Criterion, Question, QuestionKind, Said, SortAsked};
    use kalamu_core::{InputKind, JobId, SetupId};

    use super::super::sort_rule::{FileGiven, sort_files};
    use super::super::sorted::SortedBy;
    use super::*;

    /// Files answered two yes or no questions with these probabilities of yes, sorted at
    /// `thresholds` (set aside below, keep at) as the engine sorts them.
    fn sorted(
        answers: &[(SourceId, [f64; 2])],
        thresholds: [(f64, f64); 2],
        together: Together,
    ) -> DecisionSort {
        let questions = ["in_five_countries", "pilgrimage"].map(|key| Question {
            key: key.into(),
            instructions: String::new(),
            kind: QuestionKind::YesNo {
                yes: None,
                no: None,
            },
        });
        let asked = SortAsked {
            criteria: questions
                .iter()
                .zip(thresholds)
                .map(|(question, (set_aside_below, keep_at))| Criterion {
                    question: question.key.clone(),
                    option: None,
                    keep_at,
                    set_aside_below,
                })
                .collect(),
            together,
        };
        let said: Vec<[Said; 2]> = answers
            .iter()
            .map(|(_, yes)| {
                yes.map(|yes| Said::YesNo {
                    answer: yes >= 0.5,
                    yes,
                    sure: yes.max(1.0 - yes),
                })
            })
            .collect();
        let given: Vec<FileGiven<'_>> = said
            .iter()
            .map(|said| FileGiven {
                said: said.iter().map(Some).collect(),
                complete: true,
            })
            .collect();
        let sorted = sort_files(&questions, &asked, &given).unwrap_or_else(|e| panic!("{e}"));
        let mut files: Vec<_> = sorted.files.into_iter().zip(answers).collect();
        files.sort_by(|(a, _), (b, _)| a.before(b));
        DecisionSort {
            job_id: JobId::new(),
            setup_id: SetupId::new(),
            criteria: questions
                .into_iter()
                .zip(&asked.criteria)
                .zip(sorted.by)
                .map(|((question, criterion), counts)| SortedBy {
                    question,
                    option: None,
                    keep_at: criterion.keep_at,
                    set_aside_below: criterion.set_aside_below,
                    counts,
                })
                .collect(),
            together,
            files: files
                .into_iter()
                .map(|(file, (source_id, _))| SortedFile {
                    source_id: *source_id,
                    file_name: source_id.to_string(),
                    path: String::new(),
                    kind: InputKind::Text,
                    group: file.group,
                    why: file.why,
                    by: file.by,
                    complete: true,
                    piece: 0,
                })
                .collect(),
            counts: sorted.counts,
            models: Vec::new(),
            question_set: String::new(),
        }
    }

    /// The researcher decides fifty files, then moves the thresholds to see what they get right:
    /// of the same fifty, whichever question's threshold moves.
    #[test]
    fn a_threshold_of_several_questions_moved_draws_the_same_files() {
        let answers: Vec<(SourceId, [f64; 2])> = (0..1_000)
            .map(|i| {
                // Two values that have nothing to do with each other, a few of them equal.
                let first = f64::from(i * 7_919 % 401) / 400.0;
                let second = f64::from(i * 6_007 % 211) / 210.0;
                (SourceId::new(), [first, second])
            })
            .collect();
        let asked = CalibrationAsked {
            size: 50,
            most_wrong: 0.05,
        };
        for together in [Together::Every, Together::Any] {
            let at = |thresholds| {
                let sort = sorted(&answers, thresholds, together);
                sort.calibrate(&asked, |_| Some(None))
            };
            let start = at([(0.3, 0.7), (0.3, 0.7)]);
            assert_eq!((start.files.len(), start.drawn_from), (50, 1_000));
            for moved in [
                [(0.3, 0.71), (0.3, 0.7)],
                [(0.3, 0.7), (0.3, 0.9)],
                [(0.05, 0.7), (0.3, 0.7)],
                [(0.6, 0.6), (0.2, 0.95)],
            ] {
                assert_eq!(at(moved).files, start.files, "{together:?} {moved:?}");
            }
        }
    }

    /// The sample holds the lowest answers, the highest and what is between, of whichever
    /// question counts: both when every one must keep a file, either when one is enough.
    #[test]
    fn a_sample_of_several_questions_goes_from_the_lowest_answer_to_the_highest() {
        // The second question says the reverse of the first.
        let answers: Vec<(SourceId, [f64; 2])> = (0..=100)
            .map(|i| {
                let p = f64::from(i) / 100.0;
                (SourceId::new(), [p, 1.0 - p])
            })
            .collect();
        let asked = CalibrationAsked {
            size: 10,
            most_wrong: 0.05,
        };
        let counted = |together, of: fn(f64, f64) -> f64| {
            let sort = sorted(&answers, [(0.3, 0.7), (0.3, 0.7)], together);
            let sample = sort.calibrate(&asked, |_| Some(None)).files;
            let mut values: Vec<f64> = answers
                .iter()
                .filter(|(id, _)| sample.contains(id))
                .map(|(_, [a, b])| of(*a, *b))
                .collect();
            values.sort_by(f64::total_cmp);
            (values[0], values[9])
        };
        let (low, high) = counted(Together::Every, f64::min);
        assert!(low <= 0.05 && high >= 0.45, "{low} to {high}");
        let (low, high) = counted(Together::Any, f64::max);
        assert!(low <= 0.55 && high >= 0.95, "{low} to {high}");
    }
}
