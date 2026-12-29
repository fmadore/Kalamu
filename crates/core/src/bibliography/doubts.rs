//! Why a reference should be read against its page. Each doubt is worked out when the reference
//! is shown or written, from what it says now, so a value corrected takes its doubt away; none
//! is ever stored. A doubt changes nothing in the reference: it asks for a look.

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use super::{CitedReference, ReferencePart, WorkKind, names};
use crate::FieldValue;
use crate::reference::bare_doi;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum Doubt {
    /// What the model said of it, in its own words.
    Said { words: String },
    /// A part every reference of its kind has, and this one lacks.
    Missing { part: ReferencePart },
    /// It is none of the kinds of work the formats tell apart, or the model could not say.
    Unclassified,
    /// A dash stands for its authors: they are taken from the reference before.
    Repeated { part: ReferencePart },
    /// A dash stands for its authors, and the reference before does not say who they are.
    Unresolved { part: ReferencePart },
    /// Words of a value are nowhere in the reference as printed.
    NotPrinted { part: ReferencePart },
    /// Not written as such an identifier is: a figure misread, or a space in an address.
    Malformed { part: ReferencePart },
    /// The value is in two pieces, one on each side of a page break or of two entries joined.
    InTwo { part: ReferencePart },
    /// It holds several dates or numbers in brackets: two references may have been read as one.
    Several,
    /// The numbers printed before the references skip some before this one.
    Gap { from: u32, to: u32 },
    /// The first of its page, and the page before could not be read: it may begin there.
    StartMissing,
    /// The last of its page, and the page after could not be read, or the model's answer
    /// stopped there: its end may be missing.
    EndMissing,
}

impl Doubt {
    /// The doubt in words, for a file or a terminal; `label` names a part's column.
    pub fn words(&self, label: impl Fn(ReferencePart) -> String) -> String {
        match self {
            // One of a list, whatever sentence the model wrote.
            Self::Said { words } => format!("the model says: {}", words.trim_end_matches('.')),
            Self::Missing { part } => format!("{}: missing", label(*part)),
            Self::Unclassified => "kind of work not known".into(),
            Self::Repeated { part } => {
                format!(
                    "{}: a dash, for those of the reference before",
                    label(*part)
                )
            }
            Self::Unresolved { part } => {
                format!("{}: a dash, and nothing says for whom", label(*part))
            }
            Self::NotPrinted { part } => {
                format!("{}: not in the reference as printed", label(*part))
            }
            Self::Malformed { part } => format!("{}: not written as one is", label(*part)),
            Self::InTwo { part } => format!("{}: put together from two pieces", label(*part)),
            Self::Several => "may be several references read as one".into(),
            Self::Gap { from, to } if from == to => {
                format!("number {from} of the list is missing before it")
            }
            Self::Gap { from, to } => {
                format!("numbers {from} to {to} of the list are missing before it")
            }
            Self::StartMissing => "may begin on the page before, which was not read".into(),
            Self::EndMissing => "its end may be missing".into(),
        }
    }
}

/// What the pages say of a reference, besides its cells.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Around {
    pub start_missing: bool,
    pub end_missing: bool,
    /// The numbers the list skips before it.
    pub skipped: Option<(u32, u32)>,
}

pub(super) fn of(reference: &CitedReference, around: Around) -> Vec<Doubt> {
    let mut out = Vec::new();
    let said = reference.text(ReferencePart::Doubt);
    if !said.trim().is_empty() {
        out.push(Doubt::Said {
            words: said.trim().to_string(),
        });
    }
    if let Some((from, to)) = around.skipped {
        out.push(Doubt::Gap { from, to });
    }
    if around.start_missing {
        out.push(Doubt::StartMissing);
    }
    if around.end_missing {
        out.push(Doubt::EndMissing);
    }
    let printed = reference.printed();
    if several(&printed) {
        out.push(Doubt::Several);
    }
    missing(reference, &mut out);
    for part in [ReferencePart::Authors, ReferencePart::Editors] {
        if reference.repeated.iter().any(|r| r.part == part) {
            out.push(Doubt::Repeated { part });
        } else if reference.written(part).iter().any(|n| names::is_dash(n)) {
            out.push(Doubt::Unresolved { part });
        }
    }
    let words = folded(&printed);
    for cell in &reference.cells {
        let Some(part) = cell.part else { continue };
        if malformed(part, &cell.value.joined()) {
            out.push(Doubt::Malformed { part });
        }
        // What the researcher typed may well be more than the page prints.
        if !cell.typed && !words.is_empty() && !is_printed(part, &cell.value, &words) {
            out.push(Doubt::NotPrinted { part });
        }
    }
    out
}

/// The parts lacking that a reference of its kind has. An unsigned piece in a newspaper and a
/// page of a site with no date are common, and no reason to look.
fn missing(reference: &CitedReference, out: &mut Vec<Doubt>) {
    let has = |part| {
        reference.cell(part).is_none_or(|c| {
            !c.value.joined().trim().is_empty() || reference.repeated.iter().any(|r| r.part == part)
        })
    };
    let kind = WorkKind::read(&reference.text(ReferencePart::Kind));
    if reference.cell(ReferencePart::Kind).is_some() && kind == WorkKind::Other {
        out.push(Doubt::Unclassified);
    }
    let mut lacks = |part| out.push(Doubt::Missing { part });
    if !has(ReferencePart::Title) {
        lacks(ReferencePart::Title);
    }
    if !has(ReferencePart::Date) && kind != WorkKind::WebPage {
        lacks(ReferencePart::Date);
    }
    let signed = matches!(
        kind,
        WorkKind::JournalArticle
            | WorkKind::Book
            | WorkKind::Chapter
            | WorkKind::Thesis
            | WorkKind::ConferencePaper
    );
    if signed && !has(ReferencePart::Authors) && !has_editors(reference) {
        lacks(ReferencePart::Authors);
    }
    let contained = matches!(kind, WorkKind::JournalArticle | WorkKind::Chapter);
    if contained && !has(ReferencePart::Container) {
        lacks(ReferencePart::Container);
    }
}

fn has_editors(reference: &CitedReference) -> bool {
    !reference.text(ReferencePart::Editors).trim().is_empty()
}

/// Letters and figures alone, small and unaccented: what two writings of the same words share,
/// whatever their punctuation, their spaces and the hyphens a line break puts in them.
pub(super) fn folded(text: &str) -> String {
    text.nfkd()
        .filter(|c| !is_combining_mark(*c) && c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// Whether a value's words are among the printed ones (`words`, folded). A title's follow each
/// other there; a date's or a place's may stand in another order.
fn is_printed(part: ReferencePart, value: &FieldValue, words: &str) -> bool {
    let each = |text: &str| {
        text.split(|c: char| !(c.is_alphanumeric() || is_combining_mark(c)))
            .map(folded)
            .all(|w| words.contains(&w))
    };
    let run = |text: &str| words.contains(&folded(text));
    match part {
        // Said of the reference, not in it.
        ReferencePart::Printed | ReferencePart::Kind | ReferencePart::Doubt => true,
        ReferencePart::Authors | ReferencePart::Editors | ReferencePart::Translators => {
            let names = match value {
                FieldValue::List(items) => items.clone(),
                other => vec![other.joined()],
            };
            names
                .iter()
                .filter(|n| !names::is_dash(n) && !names::is_others(n))
                .all(|n| each(n))
        }
        ReferencePart::Title | ReferencePart::Container | ReferencePart::Series => {
            run(&value.joined())
        }
        ReferencePart::Doi => bare_doi(&value.joined()).is_none_or(|doi| run(&doi)),
        ReferencePart::Isbn | ReferencePart::Issn | ReferencePart::Url | ReferencePart::Pages => {
            run(&value.joined())
        }
        ReferencePart::Date
        | ReferencePart::Volume
        | ReferencePart::Issue
        | ReferencePart::Edition
        | ReferencePart::Publisher
        | ReferencePart::Place
        | ReferencePart::Accessed
        | ReferencePart::Language => each(&value.joined()),
    }
}

/// Whether an identifier or an address is not written as one is.
fn malformed(part: ReferencePart, value: &str) -> bool {
    let value = value.trim();
    if value.is_empty() {
        return false;
    }
    match part {
        ReferencePart::Doi => !is_doi(value),
        ReferencePart::Isbn => !identifiers(value).iter().all(|n| is_isbn(n)),
        ReferencePart::Issn => !identifiers(value).iter().all(|n| is_issn(n)),
        ReferencePart::Url => value.contains(char::is_whitespace) || !value.contains('.'),
        _ => false,
    }
}

fn is_doi(value: &str) -> bool {
    let Some(doi) = bare_doi(value) else {
        return false;
    };
    let Some((registrant, name)) = doi.strip_prefix("10.").and_then(|d| d.split_once('/')) else {
        return false;
    };
    let registered = registrant.split('.').next().unwrap_or_default();
    (4..=9).contains(&registered.len())
        && registrant.chars().all(|c| c.is_ascii_digit() || c == '.')
        && !name.is_empty()
        && !doi.contains(char::is_whitespace)
}

/// The numbers a cell gives, what is between brackets after one (`(hbk)`) left out: a book often
/// prints its two editions'.
fn identifiers(value: &str) -> Vec<String> {
    let mut plain = String::new();
    let mut depth = 0;
    for c in value.chars() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            _ if depth <= 0 => plain.push(c),
            _ => {}
        }
    }
    plain
        .split([',', ';', '/'])
        .map(|number| {
            number
                .trim()
                .trim_start_matches(|c: char| c.is_alphabetic() || c == ':' || c.is_whitespace())
                .chars()
                .filter(|c| c.is_ascii_digit() || c.eq_ignore_ascii_case(&'x'))
                .collect::<String>()
                .to_uppercase()
        })
        .filter(|n| !n.is_empty())
        .collect()
}

fn figures(number: &str) -> Option<Vec<u32>> {
    let last = number.chars().count().checked_sub(1)?;
    number
        .chars()
        .enumerate()
        .map(|(i, c)| match c {
            'X' if i == last => Some(10),
            c => c.to_digit(10),
        })
        .collect()
}

fn is_isbn(number: &str) -> bool {
    let Some(figures) = figures(number) else {
        return false;
    };
    match figures.len() {
        10 => {
            let sum: u32 = figures.iter().zip((1..=10).rev()).map(|(f, w)| f * w).sum();
            sum.is_multiple_of(11)
        }
        13 => {
            let sum: u32 = figures
                .iter()
                .enumerate()
                .map(|(i, f)| if i % 2 == 0 { *f } else { f * 3 })
                .sum();
            figures[12] < 10 && sum.is_multiple_of(10)
        }
        _ => false,
    }
}

fn is_issn(number: &str) -> bool {
    let Some(figures) = figures(number) else {
        return false;
    };
    let sum: u32 = figures.iter().zip((1..=8).rev()).map(|(f, w)| f * w).sum();
    figures.len() == 8 && sum.is_multiple_of(11)
}

/// Whether printed words read as two references: two dates between brackets, as an author–date
/// list prints one for each, or two numbers between square ones.
fn several(printed: &str) -> bool {
    let between = |open: char, close: char, is_one: &dyn Fn(&str) -> bool| {
        printed
            .split(open)
            .skip(1)
            .filter_map(|rest| rest.split_once(close))
            .filter(|(inside, _)| is_one(inside.trim()))
            .count()
    };
    let year = |inside: &str| {
        let inside = inside.trim_end_matches(|c: char| c.is_ascii_lowercase());
        inside.len() == 4
            && (inside.starts_with("18") || inside.starts_with("19") || inside.starts_with("20"))
            && inside.chars().all(|c| c.is_ascii_digit())
    };
    let number = |inside: &str| {
        (1..=3).contains(&inside.len()) && inside.chars().all(|c| c.is_ascii_digit())
    };
    between('(', ')', &year) > 1 || between('[', ']', &number) > 1
}

/// The number a list prints before a reference: `[12]`, `12.` or `12)`; never a year, as a
/// title may begin with one.
pub(super) fn number(printed: &str) -> Option<u32> {
    let printed = printed.trim_start();
    let bracketed = printed.strip_prefix('[');
    let rest = bracketed.unwrap_or(printed);
    let figures: String = rest.chars().take_while(char::is_ascii_digit).collect();
    let after = rest[figures.len()..].chars().next()?;
    let closed = match bracketed {
        Some(_) => after == ']',
        None => matches!(after, '.' | ')') || after == '\t',
    };
    (closed && figures.len() <= 3)
        .then(|| figures.parse().ok())
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifiers_are_checked_by_their_last_figure() {
        for (part, good) in [
            (ReferencePart::Doi, "10.1017/S0021853700023014"),
            (ReferencePart::Doi, "https://doi.org/10.1000/182"),
            (ReferencePart::Isbn, "978-2-07-036002-4"),
            (ReferencePart::Isbn, "0-306-40615-2"),
            (ReferencePart::Isbn, "ISBN 978-0-306-40615-7 (hbk)"),
            (ReferencePart::Isbn, "0-306-40615-2, 978-0-306-40615-7"),
            (ReferencePart::Issn, "0021-8537"),
            (ReferencePart::Issn, "2434-561X"),
            (ReferencePart::Url, "https://example.org/a"),
            (ReferencePart::Isbn, ""),
        ] {
            assert!(!malformed(part, good), "{good}");
        }
        for (part, bad) in [
            (ReferencePart::Doi, "doi.org"),
            (ReferencePart::Doi, "10.1017/S00218537 00023014"),
            (ReferencePart::Doi, "11.1017/x"),
            (ReferencePart::Isbn, "978-2-07-036002-5"),
            (ReferencePart::Isbn, "0-306-4061"),
            (ReferencePart::Issn, "0021-8536"),
            (ReferencePart::Url, "https://example. org/a"),
            (ReferencePart::Url, "example"),
        ] {
            assert!(malformed(part, bad), "{bad}");
        }
    }

    #[test]
    fn two_references_read_as_one_show_two_dates_or_numbers() {
        assert!(several(
            "Diallo, A. (2019). Archives. Koné, S. (2020b). Sahel."
        ));
        assert!(several("[3] Diallo, A., 2019. [4] Koné, S., 2020."));
        for one in [
            "Diallo, A. (2019). Archives et mémoire (2nd ed.).",
            "Weber, M. (1922 [1968]). Economy and Society.",
            "Diallo, A. (2019). Le tournant (1960–1970).",
            "[3] Diallo, A., 2019, [online].",
        ] {
            assert!(!several(one), "{one}");
        }
    }

    #[test]
    fn the_number_a_list_prints_is_read() {
        assert_eq!(number("[12] Diallo"), Some(12));
        assert_eq!(number(" 7. Koné"), Some(7));
        assert_eq!(number("7) Koné"), Some(7));
        for none in ["1984. Orwell", "Diallo", "[12", "2019 Koné", "12 Koné", ""] {
            assert_eq!(number(none), None, "{none}");
        }
    }

    #[test]
    fn a_value_is_looked_for_among_the_printed_words() {
        let words = folded(
            "Diallo, A. & S. Koné (2019). Archives et mé-\nmoire : enquête. Paris and Dakar, \
             12 May, 41–58. https://doi.org/10.1000/ab-12",
        );
        let text = |t: &str| FieldValue::Text(t.into());
        for (part, value) in [
            (ReferencePart::Title, "Archives et mémoire: enquête"),
            (ReferencePart::Date, "May 12, 2019"),
            (ReferencePart::Place, "Paris; Dakar"),
            (ReferencePart::Pages, "41-58"),
            (ReferencePart::Doi, "10.1000/ab-12"),
            (ReferencePart::Kind, "Journal article"),
            (ReferencePart::Issue, ""),
        ] {
            assert!(is_printed(part, &text(value), &words), "{part:?} {value}");
        }
        for (part, value) in [
            (ReferencePart::Title, "Archives et histoire"),
            (ReferencePart::Doi, "10.1000/cd-34"),
            (ReferencePart::Pages, "41-68"),
        ] {
            assert!(!is_printed(part, &text(value), &words), "{part:?} {value}");
        }
        let names =
            |items: &[&str]| FieldValue::List(items.iter().map(|n| n.to_string()).collect());
        assert!(is_printed(
            ReferencePart::Authors,
            &names(&["Diallo, A.", "Koné, S.", "et al."]),
            &words
        ));
        // A given name the page only gives the initial of.
        assert!(!is_printed(
            ReferencePart::Authors,
            &names(&["Diallo, Aminata"]),
            &words
        ));
    }
}
