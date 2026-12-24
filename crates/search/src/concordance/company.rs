//! The words that keep a term company: those near it more often than elsewhere on the same
//! pages.

use std::collections::HashMap;

use super::{Companion, Read};
use crate::words::{Spelling, key};

/// How many words on each side are looked at for the words that keep the term company.
const COMPANY: usize = 5;
/// The fewest times a word stands near the term to be listed.
const MIN_COMPANY: u32 = 3;
const MAX_COMPANY: usize = 50;

/// How often each word stands near the term, and in all, on the pages that hold it.
#[derive(Default)]
pub(super) struct Company {
    seen: HashMap<Vec<char>, (u32, u32)>,
    near: u64,
    all: u64,
}

impl Company {
    pub(super) fn read(&mut self, read: &Read, occurrences: &[(usize, usize)]) {
        let mut one = Vec::new();
        let mut next = 0;
        for w in 0..read.words.len() {
            while occurrences
                .get(next)
                .is_some_and(|(_, last)| last + COMPANY < w)
            {
                next += 1;
            }
            // The term's own words keep no one company.
            let around = occurrences[next..]
                .iter()
                .take_while(|(first, _)| *first <= w + COMPANY);
            let mut near = false;
            let mut own = false;
            for (first, last) in around {
                own |= (*first..=*last).contains(&w);
                near = true;
            }
            if own {
                continue;
            }
            self.all += 1;
            self.near += u64::from(near);
            let word = &read.words[w];
            key(
                &read.text[word.start..word.end],
                Spelling::default(),
                &mut one,
            );
            match self.seen.get_mut(one.as_slice()) {
                Some(counts) => {
                    counts.0 += u32::from(near);
                    counts.1 += 1;
                }
                None => {
                    self.seen.insert(one.clone(), (u32::from(near), 1));
                }
            }
        }
    }

    /// The words more frequent near the term than elsewhere, by how surprising that is
    /// (Dunning's log-likelihood), so that a word frequent everywhere does not come first.
    pub(super) fn strongest(self) -> Vec<Companion> {
        let (near, far) = (self.near as f64, (self.all - self.near) as f64);
        let mut out: Vec<(f64, Companion)> = self
            .seen
            .into_iter()
            .filter(|(word, (n, _))| {
                *n >= MIN_COMPANY && word.len() > 1 && !word.iter().all(char::is_ascii_digit)
            })
            .filter_map(|(word, (n, all))| {
                let (a, b) = (f64::from(n), f64::from(all - n));
                let share = (a + b) / (near + far);
                let (ea, eb) = (near * share, far * share);
                if a <= ea {
                    return None;
                }
                let part = |o: f64, e: f64| if o > 0.0 { o * (o / e).ln() } else { 0.0 };
                Some((
                    2.0 * (part(a, ea) + part(b, eb)),
                    Companion {
                        word: word.into_iter().collect(),
                        near: n,
                        times: (b > 0.0).then_some((a / near) / (b / far)),
                    },
                ))
            })
            .collect();
        out.sort_by(|(a, x), (b, y)| b.total_cmp(a).then_with(|| x.word.cmp(&y.word)));
        out.truncate(MAX_COMPANY);
        out.into_iter().map(|(_, c)| c).collect()
    }
}
