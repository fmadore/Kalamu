//! Whether a text corrected since an analysis read it still holds the quotations taken from it.
//! An answer is never rewritten: a quotation keeps the words and the place it was found with, and
//! the researcher is told which ones the correction reached.

use super::{CitedText, Evidence};
use crate::PieceRef;
use crate::snapshot::Spans;

/// A text as it is now, read once to look for many quotations.
pub struct Since {
    /// Each part's page, when it is one, and its words.
    parts: Vec<(Option<PieceRef>, String)>,
    /// Each turn's speaker and words.
    turns: Vec<(Option<String>, String)>,
}

impl Since {
    pub fn new(now: CitedText<'_>) -> Self {
        let spans = Spans::of(now.text);
        Self {
            parts: now
                .parts
                .iter()
                .map(|part| {
                    let page =
                        matches!(part.piece, PieceRef::Page { .. }).then(|| part.piece.clone());
                    let words = spans.slice(part.start, part.end).unwrap_or_default();
                    (page, spaced(words))
                })
                .collect(),
            turns: now
                .turns
                .iter()
                .map(|turn| {
                    let words = spans.turn(turn).unwrap_or_default();
                    (turn.speaker.clone(), spaced(words))
                })
                .collect(),
        }
    }

    /// Whether a quotation's words are still in the text: on the page they were found on, for a
    /// text read from pages, and said by the same speaker, for a transcript. Every letter counts,
    /// since a correction may be of one; only white space does not, a line joined being none.
    pub fn holds(&self, evidence: &Evidence) -> bool {
        let words = spaced(&evidence.quote);
        // A quotation over several turns has its speakers' names in its words.
        if evidence.speaker.is_some() && evidence.end_turn.is_none() {
            return self
                .turns
                .iter()
                .any(|(speaker, said)| *speaker == evidence.speaker && said.contains(&words));
        }
        self.parts
            .iter()
            .filter(|(page, _)| evidence.page.is_none() || *page == evidence.page)
            .any(|(_, text)| text.contains(&words))
    }
}

/// The words with one space between them.
fn spaced(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests;
