//! Logical entries across page breaks (#54), shared by the spreadsheet export and register
//! checks (#678): a row on a page marked `continues` joins onto the last row of the page
//! before when that page was read and has at least one row.
//!
//! Joining says nothing new: a text cell is its parts in the pages' order, with a space between
//! them and nothing mended (a word cut by the break stays in two), a value the pages repeat
//! written once; a list is its items, each once; two different choices are both given. Inferred
//! values are never folded into literal values.

use crate::{AnalysisSchema, Field, FieldAnswer, FieldKind, FieldValue, each_once, records};

/// One row's place in a document: `(part_index, row_index)`, both from 0.
pub type RowPlace = (usize, usize);

/// What joining needs to know about one page of a document, in reading order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageShape {
    /// Whether the page failed or could not be read.
    pub failed: bool,
    /// How many rows were read on the page.
    pub rows: usize,
    /// Whether row 0 continues the last entry of the page before.
    pub continues: bool,
}

/// Whether a page's group answer marks its first row as continuing the page before.
pub fn page_continues(schema: &AnalysisSchema, answers: &[FieldAnswer]) -> bool {
    let Some(group) = records::group(schema) else {
        return false;
    };
    answers
        .iter()
        .find(|a| a.key == group.key)
        .and_then(|a| a.context.as_ref())
        .is_some_and(|c| c.continues)
}

/// Groups page rows into logical entries in reading order. An entry on a single page has one
/// place; an entry continued over one or more page breaks has every fragment's place in order.
pub fn group_entries(pages: &[PageShape]) -> Vec<Vec<RowPlace>> {
    let mut out: Vec<Vec<RowPlace>> = Vec::new();
    for (at, page) in pages.iter().enumerate() {
        if page.failed {
            continue;
        }
        for index in 0..page.rows {
            let place = (at, index);
            let before = at.checked_sub(1).and_then(|prev| {
                let prev_page = pages.get(prev)?;
                if prev_page.failed {
                    return None;
                }
                let last = prev_page.rows.checked_sub(1)?;
                Some((prev, last))
            });
            let continues_prev = index == 0 && page.continues && before.is_some();
            match out.last_mut() {
                Some(entry) if continues_prev && entry.last().copied() == before => {
                    entry.push(place);
                }
                _ => out.push(vec![place]),
            }
        }
    }
    out
}

/// Joins the literal values of one column across the fragments of a logical entry.
/// Inferred values are never consulted.
pub fn join_column<'a>(values: impl Iterator<Item = &'a FieldValue>, column: &Field) -> FieldValue {
    match column.kind {
        FieldKind::List { .. } | FieldKind::Choices { .. } => {
            FieldValue::List(each_once(values.flat_map(|v| match v {
                FieldValue::List(items) => items.clone(),
                other => vec![other.joined()],
            })))
        }
        FieldKind::Choice { .. } => {
            FieldValue::Text(each_once(values.map(FieldValue::joined)).join("; "))
        }
        _ => FieldValue::Text(each_once(values.map(FieldValue::joined)).join(" ")),
    }
}
