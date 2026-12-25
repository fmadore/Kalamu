//! The tables a model writes in HTML (Mistral OCR, Soma and LightOnOCR-3 do), found in a page's
//! text and read into rows and cells, for the files that set them as tables ([`stretches`]) or as
//! plain lines ([`in_lines`]). The stored text keeps what the model wrote.
//!
//! Only what is surely a table is read as one, and nothing is lost: a table inside another, words
//! that stand in no cell, or more columns than a page can hold leave it as written. So does any
//! mark in a cell that is not the table's own (`<sup>`), as it is left outside tables. An answer
//! cut short keeps the rows it finished.

use kalamu_core::entities;
use kalamu_core::table_tags::{Tag, tags};

/// The most columns a table may have: Word opens no wider one, and a page holds none.
const WIDEST: usize = 63;

/// A stretch of a text: words as they were written, or a table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Stretch<'a> {
    Words(&'a str),
    Table(Table),
}

/// A table as it stands on its page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Table {
    /// What the model gave as its caption, on one or more lines; empty when nothing.
    pub caption: String,
    /// The cells that start on each row, from left to right.
    pub rows: Vec<Vec<Cell>>,
    /// How many columns it has.
    pub width: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Cell {
    /// Its words, on one or more lines.
    pub words: String,
    /// Whether it heads a column or a row.
    pub heading: bool,
    /// The first column it stands in, from 0.
    pub column: usize,
    /// How many columns and rows it covers.
    pub columns: usize,
    pub rows: usize,
}

/// What a row holds at one of its places.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Place<'a> {
    /// A cell that starts there.
    Starts(&'a Cell),
    /// A cell of a row above that still stands there.
    Covered(&'a Cell),
    /// No cell, one column wide: the row is shorter than the others.
    Empty,
}

impl Table {
    /// Each row from its first column to its last, no place left out.
    pub fn across(&self) -> Vec<Vec<Place<'_>>> {
        // By column, the cell of a row above that still stands there, and for how many rows.
        let mut standing: Vec<Option<(&Cell, usize)>> = vec![None; self.width];
        let mut across = Vec::with_capacity(self.rows.len());
        for row in &self.rows {
            let mut cells = row.iter().peekable();
            let mut places = Vec::new();
            let mut column = 0;
            while column < self.width {
                let (place, columns) =
                    if let Some(cell) = cells.next_if(|cell| cell.column == column) {
                        standing[column] = (cell.rows > 1).then(|| (cell, cell.rows - 1));
                        (Place::Starts(cell), cell.columns)
                    } else if let Some((cell, rows)) = standing[column] {
                        standing[column] = (rows > 1).then(|| (cell, rows - 1));
                        (Place::Covered(cell), cell.columns)
                    } else {
                        (Place::Empty, 1)
                    };
                places.push(place);
                column += columns;
            }
            across.push(places);
        }
        across
    }

    /// The table as lines of text: a line for each row, its cells parted by `between`. Where a
    /// cell covers several places, its words stand in the first. The caption stands above.
    pub fn lines(&self, between: &str) -> String {
        let mut lines: Vec<String> = self.caption.lines().map(String::from).collect();
        lines.extend(self.rows.iter().map(|row| {
            let mut places = vec![String::new(); self.width];
            for cell in row {
                places[cell.column] = cell.words.replace('\n', " ");
            }
            places.join(between)
        }));
        lines.join("\n")
    }
}

/// `text` cut at its tables: joined, its words and what each table was written as are the text.
pub(crate) fn stretches(text: &str) -> Vec<Stretch<'_>> {
    let tags = tags(text);
    let closed = closings(&tags);
    let mut out = Vec::new();
    let (mut from, mut next) = (0, 0);
    while let Some(tag) = tags.get(next) {
        if tag.closing || tag.name != "table" {
            next += 1;
            continue;
        }
        // Left as written, it is passed over whole: a table inside it is not read alone.
        let end = closed[next];
        if let Some((table, last)) = Reading::of(text, &tags, next, end) {
            if tag.at.start > from {
                out.push(Stretch::Words(&text[from..tag.at.start]));
            }
            out.push(Stretch::Table(table));
            from = tags[last].at.end;
            next = last + 1;
        } else {
            next = end.unwrap_or(next) + 1;
        }
    }
    if from < text.len() || out.is_empty() {
        out.push(Stretch::Words(&text[from..]));
    }
    out
}

/// `text` with each of its tables as plain lines ([`Table::lines`]), set apart from the words
/// around it, and by an empty line from another table right above.
pub(crate) fn in_lines(text: &str, between: &str) -> String {
    let mut out = String::with_capacity(text.len());
    // Where the last table ended.
    let mut ended = None;
    for stretch in stretches(text) {
        match stretch {
            Stretch::Words(words) => {
                if ended == Some(out.len()) && !words.starts_with('\n') {
                    out.push('\n');
                }
                out.push_str(words);
            }
            Stretch::Table(table) => {
                let touches = ended.is_some_and(|end| out[end..].trim().is_empty());
                let apart = if touches { "\n\n" } else { "\n" };
                while !out.is_empty() && !out.ends_with(apart) {
                    out.push('\n');
                }
                out.push_str(&table.lines(between));
                ended = Some(out.len());
            }
        }
    }
    out
}

/// For each tag that opens a table, the one that closes it, when one does.
fn closings(tags: &[Tag<'_>]) -> Vec<Option<usize>> {
    let mut closed = vec![None; tags.len()];
    let mut open = Vec::new();
    for (i, tag) in tags.iter().enumerate().filter(|(_, t)| t.name == "table") {
        if !tag.closing {
            open.push(i);
        } else if let Some(opened) = open.pop() {
            closed[opened] = Some(i);
        }
    }
    closed
}

/// A cell as it was written, before it has its place.
#[derive(Default)]
struct Written {
    words: String,
    heading: bool,
    columns: usize,
    rows: usize,
}

/// A table being read, tag after tag.
#[derive(Default)]
struct Reading {
    caption: String,
    rows: Vec<Vec<Written>>,
    /// What the words read now belong to.
    inside: Inside,
    /// Whether the last row still takes cells, and the rows read are the columns' headings.
    row_open: bool,
    heading: bool,
}

#[derive(Default, PartialEq)]
enum Inside {
    #[default]
    Nothing,
    Caption,
    Cell,
}

impl Reading {
    /// The table that tag `first` opens and `end` closes, and the last tag it takes; `None` for
    /// what is left as written. Never closed, it ends with its last whole row.
    fn of(
        text: &str,
        tags: &[Tag<'_>],
        first: usize,
        end: Option<usize>,
    ) -> Option<(Table, usize)> {
        let mut reading = Self::default();
        // Where the last whole row ended, and what had been read of the rows and the caption.
        let mut whole = (first, 0, 0);
        for i in first + 1..end.map_or(tags.len(), |end| end + 1) {
            let between = &text[tags[i - 1].at.end..tags[i].at.start];
            let read = reading.words(between) && (Some(i) == end || reading.tag(&tags[i]));
            if !read {
                if end.is_some() {
                    return None;
                }
                break;
            }
            if tags[i].name == "tr" && tags[i].closing {
                whole = (i, reading.rows.len(), reading.caption.len());
            }
        }
        if end.is_none() {
            reading.rows.truncate(whole.1);
            reading.caption.truncate(whole.2);
        }
        Some((reading.placed()?, end.unwrap_or(whole.0)))
    }

    /// Takes the words between two tags: `false` when they stand in no cell.
    fn words(&mut self, words: &str) -> bool {
        match (
            &self.inside,
            self.rows.last_mut().and_then(|row| row.last_mut()),
        ) {
            (Inside::Caption, _) => self.caption.push_str(words),
            (Inside::Cell, Some(cell)) => cell.words.push_str(words),
            _ => return words.trim().is_empty(),
        }
        true
    }

    /// Takes a tag: `false` for a table inside this one.
    fn tag(&mut self, tag: &Tag<'_>) -> bool {
        match (tag.name, tag.closing) {
            ("table", _) => return false,
            ("caption", closing) => {
                self.inside = if closing {
                    Inside::Nothing
                } else {
                    Inside::Caption
                };
            }
            ("thead" | "tbody" | "tfoot", closing) => {
                self.heading = tag.name == "thead" && !closing;
                (self.inside, self.row_open) = (Inside::Nothing, false);
            }
            ("tr", closing) => {
                if !closing {
                    self.rows.push(Vec::new());
                }
                (self.inside, self.row_open) = (Inside::Nothing, !closing);
            }
            ("th" | "td", true) => self.inside = Inside::Nothing,
            ("th" | "td", false) => {
                if !self.row_open {
                    self.rows.push(Vec::new());
                    self.row_open = true;
                }
                if let Some(row) = self.rows.last_mut() {
                    row.push(Written {
                        words: String::new(),
                        heading: self.heading || tag.name == "th",
                        columns: span(tag.attributes, "colspan"),
                        rows: span(tag.attributes, "rowspan"),
                    });
                }
                self.inside = Inside::Cell;
            }
            // A line or a block ends a line; the marks that only format words leave them.
            ("br" | "p" | "div" | "li" | "ul" | "ol", _) => {
                self.words("\n");
            }
            _ => {}
        }
        true
    }

    /// The cells read, each in its place; `None` without a cell, or with too many columns.
    fn placed(self) -> Option<Table> {
        let rows = without_empty(self.rows);
        let height = rows.len();
        // For each column, how many rows from this one on are taken by a cell.
        let mut taken: Vec<usize> = Vec::new();
        let mut placed = Vec::with_capacity(height);
        for (y, row) in rows.into_iter().enumerate() {
            let mut column = 0;
            let mut cells = Vec::with_capacity(row.len());
            for cell in row {
                while taken.get(column).is_some_and(|rows| *rows > 0) {
                    column += 1;
                }
                // It stops where a cell of a row above still stands.
                let after = taken.iter().skip(column).position(|rows| *rows > 0);
                let columns = after.map_or(cell.columns, |free| cell.columns.min(free));
                if column + columns > WIDEST {
                    return None;
                }
                let below = height - y;
                let rows = if cell.rows == 0 {
                    below
                } else {
                    cell.rows.min(below)
                };
                taken.resize(taken.len().max(column + columns), 0);
                taken[column..column + columns].fill(rows);
                cells.push(Cell {
                    words: tidied(&cell.words),
                    heading: cell.heading,
                    column,
                    columns,
                    rows,
                });
                column += columns;
            }
            placed.push(cells);
            for rows in &mut taken {
                *rows = rows.saturating_sub(1);
            }
        }
        (!placed.is_empty()).then(|| Table {
            caption: tidied(&self.caption),
            rows: placed,
            width: taken.len(),
        })
    }
}

/// The rows that hold a cell. One without any, as stands under cells that each cover two rows, is
/// none, and the cells above that cover it cover one less.
fn without_empty(rows: Vec<Vec<Written>>) -> Vec<Vec<Written>> {
    let mut kept: Vec<Vec<Written>> = Vec::with_capacity(rows.len());
    for row in rows {
        if !row.is_empty() {
            kept.push(row);
            continue;
        }
        let at = kept.len();
        for (above, row) in kept.iter_mut().enumerate() {
            for cell in row.iter_mut().filter(|cell| above + cell.rows > at) {
                cell.rows -= 1;
            }
        }
    }
    kept
}

/// How many columns or rows a cell says it covers: one when it says nothing, and 0 for all the
/// rows left (`rowspan="0"`).
fn span(attributes: &str, name: &str) -> usize {
    let said = attributes.to_ascii_lowercase();
    let value = said.split_once(name).and_then(|(_, rest)| {
        let value = rest.trim_start().strip_prefix('=')?;
        let digits = value.trim_start_matches([' ', '"', '\'']);
        let end = digits.find(|c: char| !c.is_ascii_digit());
        digits[..end.unwrap_or(digits.len())].parse().ok()
    });
    match value {
        Some(0) if name == "colspan" => 1,
        Some(value) => usize::min(value, 10_000),
        None => 1,
    }
}

/// A cell's words without the spaces HTML does not show, line by line.
fn tidied(words: &str) -> String {
    let lines = words.lines().map(|line| {
        let words = line.split([' ', '\t', '\r']).filter(|w| !w.is_empty());
        entities::decoded(&words.collect::<Vec<_>>().join(" "))
    });
    let lines: Vec<String> = lines
        .map(|line| line.trim().to_string())
        .filter(|line| !line.is_empty())
        .collect();
    lines.join("\n")
}

#[cfg(test)]
mod tests;
