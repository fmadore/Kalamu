//! The rules of a calibration, values in and values out: which files make the sample, how many of
//! those decided by hand a threshold gets right, and the thresholds suggested.
//!
//! The sample is drawn evenly along what the files were answered, from the highest to the lowest,
//! so each file is as likely to be in it as any other: what is counted on it says what to expect
//! of all the job's files, and both ends and the middle are there. It is the same each time it is
//! drawn, at whatever thresholds, so nothing is stored.

use kalamu_core::decision::{
    Group, Judged, Measured, Suggested, SuggestedThreshold, ThresholdStep,
};

use super::sort_rule::group_at;

/// A sample's file: what it is measured by, and whether the researcher kept it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Decided {
    pub(super) value: f64,
    pub(super) keep: bool,
}

/// The places taken among `from` files in the order of their answers: `size` of them, evenly
/// spaced, or all when there are no more.
pub(super) fn sample_places(from: usize, size: usize) -> Vec<usize> {
    if size >= from {
        return (0..from).collect();
    }
    // The middle of each of `size` equal parts.
    (0..size).map(|i| (2 * i + 1) * from / (2 * size)).collect()
}

/// The upper end of Wilson's 95 % interval for `wrong` of `of`: unlike the plain share, it does
/// not promise that none is wrong because none was among a few.
fn at_most(wrong: u32, of: u32) -> Option<f64> {
    if of == 0 {
        return None;
    }
    const Z: f64 = 1.96;
    let (n, p) = (f64::from(of), f64::from(wrong) / f64::from(of));
    let z2 = Z * Z;
    let middle = p + z2 / (2.0 * n);
    let half = Z * (p * (1.0 - p) / n + z2 / (4.0 * n * n)).sqrt();
    Some(((middle + half) / (1.0 + z2 / n)).min(1.0))
}

fn judged(right: usize, wrong: usize) -> Judged {
    let (right, wrong) = (right as u32, wrong as u32);
    Judged {
        right,
        wrong,
        wrong_at_most: at_most(wrong, right + wrong),
    }
}

/// The files at or above `at`: right when kept.
fn above(files: &[Decided], at: f64) -> Judged {
    let there = || files.iter().filter(|f| f.value >= at);
    judged(
        there().filter(|f| f.keep).count(),
        there().filter(|f| !f.keep).count(),
    )
}

/// The files below `at`: right when set aside.
fn below(files: &[Decided], at: f64) -> Judged {
    let there = || files.iter().filter(|f| f.value < at);
    judged(
        there().filter(|f| !f.keep).count(),
        there().filter(|f| f.keep).count(),
    )
}

/// The sample's decided files, each where the sort put it and whether the researcher kept it.
pub(super) fn measure(files: &[(Group, bool)], sampled: usize) -> Measured {
    let count = |group, keep| files.iter().filter(|f| **f == (group, keep)).count();
    Measured {
        decided: files.len() as u32,
        sampled: sampled as u32,
        kept: judged(count(Group::Kept, true), count(Group::Kept, false)),
        set_aside: judged(count(Group::SetAside, false), count(Group::SetAside, true)),
        check: (count(Group::Check, true) + count(Group::Check, false)) as u32,
    }
}

/// [`measure`] at two thresholds of one question.
fn measure_at(files: &[Decided], sampled: usize, keep_at: f64, set_aside_below: f64) -> Measured {
    let placed: Vec<_> = files
        .iter()
        .map(|f| (group_at(f.value, keep_at, set_aside_below), f.keep))
        .collect();
    measure(&placed, sampled)
}

/// Even thresholds from `low` to `high`, `per_unit` of them for each whole number.
pub(super) fn grid(low: f64, high: f64, per_unit: u32) -> Vec<f64> {
    let per = f64::from(per_unit);
    let steps = ((high - low) * per).round() as u32;
    (0..=steps)
        .map(|i| (low * per + f64::from(i)) / per)
        .collect()
}

/// Whether the thresholds run over a scale's levels rather than probabilities.
pub(super) fn is_levels((low, _): (f64, f64)) -> bool {
    low >= 1.0
}

/// Each threshold of the range in turn, for the table of what it gets right: every 0.05 of a
/// probability, every quarter of a level.
pub(super) fn steps(files: &[Decided], range: (f64, f64)) -> Vec<ThresholdStep> {
    grid(range.0, range.1, if is_levels(range) { 4 } else { 20 })
        .into_iter()
        .map(|at| ThresholdStep {
            at,
            above: above(files, at),
            below: below(files, at),
        })
        .collect()
}

/// Whether a side holds files, and no more wrong ones than accepted.
pub(super) fn accepted(side: Judged, most_wrong: f64) -> bool {
    let of = side.right + side.wrong;
    of > 0 && f64::from(side.wrong) / f64::from(of) <= most_wrong
}

/// The pair of thresholds, on the controls' own steps, that leaves the fewest of the sample's
/// files to check while neither side has more wrong ones than `most_wrong`; the narrowest such
/// pair, and in the middle of those as narrow, so files a little above or below what the sample
/// showed fall on the likelier side. None when the sample has no file kept or none set aside, or
/// when no pair is good enough.
pub(super) fn suggest(
    files: &[Decided],
    sampled: usize,
    range: (f64, f64),
    most_wrong: f64,
) -> Option<Suggested> {
    if !files.iter().any(|f| f.keep) || files.iter().all(|f| f.keep) {
        return None;
    }
    let grid = grid(range.0, range.1, if is_levels(range) { 10 } else { 100 });
    let keeps: Vec<bool> = grid
        .iter()
        .map(|at| accepted(above(files, *at), most_wrong))
        .collect();
    let under: Vec<usize> = grid
        .iter()
        .map(|at| files.iter().filter(|f| f.value < *at).count())
        .collect();
    let mut best: Option<(usize, usize)> = None;
    let mut pairs: Vec<(usize, usize)> = Vec::new();
    for (low, at) in grid.iter().enumerate() {
        if !accepted(below(files, *at), most_wrong) {
            continue;
        }
        for high in (low..grid.len()).filter(|high| keeps[*high]) {
            let cost = (under[high] - under[low], high - low);
            if best.is_none_or(|b| cost < b) {
                best = Some(cost);
                pairs.clear();
            }
            if best == Some(cost) {
                pairs.push((low, high));
            }
        }
    }
    let (low, high) = *pairs.get(pairs.len() / 2)?;
    Some(Suggested {
        keep_at: grid[high],
        set_aside_below: grid[low],
        criteria: vec![SuggestedThreshold {
            keep_at: grid[high],
            set_aside_below: grid[low],
        }],
        measured: measure_at(files, sampled, grid[high], grid[low]),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const YES_NO: (f64, f64) = (0.0, 1.0);

    fn files(given: &[(f64, bool)]) -> Vec<Decided> {
        given
            .iter()
            .map(|(value, keep)| Decided {
                value: *value,
                keep: *keep,
            })
            .collect()
    }

    #[test]
    fn the_sample_is_even_and_the_same_each_time() {
        assert_eq!(sample_places(10, 5), vec![1, 3, 5, 7, 9]);
        assert_eq!(sample_places(3, 50), vec![0, 1, 2]);
        assert_eq!(sample_places(0, 50), Vec::<usize>::new());
        assert_eq!(sample_places(10, 0), Vec::<usize>::new());
        let large = sample_places(3_104, 50);
        assert_eq!(large.len(), 50);
        assert!(large.windows(2).all(|w| (62..=63).contains(&(w[1] - w[0]))));
        assert_eq!(large.first().copied(), Some(31));
        assert!(large.last().is_some_and(|l| *l < 3_104));
    }

    #[test]
    fn each_side_is_counted_against_the_hand() {
        let f = files(&[
            (0.95, true),
            (0.8, false),
            (0.5, true),
            (0.3, true),
            (0.29, true),
            (0.1, false),
        ]);
        let m = measure_at(&f, 8, 0.8, 0.3);
        assert_eq!((m.decided, m.sampled, m.check), (6, 8, 2));
        // A file exactly at a threshold is at or above it.
        assert_eq!((m.kept.right, m.kept.wrong), (1, 1));
        assert_eq!((m.set_aside.right, m.set_aside.wrong), (1, 1));
    }

    #[test]
    fn a_few_files_all_right_promise_little() {
        assert_eq!(at_most(0, 0), None);
        let of = |wrong, n| at_most(wrong, n).map(|v| (v * 1000.0).round() / 1000.0);
        // Wilson's published values.
        assert_eq!(of(0, 10), Some(0.278));
        assert_eq!(of(0, 50), Some(0.071));
        assert_eq!(of(5, 50), Some(0.214));
        assert_eq!(of(3, 3), Some(1.0));
    }

    #[test]
    fn a_clean_split_leaves_nothing_to_check_and_cuts_in_the_middle() {
        let f = files(&[(0.9, true), (0.7, true), (0.3, false), (0.1, false)]);
        let s = suggest(&f, 4, YES_NO, 0.0).unwrap_or_else(|| panic!("none"));
        assert_eq!((s.keep_at, s.set_aside_below), (0.51, 0.51));
        assert_eq!(s.measured.check, 0);
        assert_eq!((s.measured.kept.wrong, s.measured.set_aside.wrong), (0, 0));
    }

    #[test]
    fn files_that_overlap_are_left_to_check_unless_accepted() {
        let f = files(&[
            (0.9, true),
            (0.8, true),
            (0.6, false),
            (0.4, true),
            (0.2, false),
            (0.1, false),
        ]);
        let s = suggest(&f, 6, YES_NO, 0.0).unwrap_or_else(|| panic!("none"));
        assert_eq!((s.keep_at, s.set_aside_below), (0.61, 0.4));
        assert_eq!(s.measured.check, 2);
        let s = suggest(&f, 6, YES_NO, 0.34).unwrap_or_else(|| panic!("none"));
        assert_eq!(s.measured.check, 0);
        assert!(s.measured.kept.wrong + s.measured.set_aside.wrong >= 1);
    }

    #[test]
    fn nothing_is_suggested_from_one_side_or_from_answers_that_mislead() {
        assert_eq!(suggest(&[], 0, YES_NO, 0.05), None);
        assert_eq!(
            suggest(&files(&[(0.9, true), (0.2, true)]), 2, YES_NO, 0.05),
            None
        );
        // The model is wrong way round.
        assert_eq!(
            suggest(&files(&[(0.9, false), (0.2, true)]), 2, YES_NO, 0.05),
            None
        );
    }

    #[test]
    fn a_scale_is_stepped_in_levels() {
        let f = files(&[(2.8, true), (1.2, false)]);
        let table = steps(&f, (1.0, 3.0));
        assert_eq!(table.len(), 9);
        assert_eq!((table[0].at, table[8].at), (1.0, 3.0));
        assert_eq!(steps(&f, YES_NO).len(), 21);
        let s = suggest(&f, 2, (1.0, 3.0), 0.05).unwrap_or_else(|| panic!("none"));
        assert_eq!(s.keep_at, 2.1);
    }
}
