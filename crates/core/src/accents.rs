//! A letter and its accent written as one character, where Unicode has one (#607).
//!
//! `ó` can be one character, or an `o` and a mark put over it. Both look the same, and a search,
//! a count of words or a table takes them for two spellings. Models write the first nearly
//! always, and the second now and then on the same page, so what they answer is joined before it
//! is kept.

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

/// Joins each mark to the letter it follows, where one character holds both. A letter that takes
/// none of its marks stays as written, with their order (Hebrew's points, Arabic's vowels), and
/// so does a character without marks that Unicode would write as another.
pub fn joined(text: &str) -> String {
    if !text.chars().any(is_combining_mark) {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while !rest.is_empty() {
        let next_letter = rest
            .char_indices()
            .skip(1)
            .find(|(_, c)| !is_combining_mark(*c));
        let (written, after) = rest.split_at(next_letter.map_or(rest.len(), |(at, _)| at));
        let composed: String = written.nfc().collect();
        out.push_str(if joins(written, &composed) {
            &composed
        } else {
            written
        });
        rest = after;
    }
    out
}

/// Whether `composed` joins a mark `written` keeps apart: it is shorter, or as long with another
/// letter that takes one of the marks (`ò` and a dot below, against `ọ` and a grave).
fn joins(written: &str, composed: &str) -> bool {
    let (long, short) = (written.chars().count(), composed.chars().count());
    let letter = composed.chars().next();
    let another = letter != written.chars().next() && letter.into_iter().nfd().count() > 1;
    short < long || (long > 1 && short == long && another)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mark_is_joined_to_its_letter_where_one_character_holds_both() {
        for (written, one) in [
            ("ro\u{301}, ro\u{301}", "ró, ró"),
            ("e\u{323}\u{300}w\u{300}e\u{323}", "ẹ\u{300}ẁẹ"),
            ("\u{113}\u{301}", "ḗ"),
            // The same letter, its marks shared out otherwise.
            ("o\u{300}\u{323}", "ọ\u{300}"),
            ("\u{F2}\u{323}", "ọ\u{300}"),
            // Other scripts: Greek, Arabic, Japanese, a Bengali vowel of two parts.
            ("α\u{313}\u{301}", "ἄ"),
            ("ا\u{653}", "آ"),
            ("か\u{3099}", "が"),
            ("ক\u{9C7}\u{9BE}", "ক\u{9CB}"),
        ] {
            assert_eq!(joined(written), one, "{written:?}");
            assert_eq!(joined(one), one, "{one:?}");
        }
    }

    #[test]
    fn nothing_else_of_a_text_changes() {
        for text in [
            "",
            "Ọlọ\u{301}run, ẹ\u{300}kọ\u{301}: no letter holds these marks",
            // Marks in the order they are typed, which Unicode's own form would change.
            "מ\u{5C1}\u{5B8}ל\u{5B7}\u{5B4}ם",
            "مُحَم\u{651}\u{64E}د",
            "\u{301} at the start, and\u{34F}\u{301}",
        ] {
            assert_eq!(joined(text), text, "{text:?}");
        }
        // Characters Unicode would write as others (a name's own form, a unit, a Hebrew letter with
        // its point), beside a mark that is joined.
        assert_eq!(
            joined("\u{FA19} \u{212B} \u{FB2A}\u{5B8} e\u{301}"),
            "\u{FA19} \u{212B} \u{FB2A}\u{5B8} é"
        );
    }
}
