//! The citation key of each reference: `diallo2019archives`, the first author's family name, the
//! year and the first word of the title that says something, in small letters any program that
//! reads a bibliography takes.
//!
//! A key is made once and kept. It comes from the page as the model read it, never from what the
//! researcher corrects afterwards, and each row of the page has one whether it is written to the
//! files or not, so a title corrected, an entry left out or put back, or two joined change no
//! other key. A row the researcher adds has the key its printed words gave when it was added.
//!
//! Two references of a document with the same key take a letter, in the order their pages were
//! read: a page read later (one that had failed) takes the letters left. In a job of several
//! documents each key ends with its document's number, so the same work cited in two of them has
//! two keys, the same in each document's own file and in one file of them all.

use std::collections::HashSet;

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use super::{ReferencePart, column, names};
use crate::reference::year_in;
use crate::{AnalysisSchema, FieldAnswer, FieldValue, Timestamp};

/// The most letters a name or a word gives a key.
const LONGEST: usize = 24;

/// Words a title begins with that say nothing of it, in the languages Kalamu's researchers
/// publish in the most.
const EMPTY_WORDS: [&str; 46] = [
    "a", "an", "the", "of", "on", "in", "and", "to", "for", "from", "le", "la", "les", "l", "un",
    "une", "des", "du", "de", "d", "et", "der", "die", "das", "den", "dem", "ein", "eine", "und",
    "zur", "zum", "el", "los", "las", "una", "y", "o", "os", "as", "um", "uma", "e", "il", "lo",
    "gli", "i",
];

/// A row's place among those a document's keys are told apart in: when it was read (or added),
/// then its page and its number on it.
pub type ReadAt = (Timestamp, u32, u32);

/// What each row of a page gives its key, from the page as the model read it. A dash that
/// stands for the authors of a row above it on the page is read as their name.
pub fn bases(schema: &AnalysisSchema, rows: &[Vec<FieldAnswer>]) -> Vec<String> {
    let mut before: Vec<String> = Vec::new();
    rows.iter()
        .map(|row| {
            let mut who = list(schema, row, ReferencePart::Authors);
            if who.is_empty() {
                who = list(schema, row, ReferencePart::Editors);
            }
            who = names::resolved(&who, &before).unwrap_or_default();
            if !who.is_empty() {
                before.clone_from(&who);
            }
            base(
                who.first().map(String::as_str),
                &text(schema, row, ReferencePart::Date),
                &text(schema, row, ReferencePart::Title),
            )
        })
        .collect()
}

/// What a reference with its printed words and few other cells gives its key: one the
/// researcher added, or cut from another. The words say the author and the year the cells lack:
/// their first word, and the first year among them.
pub fn base_of_printed(schema: &AnalysisSchema, row: &[FieldAnswer], printed: &str) -> String {
    let words = printed.trim_start_matches(|c: char| !c.is_alphabetic());
    let first = words.split([',', ' ', '\u{A0}', '.']).next();
    let authors = list(schema, row, ReferencePart::Authors);
    let who = authors
        .first()
        .filter(|name| !names::is_dash(name))
        .map(|name| names::read(name).family);
    let date = text(schema, row, ReferencePart::Date);
    base(
        who.as_deref().or(first),
        if date.trim().is_empty() {
            printed
        } else {
            &date
        },
        &text(schema, row, ReferencePart::Title),
    )
}

fn list(schema: &AnalysisSchema, row: &[FieldAnswer], part: ReferencePart) -> Vec<String> {
    let cell = column(schema, part)
        .and_then(|c| row.iter().find(|a| a.key == c.key))
        .map(|a| &a.value);
    match cell {
        Some(FieldValue::List(items)) => items.clone(),
        Some(FieldValue::Text(text)) if !text.trim().is_empty() => vec![text.clone()],
        _ => Vec::new(),
    }
}

fn text(schema: &AnalysisSchema, row: &[FieldAnswer], part: ReferencePart) -> String {
    list(schema, row, part)
        .into_iter()
        .next()
        .unwrap_or_default()
}

fn base(who: Option<&str>, date: &str, title: &str) -> String {
    let who = who
        .map(|name| {
            let name = names::read(name);
            // An organisation's name gives its first word that says something.
            match name.given {
                Some(_) => plain(&name.family),
                None => telling_word(&name.family),
            }
        })
        .unwrap_or_default();
    let year = year_in(date).unwrap_or_default();
    let word = telling_word(title);
    let key = format!("{}{year}{}", cut(&who), cut(&word));
    match key.chars().next() {
        None => "ref".to_string(),
        // Some programs take no key that begins with a figure.
        Some(first) if first.is_ascii_digit() => format!("ref{key}"),
        Some(_) => key,
    }
}

fn cut(word: &str) -> &str {
    word.get(..LONGEST).unwrap_or(word)
}

/// The first word of a text that is no article or preposition, or its first word when all are.
fn telling_word(text: &str) -> String {
    let words: Vec<String> = text
        .split(|c: char| !(c.is_alphanumeric() || is_combining_mark(c)))
        .map(plain)
        .filter(|w| !w.is_empty())
        .collect();
    words
        .iter()
        .find(|w| !EMPTY_WORDS.contains(&w.as_str()))
        .or(words.first())
        .cloned()
        .unwrap_or_default()
}

/// A word in small unaccented letters and figures: `Koné` is `kone`, `Ɗan Fodio` `danfodio`. A
/// letter of a script that has none of them is left out.
fn plain(word: &str) -> String {
    word.nfkd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(char::to_lowercase)
        .flat_map(|c| {
            let written = match c {
                'ß' => "ss",
                'æ' => "ae",
                'œ' => "oe",
                'ø' | 'ɔ' => "o",
                'ł' => "l",
                'đ' | 'ð' | 'ɗ' | 'ɖ' => "d",
                'þ' => "th",
                'ı' => "i",
                'ŋ' | 'ɲ' => "n",
                'ɓ' => "b",
                'ƙ' => "k",
                'ƴ' => "y",
                'ɛ' | 'ə' | 'ǝ' => "e",
                'ƒ' => "f",
                'ɣ' => "g",
                'ʋ' => "v",
                c if c.is_ascii_alphanumeric() => return vec![c],
                _ => "",
            };
            written.chars().collect()
        })
        .collect()
}

/// The keys of a document's rows, each with what gives it ([`bases`]) and when it was read. A
/// key already taken takes a letter: the row read first has none.
pub fn assigned(rows: &[(String, ReadAt)], document: Option<u32>) -> Vec<String> {
    let mut order: Vec<usize> = (0..rows.len()).collect();
    order.sort_by_key(|&i| rows[i].1);
    let mut taken: HashSet<String> = HashSet::with_capacity(rows.len());
    let mut out = vec![String::new(); rows.len()];
    for i in order {
        let base = &rows[i].0;
        let mut key = base.clone();
        let mut n = 0;
        while taken.contains(&key) {
            n += 1;
            key = format!("{base}{}", letters(n));
        }
        taken.insert(key.clone());
        out[i] = match document {
            Some(number) => format!("{key}.{number}"),
            None => key,
        };
    }
    out
}

/// `a` to `z`, then `aa` on: the `n`th, from 1.
fn letters(mut n: u32) -> String {
    let mut out = Vec::new();
    while n > 0 {
        n -= 1;
        out.push(char::from(b'a' + (n % 26) as u8));
        n /= 26;
    }
    out.iter().rev().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(ms: i64, page: u32, number: u32) -> ReadAt {
        (Timestamp(ms), page, number)
    }

    #[test]
    fn a_key_is_the_author_the_year_and_the_first_word_that_says_something() {
        for (who, date, title, key) in [
            (
                Some("Diallo, A."),
                "2019",
                "Archives et mémoire",
                "diallo2019archives",
            ),
            (
                Some("Koné, S."),
                "mars 1998",
                "L’État au Sahel",
                "kone1998etat",
            ),
            (
                Some("Ɗan Fodio, U."),
                "[1806]",
                "Bayān wujūb",
                "danfodio1806bayan",
            ),
            (
                Some("{Ministry of Culture, Burkina Faso}"),
                "2001",
                "The Report",
                "ministry2001report",
            ),
            (None, "2019", "1984", "ref20191984"),
            (None, "n.d.", "Of the", "of"),
            (None, "", "", "ref"),
            // No letter these keys have: the year alone tells it.
            (Some("الجابري، محمد"), "1990", "نقد العقل العربي", "ref1990"),
        ] {
            assert_eq!(base(who, date, title), key, "{who:?} {date} {title}");
        }
        let schema = crate::bibliography::tests::schema();
        for (printed, key) in [
            ("12. Koné, S. (2020). Le Sahel.", "kone2020"),
            ("Banque mondiale. 1999. Rapport.", "banque1999"),
            ("…", "ref"),
        ] {
            assert_eq!(base_of_printed(&schema, &[], printed), key, "{printed}");
        }
        assert_eq!(
            base(Some(&format!("{}, A.", "a".repeat(60))), "2001", ""),
            format!("{}2001", "a".repeat(24))
        );
    }

    #[test]
    fn a_key_taken_takes_a_letter_in_the_order_the_pages_were_read() {
        let rows = vec![
            ("diallo2019archives".to_string(), at(20, 3, 1)),
            // Its page failed at first and was read last.
            ("diallo2019archives".to_string(), at(90, 2, 4)),
            ("diallo2019archives".to_string(), at(20, 3, 2)),
        ];
        assert_eq!(
            assigned(&rows, None),
            [
                "diallo2019archives",
                "diallo2019archivesb",
                "diallo2019archivesa"
            ]
        );
        // Before that page was read, the others had the keys they have now.
        assert_eq!(
            assigned(&[rows[0].clone(), rows[2].clone()], None),
            ["diallo2019archives", "diallo2019archivesa"]
        );
        assert_eq!(assigned(&rows[..1], Some(3)), ["diallo2019archives.3"]);
        assert_eq!(letters(26), "z");
        assert_eq!(letters(27), "aa");
        assert_eq!(letters(703), "aaa");
    }

    #[test]
    fn a_letter_never_makes_a_key_another_row_has() {
        let rows: Vec<_> = ["sahel", "sahela", "sahel", "sahela"]
            .iter()
            .enumerate()
            .map(|(i, base)| (base.to_string(), at(1, 1, i as u32)))
            .collect();
        let keys = assigned(&rows, None);
        let distinct: HashSet<&String> = keys.iter().collect();
        assert_eq!(distinct.len(), keys.len(), "{keys:?}");
    }
}
