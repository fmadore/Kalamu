//! Suggested thresholds for several questions sorted together (`Together::Every` or
//! `Together::Any`): each criterion gets its own `(keep_at, set_aside_below)` pair on its own
//! control grid (`0.01` for probabilities, `0.1` for scale levels), leaving the fewest sample
//! files to check while neither side exceeds `most_wrong`.
//!
//! Because `set_aside_below <= keep_at` on every criterion, the Kept set depends only on the
//! upper thresholds `u` and the Set-aside set depends only on the lower thresholds `l`, and the
//! two are always disjoint. Compressing each criterion's grid into sample-equivalence cells lets
//! a multi-dimensional suffix/prefix sum plus prefix maximum solve all 2-question sorts and
//! nearly all 3-question sorts globally in a few milliseconds; larger combinations fall back to
//! deterministic coordinate sweeps over the same cells.

use kalamu_core::decision::{Group, Measured, Suggested, SuggestedThreshold, Together};

use super::calibrate_rule::{Decided, accepted, grid, is_levels, measure, suggest};
use super::sort_rule::group_at;

/// Maximum DP table size before switching to deterministic coordinate sweeps (~2 MB of counts).
const EXACT_STATE_LIMIT: usize = 250_000;

/// A sample file with one value per criterion and the researcher's hand decision.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct MultiDecided {
    pub(super) values: Vec<f64>,
    pub(super) keep: bool,
}

/// A contiguous slice `lo..=hi` of a criterion's grid whose points classify every sample file
/// identically.
#[derive(Debug, Clone, Copy)]
struct Cell {
    lo: usize,
    hi: usize,
}

struct CriterionGrid {
    points: Vec<f64>,
    cells: Vec<Cell>,
    span: f64,
}

impl CriterionGrid {
    fn new(range: (f64, f64), values: impl Iterator<Item = f64>) -> (Self, Vec<Option<usize>>) {
        let points = grid(range.0, range.1, if is_levels(range) { 10 } else { 100 });
        let m = points.len();
        let max_ge: Vec<Option<usize>> = values
            .map(|v| points.iter().rposition(|&t| v >= t))
            .collect();
        let mut splits = vec![0usize, m];
        for idx in max_ge.iter().flatten() {
            if idx + 1 < m {
                splits.push(idx + 1);
            }
        }
        splits.sort_unstable();
        splits.dedup();
        let cells: Vec<Cell> = splits
            .windows(2)
            .map(|w| Cell {
                lo: w[0],
                hi: w[1] - 1,
            })
            .collect();
        let file_cells = max_ge
            .into_iter()
            .map(|opt| opt.map(|idx| cells.partition_point(|c| c.hi < idx)))
            .collect();
        let span = (range.1 - range.0).max(f64::EPSILON);
        (
            Self {
                points,
                cells,
                span,
            },
            file_cells,
        )
    }

    /// Concrete `(set_aside_below, keep_at)` for a pair of cell indices `l <= u`: centred in
    /// the cell when `l == u` (matching single-question `suggest`), else pulled to the facing
    /// cell edges for the narrowest uncertain band.
    fn thresholds(&self, l: usize, u: usize) -> SuggestedThreshold {
        if l == u {
            let cell = self.cells[l];
            let mid = (cell.lo + cell.hi).div_ceil(2);
            let at = self.points[mid];
            SuggestedThreshold {
                keep_at: at,
                set_aside_below: at,
            }
        } else {
            SuggestedThreshold {
                keep_at: self.points[self.cells[u].lo],
                set_aside_below: self.points[self.cells[l].hi],
            }
        }
    }

    fn cell_width_norm(&self, c: usize) -> f64 {
        let cell = self.cells[c];
        (self.points[cell.hi] - self.points[cell.lo]) / self.span
    }

    fn cell_hi_norm(&self, c: usize) -> f64 {
        let cell = self.cells[c];
        (self.points[cell.hi] - self.points[0]) / self.span
    }
}

/// Evaluates `thresholds` on `files` under `together` using the exact `group_at` and
/// `Together` rules.
fn measure_multi(
    files: &[MultiDecided],
    sampled: usize,
    thresholds: &[SuggestedThreshold],
    together: Together,
) -> Measured {
    let placed: Vec<(Group, bool)> = files
        .iter()
        .map(|f| {
            let (alone, agreed) = match together {
                Together::Every => (Group::SetAside, Group::Kept),
                Together::Any => (Group::Kept, Group::SetAside),
            };
            let mut saw_alone = false;
            let mut all_agreed = true;
            for (&val, th) in f.values.iter().zip(thresholds) {
                let g = group_at(val, th.keep_at, th.set_aside_below);
                if g == alone {
                    saw_alone = true;
                    break;
                }
                if g != agreed {
                    all_agreed = false;
                }
            }
            let group = if saw_alone {
                alone
            } else if all_agreed {
                agreed
            } else {
                Group::Check
            };
            (group, f.keep)
        })
        .collect();
    measure(&placed, sampled)
}

/// Ranking key for comparing two valid multi-question suggestions: smaller is better.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct CandidateScore {
    /// Files left to check (primary: minimise).
    check: u32,
    /// Sum of normalised uncertain band widths `(keep_at - set_aside_below) / span`, in
    /// millionths (secondary: narrowest uncertain band).
    gap_micros: u64,
    /// Negative sum of normalised cell widths of `l` and `u`, in millionths (tertiary: prefer
    /// wide, balanced safety margins across all criteria rather than collapsing one criterion).
    neg_slack_micros: i64,
    /// Distance of threshold midpoints from the centre of each range, in millionths
    /// (deterministic final tie-break).
    centre_dist_micros: u64,
}

fn score_candidate(
    grids: &[CriterionGrid],
    l_coords: &[usize],
    u_coords: &[usize],
    thresholds: &[SuggestedThreshold],
    check: u32,
) -> CandidateScore {
    let mut gap = 0.0;
    let mut slack = 0.0;
    let mut centre_dist = 0.0;
    for (i, g) in grids.iter().enumerate() {
        let th = thresholds[i];
        gap += (th.keep_at - th.set_aside_below) / g.span;
        slack += g.cell_width_norm(l_coords[i]) + g.cell_width_norm(u_coords[i]);
        let mid_norm = (((th.keep_at + th.set_aside_below) * 0.5) - g.points[0]) / g.span;
        centre_dist += (mid_norm - 0.5).abs();
    }
    CandidateScore {
        check,
        gap_micros: (gap * 1_000_000.0).round() as u64,
        neg_slack_micros: -((slack * 1_000_000.0).round() as i64),
        centre_dist_micros: (centre_dist * 1_000_000.0).round() as u64,
    }
}

/// Suggests one `(keep_at, set_aside_below)` pair per criterion for `files` under `together`.
pub(super) fn suggest_together(
    files: &[MultiDecided],
    sampled: usize,
    ranges: &[(f64, f64)],
    together: Together,
    most_wrong: f64,
) -> Option<Suggested> {
    if ranges.is_empty() || !files.iter().any(|f| f.keep) || files.iter().all(|f| f.keep) {
        return None;
    }
    if let [range] = ranges {
        let single: Vec<Decided> = files
            .iter()
            .filter_map(|f| {
                Some(Decided {
                    value: *f.values.first()?,
                    keep: f.keep,
                })
            })
            .collect();
        return suggest(&single, sampled, *range, most_wrong);
    }

    let k = ranges.len();
    let mut grids = Vec::with_capacity(k);
    let mut per_dim_cells: Vec<Vec<Option<usize>>> = Vec::with_capacity(k);
    for (d, &range) in ranges.iter().enumerate() {
        let (g, fc) = CriterionGrid::new(range, files.iter().map(|f| f.values[d]));
        grids.push(g);
        per_dim_cells.push(fc);
    }

    let dims: Vec<usize> = grids.iter().map(|g| g.cells.len()).collect();
    let total_states = dims
        .iter()
        .try_fold(1usize, |acc, &d| acc.checked_mul(d))
        .filter(|&p| p <= EXACT_STATE_LIMIT);

    let chosen = match total_states {
        Some(total) => solve_exact(
            files,
            &grids,
            &per_dim_cells,
            &dims,
            total,
            together,
            most_wrong,
        ),
        None => solve_coordinate(files, sampled, &grids, together, most_wrong),
    }?;

    let thresholds: Vec<SuggestedThreshold> = grids
        .iter()
        .enumerate()
        .map(|(i, g)| g.thresholds(chosen.0[i], chosen.1[i]))
        .collect();
    let measured = measure_multi(files, sampled, &thresholds, together);
    if !accepted(measured.kept, most_wrong) || !accepted(measured.set_aside, most_wrong) {
        return None;
    }
    let first = thresholds[0];
    Some(Suggested {
        keep_at: first.keep_at,
        set_aside_below: first.set_aside_below,
        criteria: thresholds,
        measured,
    })
}

fn ok_counts(right: u32, wrong: u32, most_wrong: f64) -> bool {
    let of = right + wrong;
    of > 0 && f64::from(wrong) / f64::from(of) <= most_wrong
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct LowerChoice {
    /// Total sample files set aside by `l` (primary: maximise).
    count: u32,
    /// Sum of normalised `hi` of `l` across dimensions, in millionths (minimises gap `u - l`).
    hi_norm_micros: u64,
    /// Sum of normalised cell widths of `l`, in millionths (prefers wider safety margin).
    slack_micros: u64,
    /// Flat cell index of `l`.
    idx: usize,
}

fn decode(mut idx: usize, strides: &[usize], out: &mut [usize]) {
    for (slot, &stride) in out.iter_mut().zip(strides) {
        *slot = idx / stride;
        idx %= stride;
    }
}

/// Exact multi-dimensional suffix/prefix sum + prefix maximum DP over the compressed cell grid.
fn solve_exact(
    files: &[MultiDecided],
    grids: &[CriterionGrid],
    per_dim_cells: &[Vec<Option<usize>>],
    dims: &[usize],
    total: usize,
    together: Together,
    most_wrong: f64,
) -> Option<(Vec<usize>, Vec<usize>)> {
    let k = dims.len();
    let mut strides = vec![1usize; k];
    for d in (0..k - 1).rev() {
        strides[d] = strides[d + 1] * dims[d + 1];
    }

    let r_total = files.iter().filter(|f| f.keep).count() as u32;
    let w_total = files.len() as u32 - r_total;
    let mut r_grid = vec![0u32; total];
    let mut w_grid = vec![0u32; total];

    match together {
        Together::Every => {
            for (j, file) in files.iter().enumerate() {
                let mut flat = 0usize;
                let mut all_some = true;
                for d in 0..k {
                    if let Some(c) = per_dim_cells[d][j] {
                        flat += c * strides[d];
                    } else {
                        all_some = false;
                        break;
                    }
                }
                if all_some {
                    if file.keep {
                        r_grid[flat] += 1;
                    } else {
                        w_grid[flat] += 1;
                    }
                }
            }
            // k-D suffix sum: counts files with every coordinate >= cell.
            for d in 0..k {
                let stride = strides[d];
                let dim = dims[d];
                if dim <= 1 {
                    continue;
                }
                let block = stride * dim;
                for base in (0..total).step_by(block) {
                    for c in (0..dim - 1).rev() {
                        let dst = base + c * stride;
                        let src = dst + stride;
                        for off in 0..stride {
                            r_grid[dst + off] += r_grid[src + off];
                            w_grid[dst + off] += w_grid[src + off];
                        }
                    }
                }
            }
        }
        Together::Any => {
            for (j, file) in files.iter().enumerate() {
                let mut flat = 0usize;
                let mut can_be_below = true;
                for d in 0..k {
                    let min_lt = match per_dim_cells[d][j] {
                        None => Some(0),
                        Some(c) if c + 1 < dims[d] => Some(c + 1),
                        Some(_) => None,
                    };
                    if let Some(c) = min_lt {
                        flat += c * strides[d];
                    } else {
                        can_be_below = false;
                        break;
                    }
                }
                if can_be_below {
                    if file.keep {
                        r_grid[flat] += 1;
                    } else {
                        w_grid[flat] += 1;
                    }
                }
            }
            // k-D prefix sum: counts files with every coordinate < cell.
            for d in 0..k {
                let stride = strides[d];
                let dim = dims[d];
                if dim <= 1 {
                    continue;
                }
                let block = stride * dim;
                for base in (0..total).step_by(block) {
                    for c in 1..dim {
                        let dst = base + c * stride;
                        let src = dst - stride;
                        for off in 0..stride {
                            r_grid[dst + off] += r_grid[src + off];
                            w_grid[dst + off] += w_grid[src + off];
                        }
                    }
                }
            }
        }
    }

    let kept_counts = |idx: usize| -> (u32, u32) {
        match together {
            Together::Every => (r_grid[idx], w_grid[idx]),
            Together::Any => (r_total - r_grid[idx], w_total - w_grid[idx]),
        }
    };
    let aside_counts = |idx: usize| -> (u32, u32) {
        match together {
            Together::Every => (w_total - w_grid[idx], r_total - r_grid[idx]),
            Together::Any => (w_grid[idx], r_grid[idx]),
        }
    };

    let mut coords = vec![0usize; k];
    let mut best_l: Vec<Option<LowerChoice>> = vec![None; total];
    for (idx, slot) in best_l.iter_mut().enumerate() {
        let (r_s, w_s) = aside_counts(idx);
        if ok_counts(r_s, w_s, most_wrong) {
            decode(idx, &strides, &mut coords);
            let hi_norm: f64 = grids
                .iter()
                .enumerate()
                .map(|(d, g)| g.cell_hi_norm(coords[d]))
                .sum();
            let slack: f64 = grids
                .iter()
                .enumerate()
                .map(|(d, g)| g.cell_width_norm(coords[d]))
                .sum();
            *slot = Some(LowerChoice {
                count: r_s + w_s,
                hi_norm_micros: (hi_norm * 1_000_000.0).round() as u64,
                slack_micros: (slack * 1_000_000.0).round() as u64,
                idx,
            });
        }
    }
    // k-D prefix maximum over lower choices so `best_l[u]` holds the best accepted `l <= u`.
    for d in 0..k {
        let stride = strides[d];
        let dim = dims[d];
        if dim <= 1 {
            continue;
        }
        let block = stride * dim;
        for base in (0..total).step_by(block) {
            for c in 1..dim {
                let dst = base + c * stride;
                let src = dst - stride;
                for off in 0..stride {
                    if best_l[src + off] > best_l[dst + off] {
                        best_l[dst + off] = best_l[src + off];
                    }
                }
            }
        }
    }

    let n = files.len() as u32;
    let mut best: Option<(CandidateScore, Vec<usize>, Vec<usize>)> = None;
    let mut l_coords = vec![0usize; k];
    let mut u_coords = vec![0usize; k];
    let mut thresholds = vec![
        SuggestedThreshold {
            keep_at: 0.0,
            set_aside_below: 0.0,
        };
        k
    ];

    for (u_idx, low_opt) in best_l.iter().enumerate() {
        let Some(low) = low_opt else {
            continue;
        };
        let (r_k, w_k) = kept_counts(u_idx);
        if !ok_counts(r_k, w_k, most_wrong) {
            continue;
        }
        let check = n.saturating_sub(r_k + w_k + low.count);
        if let Some((b_score, _, _)) = &best
            && check > b_score.check
        {
            continue;
        }
        decode(low.idx, &strides, &mut l_coords);
        decode(u_idx, &strides, &mut u_coords);
        for d in 0..k {
            thresholds[d] = grids[d].thresholds(l_coords[d], u_coords[d]);
        }
        let score = score_candidate(grids, &l_coords, &u_coords, &thresholds, check);
        if best.as_ref().is_none_or(|(b, _, _)| score < *b) {
            best = Some((score, l_coords.clone(), u_coords.clone()));
        }
    }
    best.map(|(_, l, u)| (l, u))
}

/// Fallback for high-dimensional sorts (4+ questions or dense 3-question grids): deterministic
/// multi-start coordinate search over the same compressed cells.
fn solve_coordinate(
    files: &[MultiDecided],
    sampled: usize,
    grids: &[CriterionGrid],
    together: Together,
    most_wrong: f64,
) -> Option<(Vec<usize>, Vec<usize>)> {
    let k = grids.len();
    let cell_of = |d: usize, value: f64| -> usize {
        let pt = grids[d]
            .points
            .iter()
            .rposition(|&t| value >= t)
            .unwrap_or(0);
        grids[d].cells.partition_point(|c| c.hi < pt)
    };

    // Seed 1: uniform normalised thresholds from the 1D `drawn_along` projection.
    let mut seeds: Vec<(Vec<usize>, Vec<usize>)> = Vec::new();
    let along: Vec<Decided> = files
        .iter()
        .map(|f| {
            let shares = f
                .values
                .iter()
                .zip(grids)
                .map(|(&v, g)| (v - g.points[0]) / g.span);
            let value = match together {
                Together::Every => shares.min_by(f64::total_cmp),
                Together::Any => shares.max_by(f64::total_cmp),
            }
            .unwrap_or_default();
            Decided {
                value,
                keep: f.keep,
            }
        })
        .collect();
    if let Some(s) = suggest(&along, sampled, (0.0, 1.0), most_wrong) {
        let l: Vec<usize> = (0..k)
            .map(|d| cell_of(d, grids[d].points[0] + s.set_aside_below * grids[d].span))
            .collect();
        let u: Vec<usize> = (0..k)
            .map(|d| cell_of(d, grids[d].points[0] + s.keep_at * grids[d].span).max(l[d]))
            .collect();
        seeds.push((l, u));
    }

    // Seed 2: independent 1D suggestion per criterion.
    let mut ind_l = Vec::with_capacity(k);
    let mut ind_u = Vec::with_capacity(k);
    for (d, g) in grids.iter().enumerate() {
        let one: Vec<Decided> = files
            .iter()
            .map(|f| Decided {
                value: f.values[d],
                keep: f.keep,
            })
            .collect();
        let range = (g.points[0], *g.points.last().unwrap_or(&g.points[0]));
        if let Some(s) = suggest(&one, sampled, range, most_wrong) {
            let l = cell_of(d, s.set_aside_below);
            let u = cell_of(d, s.keep_at).max(l);
            ind_l.push(l);
            ind_u.push(u);
        } else {
            ind_l.push(0);
            ind_u.push(g.cells.len() - 1);
        }
    }
    seeds.push((ind_l, ind_u));

    // Seed 3: wide open band `(0, last)` on every criterion.
    seeds.push((
        vec![0; k],
        grids.iter().map(|g| g.cells.len() - 1).collect(),
    ));

    let evaluate = |l: &[usize], u: &[usize]| -> Option<CandidateScore> {
        let thresholds: Vec<SuggestedThreshold> = grids
            .iter()
            .enumerate()
            .map(|(i, g)| g.thresholds(l[i], u[i]))
            .collect();
        let m = measure_multi(files, sampled, &thresholds, together);
        if !accepted(m.kept, most_wrong) || !accepted(m.set_aside, most_wrong) {
            return None;
        }
        Some(score_candidate(grids, l, u, &thresholds, m.check))
    };

    let mut overall: Option<(CandidateScore, Vec<usize>, Vec<usize>)> = None;
    for (mut l, mut u) in seeds {
        for _pass in 0..8 {
            let mut improved = false;
            for d in 0..k {
                let mut best_d: Option<(CandidateScore, usize, usize)> =
                    evaluate(&l, &u).map(|s| (s, l[d], u[d]));
                let num = grids[d].cells.len();
                for cl in 0..num {
                    l[d] = cl;
                    for cu in cl..num {
                        u[d] = cu;
                        if let Some(score) = evaluate(&l, &u)
                            && best_d.as_ref().is_none_or(|(b, _, _)| score < *b)
                        {
                            best_d = Some((score, cl, cu));
                        }
                    }
                }
                if let Some((score, bl, bu)) = best_d {
                    if (bl, bu) != (l[d], u[d]) {
                        improved = true;
                    }
                    l[d] = bl;
                    u[d] = bu;
                    if overall.as_ref().is_none_or(|(b, _, _)| score < *b) {
                        overall = Some((score, l.clone(), u.clone()));
                    }
                }
            }
            if !improved {
                break;
            }
        }
    }
    overall.map(|(_, l, u)| (l, u))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    const PROB: (f64, f64) = (0.0, 1.0);

    fn multi(rows: &[(&[f64], bool)]) -> Vec<MultiDecided> {
        rows.iter()
            .map(|(v, keep)| MultiDecided {
                values: v.to_vec(),
                keep: *keep,
            })
            .collect()
    }

    #[test]
    fn two_questions_every_with_different_calibrations_split_cleanly() {
        // Question 1 separates around 0.80; question 2 separates around 0.35.
        // A single shared threshold cannot separate them because min(0.70, 0.95) > min(0.85, 0.40).
        let files = multi(&[
            (&[0.92, 0.45], true),
            (&[0.85, 0.40], true),
            (&[0.70, 0.95], false),
            (&[0.95, 0.25], false),
            (&[0.20, 0.15], false),
        ]);
        let s = suggest_together(&files, 5, &[PROB, PROB], Together::Every, 0.0)
            .expect("should find clean split");
        assert_eq!(s.criteria.len(), 2);
        assert_eq!(s.measured.check, 0);
        assert_eq!((s.measured.kept.right, s.measured.kept.wrong), (2, 0));
        assert_eq!(
            (s.measured.set_aside.right, s.measured.set_aside.wrong),
            (3, 0)
        );
        // Q1 centred in (0.70, 0.85] -> 0.78; Q2 centred in (0.25, 0.40] -> 0.33.
        assert_eq!(s.criteria[0].keep_at, 0.78);
        assert_eq!(s.criteria[0].set_aside_below, 0.78);
        assert_eq!(s.criteria[1].keep_at, 0.33);
        assert_eq!(s.criteria[1].set_aside_below, 0.33);
    }

    #[test]
    fn symmetric_two_question_split_keeps_both_questions_centred() {
        let files = multi(&[(&[0.90, 0.90], true), (&[0.10, 0.10], false)]);
        for together in [Together::Every, Together::Any] {
            let s = suggest_together(&files, 2, &[PROB, PROB], together, 0.0).expect("clean split");
            assert_eq!(s.measured.check, 0, "{together:?}");
            for th in &s.criteria {
                assert_eq!(
                    (th.keep_at, th.set_aside_below),
                    (0.51, 0.51),
                    "{together:?}"
                );
            }
        }
    }

    #[test]
    fn two_questions_any_with_scale_and_exact_upper_bound() {
        // Mixed probability [0, 1] and 3-level scale [1, 3], including exact 1.00 and 3.0 values.
        let files = multi(&[
            (&[1.0, 1.2], true),
            (&[0.2, 3.0], true),
            (&[0.3, 1.5], false),
            (&[0.1, 1.1], false),
        ]);
        let s = suggest_together(&files, 4, &[PROB, (1.0, 3.0)], Together::Any, 0.0)
            .expect("clean split");
        assert_eq!(s.measured.check, 0);
        assert_eq!((s.measured.kept.right, s.measured.kept.wrong), (2, 0));
        assert_eq!(
            (s.measured.set_aside.right, s.measured.set_aside.wrong),
            (2, 0)
        );
        assert!(s.criteria[0].keep_at > 0.3 && s.criteria[0].keep_at <= 1.0);
        assert!(s.criteria[1].keep_at > 1.5 && s.criteria[1].keep_at <= 3.0);
    }

    #[test]
    fn exact_dp_matches_brute_force_minimum_check_for_both_modes() {
        // Overlapping 2D dataset where brute force over all cell pairs checks the DP's optimum.
        let files = multi(&[
            (&[0.95, 0.90], true),
            (&[0.85, 0.70], true),
            (&[0.75, 0.45], false),
            (&[0.65, 0.80], true),
            (&[0.55, 0.60], false),
            (&[0.45, 0.75], false),
            (&[0.35, 0.40], true),
            (&[0.25, 0.30], false),
            (&[0.15, 0.20], false),
        ]);
        let ranges = [PROB, PROB];
        for together in [Together::Every, Together::Any] {
            for most_wrong in [0.0, 0.25] {
                let got = suggest_together(&files, files.len(), &ranges, together, most_wrong);
                // Exhaustive brute force over a coarse-but-exact value grid covering all splits.
                let (g0, _) = CriterionGrid::new(PROB, files.iter().map(|f| f.values[0]));
                let (g1, _) = CriterionGrid::new(PROB, files.iter().map(|f| f.values[1]));
                let mut best_check: Option<u32> = None;
                for l0 in 0..g0.cells.len() {
                    for u0 in l0..g0.cells.len() {
                        let t0 = g0.thresholds(l0, u0);
                        for l1 in 0..g1.cells.len() {
                            for u1 in l1..g1.cells.len() {
                                let t1 = g1.thresholds(l1, u1);
                                let m = measure_multi(&files, files.len(), &[t0, t1], together);
                                if accepted(m.kept, most_wrong) && accepted(m.set_aside, most_wrong)
                                {
                                    best_check =
                                        Some(best_check.map_or(m.check, |b| b.min(m.check)));
                                }
                            }
                        }
                    }
                }
                assert_eq!(
                    got.as_ref().map(|s| s.measured.check),
                    best_check,
                    "{together:?} most_wrong={most_wrong}"
                );
            }
        }
    }

    #[test]
    fn four_questions_coordinate_fallback_splits_cleanly() {
        let files = multi(&[
            (&[0.9, 0.8, 0.85, 2.7], true),
            (&[0.85, 0.75, 0.80, 2.5], true),
            (&[0.2, 0.9, 0.9, 2.9], false),
            (&[0.9, 0.2, 0.9, 2.9], false),
            (&[0.9, 0.9, 0.2, 2.9], false),
            (&[0.9, 0.9, 0.9, 1.2], false),
        ]);
        let ranges = [PROB, PROB, PROB, (1.0, 3.0)];
        // Call coordinate solver directly too so it is exercised even when state count is small.
        let grids: Vec<CriterionGrid> = ranges
            .iter()
            .enumerate()
            .map(|(d, &r)| CriterionGrid::new(r, files.iter().map(|f| f.values[d])).0)
            .collect();
        let (l, u) = solve_coordinate(&files, files.len(), &grids, Together::Every, 0.0)
            .expect("coordinate solver should find clean split");
        let th: Vec<SuggestedThreshold> = grids
            .iter()
            .enumerate()
            .map(|(i, g)| g.thresholds(l[i], u[i]))
            .collect();
        let m = measure_multi(&files, files.len(), &th, Together::Every);
        assert_eq!(m.check, 0);
        assert_eq!((m.kept.right, m.kept.wrong), (2, 0));
        assert_eq!((m.set_aside.right, m.set_aside.wrong), (4, 0));
    }

    #[test]
    fn misleading_answers_suggest_nothing() {
        let files = multi(&[(&[0.9, 0.9], false), (&[0.1, 0.1], true)]);
        assert_eq!(
            suggest_together(&files, 2, &[PROB, PROB], Together::Every, 0.05),
            None
        );
        assert_eq!(
            suggest_together(&files, 2, &[PROB, PROB], Together::Any, 0.05),
            None
        );
    }
}
