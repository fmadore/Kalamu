//! A text as names are looked for in it: folded character by character, each one keeping the
//! bytes it came from, so that a name found is cut from the text as written.

use std::collections::HashMap;

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use crate::timed::unspaced;

/// How a text is searched.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Look {
    /// For a glossary's terms: whole words, with capitals, accents, curly apostrophes and runs
    /// of spaces set aside. What it finds is part of a page's cache key, so that finding more
    /// would have pages already translated paid for again: it stays as it is.
    Terms,
    /// For the names a copy must not hold: also those a hyphen cuts at a line's end, that hold
    /// characters nobody sees, that are written with ligatures, or that a number touches.
    Names,
}

/// One character of a text as matching compares it, with the bytes of the text it stands for.
#[derive(Debug, Clone, Copy)]
pub(super) struct Folded {
    pub c: char,
    pub start: usize,
    pub end: usize,
    /// A hyphen its line ends on, with the line break: part of the name (`Bobo-` `Dioulasso`)
    /// or only cutting it (`Oué-` `draogo`), so a name is found both ways.
    pub cut: bool,
}

/// Characters that show nothing and may stand inside a word: a soft hyphen, zero-width spaces
/// and joiners, marks of direction, and the Arabic stroke that only stretches a word.
pub(super) fn unseen(c: char) -> bool {
    matches!(c,
        '\u{00AD}'
        | '\u{0640}'
        | '\u{180E}'
        | '\u{200B}'..='\u{200F}'
        | '\u{202A}'..='\u{202E}'
        | '\u{2060}'..='\u{206F}'
        | '\u{FEFF}'
    )
}

/// Whether a character stands inside a word without being a letter of it.
pub(super) fn joined(c: char) -> bool {
    is_combining_mark(c) || unseen(c)
}

/// A raised or lowered figure or letter: a note's call beside a name, never part of it.
fn note_call(c: char) -> bool {
    matches!(c,
        '\u{00AA}' | '\u{00B2}' | '\u{00B3}' | '\u{00B9}' | '\u{00BA}'
        | '\u{1D2C}'..='\u{1D6A}'
        | '\u{2070}'..='\u{209C}'
    )
}

/// A hyphen as typed, or as a typesetter or a text reader writes one.
fn hyphen(c: char) -> bool {
    matches!(c, '-' | '\u{2010}'..='\u{2013}' | '\u{2212}')
}

/// A character as matching compares it: lower case, its accents set aside, a curly apostrophe
/// straight. A combining mark gives nothing.
fn fold_char(c: char, look: Look, out: &mut impl FnMut(char)) {
    let c = match c {
        '\u{2019}' | '\u{2018}' | '\u{02BC}' | '\u{2032}' => '\'',
        '`' | '\u{00B4}' if look == Look::Names => '\'',
        _ => c,
    };
    let mut lower = |d: char| {
        if !is_combining_mark(d) {
            d.to_lowercase().for_each(&mut *out);
        }
    };
    match (look, c) {
        (Look::Terms, _) => std::iter::once(c).nfd().for_each(lower),
        (Look::Names, 'œ' | 'Œ') => "oe".chars().for_each(lower),
        (Look::Names, 'æ' | 'Æ') => "ae".chars().for_each(lower),
        // Ligatures, wide letters and the shapes a PDF writes Arabic letters in become the
        // letters they stand for.
        (Look::Names, _) => std::iter::once(c).nfkd().for_each(&mut lower),
    }
}

/// A text folded character by character, each run of spaces and line breaks one space, every
/// folded character keeping the bytes it came from.
pub(super) fn folded(text: &str, look: Look) -> Vec<Folded> {
    let names = look == Look::Names;
    let mut out: Vec<Folded> = Vec::with_capacity(text.len());
    let mut chars = text.char_indices().peekable();
    while let Some((start, c)) = chars.next() {
        let end = start + c.len_utf8();
        let whole = |c: char| Folded {
            c,
            start,
            end,
            cut: false,
        };
        if c.is_whitespace() {
            let in_word = out.len() > 1 && word_char(out[out.len() - 2].c);
            match out.last_mut() {
                Some(last) if last.c == ' ' => last.end = end,
                Some(last) if names && last.c == '-' && (last.cut || in_word) => {
                    last.end = end;
                    last.cut = true;
                }
                _ => out.push(whole(' ')),
            }
            continue;
        }
        if names {
            let line_ends = chars.peek().is_none_or(|(_, next)| next.is_whitespace());
            // A soft hyphen shows only where the line ends on it; `¬` is how some text readers
            // write that hyphen.
            if hyphen(c) || (line_ends && matches!(c, '\u{00AD}' | '\u{00AC}')) {
                out.push(whole('-'));
                continue;
            }
            if note_call(c) {
                out.push(whole('^'));
                continue;
            }
        }
        let before = out.len();
        if !(names && unseen(c)) {
            fold_char(c, look, &mut |f| out.push(whole(f)));
        }
        if out.len() == before
            && let Some(last) = out.last_mut()
        {
            // A mark written apart from its letter belongs to it, as does what shows nothing.
            last.end = end;
        }
    }
    out
}

/// A spelling as matching compares it: folded, its spaces trimmed and made one.
pub(super) fn key(spelling: &str, look: Look) -> String {
    let chars: String = folded(spelling, look).iter().map(|f| f.c).collect();
    chars.trim().to_string()
}

pub(super) fn word_char(c: char) -> bool {
    c.is_alphanumeric()
}

/// Whether two characters side by side are of one word, so that a name does not start or end
/// between them. In a script written without spaces (Chinese, Japanese, Thai, Lao, Khmer,
/// Burmese, Tibetan) a name's neighbours are letters of other words and nothing marks where it
/// ends, so next to such a character it always may.
fn same_word(a: char, b: char) -> bool {
    word_char(a) && word_char(b) && !unspaced(a) && !unspaced(b)
}

/// Whether a name may start at `i`. A number may touch it (a line's or a note's).
pub(super) fn starts(f: &[Folded], i: usize, look: Look) -> bool {
    i == 0 || {
        let (before, first) = (f[i - 1].c, f[i].c);
        !same_word(before, first)
            || (look == Look::Names && before.is_numeric() && first.is_alphabetic())
    }
}

/// Whether a name may end before `end`. A number may touch it (a note's).
pub(super) fn ends(f: &[Folded], end: usize, look: Look) -> bool {
    end == f.len() || {
        let (last, next) = (f[end - 1].c, f[end].c);
        !same_word(last, next) || (look == Look::Names && last.is_alphabetic() && next.is_numeric())
    }
}

/// Where the word that holds the character before `end` ends.
pub(super) fn word_end(f: &[Folded], mut end: usize) -> usize {
    while end < f.len() && same_word(f[end - 1].c, f[end].c) {
        end += 1;
    }
    end
}

/// Where `wanted` ends when the text holds it from `i` on: a hyphen its line ends on is a hyphen
/// of the name, stands for its space, or only cuts it.
fn through(f: &[Folded], i: usize, wanted: &[char]) -> Option<usize> {
    let mut at = i;
    for w in wanted {
        let mut here = f.get(at)?;
        if here.cut && at > i && !matches!(w, '-' | ' ') {
            at += 1;
            here = f.get(at)?;
        }
        if here.c != *w && !(here.cut && *w == ' ') {
            return None;
        }
        at += 1;
    }
    Some(at)
}

/// A spelling the text holds at a place.
#[derive(Debug, Clone, Copy)]
pub(super) struct Match {
    /// Where it ends, among the folded characters.
    pub end: usize,
    /// The number of what it stands for.
    pub number: usize,
    /// Its length, in folded characters.
    pub length: usize,
}

/// What a text is searched for: spellings, each with the number of what it stands for.
pub(super) struct Sought {
    /// By first character, the longest first and, at one length, the lowest number.
    by_first: HashMap<char, Vec<(Vec<char>, usize)>>,
}

impl Sought {
    pub fn of<'a>(spellings: impl IntoIterator<Item = (usize, &'a str)>, look: Look) -> Self {
        let mut by_first: HashMap<char, Vec<(Vec<char>, usize)>> = HashMap::new();
        for (number, spelling) in spellings {
            let chars: Vec<char> = key(spelling, look).chars().collect();
            // One letter alone would be found in a word of the language wherever it stands.
            if chars.iter().filter(|c| word_char(**c)).count() < 2 {
                continue;
            }
            if let Some(first) = chars.first() {
                by_first.entry(*first).or_default().push((chars, number));
            }
        }
        for wanted in by_first.values_mut() {
            wanted.sort_by(|a, b| b.0.len().cmp(&a.0.len()).then(a.1.cmp(&b.1)));
        }
        Self { by_first }
    }

    /// The spellings the text holds from `i` on, the longest first.
    pub fn at<'a>(&'a self, f: &'a [Folded], i: usize) -> impl Iterator<Item = Match> + 'a {
        let here = self.by_first.get(&f[i].c).into_iter().flatten();
        here.filter_map(move |(chars, number)| {
            Some(Match {
                end: through(f, i, chars)?,
                number: *number,
                length: chars.len(),
            })
        })
    }
}
