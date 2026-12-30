//! A stored answer that lost its tables, and the page read again for them.
//!
//! Mistral OCR gives a page's tables apart from its text, and writes `[tbl-0.html](tbl-0.html)`
//! where each stood. Up to version 2.2.0 Kalamu kept the text alone, so those answers hold the
//! place of a table and not the table. They stay as they are for the jobs that hold them; the
//! cache does not serve them to another, and the page is read again under a key of its own.

use crate::StoredResult;

/// Whether `text` holds the place of a table that was given apart from it.
pub fn lacks_a_table(text: &str) -> bool {
    text.match_indices("[tbl-").any(|(at, _)| {
        let Some((name, rest)) = text[at + 1..].split_once("](") else {
            return false;
        };
        let number = name.strip_prefix("tbl-").and_then(|n| {
            n.strip_suffix(".html")
                .or_else(|| n.strip_suffix(".md"))
                .filter(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        });
        let same = rest.strip_prefix(name);
        number.is_some() && same.is_some_and(|after| after.starts_with(')'))
    })
}

impl StoredResult {
    /// Whether the answer lost a table the model read.
    pub fn lacks_a_table(&self) -> bool {
        lacks_a_table(&self.output.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_place_of_a_table_is_known_from_any_other_link() {
        for lost in [
            "Les écoles :\n\n[tbl-0.html](tbl-0.html)\n\nBamako, 12 juin 1958.",
            "[tbl-12.html](tbl-12.html)",
            "Voir [1] puis [tbl-3.md](tbl-3.md).",
        ] {
            assert!(lacks_a_table(lost), "{lost}");
        }
        for whole in [
            "",
            "<table><tr><td>Kayes</td><td>12</td></tr></table>",
            "[tbl-0.html](tbl-1.html)",
            "[tbl-.html](tbl-.html)",
            "[tbl-0.html]",
            "[tbl-0.html](tbl-0.html",
            "![img-0.jpeg](img-0.jpeg)",
        ] {
            assert!(!lacks_a_table(whole), "{whole}");
        }
    }
}
