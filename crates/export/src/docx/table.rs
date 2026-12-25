//! A table of a page as one of Word's own, its merged cells merged and its headings in bold.

use docx_rs::{
    Docx, Paragraph, Run, Table as WordTable, TableCell, TableCellMargins, TableRow, VMergeType,
    WidthType,
};
use kalamu_core::direction::right_to_left;

use crate::html_table::{Cell, Place, Table};
use crate::word::turned;

/// How wide the text of the page is, in Word's measure, a twentieth of a point: the A4 page
/// `docx-rs` makes, without its margins.
const PAGE: usize = 8504;

/// How wide a letter is at most, about, in the same measure: at the size of the text, and at the
/// smallest a table is set in, six points for ten.
const LETTER: usize = 115;
const SMALLEST: usize = 69;

/// The empty space on either side of a cell's words, as Word leaves it, and in a table that would
/// be wider than the page.
const SIDE: usize = 115;
const NARROW_SIDE: usize = 40;

/// The table under its caption, and an empty line: Word joins two tables that touch, and wants
/// words after the last.
pub(super) fn add(mut docx: Docx, table: &Table) -> Docx {
    if !table.caption.is_empty() {
        let turned = right_to_left(&table.caption);
        docx = docx.add_paragraph(super::set(&table.caption, turned, |run| run));
    }
    let words = table.rows.iter().flatten().map(|cell| cell.words.as_str());
    let from_the_right = right_to_left(&words.collect::<Vec<_>>().join(" "));
    let look = Look::of(table, from_the_right);
    let rows = table.across().into_iter().map(|row| {
        let mut column = 0;
        let cells = row.into_iter().map(|place| {
            let (cell, columns) = look.set(place);
            let wide = look.widths[column..column + columns].iter().sum();
            column += columns;
            cell.width(wide, WidthType::Dxa)
        });
        TableRow::new(cells.collect())
    });
    let mut set = WordTable::new(rows.collect()).set_grid(look.widths.clone());
    if look.narrow {
        set = set.margins(TableCellMargins::new().margin(0, NARROW_SIDE, 0, NARROW_SIDE));
    }
    docx.add_table(if from_the_right { turned(set) } else { set })
        .add_paragraph(Paragraph::new())
}

/// How a table is set on the page.
struct Look {
    widths: Vec<usize>,
    /// Its first column is on the right.
    from_the_right: bool,
    /// It would be wider than the page: its cells leave less empty space, and its words are of
    /// `size`, in half points, when they are smaller than the text.
    narrow: bool,
    size: Option<usize>,
}

impl Look {
    /// Each column takes its longest line where the page allows, at least its longest word where
    /// that fits, the rest shared by how much each lacks. A table too wide for its words is set
    /// closer, then smaller, so that a number is not cut over two lines. A cell over several
    /// columns is not counted.
    fn of(table: &Table, from_the_right: bool) -> Self {
        let (mut words, mut lines) = (vec![1; table.width], vec![1; table.width]);
        for cell in table.rows.iter().flatten().filter(|c| c.columns == 1) {
            let word = cell.words.split_whitespace().map(|w| w.chars().count());
            let line = cell.words.lines().map(|l| l.chars().count());
            let at = cell.column;
            words[at] = word.max().unwrap_or(1).max(words[at]);
            lines[at] = line.max().unwrap_or(1).max(lines[at]);
        }
        let wide = |letters: &[usize], letter: usize, side: usize| -> Vec<usize> {
            letters.iter().map(|n| n * letter + 2 * side).collect()
        };
        let sum = |widths: &[usize]| widths.iter().sum::<usize>();
        let look = |widths| Self {
            widths,
            from_the_right,
            narrow: false,
            size: None,
        };
        let (least, most) = (wide(&words, LETTER, SIDE), wide(&lines, LETTER, SIDE));
        let (narrow, whole) = (sum(&least), sum(&most));
        if whole <= PAGE {
            // From edge to edge when it starts on the right: Word and LibreOffice do not agree
            // on the side such a table keeps to.
            let of_page = |w: &usize| w * PAGE / whole;
            return look(if from_the_right {
                most.iter().map(of_page).collect()
            } else {
                most
            });
        }
        if narrow <= PAGE {
            let lacks = least.iter().zip(&most).map(|(least, most)| most - least);
            let more = lacks.map(|lack| lack * (PAGE - narrow) / (whole - narrow));
            return look(least.iter().zip(more).map(|(w, more)| w + more).collect());
        }
        let left = PAGE.saturating_sub(table.width * 2 * NARROW_SIDE);
        let letter = (left / words.iter().sum::<usize>()).clamp(SMALLEST, LETTER);
        let close = wide(&words, letter, NARROW_SIDE);
        let total = sum(&close).max(PAGE);
        Self {
            narrow: true,
            // Twenty half points is the size of the text.
            size: (letter < LETTER).then_some(letter * 20 / LETTER),
            ..look(close.iter().map(|w| w * PAGE / total).collect())
        }
    }

    /// A place of a row as Word writes it, and how many columns it takes.
    fn set(&self, place: Place<'_>) -> (TableCell, usize) {
        let across = |cell: &Cell| match cell.columns {
            1 => TableCell::new(),
            columns => TableCell::new().grid_span(columns),
        };
        match place {
            Place::Starts(cell) => {
                let words = across(cell).add_paragraph(self.words(cell));
                let set = match cell.rows {
                    1 => words,
                    _ => words.vertical_merge(VMergeType::Restart),
                };
                (set, cell.columns)
            }
            Place::Covered(cell) => {
                let set = across(cell).vertical_merge(VMergeType::Continue);
                (set, cell.columns)
            }
            Place::Empty => (TableCell::new(), 1),
        }
    }

    fn words(&self, cell: &Cell) -> Paragraph {
        // A number has no side of its own: it takes the table's.
        let letters = cell.words.chars().any(char::is_alphabetic);
        let turned = right_to_left(&cell.words) || (self.from_the_right && !letters);
        super::set(&cell.words, turned, |run: Run| {
            let run = if cell.heading { run.bold() } else { run };
            match self.size {
                Some(size) => run.size(size),
                None => run,
            }
        })
    }
}
