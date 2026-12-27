//! A date as a description gives it, read so that documents can be placed in time: the text stays
//! as the researcher wrote it, and what is read from it says how much is known (a day, a month,
//! a year, a range) and whether the source is sure of it.
//!
//! Nothing is guessed. A date with no year, one before or after another date, two dates that
//! no word joins, or a year of the Hijri calendar on its own is not read. Where a day and a month
//! can be taken for one another (`05/03/1957`), only the year is kept.

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

mod words;

use words::*;

/// A day of the Gregorian calendar. Ordered as days follow each other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Day {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

/// How much of a date is known.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum DateKind {
    Day,
    Month,
    Year,
    /// From one date to another, a decade or a century.
    Range,
}

/// A date read from a description.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Dated {
    /// Its first day.
    pub from: Day,
    /// Its last day, the same as the first for a date known to the day.
    pub to: Day,
    pub kind: DateKind,
    /// The source does not give it for certain: written *circa*, with a question mark, or in the
    /// square brackets archivists put around a date they supply.
    pub uncertain: bool,
}

/// What a description's date says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadDate {
    /// No date, or a text that says there is none (*s.d.*, *undated*).
    Undated,
    /// A text no date could be read from.
    Unread,
    Read(Dated),
}

/// How wide each bar of a chart over time is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum TimeStep {
    #[default]
    Year,
    Decade,
}

impl TimeStep {
    pub fn years(self) -> i32 {
        match self {
            Self::Year => 1,
            Self::Decade => 10,
        }
    }

    /// The first year of the bar `year` falls in.
    pub fn start(self, year: i32) -> i32 {
        year.div_euclid(self.years()) * self.years()
    }
}

impl Dated {
    /// The bar the date falls in, by its first year; none when it runs over more than one.
    pub fn bar(&self, step: TimeStep) -> Option<i32> {
        let start = step.start(self.from.year);
        (start == step.start(self.to.year)).then_some(start)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    /// A number and how many digits it was written with.
    Number(u32, usize),
    Word(String),
    Mark(char),
}

fn tokens(text: &str) -> Vec<Token> {
    let mut out: Vec<Token> = Vec::new();
    let mut number: Option<(u32, usize)> = None;
    let mut word = String::new();
    // Compatibility forms too, so that a raised `e` or `er` reads as the letters it is.
    for c in text
        .nfkd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(char::to_lowercase)
    {
        let digit = c.to_digit(10).or(match c {
            '\u{660}'..='\u{669}' => Some(c as u32 - 0x660),
            '\u{6F0}'..='\u{6F9}' => Some(c as u32 - 0x6F0),
            _ => None,
        });
        if let Some(d) = digit {
            if !word.is_empty() {
                out.push(Token::Word(std::mem::take(&mut word)));
            }
            let (n, digits) = number.unwrap_or_default();
            number = Some((n.saturating_mul(10).saturating_add(d), digits + 1));
            continue;
        }
        if let Some((n, digits)) = number.take() {
            out.push(Token::Number(n, digits));
        }
        if c.is_alphabetic() {
            word.push(c);
            continue;
        }
        if !word.is_empty() {
            out.push(Token::Word(std::mem::take(&mut word)));
        }
        if !c.is_whitespace() {
            out.push(Token::Mark(c));
        }
    }
    if let Some((n, digits)) = number {
        out.push(Token::Number(n, digits));
    }
    if !word.is_empty() {
        out.push(Token::Word(word));
    }
    out
}

/// The parts of a date found together; those missing may be given by the date it is joined to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Parts {
    year: Option<i32>,
    month: Option<u8>,
    day: Option<u8>,
}

fn days_in(year: i32, month: u8) -> u8 {
    match month {
        4 | 6 | 9 | 11 => 30,
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        2 => 28,
        _ => 31,
    }
}

fn years(from: i32, to: i32, kind: DateKind) -> Dated {
    Dated {
        from: Day {
            year: from,
            month: 1,
            day: 1,
        },
        to: Day {
            year: to,
            month: 12,
            day: 31,
        },
        kind,
        uncertain: false,
    }
}

impl Parts {
    fn dated(self) -> Option<Dated> {
        let year = self.year?;
        let Some(month) = self.month else {
            return self
                .day
                .is_none()
                .then(|| years(year, year, DateKind::Year));
        };
        if !(1..=12).contains(&month) {
            return None;
        }
        let last = days_in(year, month);
        let (first, last, kind) = match self.day {
            Some(day) if (1..=last).contains(&day) => (day, day, DateKind::Day),
            Some(_) => return None,
            None => (1, last, DateKind::Month),
        };
        Some(Dated {
            from: Day {
                year,
                month,
                day: first,
            },
            to: Day {
                year,
                month,
                day: last,
            },
            kind,
            uncertain: false,
        })
    }
}

struct Reader {
    tokens: Vec<Token>,
}

/// What stands at a place of the text.
enum Found {
    Parts(Parts),
    Span(Dated),
}

impl Reader {
    fn number(&self, at: usize) -> Option<(u32, usize)> {
        match self.tokens.get(at) {
            Some(Token::Number(n, digits)) => Some((*n, *digits)),
            _ => None,
        }
    }

    fn word(&self, at: usize) -> Option<&str> {
        match self.tokens.get(at) {
            Some(Token::Word(w)) => Some(w),
            _ => None,
        }
    }

    fn is(&self, at: usize, words: &[&str]) -> bool {
        self.word(at).is_some_and(|w| words.contains(&w))
    }

    fn mark(&self, at: usize) -> Option<char> {
        match self.tokens.get(at) {
            Some(Token::Mark(c)) => Some(*c),
            _ => None,
        }
    }

    fn month(&self, at: usize) -> Option<u8> {
        let word = self.word(at)?;
        (1..=12).find(|m| MONTHS[usize::from(*m) - 1].contains(&word))
    }

    fn year(&self, at: usize) -> Option<i32> {
        let (n, digits) = self.number(at)?;
        (digits == 4 && (1000..2200).contains(&n)).then_some(n as i32)
    }

    fn day(&self, at: usize) -> Option<u8> {
        let (n, digits) = self.number(at)?;
        (digits <= 2 && (1..=31).contains(&n)).then_some(n as u8)
    }

    /// Past what may stand between a day, a month and a year: a comma, a full stop, *of*, *de*.
    fn past_links(&self, mut at: usize) -> usize {
        while matches!(self.mark(at), Some(',' | '.')) || self.is(at, LINKS) {
            at += 1;
        }
        at
    }

    /// Past an ordinal's ending, *1st*, *1er*.
    fn past_ordinal(&self, at: usize) -> usize {
        let at = if self.is(at, ORDINALS) { at + 1 } else { at };
        self.past_links(at)
    }

    /// Three numbers between the same marks: `1957-03-05`, `5/3/1957`, `5.3.1957`.
    fn numeric(&self, at: usize) -> Option<(Parts, usize)> {
        let mark = self.mark(at + 1).filter(|c| matches!(c, '-' | '/' | '.'))?;
        if self.mark(at + 3) != Some(mark) {
            return None;
        }
        let end = at + 5;
        let two_digits = |at: usize| self.number(at).filter(|(_, d)| *d <= 2);
        if let (Some(year), Some((month, _)), Some((day, _))) =
            (self.year(at), two_digits(at + 2), two_digits(at + 4))
        {
            // Keep impossible month/day values (e.g. `1957-05-99`, `1957-13-05`, `1957-05-00`)
            // so `Parts::dated` refuses the whole date instead of falling back to `1957-05`.
            let parts = Parts {
                year: Some(year),
                month: Some(month as u8),
                day: Some(day as u8),
            };
            return Some((parts, end));
        }
        let small = |at: usize| {
            self.number(at)
                .filter(|(n, d)| *d <= 2 && (1..=31).contains(n))
        };
        let ((a, _), (b, _), year) = (small(at)?, small(at + 2)?, self.year(at + 4)?);
        let year = Some(year);
        // Between full stops the day comes first, in every language that writes dates so.
        let (day, month) = match (a, b) {
            _ if b > 12 && a <= 12 => (b, a),
            _ if b > 12 => return None,
            _ if a > 12 || a == b || mark == '.' => (a, b),
            _ => {
                return Some((
                    Parts {
                        year,
                        ..Parts::default()
                    },
                    end,
                ));
            }
        };
        Some((
            Parts {
                year,
                month: Some(month as u8),
                day: Some(day as u8),
            },
            end,
        ))
    }

    /// A date, or part of one, at `at`, and where it ends.
    fn at(&self, at: usize) -> Option<(Found, usize)> {
        if let Some((parts, end)) = self.numeric(at) {
            return Some((Found::Parts(parts), end));
        }
        // The nineteenth century, by a number or in Roman numerals.
        let ordinal = self
            .number(at)
            .filter(|(_, digits)| *digits <= 2)
            .map(|(n, _)| n)
            .or_else(|| roman(self.word(at)?));
        if let Some(n) = ordinal.filter(|n| (10..=21).contains(n)) {
            let end = self.past_ordinal(at + 1);
            if self.is(end, CENTURY) {
                let last = n as i32 * 100;
                return Some((
                    Found::Span(years(last - 99, last, DateKind::Range)),
                    end + 1,
                ));
            }
        }
        if let Some(year) = self.year(at) {
            // `1957-05`, as references write a month.
            if self.mark(at + 1) == Some('-')
                && let Some((month, 2)) = self.number(at + 2)
                && (1..=12).contains(&month)
            {
                let parts = Parts {
                    year: Some(year),
                    month: Some(month as u8),
                    day: None,
                };
                return Some((Found::Parts(parts), at + 3));
            }
            // The 1890s, `1890er`; *années 1890* is told by the word before.
            let tens = year % 10 == 0;
            let apostrophe = usize::from(matches!(self.mark(at + 1), Some('\'' | '’')));
            if tens && self.is(at + 1 + apostrophe, &["s", "er"]) {
                let long = if year % 100 == 0 { 99 } else { 9 };
                let span = years(year, year + long, DateKind::Range);
                return Some((Found::Span(span), at + 2 + apostrophe));
            }
            if tens && at > 0 && self.is(at - 1, &["annees", "decennie"]) {
                return Some((Found::Span(years(year, year + 9, DateKind::Range)), at + 1));
            }
            // `1910/12` and `1891–93`: the second year shortened. With a slash or a dash, twelve
            // or less could be a month, which the range holds too.
            if matches!(self.mark(at + 1), Some('-' | '–' | '—' | '/'))
                && let Some((short, 2)) = self.number(at + 2)
                && !matches!(self.mark(at + 3), Some('-' | '/' | '.'))
            {
                let last = year / 100 * 100 + short as i32;
                if last > year {
                    let mut span = years(year, last, DateKind::Range);
                    span.uncertain = short <= 12;
                    return Some((Found::Span(span), at + 3));
                }
            }
            return Some((
                Found::Parts(Parts {
                    year: Some(year),
                    ..Parts::default()
                }),
                at + 1,
            ));
        }
        if let Some(day) = self.day(at) {
            let next = self.past_ordinal(at + 1);
            if let Some(month) = self.month(next) {
                let after = self.past_links(next + 1);
                let year = self.year(after);
                let end = if year.is_some() { after + 1 } else { next + 1 };
                let parts = Parts {
                    year,
                    month: Some(month),
                    day: Some(day),
                };
                return Some((Found::Parts(parts), end));
            }
            // The end of *March 5–7, 1957*, or the start of *5–7 mars 1957*.
            let year = self.year(next);
            let end = if year.is_some() { next + 1 } else { at + 1 };
            return Some((
                Found::Parts(Parts {
                    year,
                    month: None,
                    day: Some(day),
                }),
                end,
            ));
        }
        let month = self.month(at)?;
        let next = self.past_links(at + 1);
        if let Some(day) = self.day(next) {
            let after = self.past_ordinal(next + 1);
            let year = self.year(after);
            let end = if year.is_some() { after + 1 } else { next + 1 };
            let parts = Parts {
                year,
                month: Some(month),
                day: Some(day),
            };
            return Some((Found::Parts(parts), end));
        }
        let year = self.year(next);
        let end = if year.is_some() { next + 1 } else { at + 1 };
        Some((
            Found::Parts(Parts {
                year,
                month: Some(month),
                day: None,
            }),
            end,
        ))
    }

    /// Whether the year that ends just before `end` is of the Hijri calendar: said after it, or
    /// by the month before it.
    fn hijri(&self, at: usize, end: usize) -> bool {
        // *Rabi al-awwal 1344*: the words just before the year, a day or a bracket ending them.
        let month = (0..at)
            .rev()
            .take_while(|i| {
                self.word(*i).is_some() || matches!(self.mark(*i), Some('-' | '\'' | '’'))
            })
            .take(4)
            .any(|i| self.is(i, HIJRI_MONTHS));
        let after = if self.is(end, &["de", "of"]) { 4 } else { 1 };
        month || (end..end + after).any(|i| self.is(i, HIJRI))
    }
}

fn roman(word: &str) -> Option<u32> {
    // The ending of `XIXe` is part of the word.
    let word = word
        .strip_suffix("eme")
        .or(word.strip_suffix('e'))
        .unwrap_or(word);
    let numerals = [
        "x", "xi", "xii", "xiii", "xiv", "xv", "xvi", "xvii", "xviii", "xix", "xx", "xxi",
    ];
    numerals
        .iter()
        .position(|r| *r == word)
        .map(|i| i as u32 + 10)
}

/// Two dates joined into one range, each taking from the other what it leaves out: *5–7 mars
/// 1957*, *January to March 1957*.
fn joined(a: Parts, b: Parts) -> Option<Dated> {
    let first = Parts {
        year: a.year.or(b.year),
        month: a.month.or(if a.day.is_some() { b.month } else { None }),
        day: a.day,
    };
    let last = Parts {
        year: b.year.or(a.year),
        month: b.month.or(if b.day.is_some() { a.month } else { None }),
        day: b.day,
    };
    range(first.dated()?, last.dated()?)
}

fn range(a: Dated, b: Dated) -> Option<Dated> {
    (a.from < b.from).then_some(Dated {
        from: a.from,
        to: b.to,
        kind: DateKind::Range,
        uncertain: a.uncertain || b.uncertain,
    })
}

/// Reads the date `text` gives.
pub fn read_date(text: &str) -> ReadDate {
    let reader = Reader {
        tokens: tokens(text),
    };
    let said = reader
        .tokens
        .iter()
        .filter_map(|t| match t {
            Token::Word(w) => Some(w.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>();
    let numbers = reader.tokens.iter().any(|t| matches!(t, Token::Number(..)));
    if !numbers {
        let (spaced, close) = (said.join(" "), said.concat());
        if said.is_empty()
            || NO_DATE.contains(&spaced.as_str())
            || NO_DATE.contains(&close.as_str())
        {
            return ReadDate::Undated;
        }
    }
    if said.iter().any(|w| OPEN.contains(w)) {
        return ReadDate::Unread;
    }
    match read(&reader, said.iter().any(|w| BETWEEN.contains(w))) {
        Some(mut dated) => {
            dated.uncertain |= said.iter().any(|w| ABOUT.contains(w))
                || reader
                    .tokens
                    .iter()
                    .any(|t| matches!(t, Token::Mark('?' | '[' | '~' | '؟')));
            ReadDate::Read(dated)
        }
        None => ReadDate::Unread,
    }
}

fn read(reader: &Reader, between: bool) -> Option<Dated> {
    let mut found: Vec<Dated> = Vec::new();
    let mut at = 0;
    while at < reader.tokens.len() {
        if reader.is(at, NUMBERED) {
            // *No. 1912*: the number after it is no year.
            at += 1;
            while matches!(reader.mark(at), Some('.' | '°' | 'º')) || reader.is(at, &["o"]) {
                at += 1;
            }
            at += usize::from(reader.number(at).is_some());
            continue;
        }
        let Some((first, end)) = reader.at(at) else {
            at += 1;
            continue;
        };
        if reader.hijri(at, end) {
            at = end;
            continue;
        }
        let dash = matches!(reader.mark(end), Some('-' | '–' | '—' | '/'));
        let and = reader.is(end, AND) || reader.mark(end) == Some('&');
        let incomplete = matches!(first, Found::Parts(Parts { year: None, .. }));
        if dash || reader.is(end, TO) || (and && (between || incomplete)) {
            let mut next = end + 1;
            while reader.is(next, &["a", "au", "le", "the", "l"])
                || matches!(reader.mark(next), Some('\'' | '’'))
            {
                next += 1;
            }
            if let Some((second, past)) = reader.at(next)
                && !reader.hijri(next, past)
            {
                let both = match (&first, second) {
                    (Found::Parts(a), Found::Parts(b)) => joined(*a, b),
                    (Found::Span(a), Found::Span(b)) => range(*a, b),
                    (Found::Span(a), Found::Parts(b)) => range(*a, b.dated()?),
                    (Found::Parts(a), Found::Span(b)) => range(a.dated()?, b),
                };
                let mut both = both?;
                both.uncertain |= between;
                found.push(both);
                at = past;
                continue;
            }
        }
        match first {
            Found::Span(span) => found.push(span),
            // A day or a month with no year is no date yet; an impossible day is none either.
            Found::Parts(parts) if parts.year.is_some() => found.push(parts.dated()?),
            Found::Parts(_) => {}
        }
        at = end;
    }
    // A year of each calendar, `1344/1926` or `1344 (1926)`: the Gregorian one is kept.
    let calendars = |a: &Dated, b: &Dated| {
        a.from.year < 1500 && (560..650).contains(&(b.from.year - a.from.year))
    };
    match found.as_slice() {
        [one] if one.kind == DateKind::Range && one.from.year < 1500 => {
            let gap = one.to.year - one.from.year;
            Some(if (560..650).contains(&gap) {
                years(one.to.year, one.to.year, DateKind::Year)
            } else {
                *one
            })
        }
        [one] => Some(*one),
        [a, b] if a == b => Some(*a),
        [a, b] if calendars(a, b) => Some(*b),
        [b, a] if calendars(a, b) => Some(*b),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
