//! A text's words, as a concordance counts and compares them: runs of letters and digits, with
//! the marks written on them. What stands between two words (spaces, punctuation, an
//! apostrophe, a hyphen) belongs to neither, so `l'Union` is two words, as `porte-parole` is.
//! A script written without spaces between words gives a word per character. The tags of a table
//! a model wrote in HTML are no words ([`shown`]).
//!
//! Arabic vowel marks and the way a letter is drawn never tell two words apart; capitals do only
//! when asked to, and accents unless asked not to.

use kalamu_core::letters::{joined, shaped_mark, unseen};
use kalamu_core::table_tags::{JOINER, blanked};
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use crate::fold::{drawn, letters, unspaced};

/// How two words are compared.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Spelling {
    /// Accents set aside: `élève` is `eleve`.
    pub any_accent: bool,
    /// Capitals told apart: `Etat` is not `etat`.
    pub case: bool,
    /// The spellings of early print taken as one: u and v; i, j and y; the long s; ss and ß; a
    /// word broken across two lines.
    pub old: bool,
}

/// One word: where it stands, `[start, end)` in characters. A word broken across two lines runs
/// over the hyphen and the line break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Word {
    pub start: usize,
    pub end: usize,
}

/// The characters of a text whose words are read: spaces for a table's tags ([`blanked`]).
pub(crate) fn shown(text: &str) -> Vec<char> {
    blanked(text).chars().collect()
}

/// Some of a text's characters ([`shown`]) as they are read, on one line.
pub(crate) fn line(text: &[char]) -> String {
    let read: String = text.iter().filter(|c| **c != JOINER).collect();
    read.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The words of a text ([`shown`]), in order.
pub(crate) fn words(text: &[char], old: bool) -> Vec<Word> {
    let mut out: Vec<Word> = Vec::new();
    let mut i = 0;
    while i < text.len() {
        if !letter(text[i]) {
            i += 1;
            continue;
        }
        let start = i;
        let alone = unspaced(text[i]);
        i += 1;
        while i < text.len()
            && ((!alone && text[i].is_alphanumeric() && !unspaced(text[i])) || joined(text[i]))
        {
            i += 1;
        }
        // What shows nothing after the last letter is not of the word.
        while unseen(text[i - 1]) {
            i -= 1;
        }
        if old
            && let Some(last) = out.last_mut()
            && text[start].is_lowercase()
            && broken(&text[last.end..start])
        {
            last.end = i;
            continue;
        }
        out.push(Word { start, end: i });
    }
    out
}

/// A letter or a digit: a word starts with one.
fn letter(c: char) -> bool {
    c.is_alphanumeric() && !joined(c)
}

/// Whether what stands between two words is a hyphen at the end of a line.
fn broken(between: &[char]) -> bool {
    matches!(
        between.first(),
        Some('-' | '\u{2010}' | '\u{2011}' | '¬' | '=')
    ) && between[1..].iter().all(|c| c.is_whitespace())
        && between.contains(&'\n')
}

/// How many words a text holds.
pub(crate) fn count(text: &str) -> u32 {
    words(&shown(text), false).len() as u32
}

/// Arabic's vowel marks, which most texts leave out.
fn vowel_mark(c: char) -> bool {
    is_combining_mark(c) && matches!(c, '\u{600}'..='\u{6FF}')
}

/// A word, or part of one, as it is compared.
pub(crate) fn key(word: &[char], spelling: Spelling, out: &mut Vec<char>) {
    out.clear();
    if word.iter().all(char::is_ascii_lowercase) {
        // Most of a Latin text: nothing to compose or lower.
        out.extend(word.iter().map(|c| if spelling.old { old(*c) } else { *c }));
        return;
    }
    let mut put = |c: char| {
        if spelling.old {
            match c {
                'ß' => out.extend(['s', 's']),
                c => out.push(old(c)),
            }
        } else {
            out.push(c);
        }
    };
    let lower = |c: char| {
        let small = (!spelling.case).then(|| c.to_lowercase());
        let kept = spelling.case.then_some(c);
        small.into_iter().flatten().chain(kept)
    };
    let kept = |c: &char| {
        (c.is_alphanumeric() && !unseen(*c) && !shaped_mark(*c))
            || (is_combining_mark(*c) && *c != JOINER)
    };
    let undrawn: Vec<char>;
    let word = if word.iter().any(|c| drawn(*c)) {
        undrawn = word
            .iter()
            .copied()
            .filter(kept)
            .flat_map(letters)
            .collect();
        undrawn.as_slice()
    } else {
        word
    };
    let letters = word.iter().copied().filter(kept);
    // Composed first, so that an accent typed apart is the letter it makes, then a mark that
    // stays apart is a vowel mark or, when accents do not count, any.
    if spelling.any_accent {
        letters
            .nfd()
            .filter(|c| !is_combining_mark(*c))
            .flat_map(lower)
            .for_each(&mut put);
    } else {
        letters
            .nfc()
            .filter(|c| !vowel_mark(*c))
            .flat_map(lower)
            .for_each(&mut put);
    }
}

fn old(c: char) -> char {
    match c {
        'v' => 'u',
        'j' | 'y' => 'i',
        'ſ' => 's',
        c => c,
    }
}

/// A word looked for: letters, and `*` for any number of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Pattern {
    /// The runs of letters between stars, as [`key`] writes them; the first and last empty when
    /// the word begins or ends with a star.
    runs: Vec<Vec<char>>,
    /// The same runs as typed, for the index.
    pub typed: Vec<String>,
}

impl Pattern {
    /// The words of what was typed, each a pattern.
    pub fn read(typed: &str, spelling: Spelling) -> Vec<Self> {
        let mut out = Vec::new();
        let chars: Vec<char> = typed.chars().collect();
        let mut i = 0;
        let starts = |c: char| c == '*' || letter(c);
        let part = |c: char| c == '*' || c.is_alphanumeric() || joined(c);
        while i < chars.len() {
            if !starts(chars[i]) {
                i += 1;
                continue;
            }
            let start = i;
            let alone = unspaced(chars[i]);
            i += 1;
            while i < chars.len()
                && (joined(chars[i]) || (!alone && part(chars[i]) && !unspaced(chars[i])))
            {
                i += 1;
            }
            let runs: Vec<&[char]> = chars[start..i].split(|c| *c == '*').collect();
            out.push(Self {
                runs: runs
                    .iter()
                    .map(|run| {
                        let mut k = Vec::new();
                        key(run, spelling, &mut k);
                        k
                    })
                    .collect(),
                typed: runs.iter().map(|run| run.iter().collect()).collect(),
            });
        }
        out
    }

    /// Whether it says anything of the word: a star alone takes any.
    pub fn says(&self) -> bool {
        self.runs.iter().any(|r| !r.is_empty())
    }

    pub fn has_star(&self) -> bool {
        self.runs.len() > 1
    }

    pub fn takes(&self, word: &[char]) -> bool {
        let [first, middle @ .., last] = self.runs.as_slice() else {
            return self.runs.first().is_some_and(|only| only == word);
        };
        let Some(mut rest) = word.strip_prefix(first.as_slice()) else {
            return false;
        };
        for run in middle.iter().filter(|r| !r.is_empty()) {
            let Some(at) = rest.windows(run.len()).position(|w| w == run.as_slice()) else {
                return false;
            };
            rest = &rest[at + run.len()..];
        }
        rest.ends_with(last)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn split(text: &str, old: bool) -> Vec<String> {
        let chars: Vec<char> = text.chars().collect();
        words(&chars, old)
            .into_iter()
            .map(|w| chars[w.start..w.end].iter().collect())
            .collect()
    }

    fn same(a: &str, b: &str, spelling: Spelling) -> bool {
        let of = |t: &str| {
            let mut k = Vec::new();
            key(&t.chars().collect::<Vec<_>>(), spelling, &mut k);
            k
        };
        of(a) == of(b)
    }

    fn takes(pattern: &str, word: &str) -> bool {
        let mut k = Vec::new();
        key(
            &word.chars().collect::<Vec<_>>(),
            Spelling::default(),
            &mut k,
        );
        let read = Pattern::read(pattern, Spelling::default());
        assert_eq!(read.len(), 1, "{pattern}");
        read[0].takes(&k)
    }

    #[test]
    fn a_word_is_a_run_of_letters_and_the_marks_on_them() {
        assert_eq!(
            split("L'Union, porte-parole.", false),
            ["L", "Union", "porte", "parole"]
        );
        assert_eq!(split("قَالَ الشَّيْخُ", false), ["قَالَ", "الشَّيْخُ"]);
        assert_eq!(
            split("清真寺 à Paris", false),
            ["清", "真", "寺", "à", "Paris"]
        );
        assert_eq!(split("mis-\nsion", false), ["mis", "sion"]);
        assert_eq!(
            split("mis-\n  sion et porte-parole", true),
            ["mis-\n  sion", "et", "porte", "parole"]
        );
        // Stretched, broken by a soft hyphen or read both ways, a word is still one; a stroke or
        // a mark on its own is none.
        assert_eq!(
            split("الإســلام ـ محمد\u{200F} Ouaga\u{AD}dougou \u{FE76}", false),
            ["الإســلام", "محمد", "Ouaga\u{AD}dougou"]
        );
        // A line that ends on a hyphen before a name is not a word cut in two.
        assert_eq!(split("Saint-\nLouis", true), ["Saint", "Louis"]);
    }

    #[test]
    fn accents_tell_words_apart_unless_asked_not_to() {
        let strict = Spelling::default();
        assert!(same("Élève", "élève", strict));
        assert!(same("e\u{301}cole", "école", strict));
        assert!(!same("élève", "eleve", strict));
        assert!(same("الشَّيْخُ", "الشيخ", strict));
        assert!(!same("أمير", "امير", strict));
        let case = Spelling {
            case: true,
            ..strict
        };
        assert!(same("État", "État", case) && !same("État", "état", case));
        let any = Spelling {
            any_accent: true,
            ..Spelling::default()
        };
        assert!(same("élève", "ELEVE", any));
        assert!(same("أمير", "امير", any));
    }

    #[test]
    fn the_way_a_letter_is_drawn_never_tells_words_apart() {
        let strict = Spelling::default();
        for (a, b) in [
            ("ﻣﺤﻤﺪ", "محمد"),
            ("ﻣﹸﺤﹶﻤﱠﺪ", "محمد"),
            ("الإســلام", "الإسلام"),
            ("ﷲ", "الله"),
            ("oﬃce", "office"),
            ("XIXᵉ", "XIXe"),
            ("Ouaga\u{AD}dougou", "Ouagadougou"),
        ] {
            assert!(same(a, b, strict), "{a} {b}");
        }
        // The hamza is a letter's own, in a PDF's shapes too.
        assert!(same("ﺃﻣﻴﺮ", "أمير", strict) && !same("ﺃﻣﻴﺮ", "امير", strict));
        assert!(takes("*ﻣﺤﻤﺪ*", "بمحمد") && takes("محمد", "ﻣﺤﻤﺪ"));
        // The space that shows nothing, which Thai is often written with, is no word typed.
        let typed = |t: &str| Pattern::read(t, strict).len();
        assert_eq!(typed("ไป\u{200B}มา"), typed("ไปมา"));
        assert_eq!(typed("\u{200B}ไป"), typed("ไป"));
        assert_eq!(typed("\u{FEFF}北京"), typed("北京"));
        // Standalone invisible/joined marks (RTL mark, tatweel, soft hyphen, shaped vowel)
        // never become empty patterns that make a phrase match nothing.
        for phrase in [
            "الشيخ \u{200F} محمد",
            "محمد،\u{200F} علي",
            "الشيخ ـ محمد",
            "الشيخ \u{FE76} محمد",
            "UNIVERSITY \u{00AD} OF NEBRASKA",
        ] {
            let patterns = Pattern::read(phrase, strict);
            assert!(
                patterns.iter().all(Pattern::says),
                "empty pattern in {phrase:?}: {patterns:?}"
            );
        }
    }

    #[test]
    fn the_spellings_of_early_print_are_one() {
        let old = Spelling {
            old: true,
            ..Spelling::default()
        };
        for (a, b) in [
            ("vniuers", "univers"),
            ("iuſtice", "justice"),
            ("roy", "roi"),
            ("groß", "gross"),
        ] {
            assert!(same(a, b, old), "{a} {b}");
            assert!(!same(a, b, Spelling::default()), "{a} {b}");
        }
    }

    #[test]
    fn a_star_stands_for_any_letters() {
        assert!(takes("laïc*", "laïcité"));
        assert!(takes("laïc*", "laïc"));
        assert!(!takes("laïc*", "laïque"));
        assert!(takes("*مسجد*", "بالمسجد"));
        assert!(takes("a*b*c", "axxbyyc"));
        assert!(!takes("ab*ba", "aba"));
        assert!(!takes("union", "réunion"));
        assert!(!Pattern::read("*", Spelling::default())[0].says());
    }
}
