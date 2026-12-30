//! What two texts share, the words of both in the same order: runs of words that a few others
//! may part, and those stretches joined where the text between them was cut, added or rewritten.
//!
//! Only runs of words both texts hold are ever looked at, so a text is never set against one
//! that shares nothing with it.

use std::collections::{HashMap, HashSet};
use std::ops::Range;

/// How many words in a row, the same in both texts, a stretch is found by.
const RUN: usize = 3;
/// The most words between two such runs of one stretch, in either text.
pub(crate) const GAP: usize = 15;
/// A stretch of fewer words is chance, even beside another.
const SMALL: usize = 6;
/// A run that stands more often than this in the text asked about says nothing of where.
const OFTEN: usize = 32;
/// The most words between two stretches of one passage, whatever they hold.
const FAR: usize = 1000;
/// How many stretches back one that a stretch follows is looked for: more than a passage of
/// [`FAR`] words can hold.
const BACK: usize = FAR / SMALL + 1;

/// The number of a word the text asked about does not hold.
pub(crate) const UNKNOWN: u32 = u32::MAX;

/// The text asked about, ready for others to be read against it.
#[derive(Default)]
pub(crate) struct Sought {
    words: usize,
    ids: HashMap<Vec<char>, u32>,
    runs: HashMap<[u32; RUN], Vec<u32>>,
}

impl Sought {
    /// `words` are the text's, as they are compared, and `within` those looked for.
    pub fn new(words: &[Vec<char>], within: Range<usize>) -> Self {
        let mut out = Self {
            words: words.len(),
            ..Self::default()
        };
        let ids: Vec<u32> = words
            .iter()
            .map(|w| {
                let next = out.ids.len() as u32;
                *out.ids.entry(w.clone()).or_insert(next)
            })
            .collect();
        for (at, run) in ids[within.clone()].windows(RUN).enumerate() {
            if let Ok(run) = <[u32; RUN]>::try_from(run) {
                let places = out.runs.entry(run).or_default();
                places.push((within.start + at) as u32);
            }
        }
        out.runs.retain(|_, places| places.len() <= OFTEN);
        out
    }

    /// How many words the text has.
    pub fn words(&self) -> usize {
        self.words
    }

    /// A word's number, or [`UNKNOWN`].
    pub fn id(&self, word: &[char]) -> u32 {
        self.ids.get(word).copied().unwrap_or(UNKNOWN)
    }

    /// The runs of words another text shares, as (where it stands here, where it stands there),
    /// in the other's order.
    fn seeds(&self, other: &[u32]) -> Vec<(u32, u32)> {
        let mut out = Vec::new();
        for (at, run) in other.windows(RUN).enumerate() {
            if run.contains(&UNKNOWN) {
                continue;
            }
            let Ok(run) = <[u32; RUN]>::try_from(run) else {
                continue;
            };
            let here = self.runs.get(&run).into_iter().flatten();
            out.extend(here.map(|here| (*here, at as u32)));
        }
        out
    }

    /// The passages another text shares with this one, those with the most words first: each
    /// holds a stretch of `least` words at least.
    pub fn shared(&self, other: &[u32], least: usize) -> Vec<Shared> {
        let seeds = self.seeds(other);
        if seeds.len() * RUN < least {
            return Vec::new();
        }
        joined(stretches(&seeds), least)
    }
}

/// The words two texts share, as pairs of their places, both going up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Shared {
    pub pairs: Vec<(u32, u32)>,
}

impl Shared {
    /// From its first word to past its last, in the text asked about.
    pub fn here(&self) -> Range<usize> {
        self.span(|p| p.0)
    }

    /// The same in the other text.
    pub fn there(&self) -> Range<usize> {
        self.span(|p| p.1)
    }

    fn span(&self, side: impl Fn(&(u32, u32)) -> u32) -> Range<usize> {
        let first = self.pairs.first().map_or(0, &side) as usize;
        let last = self.pairs.last().map_or(0, |p| side(p) + 1) as usize;
        first..last
    }
}

/// The stretches the runs make, each word of either text in one at the most, the longest first.
fn stretches(seeds: &[(u32, u32)]) -> Vec<Shared> {
    // The best stretch that ends on each run, in half words, and the run before it there. Each
    // word that parts two runs takes back half of one the second adds, so that a stretch ends
    // where the words shared become fewer than those that are not.
    let mut best: Vec<(i64, Option<usize>)> = Vec::with_capacity(seeds.len());
    for (n, (here, there)) in seeds.iter().enumerate() {
        let mut ends = (2 * RUN as i64, None);
        for (k, (a, b)) in seeds[..n].iter().enumerate().rev() {
            let down = (there - b) as usize;
            if down > GAP + RUN {
                break;
            }
            let Some(across) = here.checked_sub(*a).map(|n| n as usize) else {
                continue;
            };
            // On in step with it, or wholly after it: no word is taken twice.
            let follows = across == down || (across >= RUN && down >= RUN);
            if across == 0 || across > GAP + RUN || !follows {
                continue;
            }
            let adds = across.min(RUN);
            let parted = across.max(down) - adds;
            let score = best[k].0 + 2 * adds as i64 - parted as i64;
            if score > ends.0 {
                ends = (score, Some(k));
            }
        }
        best.push(ends);
    }

    let mut order: Vec<usize> = (0..seeds.len()).collect();
    order.sort_by_key(|n| (-best[*n].0, *n));
    let mut used = vec![false; seeds.len()];
    let mut taken_here: HashSet<u32> = HashSet::new();
    let mut taken_there: HashSet<u32> = HashSet::new();
    let mut out = Vec::new();
    for n in order {
        let mut runs = Vec::new();
        let mut at = Some(n);
        while let Some(k) = at.filter(|k| !used[*k]) {
            used[k] = true;
            runs.push(seeds[k]);
            at = best[k].1;
        }
        let mut pairs: Vec<(u32, u32)> = Vec::new();
        for (here, there) in runs.into_iter().rev() {
            let words = (0..RUN as u32).map(|n| (here + n, there + n));
            let last = pairs.last().copied();
            pairs.extend(words.filter(|p| last.is_none_or(|l| p.0 > l.0 && p.1 > l.1)));
        }
        // What a better stretch took already, in either text, is a passage said twice.
        pairs.retain(|(a, b)| !taken_here.contains(a) && !taken_there.contains(b));
        if pairs.len() < SMALL {
            continue;
        }
        taken_here.extend(pairs.iter().map(|p| p.0));
        taken_there.extend(pairs.iter().map(|p| p.1));
        out.push(Shared { pairs });
    }
    out
}

/// Stretches that follow each other in both texts, joined into passages. The longer both are,
/// the more may stand between them: a paragraph left out of a reprint, but not the columns
/// between a newspaper's name and an article.
fn joined(mut stretches: Vec<Shared>, least: usize) -> Vec<Shared> {
    stretches.sort_by_key(|s| (s.here().start, s.there().start));
    let follows = |before: &Shared, after: &Shared| {
        let parted = |end: usize, start: usize| start.checked_sub(end);
        let here = parted(before.here().end, after.here().start);
        let there = parted(before.there().end, after.there().start);
        let (Some(here), Some(there)) = (here, there) else {
            return false;
        };
        let words = before.pairs.len().min(after.pairs.len());
        here.min(there) <= 10 + words && here.max(there) <= (10 + 4 * words).min(FAR)
    };
    let mut best: Vec<(usize, Option<usize>)> = Vec::with_capacity(stretches.len());
    for (n, after) in stretches.iter().enumerate() {
        let before = (n.saturating_sub(BACK)..n)
            .filter(|k| follows(&stretches[*k], after))
            .max_by_key(|k| (best[*k].0, *k));
        let words = before.map_or(0, |k| best[k].0) + after.pairs.len();
        best.push((words, before));
    }
    let mut order: Vec<usize> = (0..stretches.len()).collect();
    order.sort_by_key(|n| (std::cmp::Reverse(best[*n].0), *n));
    let mut used = vec![false; stretches.len()];
    let mut out = Vec::new();
    for n in order {
        let mut parts = Vec::new();
        let mut at = Some(n);
        while let Some(k) = at.filter(|k| !used[*k]) {
            used[k] = true;
            parts.push(k);
            at = best[k].1;
        }
        if parts.iter().all(|k| stretches[*k].pairs.len() < least) {
            continue;
        }
        let pairs = parts.iter().rev();
        out.push(Shared {
            pairs: pairs
                .flat_map(|k| stretches[*k].pairs.iter().copied())
                .collect(),
        });
    }
    out.sort_by_key(|s| std::cmp::Reverse(s.pairs.len()));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(text: &str) -> Vec<Vec<char>> {
        text.split_whitespace()
            .map(|w| w.chars().collect())
            .collect()
    }

    /// The passages `there` shares with `here`, as the words from the first to the last in each.
    fn said(here: &str, there: &str, least: usize) -> Vec<(String, String, usize)> {
        let (a, b) = (words(here), words(there));
        let sought = Sought::new(&a, 0..a.len());
        let ids: Vec<u32> = b.iter().map(|w| sought.id(w)).collect();
        let text = |words: &[Vec<char>], at: Range<usize>| {
            let words = words[at].iter().map(|w| w.iter().collect::<String>());
            words.collect::<Vec<_>>().join(" ")
        };
        let found = sought.shared(&ids, least).into_iter();
        found
            .map(|s| (text(&a, s.here()), text(&b, s.there()), s.pairs.len()))
            .collect()
    }

    /// `n` words that stand in no other text of these tests.
    fn own(name: &str, n: usize) -> String {
        let words: Vec<String> = (0..n).map(|i| format!("{name}{i}")).collect();
        words.join(" ")
    }

    const DISPATCH: &str = "le ministre des cultes a reçu hier les responsables de la communauté \
        musulmane pour préparer le pèlerinage de cette année";

    #[test]
    fn a_passage_is_found_among_other_words() {
        let here = format!("{} {DISPATCH} {}", own("a", 30), own("b", 30));
        let there = format!("{} {DISPATCH} {}", own("c", 50), own("d", 9));
        let found = said(&here, &there, 12);
        assert_eq!(found, [(DISPATCH.into(), DISPATCH.into(), 20)]);
        assert!(said(&here, &there, 21).is_empty());
        assert!(said(&here, &own("e", 100), 12).is_empty());
    }

    #[test]
    fn words_changed_left_out_and_added_do_not_part_it() {
        let there = "le ministre des cultes a reçu mercredi à son cabinet les responsables de la \
            communauté musulmane pour préparer le hadj de cette année";
        let found = said(DISPATCH, there, 12);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].0, DISPATCH);
        assert_eq!(found[0].2, 18);
    }

    #[test]
    fn a_paragraph_left_out_does_not_part_a_reprint_but_columns_do() {
        let (a, b) = (own("x", 40), own("y", 40));
        let whole = format!("{a} {} {b}", own("cut", 120));
        let found = said(&whole, &format!("{a} {b}"), 12);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].2, 80);
        // The same two passages with other articles between them, in both.
        let one = format!("{a} {} {b}", own("p", 400));
        let two = format!("{a} {} {b}", own("q", 300));
        assert_eq!(said(&one, &two, 12).len(), 2);
    }

    #[test]
    fn a_passage_said_twice_there_is_taken_once() {
        let there = format!("{DISPATCH} {} {DISPATCH}", own("z", 60));
        assert_eq!(said(DISPATCH, &there, 12).len(), 1);
        let found = said(&there, DISPATCH, 12);
        assert_eq!(found.len(), 1);
    }

    #[test]
    fn small_stretches_count_only_beside_a_longer_one() {
        let near = "les fidèles se sont retrouvés";
        let here = format!("{DISPATCH} {} {near} hier", own("k", 5));
        let there = format!("{DISPATCH} {} {near} hier", own("l", 16));
        assert_eq!(said(&here, &there, 12)[0].2, 26);
        let alone = format!("{} {near} hier", own("m", 16));
        assert!(said(&here, &alone, 12).is_empty());
    }

    #[test]
    fn only_the_words_asked_about_are_looked_for() {
        let here = words(&format!("{DISPATCH} {}", own("n", 40)));
        let sought = Sought::new(&here, 20..here.len());
        let there: Vec<u32> = here.iter().map(|w| sought.id(w)).collect();
        let found = sought.shared(&there, 12);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].here(), 20..60);
    }
}
