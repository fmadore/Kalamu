//! One value from the rows of a reference that is in several: cut by a page break, or read as
//! two entries and joined again. Nothing is chosen between two values that differ but the kind
//! of work, which the row read last says best, having been read with the one before.

use super::ReferencePart;
use crate::{FieldKind, FieldValue};

/// The value, and whether it was put together from two pieces: a title begun on one page and
/// ended on the next.
pub(super) fn value(
    part: Option<ReferencePart>,
    kind: &FieldKind,
    values: &[&FieldValue],
) -> (FieldValue, bool) {
    if let [only] = values {
        return ((*only).clone(), false);
    }
    if matches!(kind, FieldKind::List { .. } | FieldKind::Choices { .. }) {
        let items = values.iter().flat_map(|v| match v {
            FieldValue::List(items) => items.clone(),
            other => vec![other.joined()],
        });
        return (FieldValue::List(once(items)), false);
    }
    let texts = once(values.iter().map(|v| v.joined()));
    if matches!(kind, FieldKind::Choice { .. }) {
        return (
            FieldValue::Text(texts.last().cloned().unwrap_or_default()),
            false,
        );
    }
    if part == Some(ReferencePart::Doubt) {
        return (FieldValue::Text(texts.join("; ")), false);
    }
    // A piece the other holds already says nothing more.
    let pieces: Vec<&String> = texts
        .iter()
        .enumerate()
        .filter(|(at, text)| {
            !texts
                .iter()
                .enumerate()
                .any(|(other, whole)| other != *at && whole.contains(text.as_str()))
        })
        .map(|(_, text)| text)
        .collect();
    let mut out = String::new();
    for piece in &pieces {
        join(&mut out, piece, part.is_some_and(ReferencePart::is_address));
    }
    (FieldValue::Text(out), pieces.len() > 1)
}

/// `piece` after what is written: at once in an address, or after the dash of a range (`41–`,
/// `58`); without its hyphen where a word was cut; after a space otherwise.
fn join(out: &mut String, piece: &str, address: bool) {
    let cut_word = out.ends_with('-')
        && out.chars().rev().nth(1).is_some_and(char::is_alphabetic)
        && piece.chars().next().is_some_and(char::is_lowercase);
    if address {
    } else if cut_word {
        out.pop();
    } else if !out.is_empty() && !out.ends_with(['-', '\u{2013}', '\u{2014}']) {
        out.push(' ');
    }
    out.push_str(piece);
}

/// Those that say something, each once.
fn once(items: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for item in items {
        let item = item.trim();
        if !item.is_empty() && !out.iter().any(|o| o.to_lowercase() == item.to_lowercase()) {
            out.push(item.to_string());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(part: ReferencePart, pieces: [&str; 2]) -> (String, bool) {
        let values = pieces.map(|p| FieldValue::Text(p.into()));
        let (value, in_two) = value(Some(part), &FieldKind::Text, &[&values[0], &values[1]]);
        (value.joined(), in_two)
    }

    #[test]
    fn two_pieces_of_a_value_are_put_together_as_they_were_printed() {
        use ReferencePart::*;
        for (part, pieces, one, in_two) in [
            (
                Title,
                ["Archives et", "mémoire"],
                "Archives et mémoire",
                true,
            ),
            (
                Title,
                ["Archives et mé-", "moire"],
                "Archives et mémoire",
                true,
            ),
            (Title, ["Rouch-", "Paris"], "Rouch-Paris", true),
            (
                Title,
                ["Archives et mémoire", ""],
                "Archives et mémoire",
                false,
            ),
            (Title, ["Archives", "archives"], "Archives", false),
            (Volume, ["12", "12(2)"], "12(2)", false),
            (Pages, ["41–", "58"], "41–58", true),
            (Doi, ["10.1000/ab", "-12"], "10.1000/ab-12", true),
            (Doubt, ["one", "two"], "one; two", false),
        ] {
            assert_eq!(text(part, pieces), (one.to_string(), in_two), "{pieces:?}");
        }
    }

    #[test]
    fn names_are_listed_once_and_the_kind_read_last_is_the_works() {
        let list = |items: &[&str]| FieldValue::List(items.iter().map(|n| n.to_string()).collect());
        let (a, b) = (list(&["Diallo, A."]), list(&["Diallo, A.", "Koné, S."]));
        assert_eq!(
            value(
                Some(ReferencePart::Authors),
                &FieldKind::List { max: None },
                &[&a, &b]
            ),
            (list(&["Diallo, A.", "Koné, S."]), false)
        );
        let kinds = ["Book", "Journal article"].map(|k| FieldValue::Text(k.into()));
        let choice = FieldKind::Choice {
            values: vec!["Book".into(), "Journal article".into()],
        };
        assert_eq!(
            value(Some(ReferencePart::Kind), &choice, &[&kinds[0], &kinds[1]])
                .0
                .joined(),
            "Journal article"
        );
    }
}
