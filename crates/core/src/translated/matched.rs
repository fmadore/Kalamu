//! Which passage of a translation stands for which of its original, in the order both are read:
//! told from how long each is, and from the numbers and names both hold. A paragraph the
//! translation joins to the next, or cuts in two, is still translated; one that nothing stands
//! for may have been left out.

use std::ops::Range;

use super::passages::Passage;

/// What a passage that nothing stands for costs, and as much each passage that shares its
/// translation with the one before: the lengths then tell which of the two it is. Set, as those
/// below, on published translations into 54 languages, so that nothing is said of a whole one
/// (docs/decisions/2026-12-29-a-translation-looked-at-beside-its-original.md).
const EACH: f32 = 4.0;
/// How far apart two lengths are before it counts, and the most it can cost.
const SPREAD: f32 = 9.0;
const FAR: f32 = 14.0;
/// The most numbers and names in common that count, one off the cost for each.
const SHARED: u8 = 3;
/// The most passages that one can stand for.
const MOST: usize = 8;
/// Past this many pairs, the passages are not matched.
const PAIRS: usize = 1_000_000;
/// What a passage left as it is has in common with itself: it was in the language asked for, and
/// is as long as it was, whatever is usual.
const KEPT: u8 = u8::MAX;

/// Passages of the original and those of the translation that stand for them; one of the two
/// ranges is empty where nothing does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Match {
    pub original: Range<usize>,
    pub translation: Range<usize>,
}

/// The passages of both texts matched in order, and what that costs, `ratio` characters of the
/// translation being usual for one of the original; `None` when there are too many.
pub(super) fn matched(
    from: &[Passage<'_>],
    to: &[Passage<'_>],
    ratio: f32,
) -> Option<(f32, Vec<Match>)> {
    let (n, m) = (from.len(), to.len());
    if n.saturating_mul(m) > PAIRS {
        return None;
    }
    let width = m + 1;
    // How many characters stand before each passage, and what each two have in common.
    let before = |passages: &[Passage<'_>], by: f32| -> Vec<f32> {
        let mut sum = 0.0;
        let sums = passages.iter().map(|p| {
            sum += p.chars as f32 * by;
            sum
        });
        [0.0].into_iter().chain(sums.collect::<Vec<_>>()).collect()
    };
    let (source, target) = (before(from, ratio), before(to, 1.0));
    let shared: Vec<u8> = from
        .iter()
        .flat_map(|a| {
            to.iter().map(|b| {
                if a.words == b.words {
                    return KEPT;
                }
                a.marks.intersection(&b.marks).take(SHARED.into()).count() as u8
            })
        })
        .collect();
    let cost = |a: &Range<usize>, b: &Range<usize>| {
        let s = source[a.end] - source[a.start];
        let t = target[b.end] - target[b.start];
        let pairs = a.clone().flat_map(|i| b.clone().map(move |j| (i, j)));
        let common: u8 = pairs
            .map(|(i, j)| shared[i * m + j])
            .fold(0, u8::saturating_add);
        let far = match (a.len(), b.len(), common) {
            (1, 1, KEPT) => 0.0,
            _ => (t - s).powi(2) / (2.0 * SPREAD * (s.max(t) + 20.0)),
        };
        let more = (a.len() + b.len() - 2) as f32 * EACH;
        more + far.min(FAR) - f32::from(common.min(SHARED))
    };
    let mut best = vec![(f32::INFINITY, 0usize, 0usize); (n + 1) * width];
    best[0].0 = 0.0;
    for i in 0..=n {
        for j in 0..=m {
            let (so_far, ..) = best[i * width + j];
            let mut reach = |di: usize, dj: usize, cost: f32| {
                let at = &mut best[(i + di) * width + j + dj];
                if so_far + cost < at.0 {
                    *at = (so_far + cost, di, dj);
                }
            };
            if i < n {
                reach(1, 0, EACH);
            }
            if j < m {
                reach(0, 1, EACH);
            }
            for di in 1..=MOST.min(n - i) {
                if j < m {
                    reach(di, 1, cost(&(i..i + di), &(j..j + 1)));
                }
            }
            for dj in 2..=MOST.min(m - j) {
                if i < n {
                    reach(1, dj, cost(&(i..i + 1), &(j..j + dj)));
                }
            }
        }
    }
    let mut out = Vec::new();
    let (mut i, mut j) = (n, m);
    while (i, j) != (0, 0) {
        let (_, di, dj) = best[i * width + j];
        out.push(Match {
            original: i - di..i,
            translation: j - dj..j,
        });
        (i, j) = (i - di, j - dj);
    }
    out.reverse();
    Some((best[n * width + m].0, out))
}
