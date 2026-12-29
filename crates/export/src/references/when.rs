//! A reference's date, read from the words it is printed with. The formats hold a year, a month
//! and a day in figures; a date that is anything else (*n.d.*, *in press*, a year between
//! brackets) is written as it is printed.

use kalamu_core::dated::{DateKind, ReadDate, read_date};
use kalamu_core::reference::kept;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum When {
    On {
        year: i32,
        month: Option<u8>,
        day: Option<u8>,
    },
    /// From one year to another.
    Years(i32, i32),
    Words(String),
}

/// A date, and the letter that tells two works of one year apart in the list that cites them
/// (`2019a`): no part of the work's own date.
pub(super) fn read(printed: &str) -> Option<(When, Option<char>)> {
    let printed = kept(printed)?;
    let (text, letter) = letter_apart(&printed);
    let when = match read_date(text) {
        ReadDate::Read(date) if !date.uncertain => {
            let (year, month, day) = (date.from.year, date.from.month, date.from.day);
            let on = |month, day| When::On { year, month, day };
            match date.kind {
                DateKind::Day => Some(on(Some(month), Some(day))),
                DateKind::Month => Some(on(Some(month), None)),
                DateKind::Year => Some(on(None, None)),
                DateKind::Range => {
                    (years(text) == [year, date.to.year]).then_some(When::Years(year, date.to.year))
                }
            }
        }
        _ => None,
    };
    // A letter is a year's: a date in words keeps it where it is printed.
    Some(match when {
        Some(when) => (when, letter),
        None => (When::Words(printed), None),
    })
}

fn letter_apart(date: &str) -> (&str, Option<char>) {
    match date.char_indices().next_back() {
        Some((at, letter))
            if at == 4
                && letter.is_ascii_lowercase()
                && date[..at].chars().all(|c| c.is_ascii_digit()) =>
        {
            (&date[..at], Some(letter))
        }
        _ => (date, None),
    }
}

/// The years a text writes in full.
fn years(text: &str) -> Vec<i32> {
    text.split(|c: char| !c.is_ascii_digit())
        .filter(|digits| digits.len() == 4)
        .filter_map(|digits| digits.parse().ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_date_is_figures_when_it_is_sure_and_words_otherwise() {
        let on = |year, month, day| When::On { year, month, day };
        for (printed, when, letter) in [
            ("2019", on(2019, None, None), None),
            ("2019a", on(2019, None, None), Some('a')),
            ("mars 1957", on(1957, Some(3), None), None),
            ("12 mars 1957", on(1957, Some(3), Some(12)), None),
            ("March 12, 1957", on(1957, Some(3), Some(12)), None),
            ("2019–2020", When::Years(2019, 2020), None),
        ] {
            assert_eq!(read(printed), Some((when, letter)), "{printed}");
        }
        for words in [
            "n.d.",
            "in press",
            "[1806]",
            "1922 [1968]",
            "XIXe siècle",
            "forthcoming a",
        ] {
            assert_eq!(read(words), Some((When::Words(words.into()), None)));
        }
        assert_eq!(read("  "), None);
    }
}
