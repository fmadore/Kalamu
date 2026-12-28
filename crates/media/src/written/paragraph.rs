//! A paragraph of a word processor's file, with what its styles say of it and where it stands.

use std::collections::HashMap;

use kalamu_core::draft::DraftParagraph;

/// How far in a paragraph stands before it is taken for set in, in twentieths of a point (half
/// a centimetre).
const SET_IN: i32 = 280;

/// A style of paragraphs, as the file defines it.
#[derive(Debug, Clone, Default)]
pub(crate) struct Style {
    pub(crate) name: String,
    pub(crate) based_on: Option<String>,
    /// How far in its paragraphs stand, in twentieths of a point.
    pub(crate) left: Option<i32>,
    pub(crate) list: bool,
}

/// A file's styles of paragraphs, by the name its paragraphs ask for them.
#[derive(Debug, Default)]
pub(crate) struct Styles(HashMap<String, Style>);

impl Extend<(String, Style)> for Styles {
    fn extend<T: IntoIterator<Item = (String, Style)>>(&mut self, more: T) {
        self.0.extend(more);
    }
}

/// What is said of a paragraph by its style.
#[derive(Debug, Clone, Default)]
struct Said {
    name: String,
    left: i32,
    list: bool,
}

impl Styles {
    /// What a style says, taking from the one it is based on what it leaves out.
    fn said_by(&self, id: &str) -> Said {
        let mut out = Said::default();
        let mut left = None;
        let mut next = Some(id.to_string());
        // A style based on itself ends the chain as a long one does.
        for _ in 0..16 {
            let Some(style) = next.and_then(|id| self.0.get(&id)) else {
                break;
            };
            // The first name that says something: *My quote*, based on *Quote*, is a quotation.
            out.name = format!("{} {}", out.name, style.name.to_lowercase());
            left = left.or(style.left);
            out.list |= style.list;
            next = style.based_on.clone();
        }
        out.left = left.unwrap_or_default();
        out
    }
}

/// A note as the file names it, among its footnotes or its endnotes.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct NoteId {
    pub(crate) endnote: bool,
    pub(crate) id: String,
}

/// Where a paragraph stands in the outermost table that holds it: its row, counted over the
/// whole file, and its place in the row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Cell {
    pub(super) row: usize,
    place: usize,
}

/// The tables open around the reader. One in a cell of another is read with that cell.
#[derive(Default)]
pub(crate) struct Tables {
    open: usize,
    row: usize,
    place: usize,
}

impl Tables {
    pub(crate) fn opened(&mut self) {
        self.open += 1;
    }

    pub(crate) fn closed(&mut self) {
        self.open = self.open.saturating_sub(1);
    }

    pub(crate) fn next_row(&mut self) {
        if self.in_the_outermost() {
            self.row += 1;
            self.place = 0;
        }
    }

    pub(crate) fn next_cell(&mut self) {
        if self.in_the_outermost() {
            self.place += 1;
        }
    }

    /// Whether what is met now stands in the outermost table, not in one of its cells' own.
    pub(crate) fn in_the_outermost(&self) -> bool {
        self.open == 1
    }

    pub(crate) fn cell(&self) -> Option<Cell> {
        (self.open > 0).then_some(Cell {
            row: self.row,
            place: self.place,
        })
    }
}

/// A paragraph being read.
#[derive(Default)]
pub(crate) struct ReadParagraph {
    pub(crate) paragraph: DraftParagraph,
    /// Where it calls a note, in characters, and which.
    pub(crate) calls: Vec<(usize, NoteId)>,
    pub(crate) cell: Option<Cell>,
    /// How far in it stands by itself, in twentieths of a point, whatever its style says.
    pub(crate) left: Option<i32>,
    chars: usize,
    said: Said,
}

impl ReadParagraph {
    pub(crate) fn new(cell: Option<Cell>) -> Self {
        Self {
            cell,
            ..Self::default()
        }
    }

    pub(crate) fn styled(&mut self, styles: &Styles, id: &str) {
        self.said = styles.said_by(id);
    }

    pub(crate) fn push(&mut self, text: &str) {
        self.paragraph.text.push_str(text);
        self.chars += text.chars().count();
    }

    /// Calls `note` where its words have come to.
    pub(crate) fn call(&mut self, note: NoteId) {
        self.calls.push((self.chars, note));
    }

    /// Read to its end: what its style says of it, beside what it says itself.
    pub(crate) fn finished(mut self) -> Self {
        let has = |words: &[&str]| words.iter().any(|w| self.said.name.contains(w));
        self.paragraph.quotation = has(&["quot", "citation", "zitat", "block text"]);
        self.paragraph.heading |= has(&["heading", "title", "toc "]);
        self.paragraph.bibliography |= has(&["bibliograph", "literaturverzeichnis"]);
        self.paragraph.list |= self.said.list;
        self.paragraph.indented = self.left.unwrap_or(self.said.left) >= SET_IN;
        self.said = Said::default();
        self
    }
}
