//! A line as it is seen, put back in the order it is read: the other way round from
//! [`super::as_seen`]. All that is known of a PDF's letters is where they stand on the page.
//!
//! Unicode's algorithm goes from what is read to what is seen, and loses something on the way: a
//! year beside a Latin name in an Arabic line is seen the same whichever of the two is read first.
//! It is then read as Latin text would be, from the left.

use std::ops::Range;

use unicode_bidi::{BidiClass, bidi_class};

use super::mirrored;

/// What a letter, a digit or a sign does to the order of its line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// A letter read from the left.
    Left,
    /// A letter read from the right.
    Right,
    /// A digit; an `arabic` one (`٣`) belongs to no Latin passage.
    Digit {
        arabic: bool,
    },
    /// What holds two numbers together everywhere (`2020/04/05`, `1.5`).
    Common,
    /// What holds two numbers together, but after an Arabic letter (`12-15`).
    Sign,
    /// What goes with a number, but after an Arabic letter (`%`, `$`).
    Unit,
    /// A bracket or a quotation mark whose hollow is seen on its right, `(`.
    Opens,
    /// One whose hollow is seen on its left, `)`.
    Closes,
    Other,
}

fn kind(unit: &str) -> Kind {
    let mut kind = Kind::Other;
    for c in unit.chars() {
        kind = match bidi_class(c) {
            BidiClass::L => return Kind::Left,
            BidiClass::R | BidiClass::AL => return Kind::Right,
            BidiClass::EN => return Kind::Digit { arabic: false },
            BidiClass::AN => return Kind::Digit { arabic: true },
            BidiClass::CS => Kind::Common,
            BidiClass::ES => Kind::Sign,
            BidiClass::ET => Kind::Unit,
            _ => match c {
                '(' | '[' | '{' | '<' | '«' | '‹' => Kind::Opens,
                ')' | ']' | '}' | '>' | '»' | '›' => Kind::Closes,
                _ => kind,
            },
        };
    }
    kind
}

/// Whether the last letter of `text` is Arabic's or of a script that follows its rules (Syriac,
/// Thaana): the numbers after it then stand apart (`12-15` is seen `15-12`). `None` without one.
fn after_arabic(text: &str) -> Option<bool> {
    text.chars().rev().find_map(|c| match bidi_class(c) {
        BidiClass::AL => Some(true),
        BidiClass::R | BidiClass::L => Some(false),
        _ => None,
    })
}

/// The line whose letters are `seen` from the left, in the order it is read: each a letter with
/// the marks it bears, a digit, a sign or a space. A bracket is given as it is seen, and comes
/// back as it is written. `before` is what was read before the line, whose last letter says how
/// a number at its start is taken.
pub fn as_read(seen: &[&str], right_to_left: bool, before: &str) -> String {
    let kinds: Vec<Kind> = seen.iter().map(|unit| kind(unit)).collect();
    let mut line = Line {
        seen,
        kinds,
        read: String::new(),
        arabic: after_arabic(before).unwrap_or(right_to_left),
    };
    let whole = 0..seen.len();
    if right_to_left {
        line.add_from_right(whole);
    } else {
        let mut at = 0;
        for stretch in line.stretches(&whole, Kind::Right) {
            line.add_from_left(at..stretch.start);
            at = stretch.end;
            line.add_from_right(stretch);
        }
        line.add_from_left(at..whole.end);
    }
    line.read
}

struct Line<'a> {
    seen: &'a [&'a str],
    kinds: Vec<Kind>,
    read: String,
    /// Whether the last letter read is Arabic's.
    arabic: bool,
}

impl Line<'_> {
    fn add_from_left(&mut self, range: Range<usize>) {
        for unit in &self.seen[range] {
            self.read.push_str(unit);
        }
    }

    /// Reads `range` from its right end: letters one by one, a number and a Latin passage each
    /// from its own left.
    fn add_from_right(&mut self, range: Range<usize>) {
        let mut passages = self.stretches(&range, Kind::Left);
        let mut end = range.end;
        while end > range.start {
            if let Some(passage) = passages.pop_if(|passage| passage.end == end) {
                end = passage.start;
                self.add_from_left(passage);
                continue;
            }
            let from = passages.last().map_or(range.start, |passage| passage.end);
            let start = self.number(from..end).unwrap_or(end - 1);
            if start + 1 == end {
                let unit = self.seen[start];
                self.arabic = after_arabic(unit).unwrap_or(self.arabic);
                self.read.extend(unit.chars().map(mirrored));
            } else {
                self.add_from_left(start..end);
            }
            end = start;
        }
    }

    /// Where the number that ends `range` begins, with the signs that hold it together, if one
    /// does.
    fn number(&self, range: Range<usize>) -> Option<usize> {
        let digit = |at: usize| range.contains(&at) && matches!(self.kinds[at], Kind::Digit { .. });
        let unit = |at: usize| !self.arabic && range.contains(&at) && self.kinds[at] == Kind::Unit;
        let mut at = range.end.checked_sub(1)?;
        while unit(at) && at > range.start {
            at -= 1;
        }
        if !digit(at) {
            return None;
        }
        while at > range.start {
            let before = at - 1;
            let holds = match self.kinds[before] {
                Kind::Common => true,
                Kind::Sign => !self.arabic,
                _ => false,
            };
            if digit(before) || unit(before) {
                at = before;
            } else if holds && before > range.start && digit(before - 1) && digit(at) {
                at = before - 1;
            } else {
                break;
            }
        }
        Some(at)
    }

    /// The passages of `range` whose letters go the way of `letters`, from the left, each with
    /// the signs, the spaces and the numbers between two of its letters, its brackets whole. A
    /// Latin passage takes the number seen after it: it would stand on its other side otherwise.
    fn stretches(&self, range: &Range<usize>, letters: Kind) -> Vec<Range<usize>> {
        let other = if letters == Kind::Left {
            Kind::Right
        } else {
            Kind::Left
        };
        let mut out: Vec<Range<usize>> = Vec::new();
        let mut at = range.start;
        while at < range.end {
            if self.kinds[at] != letters {
                at += 1;
                continue;
            }
            let (start, mut end) = (at, at + 1);
            let limit = (at..range.end)
                .find(|&i| self.kinds[i] == other)
                .unwrap_or(range.end);
            for i in at..limit {
                let number = letters == Kind::Left
                    && match self.kinds[i] {
                        Kind::Digit { arabic } => !arabic,
                        Kind::Unit => i == end && self.kinds[i - 1] != letters,
                        _ => false,
                    };
                if self.kinds[i] == letters || number {
                    end = i + 1;
                }
            }
            let from = out.last().map_or(range.start, |stretch| stretch.end);
            let whole = self.with_brackets(start..end, from..limit);
            at = whole.end;
            out.push(whole);
        }
        out
    }

    /// `stretch` with the brackets that close those it opens, and that open those it closes,
    /// where no letter stands between: looked for `within`.
    fn with_brackets(&self, stretch: Range<usize>, within: Range<usize>) -> Range<usize> {
        let (mut open, mut closed) = (Vec::new(), Vec::new());
        for i in stretch.clone() {
            match self.kinds[i] {
                Kind::Opens => open.push(i),
                Kind::Closes if open.pop_if(|o| self.pair(*o, i)).is_none() => closed.push(i),
                _ => {}
            }
        }
        let (mut start, mut end) = (stretch.start, stretch.end);
        for i in stretch.end..within.end {
            if self.kinds[i] == Kind::Closes {
                if open.pop_if(|o| self.pair(*o, i)).is_none() {
                    break;
                }
                end = i + 1;
            }
        }
        closed.reverse();
        for i in (within.start..stretch.start).rev() {
            if self.kinds[i] == Kind::Opens {
                if closed.pop_if(|c| self.pair(i, *c)).is_none() {
                    break;
                }
                start = i;
            }
        }
        start..end
    }

    /// Whether the brackets seen at `open` and `close` are the two of one kind.
    fn pair(&self, open: usize, close: usize) -> bool {
        self.seen[open]
            .chars()
            .map(mirrored)
            .eq(self.seen[close].chars())
    }
}

#[cfg(test)]
mod tests {
    use super::super::as_seen;
    use super::*;

    /// A line's letters from the left, each with its marks, as the page would show it.
    fn seen(line: &str, right_to_left: bool) -> Vec<String> {
        let seen = as_seen(line, right_to_left);
        let mut units: Vec<String> = Vec::new();
        let mut marks = String::new();
        for c in seen.chars() {
            if bidi_class(c) == BidiClass::NSM {
                marks.push(c);
            } else {
                units.push(format!("{c}{marks}"));
                marks.clear();
            }
        }
        units
    }

    fn back(line: &str, right_to_left: bool, before: &str) -> String {
        let seen = seen(line, right_to_left);
        let units: Vec<&str> = seen.iter().map(String::as_str).collect();
        as_read(&units, right_to_left, before)
    }

    #[test]
    fn a_line_read_add_from_right_comes_back_as_it_was_written() {
        for line in [
            "كتب القاضي إلى الوالي",
            "بِسْمِ اللَّهِ الرَّحْمَٰنِ الرَّحِيمِ (2) مَالِكِ يَوْمِ الدِّينِ",
            "من 12 فبراير إلى 5 أبريل 2020، كما في (الشكل 3) و[الجدول 4]، بنسبة 93.5% أو 94%",
            "المكتبات (Sichuan University Library, 2020).",
            "قال الشيخ: «إن العلم نور»، ثم كتب إلى WeChat و Micro-blog رسالة بتاريخ 2020/04/05.",
            "دار المسلم (ت 320هـ/932م)، القاهرة، ص. 12-15.",
            "كما قال Nobles, C.S. (1993). p : 702.",
            "وصل John Smith (Oxford) من «Le Monde» و{Le Soir «illustré»} إلى مالي",
            "في سنة ١٩٥٧ و١٢٫٥٪ من الناس، ۱۲ تومان",
            "ראו (פרק 3), עמ' 12-15, כ-5% או $20.",
            "הוא כתב: \"שלום\" אל Oxford University Press בלונדון.",
            "ߒߞߏ 12",
            "",
        ] {
            assert_eq!(back(line, true, ""), line);
        }
    }

    #[test]
    fn a_line_read_add_from_left_keeps_its_order_but_for_what_is_not() {
        for line in [
            "Dakar, le 3 mai 1957 (soir)",
            "Le cadi (القاضي) de Kankan, ou القاضي العام [الوالي], en 1957",
            "Le titre الألفاظ الكتابية, puis ספר ישעיהו.",
            "من 12 فبراير إلى مايو, dit-il",
        ] {
            assert_eq!(back(line, false, ""), line);
        }
    }

    #[test]
    fn a_number_at_a_line_s_start_is_taken_as_the_line_before_says() {
        // The end of a paragraph, alone on its line: `.15-12` is seen after Arabic letters.
        assert_eq!(
            as_read(&[".", "15", "-", "12"], true, "القاهرة، ص."),
            "12-15."
        );
        assert_eq!(as_read(&[".", "12", "-", "15"], true, "ראו עמ'"), "12-15.");
        assert_eq!(as_read(&["15", "-", "12"], true, ""), "12-15");
        assert_eq!(as_read(&["12", "-", "15"], false, "القاهرة"), "12-15");
    }

    #[test]
    fn what_is_seen_alike_is_read_add_from_left_as_latin_text_is() {
        // The year may have been written before the name or after it.
        let (first, last) = ("في 1957 Smith ثم", "في Smith 1957 ثم");
        assert_eq!(as_seen(first, true), as_seen(last, true));
        assert_eq!(back(first, true, ""), last);
        let (first, last) = ("Voir (1320) كتاب ici", "Voir كتاب (1320) ici");
        assert_eq!(as_seen(first, false), as_seen(last, false));
        assert_eq!(back(last, false, ""), first);
    }
}
