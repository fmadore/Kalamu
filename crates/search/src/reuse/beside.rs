//! A passage two texts share, set side by side: the words that are the same in both, those a
//! letter or two apart, and those only one of them has.

use std::ops::Range;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::chain::GAP;
use crate::quotations::aligned::{Step, alike, steps};

/// How many words past either end of a passage are read for more of it: what stands beyond a
/// misread or a changed word.
const EDGE: usize = 12;

/// How a stretch of a shared passage compares in the two texts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ReuseKind {
    /// The same words. Accents, capitals, punctuation, the spellings of early print and words
    /// broken across lines are not compared.
    Same,
    /// Words a letter or two apart: misread, spelled otherwise, or another word after all.
    Near,
    /// Other words, or words one of the two does not have.
    Changed,
}

/// A stretch of the passage: its words in each text, none where a text has none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Run {
    pub kind: ReuseKind,
    pub here: Range<usize>,
    pub there: Range<usize>,
}

/// Sets a passage side by side, given the words of both texts as they are compared and the pairs
/// of them it was found by. Its ends may lie a little further out than the first and last pair.
pub(crate) fn beside(here: &[Vec<char>], there: &[Vec<char>], pairs: &[(u32, u32)]) -> Vec<Run> {
    let place = |p: &(u32, u32)| (p.0 as usize, p.1 as usize);
    let (Some(first), Some(last)) = (pairs.first().map(place), pairs.last().map(place)) else {
        return Vec::new();
    };
    let before = {
        let a: Vec<&Vec<char>> = here[..first.0].iter().rev().take(EDGE).collect();
        let b: Vec<&Vec<char>> = there[..first.1].iter().rev().take(EDGE).collect();
        reach(&a, &b)
    };
    let after = {
        let a: Vec<&Vec<char>> = here[last.0 + 1..].iter().take(EDGE).collect();
        let b: Vec<&Vec<char>> = there[last.1 + 1..].iter().take(EDGE).collect();
        reach(&a, &b)
    };

    let start = (first.0 - before.0, first.1 - before.1);
    let end = (last.0 + 1 + after.0, last.1 + 1 + after.1);
    let mut set: Vec<Step> = Vec::new();
    let mut at = start;
    for next in pairs.iter().map(place).chain([end]) {
        let (a, b) = (at.0..next.0, at.1..next.1);
        let gap = between(&here[a], &there[b]).into_iter();
        set.extend(gap.map(|(x, y)| (x.map(|x| x + at.0), y.map(|y| y + at.1))));
        if next != end {
            set.push((Some(next.0), Some(next.1)));
        }
        at = (next.0 + 1, next.1 + 1);
    }
    runs(here, there, &set, start)
}

/// How far past an end of a passage its words go on, in each text, given those that follow it
/// there: up to where they are most the same.
fn reach(here: &[&Vec<char>], there: &[&Vec<char>]) -> (usize, usize) {
    let mut score = vec![vec![0i32; there.len() + 1]; here.len() + 1];
    let mut best = (0, (0, 0));
    for i in 0..=here.len() {
        for j in 0..=there.len() {
            if i == 0 || j == 0 {
                score[i][j] = -((i + j) as i32);
                continue;
            }
            let (a, b) = (here[i - 1], there[j - 1]);
            let pair = match compare(a, b) {
                ReuseKind::Same => 2,
                ReuseKind::Near => 1,
                ReuseKind::Changed => -2,
            };
            score[i][j] = (score[i - 1][j - 1] + pair)
                .max(score[i - 1][j] - 1)
                .max(score[i][j - 1] - 1);
            if score[i][j] > best.0 {
                best = (score[i][j], (i, j));
            }
        }
    }
    best.1
}

/// What stands between two pairs of a passage's words, set word by word. Where both texts say
/// much there, the few words they happen to share in passing are not what they have in common.
fn between(here: &[Vec<char>], there: &[Vec<char>]) -> Vec<Step> {
    let few = here.len().min(there.len());
    let apart = |here: Range<usize>, there: Range<usize>| {
        let left = here.map(|a| (Some(a), None));
        left.chain(there.map(|b| (None, Some(b))))
    };
    if few == 0 || few > GAP {
        return apart(0..here.len(), 0..there.len()).collect();
    }
    let set = steps(here, there, false);
    let pair = |step: &Step| match step {
        (Some(a), Some(b)) => compare(&here[*a], &there[*b]) != ReuseKind::Changed,
        _ => false,
    };
    let least = 1 + few / 8;
    let mut out: Vec<Step> = Vec::with_capacity(set.len());
    let mut at = 0;
    for run in set.chunk_by(|x, y| pair(x) == pair(y)) {
        let edge = at == 0 || at + run.len() == set.len();
        if pair(&run[0]) && run.len() < least && !edge {
            let words = |side: fn(&Step) -> Option<usize>| {
                let mut words = run.iter().filter_map(side);
                let first = words.next().unwrap_or_default();
                first..words.next_back().unwrap_or(first) + 1
            };
            out.extend(apart(words(|s| s.0), words(|s| s.1)));
        } else {
            out.extend(run);
        }
        at += run.len();
    }
    out
}

/// The words set against each other gathered into stretches, from `start` in each text.
fn runs(here: &[Vec<char>], there: &[Vec<char>], set: &[Step], start: (usize, usize)) -> Vec<Run> {
    let kind = |step: &Step| match step {
        (Some(a), Some(b)) => compare(&here[*a], &there[*b]),
        _ => ReuseKind::Changed,
    };
    let mut out: Vec<Run> = Vec::new();
    let (mut a, mut b) = start;
    let mut put = |kind: ReuseKind, steps: &[Step]| {
        let (from_a, from_b) = (a, b);
        a += steps.iter().filter(|s| s.0.is_some()).count();
        b += steps.iter().filter(|s| s.1.is_some()).count();
        match out.last_mut() {
            Some(last) if last.kind == kind => (last.here.end, last.there.end) = (a, b),
            _ => out.push(Run {
                kind,
                here: from_a..a,
                there: from_b..b,
            }),
        }
    };
    let same = |step: &Step| kind(step) == ReuseKind::Same;
    for part in set.chunk_by(|x, y| same(x) == same(y)) {
        // `porteparole` and `porte-parole` are the same letters cut into words otherwise.
        let letters = |side: fn(&Step) -> Option<usize>, words: &[Vec<char>]| {
            let words = part.iter().filter_map(side).map(|at| words[at].as_slice());
            words.collect::<Vec<_>>().concat()
        };
        if same(&part[0]) || letters(|s| s.0, here) == letters(|s| s.1, there) {
            put(ReuseKind::Same, part);
            continue;
        }
        for run in part.chunk_by(|x, y| kind(x) == kind(y)) {
            put(kind(&run[0]), run);
        }
    }
    out
}

/// How one word compares with another. A figure is never taken for a misreading of another, nor
/// a word of three letters, too short to tell.
fn compare(a: &[char], b: &[char]) -> ReuseKind {
    let letters = |w: &[char]| w.len() > 3 && !w.iter().any(|c| c.is_numeric());
    if a == b {
        ReuseKind::Same
    } else if letters(a) && letters(b) && alike(a, b) {
        ReuseKind::Near
    } else {
        ReuseKind::Changed
    }
}

#[cfg(test)]
mod tests {
    use super::super::chain::Sought;
    use super::*;

    fn words(text: &str) -> Vec<Vec<char>> {
        text.split_whitespace()
            .map(|w| w.chars().collect())
            .collect()
    }

    /// The first passage two texts share, its stretches as `same`, `~here|there` for those near
    /// and `!here|there` for those changed.
    fn set(here: &str, there: &str) -> Vec<String> {
        let (a, b) = (words(here), words(there));
        let sought = Sought::new(&a, 0..a.len());
        let ids: Vec<u32> = b.iter().map(|w| sought.id(w)).collect();
        let Some(shared) = sought.shared(&ids, 8).into_iter().next() else {
            return Vec::new();
        };
        let text = |words: &[Vec<char>], at: &Range<usize>| {
            let words = words[at.clone()]
                .iter()
                .map(|w| w.iter().collect::<String>());
            words.collect::<Vec<_>>().join(" ")
        };
        let runs = beside(&a, &b, &shared.pairs).into_iter();
        runs.map(|r| {
            let (own, other) = (text(&a, &r.here), text(&b, &r.there));
            match r.kind {
                ReuseKind::Same => own,
                ReuseKind::Near => format!("~{own}|{other}"),
                ReuseKind::Changed => format!("!{own}|{other}"),
            }
        })
        .collect()
    }

    #[test]
    fn words_left_out_added_changed_and_misread_are_told_apart() {
        assert_eq!(
            set(
                "hier le ministre des cultes a reçu les responsables de la communauté musulmane \
                 de Bobo pour préparer le pèlerinage de 1987",
                "lundi le ministre des cultes a longuement reçu les responsables de la \
                 cornmunauté musulmane pour préparer le pèlerinage de 1988",
            ),
            [
                "le ministre des cultes a",
                "!|longuement",
                "reçu les responsables de la",
                "~communauté|cornmunauté",
                "musulmane",
                "!de Bobo|",
                "pour préparer le pèlerinage de",
            ]
        );
    }

    #[test]
    fn a_passage_goes_on_past_a_word_changed_near_its_end() {
        assert_eq!(
            set(
                "avis aux fidèies les imams de la ville appellent au calme et à la prière hier \
                 soir encore",
                "avis aux fidèles les imams de la ville appellent au calme et à la prière mardi \
                 soir encore",
            ),
            [
                "avis aux",
                "~fidèies|fidèles",
                "les imams de la ville appellent au calme et à la prière",
                "!hier|mardi",
                "soir encore",
            ]
        );
    }

    #[test]
    fn a_word_cut_otherwise_is_the_same() {
        assert_eq!(
            set(
                "selon eux et le porte parole des imams la fête aura lieu dimanche prochain",
                "selon eux et le porteparole des imams la fête aura lieu dimanche prochain",
            ),
            ["selon eux et le porte parole des imams la fête aura lieu dimanche prochain"]
        );
    }

    #[test]
    fn words_met_by_chance_in_a_rewritten_part_are_not_shared() {
        let set = set(
            "la communauté musulmane de la région a célébré la fête dans la joie un deux la \
             trois quatre de cinq six sept huit neuf puis les fidèles ont prié pour la paix dans le pays",
            "la communauté musulmane de la région a célébré la fête dans la joie dix la onze \
             douze treize quatorze quinze de seize vingt puis les fidèles ont prié pour la paix dans le pays",
        );
        assert_eq!(set.len(), 3, "{set:?}");
        assert!(set[1].starts_with("!un deux la trois"), "{set:?}");
    }
}
