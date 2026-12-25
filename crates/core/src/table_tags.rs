//! The tags of the tables that models write in HTML (Mistral OCR, Soma and LightOnOCR-3 do), found
//! in a page's text. The files and the review set such a table as one; what counts, compares or
//! looks for words passes its tags over, and reads its entities ([`blanked`]).

use std::borrow::Cow;
use std::ops::Range;

use crate::entities;

/// Stands after a character an entity of a table names, once for each other character it is
/// written with: a mark that shows nothing (U+034F), which whoever reads words passes over.
pub const JOINER: char = '\u{34F}';

/// The tags that make a table, and those that only format the words of a cell.
const TAGS: [&str; 28] = [
    "table", "caption", "colgroup", "col", "thead", "tbody", "tfoot", "tr", "th", "td", "br", "p",
    "div", "li", "ul", "ol", "b", "strong", "i", "em", "u", "s", "span", "font", "small", "big",
    "center", "a",
];

/// A tag, where it stands in the text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tag<'a> {
    /// `[start, end)` in bytes, its `<` and `>` included.
    pub at: Range<usize>,
    /// Its name in small letters.
    pub name: &'static str,
    pub closing: bool,
    /// What it says after its name, as written.
    pub attributes: &'a str,
}

/// Every tag of a table in `text`; none when it holds no table. A `<` in prose is no tag.
pub fn tags(text: &str) -> Vec<Tag<'_>> {
    let found: Vec<Tag<'_>> = text
        .match_indices('<')
        .filter_map(|(at, _)| tag_at(text, at))
        .collect();
    if found.iter().any(|tag| tag.name == "table") {
        found
    } else {
        Vec::new()
    }
}

fn tag_at(text: &str, at: usize) -> Option<Tag<'_>> {
    let inside = &text[at + 1..];
    let inside = &inside[..inside.find(['<', '>'])?];
    if !text[at + 1 + inside.len()..].starts_with('>') {
        return None;
    }
    let words = inside.strip_prefix('/').unwrap_or(inside);
    let name = &words[..words
        .find(|c: char| !c.is_ascii_alphanumeric())
        .unwrap_or(words.len())];
    let attributes = &words[name.len()..];
    if !attributes.is_empty() && !attributes.starts_with(|c: char| c == '/' || c.is_whitespace()) {
        return None;
    }
    let name = TAGS
        .into_iter()
        .find(|tag| tag.eq_ignore_ascii_case(name))?;
    Some(Tag {
        at: at..at + inside.len() + 2,
        name,
        closing: inside.starts_with('/'),
        attributes,
    })
}

/// `text` as it is read, every word where it stood, counted in characters: a space for each
/// character of its tables' tags, so that none is taken for a word, and in a table an entity
/// (`&amp;`) as the character it names, then [`JOINER`]s.
pub fn blanked(text: &str) -> Cow<'_, str> {
    if !text.contains('<') {
        return Cow::Borrowed(text);
    }
    let tags = tags(text);
    if tags.is_empty() {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len());
    let mut from = 0;
    let mut in_table = false;
    for tag in tags {
        read(&text[from..tag.at.start], in_table, &mut out);
        out.extend(text[tag.at.clone()].chars().map(|_| ' '));
        if tag.name == "table" {
            in_table = !tag.closing;
        }
        from = tag.at.end;
    }
    read(&text[from..], in_table, &mut out);
    Cow::Owned(out)
}

fn read(words: &str, in_table: bool, out: &mut String) {
    if !in_table {
        return out.push_str(words);
    }
    for (written, named) in entities::cut(words) {
        let Some(named) = named else {
            out.push_str(written);
            continue;
        };
        out.push(named);
        let rest = if named.is_whitespace() { ' ' } else { JOINER };
        out.extend(written.chars().skip(1).map(|_| rest));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Worked cases of which tags are a table's, written for the interface, whose own rule
    /// (`src/lib/tableTags.ts`) must find the same: both count a text's characters with them.
    #[test]
    fn export_tag_cases_for_the_interface() -> Result<(), Box<dyn std::error::Error>> {
        let cases = [
            "<table><tr><td>Kayes</td><td>12</td></tr></table>",
            "Écoles :\n<TABLE border=1>\n <tr><td colspan=\"2\">Ségou<br/>1956</TD>",
            "<table><tr><td>XIX<sup>e</sup>, a < b et <12></td></tr></table> <i>annuel</i>",
            "Bamako <b>1958</b><br>",
            "a < b, <td>12</td>, <table 12",
            "<tablet><table/><td title=\"été\">é</td>",
            "D&amp;S <table><tr><td>Gao &amp; l&#39;Air&nbsp;12</td></tr></table> D&amp;S",
            "",
        ];
        let cases: Vec<serde_json::Value> = cases
            .iter()
            .map(|text| serde_json::json!({ "text": text, "blanked": blanked(text) }))
            .collect();
        crate::test_support::write_interface_json("src/lib/tagCases.json", &cases)
    }

    #[test]
    fn a_table_s_tags_become_spaces_and_nothing_else_moves() {
        let text = "Écoles <table><tr><td title=\"été\">Kayes</td></tr></table> <i>annuel</i>";
        let without = blanked(text);
        assert_eq!(without.chars().count(), text.chars().count());
        assert_eq!(
            without.split_whitespace().collect::<Vec<_>>(),
            ["Écoles", "Kayes", "annuel"]
        );
        let at = |text: &str| text.chars().position(|c| c == 'K');
        assert_eq!(at(&without), at(text));
        // In a table, an entity is read as the character it names.
        let text = "<table><td>caf&#233;s</td><td>12</td></table>";
        let read: String = blanked(text).chars().filter(|c| *c != JOINER).collect();
        assert_eq!(read.split_whitespace().collect::<Vec<_>>(), ["cafés", "12"]);
        assert_eq!(blanked(text).chars().count(), text.chars().count());
        // Without a table, nothing is taken for a tag.
        for text in ["", "a < b", "Bamako <b>1958</b>", "<td>12</td>"] {
            assert!(matches!(blanked(text), Cow::Borrowed(same) if same == text));
        }
    }
}
