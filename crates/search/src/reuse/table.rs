//! Shared passages as a table, a row for each pair: both documents named with their identifiers
//! and their dates as they are recorded, where the passage stands in each, its words in each,
//! and what the researcher said of it.

use kalamu_core::{CsvCells, PieceRef, ReuseVerdict, ReusedText, Table, Timestamp};

use super::{DecidedReuse, ReusePlace, ReuseReport, ReusedPassage};
use crate::concordance::place;

const HEADINGS: [&str; 25] = [
    "document",
    "document_id",
    "date",
    "citation_key",
    "place",
    "from_character",
    "to_character",
    "text",
    "other_document",
    "other_document_id",
    "other_date",
    "other_citation_key",
    "other_place",
    "other_from_character",
    "other_to_character",
    "other_text",
    "words_shared",
    "words_near",
    "percent_of_document",
    "percent_of_other",
    "also_in",
    "decision",
    "decided_on",
    "text_changed_since",
    "note",
];

/// One side of a row, from the document's name to the passage's words.
struct Side<'a> {
    title: &'a str,
    id: String,
    date: Option<&'a str>,
    key: Option<&'a str>,
    place: String,
    span: (u32, u32),
    text: String,
}

impl Side<'_> {
    fn cells(self) -> [String; 8] {
        [
            self.title.to_string(),
            self.id,
            self.date.unwrap_or_default().to_string(),
            self.key.unwrap_or_default().to_string(),
            self.place,
            self.span.0.to_string(),
            self.span.1.to_string(),
            self.text,
        ]
    }
}

fn table(rows: Vec<Vec<String>>) -> Table {
    Table {
        headings: HEADINGS.map(String::from).to_vec(),
        rows,
        cells: CsvCells::Guarded,
    }
}

impl ReuseReport {
    /// The passages listed as a table.
    pub fn table(&self) -> Table {
        table(self.passages.iter().map(ReusedPassage::row).collect())
    }
}

impl ReusedPassage {
    fn row(&self) -> Vec<String> {
        let side = |at: &'_ ReusePlace, own: bool| {
            Side {
                title: &at.title,
                id: at.document_id.to_string(),
                date: at.date.as_deref(),
                key: at.citation_key.as_deref(),
                place: at.place(),
                span: (at.start, at.end),
                text: self.text(own),
            }
            .cells()
        };
        let mut row = Vec::with_capacity(HEADINGS.len());
        row.extend(side(&self.own, true));
        row.extend(side(&self.other, false));
        row.extend([
            self.shared.to_string(),
            self.near.to_string(),
            self.own.share.to_string(),
            self.other.share.to_string(),
            self.also_in.to_string(),
        ]);
        match &self.mark {
            Some(m) => row.extend(decided(m.verdict, m.decided_at, m.changed, &m.note)),
            None => row.extend([const { String::new() }; 4]),
        }
        row
    }
}

/// Every decision of a project as a table: what was found, as it stood when it was decided on.
pub fn decisions_table(decisions: &[DecidedReuse]) -> Table {
    let row = |d: &DecidedReuse| {
        let sides = [(&d.own, &d.decision.own), (&d.other, &d.decision.other)];
        let mut row = Vec::with_capacity(HEADINGS.len());
        for (named, text) in sides {
            row.extend(
                Side {
                    title: &named.title,
                    id: text.document_id.to_string(),
                    date: named.date.as_deref(),
                    key: named.citation_key.as_deref(),
                    place: reuse_pages(text),
                    span: (text.start, text.end),
                    text: text.text.clone(),
                }
                .cells(),
            );
        }
        let said = &d.decision;
        row.extend([
            said.shared.to_string(),
            said.near.to_string(),
            String::new(),
            String::new(),
            String::new(),
        ]);
        row.extend(decided(
            said.verdict,
            said.decided_at,
            d.changed,
            &said.note,
        ));
        row
    };
    table(decisions.iter().map(row).collect())
}

fn decided(verdict: ReuseVerdict, at: Timestamp, changed: bool, note: &str) -> [String; 4] {
    [
        verdict.as_words().to_string(),
        at.utc_date(),
        if changed { "yes" } else { "no" }.to_string(),
        note.to_string(),
    ]
}

/// Where the text a decision was made on stands: its pages.
pub fn reuse_pages(text: &ReusedText) -> String {
    pages(
        (&text.piece, text.index),
        (&text.last_piece, text.last_index),
    )
}

/// The page or part a passage begins on, and the one it ends on when it is another.
fn pages((first, index): (&PieceRef, u32), (last, last_index): (&PieceRef, u32)) -> String {
    let from = place(None, first, index);
    if index == last_index {
        from
    } else {
        format!("{from} – {}", place(None, last, last_index))
    }
}

impl ReusePlace {
    /// Its pages, or when it is said in a recording.
    pub fn place(&self) -> String {
        match self.at_ms {
            Some(_) => place(self.at_ms, &self.piece, self.index),
            None => pages(
                (&self.piece, self.index),
                (&self.last_piece, self.last_index),
            ),
        }
    }
}
