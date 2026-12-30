//! A concordance as tables, and a line's place in words.

use kalamu_core::{CsvCells, PieceRef, Table};

use super::{Concordance, ConcordanceLine};

fn number(value: f64) -> String {
    format!("{value:.2}")
}

/// A passage's page, or the time in its recording.
pub(crate) fn place(at_ms: Option<u64>, piece: &PieceRef, index: u32) -> String {
    match (at_ms, piece.label()) {
        (Some(at), _) => kalamu_core::result::short_clock(at),
        (None, label) if label.is_empty() => (index + 1).to_string(),
        (None, label) => label,
    }
}

impl ConcordanceLine {
    /// Its page, or its time in a recording.
    pub fn place(&self) -> String {
        place(self.at_ms, &self.piece, self.index)
    }
}

impl Concordance {
    /// The lines as a table, the words found in a column of their own.
    pub fn lines_table(&self) -> Table {
        Table {
            headings: [
                "document", "date", "place", "before", "words", "after", "reviewed",
            ]
            .map(String::from)
            .to_vec(),
            rows: self
                .lines
                .iter()
                .map(|l| {
                    vec![
                        l.title.clone(),
                        l.date.clone().unwrap_or_default(),
                        l.place(),
                        l.before.clone(),
                        l.words.clone(),
                        l.after.clone(),
                        if l.reviewed { "yes" } else { "no" }.to_string(),
                    ]
                })
                .collect(),
            cells: CsvCells::Guarded,
        }
    }

    /// How often the term occurs in each document it stands in.
    pub fn documents_table(&self) -> Table {
        Table {
            headings: ["document", "date", "count", "words", "per_10000_words"]
                .map(String::from)
                .to_vec(),
            rows: self
                .documents
                .iter()
                .map(|d| {
                    vec![
                        d.title.clone(),
                        d.date.clone().unwrap_or_default(),
                        d.count.to_string(),
                        d.words.to_string(),
                        number(d.rate),
                    ]
                })
                .collect(),
            cells: CsvCells::Guarded,
        }
    }
}
