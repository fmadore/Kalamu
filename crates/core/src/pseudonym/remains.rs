//! What a pseudonymised copy still holds of the names it replaces: a surname or a first name on
//! its own, a name joined to another word. Never replaced by rule, since another person may
//! bear it: marked where it stands and listed, for the researcher to decide.

use std::collections::{BTreeSet, HashMap, HashSet};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::matching::{
    Folded, Look, Match, Sought, ends, folded, joined, key, starts, unseen, word_char, word_end,
};
use super::{Applied, Piece, Rule, apply, push_text};
use crate::EntryId;
use crate::timed::unspaced;

/// Words this short may be a surname (`Bâ`, `Sy`) or an article (`La`, `El`).
const SHORT: usize = 3;

/// A word still in a copy that is part of a name it replaces.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Remain {
    /// As the text writes it, the first time: whole, where a line's end cuts it.
    pub written: String,
    pub times: u32,
    /// The names it is part of, one per entry: a surname two people share is part of both.
    pub of: Vec<PartOf>,
}

/// A replaced name a word is part of.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PartOf {
    pub entry: EntryId,
    /// The spelling of the entry that holds the word.
    pub name: String,
    pub replacement: String,
}

/// A word of the names replaced, or several that follow each other in one, and the rules whose
/// names hold it with the first spelling that does.
struct Part {
    words: String,
    of: Vec<(usize, String)>,
}

/// Where the words of a spelling start and end: between spaces ("Jean-Baptiste", "N'Diaye"), and
/// between any two marks ("Jean", "Baptiste", "Diaye").
fn words(spelling: &str, apart: impl Fn(char) -> bool) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = Vec::new();
    let mut open: Option<usize> = None;
    let mut last = 0;
    for (at, c) in spelling.char_indices() {
        if word_char(c) {
            open.get_or_insert(at);
            last = at + c.len_utf8();
        } else if joined(c) {
            last = at + c.len_utf8();
        } else if apart(c)
            && let Some(from) = open.take()
        {
            out.push((from, last));
        }
    }
    out.extend(open.map(|from| (from, last)));
    out
}

/// Whether a word of a spelling may be looked for on its own: two letters at least, three in a
/// script that has no capitals and writes its articles and links as words (`بن`), and a capital
/// where the spelling has some: not *de* in "Jeanne de Souza".
fn may_stand_alone(word: &str, capitals: bool) -> bool {
    let Some(first) = word.chars().next() else {
        return false;
    };
    let cased = first.is_lowercase() || first.is_uppercase();
    let least = if cased || unspaced(first) { 2 } else { SHORT };
    !(capitals && first.is_lowercase())
        && word.chars().filter(|c| c.is_alphabetic()).count() >= least
}

/// The parts of every spelling, each once: its words, and those that follow each other when the
/// first and the last may stand alone ("Hampâté Bâ" in "Amadou Hampâté Bâ").
fn parts(rules: &[Rule]) -> Vec<Part> {
    let mut out: Vec<Part> = Vec::new();
    let mut by_words: HashMap<String, usize> = HashMap::new();
    let mut add = |words: &str, number: usize, spelling: &String| {
        let at = *by_words.entry(key(words, Look::Names)).or_insert_with(|| {
            out.push(Part {
                words: words.to_string(),
                of: Vec::new(),
            });
            out.len() - 1
        });
        if !out[at].of.iter().any(|(n, _)| *n == number) {
            out[at].of.push((number, spelling.clone()));
        }
    };
    for (number, rule) in rules.iter().enumerate() {
        for spelling in &rule.spellings {
            let capitals = spelling.chars().any(char::is_uppercase);
            let alone = |(from, to): (usize, usize)| may_stand_alone(&spelling[from..to], capitals);
            let whole: Vec<_> = words(spelling, char::is_whitespace);
            for (n, first) in whole.iter().enumerate().filter(|(_, w)| alone(**w)) {
                for last in whole[n..].iter().filter(|w| alone(**w)) {
                    add(&spelling[first.0..last.1], number, spelling);
                }
            }
            for word in words(spelling, |_| true).into_iter().filter(|w| alone(*w)) {
                add(&spelling[word.0..word.1], number, spelling);
            }
        }
    }
    out
}

fn sought(parts: &[Part]) -> Sought {
    let words = parts.iter().map(|p| p.words.as_str());
    Sought::of(words.enumerate(), Look::Names)
}

/// Whether the character `at` stands for is written small.
fn small(text: &str, at: Folded) -> bool {
    text[at.start..]
        .chars()
        .next()
        .is_some_and(char::is_lowercase)
}

/// A stretch of a text without the hyphens and line breaks that cut it, nor what shows nothing.
fn whole(text: &str, f: &[Folded]) -> String {
    let mut out = String::new();
    let mut last = None;
    // A ligature is several folded characters standing for the same bytes.
    for c in f.iter().filter(|c| !c.cut) {
        if last.replace(c.start) != Some(c.start) {
            let written = text[c.start..c.end].chars().filter(|c| !unseen(*c));
            out.extend(written.map(|c| if c.is_whitespace() { ' ' } else { c }));
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// How a text writes the words looked for.
struct Writing {
    /// It begins some of its words with a capital, so a small one marks an ordinary word: `rose`
    /// beside "Rose". False for a transcript written without any.
    capitals: bool,
    /// Short words it also writes small, folded, taken for articles and links (`La`, `la`).
    ordinary: HashSet<String>,
}

impl Writing {
    fn of(pieces: &[Piece]) -> Self {
        let (mut large, mut little) = (0usize, 0usize);
        let mut ordinary = HashSet::new();
        for text in texts(pieces) {
            let f = folded(text, Look::Names);
            let mut i = 0;
            while i < f.len() {
                if !word_char(f[i].c) {
                    i += 1;
                    continue;
                }
                let end = word_end(&f, i + 1);
                // Half a word cut at a line's end is no word of its own.
                let half = (i > 0 && f[i - 1].cut) || (end < f.len() && f[end].cut);
                if small(text, f[i]) {
                    little += 1;
                    if end - i <= SHORT && !half {
                        ordinary.insert(f[i..end].iter().map(|c| c.c).collect());
                    }
                } else {
                    large += 1;
                }
                i = end;
            }
        }
        Self {
            // One word in a hundred is less than its sentences and names would give.
            capitals: large * 100 >= little,
            ordinary,
        }
    }

    /// Whether a word found, `length` letters long and written small or not, may be a name.
    fn may_be_a_name(&self, words: &str, length: usize, small: bool) -> bool {
        if small && (self.capitals || length <= SHORT) {
            return false;
        }
        length > SHORT || !self.ordinary.contains(&key(words, Look::Names))
    }
}

fn texts(pieces: &[Piece]) -> impl Iterator<Item = &str> {
    pieces.iter().filter_map(|p| match p {
        Piece::Text { text } => Some(text.as_str()),
        Piece::Part { .. } | Piece::Name { .. } => None,
    })
}

/// The part the text holds at `i`: whole, or the beginning of a longer word when the part is
/// long enough to say something (`Ouédraogos`, `MoussaOuédraogo`). Its match, and its end.
fn part_at(sought: &Sought, f: &[Folded], i: usize) -> Option<(Match, usize)> {
    if !starts(f, i, Look::Names) {
        return None;
    }
    let mut joined = None;
    for m in sought.at(f, i) {
        if ends(f, m.end, Look::Names) {
            return Some((m, m.end));
        }
        if joined.is_none() && m.length > SHORT {
            joined = Some((m, word_end(f, m.end)));
        }
    }
    joined
}

/// Marks, in the text of a copy, the words that are part of a name it replaces, and lists them,
/// the most frequent first. Names left as written are the researcher's choice, and not listed.
pub fn remains(copy: &mut Applied, rules: &[Rule]) -> Vec<Remain> {
    let parts = parts(rules);
    let sought = sought(&parts);
    let writing = Writing::of(&copy.pieces);
    let mut listed: Vec<Remain> = Vec::new();
    let mut by_word: HashMap<String, usize> = HashMap::new();
    let mut pieces = Vec::with_capacity(copy.pieces.len());
    for piece in std::mem::take(&mut copy.pieces) {
        let Piece::Text { text } = piece else {
            pieces.push(piece);
            continue;
        };
        let f = folded(&text, Look::Names);
        let (mut i, mut written_to) = (0, 0);
        while i < f.len() {
            let found = part_at(&sought, &f, i).filter(|(m, _)| {
                writing.may_be_a_name(&parts[m.number].words, m.length, small(&text, f[i]))
            });
            let Some((m, end)) = found else {
                i += 1;
                continue;
            };
            let (from, to) = (f[i].start, f[end - 1].end);
            let shown = if end == m.end && f[i..end].iter().any(|c| c.cut) {
                parts[m.number].words.clone()
            } else {
                whole(&text, &f[i..end])
            };
            let at = *by_word.entry(key(&shown, Look::Names)).or_insert_with(|| {
                listed.push(Remain {
                    written: shown,
                    times: 0,
                    of: parts[m.number]
                        .of
                        .iter()
                        .map(|(rule, name)| PartOf {
                            entry: rules[*rule].entry,
                            name: name.clone(),
                            replacement: rules[*rule].replacement.clone(),
                        })
                        .collect(),
                });
                listed.len() - 1
            });
            listed[at].times += 1;
            push_text(&mut pieces, &text[written_to..from]);
            pieces.push(Piece::Part {
                written: text[from..to].to_string(),
            });
            written_to = to;
            i = end;
        }
        push_text(&mut pieces, &text[written_to..]);
    }
    copy.pieces = pieces;
    listed.sort_by_key(|r| std::cmp::Reverse(r.times));
    listed
}

/// The entries of the names a title still holds part of, whatever its capitals and wherever in a
/// word: a file's name often has none, and puts an initial before a surname (`mtraore`).
fn left_in_title(copy: &Applied, rules: &[Rule]) -> BTreeSet<usize> {
    let parts = parts(rules);
    let sought = sought(&parts);
    let mut out = BTreeSet::new();
    for text in texts(&copy.pieces) {
        let f = folded(text, Look::Names);
        for i in 0..f.len() {
            let found = part_at(&sought, &f, i)
                .map(|(m, _)| m)
                .filter(|m| m.length >= SHORT || !small(text, f[i]))
                .or_else(|| sought.at(&f, i).find(|m| m.length > SHORT));
            if let Some(m) = found {
                out.extend(parts[m.number].of.iter().map(|(rule, _)| *rule));
            }
        }
    }
    out
}

/// A document's title as its copy carries it, in its file's name and to the model that reads it:
/// its names replaced, also where a file's name writes them with `_`, `-` or `.` between their
/// words. When part of a name would still stand in it, nothing of it is kept but the
/// replacements of the names it holds, since nobody checks a title as they do the copy's text.
pub fn copied_title(title: &str, rules: &[Rule]) -> String {
    let none = BTreeSet::new();
    let as_written = apply(title, rules, &none);
    let mut left = left_in_title(&as_written, rules);
    if left.is_empty() {
        return as_written.text();
    }
    let spaced: String = title
        .chars()
        .map(|c| if matches!(c, '_' | '-' | '.') { ' ' } else { c })
        .collect();
    let spaced = apply(&spaced, rules, &none);
    left = left_in_title(&spaced, rules);
    if left.is_empty() {
        let text = spaced.text();
        return text.split_whitespace().collect::<Vec<_>>().join(" ");
    }
    let found = |rule: &Rule| spaced.found.iter().any(|f| f.entry == rule.entry);
    let mut names: Vec<&str> = Vec::new();
    for (number, rule) in rules.iter().enumerate() {
        if (left.contains(&number) || found(rule)) && !names.contains(&rule.replacement.as_str()) {
            names.push(&rule.replacement);
        }
    }
    names.join(", ")
}
