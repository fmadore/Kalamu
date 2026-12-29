//! A page's text line by line, from its letters and where they stand ([`super::letters`]). Many
//! files write no space between two words, only place them apart, and Arabic from the left, as it
//! is seen: the page says what the order of its letters does not.

use std::collections::HashMap;

use kalamu_core::accents;
use kalamu_core::direction::{as_read, right_to_left};
use kalamu_core::letters::joined;
use unicode_normalization::UnicodeNormalization;

use super::letters::{Drawn, Letter, is_mark};

/// How far a letter may stand from its line, in shares of its own size, and be on it still: an
/// exponent, or the figure of a note.
const SAME_LINE: f64 = 0.7;
/// A gap between two letters read as a space, in shares of their size: a word space is a fifth
/// of it at the least, and letters are set apart by less.
const WORD_GAP: f64 = 0.15;
/// Letters all set apart by as much as this, as in a title, are those of one word.
const SPACED_OUT: f64 = 0.35;
/// Between two characters of a script that puts no space between words, a line set wide has
/// gaps that say nothing.
const UNSPACED_GAP: f64 = 0.5;
/// How near one another two letters are one letter drawn twice, for a bold the font has not or
/// for its edge, in shares of their size; and the farthest they are looked at for it, in points.
const TWICE: f64 = 0.1;
const FARTHEST: f64 = 8.0;
/// How many letters on each side of a space or a mark are looked at for the one it goes with.
const BESIDE: usize = 8;

/// The text of a page whose letters these are, in the order the file writes its lines.
pub(super) fn text(letters: Vec<Letter>) -> String {
    let lines = columns(lines(once(letters)));
    let whole: String = lines
        .iter()
        .flat_map(|line| line.iter().map(|letter| letter.text.as_str()))
        .collect();
    let block = right_to_left(&whole);
    let read = |by_place: bool| {
        let mut out = String::new();
        for line in &lines {
            let text = line_text(line, block, by_place, &out);
            let text = text.trim();
            if !text.is_empty() {
                if !out.is_empty() {
                    out.push('\n');
                }
                out.push_str(text);
            }
        }
        out
    };
    let text = read(true);
    // The words a scan was given may be written in the order they are read, from the left like
    // any other: their places say nothing then.
    let text = if block && backwards(&text) {
        read(false)
    } else {
        text
    };
    accents::joined(&text)
}

/// The letters without those drawn a second time.
fn once(letters: Vec<Letter>) -> Vec<Letter> {
    let cell = |at: f64| (at / FARTHEST).floor() as i64;
    let mut drawn: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    let mut out: Vec<Letter> = Vec::with_capacity(letters.len());
    for letter in letters {
        if letter.text.trim().is_empty() {
            out.push(letter);
            continue;
        }
        let near = (letter.size * TWICE).min(FARTHEST);
        let cells = |at: f64| cell(at - near)..=cell(at + near);
        let same = |other: &Letter| {
            other.text == letter.text
                && other.along == letter.along
                && (other.from - letter.from).abs() < near
                && (other.across - letter.across).abs() < near
                && (other.size - letter.size).abs() < near
        };
        let twice = cells(letter.from).any(|x| {
            cells(letter.across).any(|y| {
                drawn
                    .get(&(x, y))
                    .is_some_and(|all| all.iter().any(|&at| same(&out[at])))
            })
        });
        if !twice {
            let at = (cell(letter.from), cell(letter.across));
            drawn.entry(at).or_default().push(out.len());
            out.push(letter);
        }
    }
    out
}

/// The letters written one after the other at one height, line by line.
fn lines(letters: Vec<Letter>) -> Vec<Vec<Letter>> {
    let mut out: Vec<Vec<Letter>> = Vec::new();
    // The way the line goes and the height of the last letter that shows.
    let mut last: Option<((f64, f64), f64)> = None;
    for letter in letters {
        let blank = letter.text.trim().is_empty();
        let same = last.is_some_and(|(along, across)| {
            let turned = (along.0 - letter.along.0).abs() + (along.1 - letter.along.1).abs();
            turned < 0.01 && (across - letter.across).abs() < letter.size * SAME_LINE
        });
        if !(blank && same) {
            last = Some((letter.along, letter.across));
        }
        match out.last_mut() {
            Some(line) if same => line.push(letter),
            _ => out.push(vec![letter]),
        }
    }
    out
}

/// The lines, those of one character each that go down the page made one: a column of Chinese or
/// Japanese written from the top.
fn columns(lines: Vec<Vec<Letter>>) -> Vec<Vec<Letter>> {
    let below = |a: &[Letter], b: &[Letter]| {
        let ([a], [b]) = (a, b) else {
            return false;
        };
        let down = (a.across - b.across) / a.size.max(b.size);
        let aside = ((a.from + a.to) - (b.from + b.to)) / 2.0;
        unspaced(&a.text)
            && unspaced(&b.text)
            && a.along == b.along
            && (0.5..1.8).contains(&down)
            && aside.abs() < a.size * 0.6
    };
    let mut out: Vec<Vec<Letter>> = Vec::with_capacity(lines.len());
    let mut lines = lines.into_iter().peekable();
    while let Some(line) = lines.next() {
        let mut column = vec![line];
        while let Some(next) =
            lines.next_if(|next| column.last().is_some_and(|last| below(last, next)))
        {
            column.push(next);
        }
        // Two of them may be two short lines.
        if column.len() < 3 {
            out.append(&mut column);
            continue;
        }
        let mut letters: Vec<Letter> = column.into_iter().flatten().collect();
        for (place, letter) in letters.iter_mut().enumerate() {
            letter.from = place as f64 * letter.size;
            letter.to = letter.from + letter.size;
        }
        out.push(letters);
    }
    out
}

/// Whether every character of `text` is of a script that puts no space between words, or stands
/// among them: Chinese, Japanese, and their signs.
fn unspaced(text: &str) -> bool {
    !text.is_empty()
        && text.chars().all(|c| {
            matches!(c,
                '\u{2E80}'..='\u{31FF}'
                | '\u{3400}'..='\u{4DBF}'
                | '\u{4E00}'..='\u{9FFF}'
                | '\u{F900}'..='\u{FAFF}'
                | '\u{FE30}'..='\u{FE4F}'
                | '\u{FF00}'..='\u{FFEF}'
                | '\u{20000}'..='\u{3FFFF}'
            )
        })
}

/// A line's text in the order it is read, in a page that reads from the right (`block`) or not:
/// from the places of its letters, or in the order they are written. `before` is the page's text
/// until there.
fn line_text(line: &[Letter], block: bool, by_place: bool, before: &str) -> String {
    let written: String = line.iter().map(|letter| letter.text.as_str()).collect();
    let (right, left) = sides(&written);
    // A line of a page read from the right that holds figures alone is one of its lines, and so
    // is one that ends, on its left, with the full stop of an Arabic sentence.
    let own = right > 0 || (block && (left == 0 || stops_on_the_left(line)));
    if !own || !by_place {
        let letters = with_accents(line);
        let letters: Vec<&Letter> = letters.iter().collect();
        let shown = (0..letters.len()).filter(|&at| !covered(at, &letters));
        let units: Vec<Unit> = shown.map(|at| Unit::alone(letters[at])).collect();
        return spaced(&units, line, false).concat();
    }
    let units = seen(line);
    let seen = spaced(&units, line, true);
    let seen: Vec<&str> = seen.iter().map(String::as_str).collect();
    as_read(&seen, right > left || block, before)
}

/// How many letters of `text` are read from the right, and from the left.
fn sides(text: &str) -> (usize, usize) {
    let mut one = [0; 4];
    text.chars().fold((0, 0), |(right, left), c| {
        let c = &*c.encode_utf8(&mut one);
        if right_to_left(c) {
            (right + 1, left)
        } else {
            (
                right,
                left + usize::from(c.chars().all(char::is_alphabetic)),
            )
        }
    })
}

/// Whether the leftmost sign of `line` is one that ends a sentence or cuts it, which no line read
/// from the left starts with.
fn stops_on_the_left(line: &[Letter]) -> bool {
    line.iter()
        .filter(|letter| !letter.text.trim().is_empty())
        .min_by(|a, b| a.from.total_cmp(&b.from))
        .is_some_and(|first| matches!(first.text.as_str(), "." | "," | ";" | ":" | "!" | "،" | "؛"))
}

/// A letter with the marks it bears, or a sign, a figure or a space.
struct Unit<'a> {
    text: String,
    letter: &'a Letter,
}

impl<'a> Unit<'a> {
    fn alone(letter: &'a Letter) -> Self {
        Self {
            text: letter.text.clone(),
            letter,
        }
    }

    fn blank(&self) -> bool {
        self.text.trim().is_empty()
    }
}

/// The line from its left, each letter with its marks and each bracket as it is seen.
fn seen(line: &[Letter]) -> Vec<Unit<'_>> {
    let mut letters: Vec<&Letter> = line.iter().filter(|l| !l.text.is_empty()).collect();
    letters.sort_by(|a, b| middle(a).total_cmp(&middle(b)));
    let (marks, bases): (Vec<&Letter>, Vec<&Letter>) = letters
        .into_iter()
        .partition(|letter| is_mark(&letter.text));
    let mut units: Vec<Unit<'_>> = (0..bases.len())
        .filter(|&at| !covered(at, &bases))
        .map(|at| {
            let base = bases[at];
            let mut unit = Unit::alone(base);
            if stretches(at, &bases) {
                unit.text.clear();
            } else if let Some(c) = unit.text.chars().next() {
                match base.drawn {
                    Drawn::Opens => unit.text = hollow(c, true).to_string(),
                    Drawn::Closes => unit.text = hollow(c, false).to_string(),
                    Drawn::AsSaid | Drawn::Stroke => {}
                }
            }
            unit
        })
        .collect();
    for mark in marks {
        let at = middle(mark);
        let away = |unit: &Unit<'_>| {
            let letter = unit.letter;
            (letter.from - at).max(at - letter.to).max(0.0)
        };
        let next = units.partition_point(|unit| middle(unit.letter) < at);
        let base = units
            .iter_mut()
            .take(next + BESIDE)
            .skip(next.saturating_sub(BESIDE))
            .filter(|unit| !unit.blank())
            .min_by(|a, b| away(a).total_cmp(&away(b)));
        match base {
            Some(base) => base.text.push_str(&mark.text),
            None => units.push(Unit::alone(mark)),
        }
    }
    units
}

fn middle(letter: &Letter) -> f64 {
    (letter.from + letter.to) / 2.0
}

/// Whether the letter at `at` is a space that others of the line hide: one written between two
/// letters that were then drawn over it, or after two drawn as one.
fn covered(at: usize, letters: &[&Letter]) -> bool {
    let blank = letters[at];
    if !blank.text.trim().is_empty() {
        return false;
    }
    let beside = &letters[at.saturating_sub(BESIDE)..letters.len().min(at + BESIDE + 1)];
    let over: Vec<f64> = beside
        .iter()
        .filter(|letter| !letter.text.trim().is_empty())
        .map(|letter| letter.to.min(blank.to) - letter.from.max(blank.from))
        .filter(|over| *over >= 0.0)
        .collect();
    !over.is_empty() && over.iter().sum::<f64>() >= 0.9 * (blank.to - blank.from)
}

/// Whether the letter at `at` is a stroke between two letters of an Arabic word, which only
/// stretches it to fill its line. One at the end of a word is written on purpose (`هـ`).
fn stretches(at: usize, letters: &[&Letter]) -> bool {
    let stroke = |letter: &Letter| letter.drawn == Drawn::Stroke || letter.text == "\u{640}";
    // The letter it leads to on one side, past other strokes and no gap.
    let joins = |beside: &mut dyn Iterator<Item = &&Letter>| {
        let mut last = letters[at];
        beside
            .take_while(|next| {
                let gap = (next.from - last.to).max(last.from - next.to);
                last = next;
                gap < last.em * WORD_GAP
            })
            .find(|next| !stroke(next))
            .is_some_and(|next| right_to_left(&next.text))
    };
    stroke(letters[at])
        && joins(&mut letters[..at].iter().rev())
        && joins(&mut letters[at + 1..].iter())
}

/// `c`, a bracket or a quotation mark, hollow on its right as it is seen when it `opens`.
fn hollow(c: char, opens: bool) -> char {
    const PAIRS: [(char, char); 6] = [
        ('(', ')'),
        ('[', ']'),
        ('{', '}'),
        ('<', '>'),
        ('«', '»'),
        ('‹', '›'),
    ];
    PAIRS
        .iter()
        .find(|(open, close)| [*open, *close].contains(&c))
        .map_or(c, |&(open, close)| if opens { open } else { close })
}

/// The units' texts, with a space between two that stand apart; `from_left` when they are in the
/// order they are seen.
fn spaced(units: &[Unit<'_>], line: &[Letter], from_left: bool) -> Vec<String> {
    let usual = Usual::of(line);
    let mut out: Vec<String> = Vec::with_capacity(units.len());
    let mut before: Option<&Unit<'_>> = None;
    let mut space = false;
    for unit in units {
        if unit.text.is_empty() {
            // It says nothing, and still fills its place.
            before = Some(unit);
            continue;
        }
        if unit.blank() {
            space = true;
            continue;
        }
        if let Some(before) = before {
            let (a, b) = (before.letter, unit.letter);
            let em = a.em.max(b.em);
            let apart = if unspaced(&before.text) && unspaced(&unit.text) {
                UNSPACED_GAP
            } else {
                WORD_GAP
            };
            let gap = b.from - a.to;
            let back = !from_left && b.to < a.from - em;
            if space || back || gap > em * (apart + usual.between(a, b)) {
                out.push(" ".into());
            }
        }
        out.push(unit.text.clone());
        before = Some(unit);
        space = false;
    }
    out
}

/// How far apart the letters of a word stand on a line, in shares of their size: nothing but for
/// letters set apart, as a title's or a word's that a German text stresses.
struct Usual {
    line: f64,
    shown: HashMap<u32, f64>,
}

impl Usual {
    fn of(line: &[Letter]) -> Self {
        let mut all = Vec::new();
        let mut shown: HashMap<u32, Vec<f64>> = HashMap::new();
        for pair in line.windows(2) {
            let [a, b] = pair else { continue };
            if a.text.trim().is_empty() || b.text.trim().is_empty() {
                continue;
            }
            // Either letter may stand on the left: a line read from the right may be written so.
            let gap = (b.from - a.to).max(a.from - b.to);
            let gap = gap / a.em.max(b.em);
            all.push(gap);
            if a.shown == b.shown {
                shown.entry(a.shown).or_default().push(gap);
            }
        }
        // Where the letters of words are set apart, nearly all of them are; where they are not,
        // a good part of the gaps are none. A few letters may be as many words.
        let least = |mut gaps: Vec<f64>| {
            gaps.sort_by(f64::total_cmp);
            let one = gaps.get(gaps.len() / 5).copied().unwrap_or(0.0);
            (gaps.len() > 2).then(|| one.clamp(0.0, SPACED_OUT))
        };
        Self {
            shown: shown
                .into_iter()
                .filter_map(|(shown, gaps)| Some((shown, least(gaps)?)))
                .collect(),
            line: least(all).unwrap_or(0.0),
        }
    }

    fn between(&self, a: &Letter, b: &Letter) -> f64 {
        let own = |letter: &Letter| self.shown.get(&letter.shown).copied();
        match (own(a), own(b)) {
            (Some(a), Some(b)) => a.min(b),
            (Some(one), None) | (None, Some(one)) => one,
            (None, None) => self.line,
        }
    }
}

/// The line with each accent drawn apart from its letter, as TeX does with some fonts (`´e`),
/// joined to it.
fn with_accents(line: &[Letter]) -> Vec<Letter> {
    let mut out: Vec<Letter> = Vec::with_capacity(line.len());
    let mut accent: Option<Letter> = None;
    let over = |a: &Letter, b: &Letter| {
        let shared = a.to.min(b.to) - a.from.max(b.from);
        shared > 0.5 * (a.to - a.from).min(b.to - b.from)
    };
    for letter in line {
        if let Some(mark) = accent.take() {
            if let Some(whole) = Some(letter)
                .filter(|letter| over(&mark, letter))
                .and_then(|letter| accented(&letter.text, &mark.text))
            {
                out.push(Letter {
                    text: whole,
                    ..letter.clone()
                });
                continue;
            }
            out.push(mark);
        }
        if combining(&letter.text).is_some() {
            // A cedilla is drawn after its letter.
            if let Some(last) = out.last_mut().filter(|last| over(letter, last))
                && let Some(whole) = accented(&last.text, &letter.text)
            {
                last.text = whole;
                continue;
            }
            accent = Some(letter.clone());
            continue;
        }
        out.push(letter.clone());
    }
    out.extend(accent);
    out
}

/// The mark that joins a letter for an accent drawn alone.
fn combining(accent: &str) -> Option<char> {
    let mut chars = accent.chars();
    let (Some(c), None) = (chars.next(), chars.next()) else {
        return None;
    };
    Some(match c {
        '`' => '\u{300}',
        '´' => '\u{301}',
        'ˆ' | '^' => '\u{302}',
        '˜' | '~' => '\u{303}',
        '¯' | 'ˉ' => '\u{304}',
        '˘' => '\u{306}',
        '˙' => '\u{307}',
        '¨' => '\u{308}',
        '˚' => '\u{30a}',
        '˝' => '\u{30b}',
        'ˇ' => '\u{30c}',
        '¸' => '\u{327}',
        '˛' => '\u{328}',
        '\u{300}'..='\u{36f}' => c,
        _ => return None,
    })
}

/// `letter` with its accent; `None` when the two are not one letter, but a letter beside a sign.
fn accented(letter: &str, accent: &str) -> Option<String> {
    let mark = combining(accent)?;
    let mut chars = letter.chars();
    let (Some(c), None) = (chars.next(), chars.next()) else {
        return None;
    };
    let base = match c {
        'ı' => 'i',
        'ȷ' => 'j',
        c => c,
    };
    let whole: String = [base, mark].into_iter().nfc().collect();
    let one = whole.chars().count() == 1 || accent.starts_with(mark);
    (base.is_alphabetic() && one).then_some(whole)
}

/// Whether the words of a text read from the right have the letters that end a word at their
/// start instead: their letters were turned over once too often.
fn backwards(text: &str) -> bool {
    let last = |c: char| matches!(c, 'ة' | 'ى' | 'ך' | 'ם' | 'ן' | 'ף' | 'ץ');
    let (mut right, mut wrong) = (0, 0);
    for word in text.split(|c: char| !c.is_alphabetic() && !joined(c)) {
        let mut letters = word.chars().filter(|c| !joined(*c));
        let (Some(first), Some(end)) = (letters.next(), letters.next_back()) else {
            continue;
        };
        right += usize::from(last(end));
        wrong += usize::from(last(first));
    }
    wrong > 2 && wrong > 2 * right
}
