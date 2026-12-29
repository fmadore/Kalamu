//! The numbers of a text, and whether its translation holds them, however it writes them: `12 500`
//! for `12,500` or `12.500`, `٣٫٥` for `3.5`, `2.5万` for `25,000`, `19th` for `XIXe`, `10:30` for
//! `22 h 30`.

use std::collections::HashSet;

use crate::figures::{figure, roman};

/// Below this, a number is as often written in words (`trois`, `a dozen`), and is not looked for.
const IN_FIGURES: u32 = 13;

/// A number of a text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Number<'a> {
    /// As the text writes it, and where that starts, in bytes.
    pub written: &'a str,
    pub at: usize,
    /// What it may be: its marks taken for those of the thousands, or for a decimal's.
    readings: Vec<String>,
    /// Its groups of figures, when each may be a number of its own (`1957.12`, `100 200`).
    groups: Vec<String>,
    /// An hour of the day, with its minutes where it has some.
    hour: Option<(u32, Option<u32>)>,
    /// Its figures without the zeros around them.
    telling: String,
    /// It counts in ten thousands, or the like (`2.5万`), where another language writes the zeros or
    /// says `million`: it is known by its telling figures.
    counts: bool,
}

/// A mark that may stand once between two figures of one number.
fn within(c: char) -> bool {
    matches!(
        c,
        '.' | ',' | '\'' | '’' | '٫' | '٬' | ' ' | '\u{A0}' | '\u{202F}' | '\u{2009}'
    )
}

/// A number as two are compared, without the zeros before it.
fn plain(figures: &str) -> String {
    match figures.trim_start_matches('0') {
        "" => "0".into(),
        rest => rest.into(),
    }
}

/// The figures that tell a number from another ten times as large.
fn telling(figures: &str) -> String {
    figures.trim_matches('0').into()
}

/// Groups of three figures after the first, or of two before the last as India writes them.
fn thousands(groups: &[String]) -> bool {
    let Some((first, rest)) = groups.split_first() else {
        return false;
    };
    let Some((last, middle)) = rest.split_last() else {
        return true;
    };
    let by = |n: usize| middle.iter().all(|g| g.len() == n);
    first.len() <= 3 && last.len() == 3 && (by(3) || (by(2) && first.len() <= 2))
}

/// The hour and minutes that a run of figures without a mark may be: `2230`, `603`.
fn clock(figures: &str) -> Option<(u32, Option<u32>)> {
    if !(3..=4).contains(&figures.len()) {
        return None;
    }
    let (hour, minutes) = figures.split_at(figures.len() - 2);
    let (hour, minutes) = (hour.parse().ok()?, minutes.parse().ok()?);
    (hour < 24 && minutes < 60).then_some((hour, Some(minutes)))
}

impl<'a> Number<'a> {
    fn of(text: &'a str, from: usize, to: usize, groups: Vec<String>, decimal: bool) -> Self {
        let mut readings = Vec::new();
        if thousands(&groups) {
            readings.push(plain(&groups.concat()));
        }
        if let [head @ .., last] = groups.as_slice()
            && decimal
            && !head.is_empty()
            && thousands(head)
        {
            let whole = plain(&head.concat());
            readings.push(match last.trim_end_matches('0') {
                "" => whole,
                decimals => format!("{whole}.{decimals}"),
            });
        }
        let hour = match groups.as_slice() {
            [figures] => clock(figures),
            _ => None,
        };
        Self {
            written: &text[from..to],
            at: from,
            readings,
            telling: telling(&groups.concat()),
            groups: groups.iter().map(|g| plain(g)).collect(),
            hour,
            counts: false,
        }
    }

    /// Whether it is looked for in a translation.
    pub fn told(&self) -> bool {
        if self.counts {
            // A million, thirty thousand: as often in words.
            return self.telling.len() > 1;
        }
        self.readings.iter().chain(&self.groups).any(|value| {
            value.contains('.') || value.parse::<u32>().map_or(true, |n| n >= IN_FIGURES)
        })
    }

    /// What two passages that hold it have in common.
    pub fn values(&self) -> impl Iterator<Item = &String> {
        self.readings.iter().filter(|value| value.len() > 1)
    }

    /// Whether both may be the same number.
    pub fn same(&self, other: &Self) -> bool {
        self.readings.iter().any(|r| other.readings.contains(r))
    }
}

/// The numbers of a text, in order.
pub(super) fn numbers(text: &str) -> Vec<Number<'_>> {
    let mut out = Vec::new();
    let mut chars = text.char_indices().peekable();
    while let Some((from, c)) = chars.next() {
        let Some(first) = figure(c) else { continue };
        let digit = |n: u32| char::from_digit(n, 10).unwrap_or('0');
        let mut groups = vec![String::from(digit(first))];
        let mut starts = vec![from];
        let mut ends = vec![from + c.len_utf8()];
        let mut last_mark = None;
        loop {
            let mut ahead = chars.clone();
            let Some((at, c)) = ahead.next() else { break };
            if let Some(n) = figure(c) {
                chars = ahead;
                if let (Some(group), Some(end)) = (groups.last_mut(), ends.last_mut()) {
                    group.push(digit(n));
                    *end = at + c.len_utf8();
                }
                continue;
            }
            // One mark, then a figure: the same number goes on.
            let next = ahead.next().and_then(|(at, d)| Some((at, d, figure(d)?)));
            let Some((at, d, n)) = next.filter(|_| within(c)) else {
                break;
            };
            chars = ahead;
            groups.push(String::from(digit(n)));
            starts.push(at);
            ends.push(at + d.len_utf8());
            last_mark = Some(c);
        }
        let decimal = last_mark.is_some_and(|mark| !mark.is_whitespace());
        let to = ends.last().copied().unwrap_or(from);
        let whole = Number::of(text, from, to, groups.clone(), decimal);
        if whole.readings.is_empty() {
            // Numbers beside one another: a row of figures, a date (`12.05.1957`).
            out.extend(
                groups
                    .into_iter()
                    .zip(starts)
                    .zip(ends)
                    .map(|((group, from), to)| Number::of(text, from, to, vec![group], false)),
            );
        } else {
            out.push(whole);
        }
    }
    let mut out = counted(text, out);
    hours(text, &mut out);
    out
}

/// What the characters after a number make it count, as East Asia writes them: hundreds and
/// thousands, then ten thousands and more, each as a power of ten.
#[derive(Clone, Copy)]
struct Counting {
    hundreds: u32,
    more: u32,
    end: usize,
}

fn counting(text: &str, from: usize) -> Counting {
    let mut of = Counting {
        hundreds: 0,
        more: 0,
        end: from,
    };
    let after = &text[from..];
    let rest = after.strip_prefix([' ', '\u{A0}']).unwrap_or(after);
    let from = text.len() - rest.len();
    // A kilogram and a kilometre, not a thousand grams.
    let unit = ['克', '米', '瓦', '伏', '赫', '卡', '焦', '帕'];
    for (at, c) in rest.char_indices() {
        let (hundreds, more) = match c {
            '千' if rest[at + c.len_utf8()..].starts_with(unit) => break,
            '百' | '백' => (2, 0),
            '千' | '仟' | '천' => (3, 0),
            '万' | '萬' | '만' => (0, 4),
            '億' | '亿' | '억' => (0, 8),
            '兆' | '조' => (0, 12),
            _ => break,
        };
        of.hundreds += hundreds;
        of.more += more;
        of.end = from + at + c.len_utf8();
    }
    of
}

/// The numbers that count in hundreds, in ten thousands or more, each with all that is one number
/// with it: `2.5万`, `1億2000万`, `3만 5천`.
fn counted<'a>(text: &'a str, numbers: Vec<Number<'a>>) -> Vec<Number<'a>> {
    /// A number is added up in millionths, for `1.35百万`.
    const PARTS: u32 = 6;
    let parts = |number: &Number<'_>| {
        let reading = number.readings.first()?;
        let (whole, decimals) = reading.split_once('.').unwrap_or((reading, ""));
        let zeros = PARTS.checked_sub(decimals.len() as u32)?;
        let figures: u128 = format!("{whole}{decimals}").parse().ok()?;
        figures.checked_mul(10u128.checked_pow(zeros)?)
    };
    let mut out = Vec::with_capacity(numbers.len());
    let mut rest = numbers.into_iter().peekable();
    while let Some(first) = rest.next() {
        let mut of = counting(text, first.at + first.written.len());
        let value = parts(&first).filter(|_| of.hundreds + of.more > 0);
        let Some(mut value) = value else {
            out.push(first);
            continue;
        };
        // What was counted in ten thousands or more, and what may still be: the `8千5百` of
        // `5億8千5百万`.
        let (mut sum, mut open) = (0u128, 0u128);
        loop {
            open = open.saturating_add(value.saturating_mul(10u128.saturating_pow(of.hundreds)));
            if of.more > 0 {
                let times = 10u128.saturating_pow(of.more);
                sum = sum.saturating_add(open.saturating_mul(times));
                open = 0;
            }
            let Some(next) = rest.peek() else { break };
            let then = counting(text, next.at + next.written.len());
            // Korean parts the two with a space.
            let near = match &text[of.end..next.at] {
                "" => true,
                " " | "\u{A0}" => {
                    let hangul = text[..of.end].ends_with(['백', '천', '만', '억', '조']);
                    hangul || then.hundreds + then.more > 0
                }
                _ => false,
            };
            let more = parts(next).filter(|_| near && of.hundreds + of.more > 0);
            let Some(more) = more else { break };
            (value, of) = (more, then);
            rest.next();
        }
        let figures = (sum.saturating_add(open) / 10u128.pow(PARTS)).to_string();
        out.push(Number {
            written: &text[first.at..of.end],
            at: first.at,
            telling: telling(&figures),
            readings: vec![figures.clone()],
            groups: vec![figures],
            hour: None,
            counts: true,
        });
    }
    out
}

/// The numbers that are an hour of the day: `22 h 30`, `10:30`, `22h`, `4時30分`.
fn hours(text: &str, numbers: &mut [Number<'_>]) {
    for at in 0..numbers.len() {
        let hour = &numbers[at];
        let Ok(value) = hour
            .written
            .chars()
            .filter_map(figure)
            .try_fold(0u32, |n, d| {
                n.checked_mul(10).and_then(|n| n.checked_add(d)).ok_or(())
            })
        else {
            continue;
        };
        if hour.groups.len() > 1 || value > 24 {
            continue;
        }
        let after = &text[hour.at + hour.written.len()..];
        let rest = after.trim_start_matches([' ', '\u{A0}', '\u{202F}']);
        let is_mark = |c: &char| matches!(c, ':' | 'h' | 'H' | '時' | '时' | '点' | '點' | '시');
        let Some(mark) = rest.chars().next().filter(is_mark) else {
            continue;
        };
        let rest = rest[mark.len_utf8()..].trim_start_matches([' ', '\u{A0}', '\u{202F}']);
        let minutes_at = text.len() - rest.len();
        let minutes = numbers.get(at + 1).filter(|next| {
            next.at == minutes_at && next.groups.len() == 1 && next.written.chars().count() == 2
        });
        let minutes = minutes.and_then(|next| next.groups[0].parse::<u32>().ok());
        // `22 hommes`; no space parts the words of Chinese or Japanese, where only a length of
        // time reads otherwise.
        let word_goes_on = if mark.is_ascii() {
            rest.chars().next().is_some_and(char::is_alphabetic)
                && after.len() - rest.len() == mark.len_utf8()
        } else {
            rest.starts_with(['間', '间', '간'])
        };
        if minutes.is_some_and(|m| m < 60) || (mark != ':' && !word_goes_on) {
            numbers[at].hour = Some((value, minutes));
        }
    }
}

/// Every number a text may be read as holding.
#[derive(Debug, Default)]
pub(super) struct Held {
    values: HashSet<String>,
    hours: HashSet<(u32, Option<u32>)>,
    /// The telling figures of its numbers, and of those that count in ten thousands or the like.
    telling: HashSet<String>,
    counting: HashSet<String>,
}

impl Held {
    pub fn of<'a>(text: &str, numbers: impl IntoIterator<Item = &'a Number<'a>>) -> Self {
        let mut held = Self::default();
        for number in numbers {
            held.values.extend(number.readings.iter().cloned());
            held.values.extend(number.groups.iter().cloned());
            held.hours.extend(number.hour);
            held.telling.insert(number.telling.clone());
            if number.counts {
                held.counting.insert(number.telling.clone());
            }
        }
        let words = text.split(|c: char| !c.is_alphanumeric());
        held.values
            .extend(words.filter_map(numeral).map(|n| n.to_string()));
        held
    }

    /// Whether the text holds a number of its original.
    pub fn has(&self, number: &Number<'_>) -> bool {
        let held = |value: &String| self.values.contains(value);
        if number.readings.iter().any(held) || number.groups.iter().all(held) {
            return true;
        }
        let telling = if number.counts {
            &self.telling
        } else {
            &self.counting
        };
        if telling.contains(&number.telling) {
            return true;
        }
        if let Some((hour, minutes)) = number.hour {
            let other = if hour >= 12 { hour - 12 } else { hour + 12 };
            let written = |h: u32| {
                self.hours.contains(&(h, minutes))
                    || (minutes.is_none() && self.values.contains(&h.to_string()))
            };
            // Ten at night, and midnight that some call twelve.
            if written(hour) || written(other) || (other == 0 && written(12)) {
                return true;
            }
        }
        match number.groups.as_slice() {
            // The seventies, for the 1970s; and 1957, for '57.
            [year] if year.len() == 4 && number.readings.len() == 1 => {
                let short = &year[2..];
                matches!(year.as_bytes()[0], b'1' | b'2')
                    && short >= "13"
                    && self.values.contains(short)
            }
            [short] if short.len() == 2 => self
                .values
                .iter()
                .any(|year| year.len() == 4 && year.ends_with(short.as_str())),
            _ => false,
        }
    }
}

/// What a word in Roman figures is worth, with the ending some languages give it (`XIXe`, `XXth`).
fn numeral(word: &str) -> Option<u32> {
    const ENDINGS: [&str; 12] = [
        "e", "eme", "\u{e8}me", "er", "re", "nd", "st", "th", "es", "o", "a", "\u{ba}",
    ];
    let small = word.to_lowercase();
    // Two figures at least before an ending: `de` and `le` are words.
    let ended = |ending: &&str| small.strip_suffix(*ending).filter(|n| n.len() > 1);
    roman(word).or_else(|| ENDINGS.iter().filter_map(ended).find_map(roman))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn missing(original: &str, translation: &str) -> Vec<String> {
        let found = numbers(translation);
        let held = Held::of(translation, &found);
        numbers(original)
            .iter()
            .filter(|n| n.told() && !held.has(n))
            .map(|n| n.written.to_string())
            .collect()
    }

    #[test]
    fn a_number_is_the_same_however_each_language_writes_it() {
        for (original, translation) in [
            ("12 500 habitants", "12,500 inhabitants"),
            ("12.500 Einwohner", "12\u{202F}500 habitants"),
            ("3,5 % du total", "3.5% of the total"),
            ("1.234,50 €", "€1,234.5"),
            ("12,34,567 people", "1 234 567 personnes"),
            ("en 1957", "عام ١٩٥٧"),
            ("سنة ۱۳۷۷ هـ", "1377 AH"),
            ("au XIXe siècle", "in the 19th century"),
            ("in the 19th century", "au XIXe siècle"),
            ("Louis 14", "Louis XIV"),
            ("à 22 h 30", "at 10:30 p.m."),
            ("à 22h", "at 10 p.m."),
            ("at 2230 hours", "à 22 h 30"),
            ("flight 603", "à 6:03"),
            ("the 1970s", "les années 70"),
            ("le 13/05/57", "13 May 1957"),
            ("12.05.1957", "12 May 1957"),
            ("1957-58", "1957–1958"),
            ("pages 100 200", "pages 100 and 200"),
            ("20,0 kg", "20 kg"),
            ("trois hommes et 5 femmes", "three men and five women"),
            ("077 123 45 67", "077 123 45 67"),
            ("25,000 people", "2.5万人"),
            ("1.35 million tonnes", "約135万トン"),
            ("$110 million", "1.1億ドル"),
            ("160億ドル", "$16 billion"),
            ("1億2000万円", "120 million yen"),
            ("3만 5천 명", "35 000 personnes"),
            ("2万5000人", "25,000 people"),
            ("2.5 万人", "25,000 people"),
            ("5億8千5百万ドル", "$585 million"),
            ("2만 5000명", "25,000 people"),
            ("100万人", "a million people"),
            ("17時に", "at 5 p.m."),
            ("오후 4시 30분", "at 4:30 p.m."),
        ] {
            assert_eq!(missing(original, translation), [""; 0], "{original}");
        }
    }

    #[test]
    fn a_number_changed_or_left_out_is_missing() {
        for (original, translation, lost) in [
            ("en 1957", "in 1975", vec!["1957"]),
            ("12 500 habitants", "12,050 inhabitants", vec!["12 500"]),
            ("3,5 %", "35%", vec!["3,5"]),
            ("35 %", "3.5%", vec!["35"]),
            ("عام ١٩٥٧", "in 1967", vec!["١٩٥٧"]),
            ("à 22 h 30", "at 10:15 p.m.", vec!["22", "30"]),
            (
                "40 francs et 1 200 hommes",
                "some francs",
                vec!["40", "1 200"],
            ),
            ("0,75", "75", vec!["0,75"]),
            ("150 km", "15千米", vec!["150"]),
            ("13万人", "150,000 people", vec!["13万"]),
            ("130,000 people", "15万人", vec!["130,000"]),
            ("1億2000万円", "200 million yen", vec!["1億2000万"]),
            ("15時間", "for 3 hours", vec!["15"]),
        ] {
            assert_eq!(missing(original, translation), lost, "{original}");
        }
    }

    #[test]
    fn a_number_says_where_it_stands() {
        let text = "né en ١٩٥٧, mort le 12.05.1999";
        let found = numbers(text);
        let written: Vec<_> = found.iter().map(|n| (n.written, &text[n.at..])).collect();
        assert_eq!(written[0], ("١٩٥٧", "١٩٥٧, mort le 12.05.1999"));
        assert_eq!(written[1], ("12", "12.05.1999"));
        assert_eq!(written[3], ("1999", "1999"));
        assert_eq!(written.len(), 4);
    }

    #[test]
    fn a_roman_numeral_is_read_with_its_ending() {
        for (word, worth) in [("XIX", 19), ("XIXe", 19), ("XXth", 20), ("xxi\u{e8}me", 21)] {
            assert_eq!(numeral(word), Some(worth), "{word}");
        }
        for word in ["civil", "de", "le", "Ille", "the"] {
            assert_eq!(numeral(word), None, "{word}");
        }
    }
}
