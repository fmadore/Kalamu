//! Centuries, by a number or in Roman numerals: *19th century*, *XIXe siècle*. Several often share
//! one word, after the last of them, and are read together or not at all: *18th–19th century*,
//! *fin XVIIIe - début XIXe siècle*, *16th, 17th and 18th centuries*.

use super::words::{AND, CENTURY, ORDINALS, TO};
use super::{DateKind, Dated, Reader, years};

/// Passed over before the second of two joined centuries: an article, and a word that keeps to a
/// part of it, since the whole of it is read.
const LEADS: &[&str] = &[
    "the", "le", "du", "des", "early", "mid", "late", "debut", "mi", "milieu", "fin", "anfang",
    "mitte", "ende",
];

impl Dated {
    /// Whether it is whole centuries, one or more.
    pub(super) fn centuries(&self) -> bool {
        self.from.year % 100 == 1 && self.to.year % 100 == 0
    }
}

impl Reader {
    /// The centuries named from `at`, and where they end.
    pub(super) fn centuries(&self, at: usize) -> Option<(Dated, usize)> {
        let (first, last, end) = self.named(at)?;
        // One before the year 1000 is read only as the start of a range.
        (last >= 10).then(|| (years(first * 100 - 99, last * 100, DateKind::Range), end))
    }

    /// The first and the last century named from `at`, each by a word of its own or by that of
    /// those it is joined to, and where they end.
    fn named(&self, at: usize) -> Option<(i32, i32, usize)> {
        let first = self.century(at)?;
        let end = self.past_ordinal(at + 1);
        let said = self.is(end, CENTURY);
        let end = end + usize::from(said);
        let mark = matches!(self.mark(end), Some('-' | '–' | '—' | '/'));
        let slash = self.mark(end) == Some('/');
        let range = mark && !slash || self.is(end, TO);
        let joined = mark || range || self.is(end, AND) || self.mark(end) == Some('&');
        // A number that is not written as a century's is one only before a dash: *18-19th*.
        let rest = (said || mark || self.ordinal(at))
            .then(|| self.named(self.past_lead(end + usize::from(joined))))
            .flatten();
        match rest {
            // *13th/19th century*: the same one, by the Hijri calendar and by ours.
            Some((next, last, end)) if slash && next == first + 6 => Some((next, last, end)),
            // Two that do not follow each other are no range, unless they are said to be.
            Some((next, last, end))
                if next == first || next == first + 1 || range && next > first =>
            {
                Some((first, last, end))
            }
            _ => said.then_some((first, first, end)),
        }
    }

    fn century(&self, at: usize) -> Option<i32> {
        let n = match self.number(at) {
            Some((n, digits)) => i32::try_from(n).ok().filter(|_| digits <= 2)?,
            None => roman(self.word(at)?)?,
        };
        (1..=21).contains(&n).then_some(n)
    }

    fn past_lead(&self, mut at: usize) -> usize {
        // The hyphen of *mid-19th* too.
        while self.is(at, LEADS) || self.mark(at) == Some('-') && self.is(at - 1, &["mid", "mi"]) {
            at += 1;
        }
        at
    }

    /// Whether the number at `at` is written as a century's is: *18th*, *18.*, *XVIIIe*.
    fn ordinal(&self, at: usize) -> bool {
        match self.word(at) {
            Some(roman) => roman.ends_with('e'),
            None => self.is(at + 1, ORDINALS) || self.mark(at + 1) == Some('.'),
        }
    }

    /// Whether what was passed over at `at` is a century's number. Beside a century that was
    /// read, it means that half of the text was not.
    pub(super) fn lone_century(&self, at: usize) -> bool {
        self.ordinal(at) && self.century(at).is_some_and(|n| n >= 10)
    }
}

fn roman(word: &str) -> Option<i32> {
    // The ending of `XIXe` is part of the word.
    let word = word
        .strip_suffix("eme")
        .or(word.strip_suffix('e'))
        .unwrap_or(word);
    let numerals = [
        "i", "ii", "iii", "iv", "v", "vi", "vii", "viii", "ix", "x", "xi", "xii", "xiii", "xiv",
        "xv", "xvi", "xvii", "xviii", "xix", "xx", "xxi",
    ];
    (1..)
        .zip(numerals)
        .find(|(_, r)| *r == word)
        .map(|(n, _)| n)
}
