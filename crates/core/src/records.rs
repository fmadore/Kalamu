//! Records: an analysis whose only field is a repeating group ("one of these per entry"), its
//! columns text, choice and list fields (#171). A directory, a register or a membership list
//! holds dozens of entries of the same shape on a page, so such an analysis reads each page on
//! its own and answers it with the page's rows, in reading order; each row is one entry.
//!
//! What makes an analysis records is its fields, never its name: [`group`]. The rows the
//! researcher corrects, adds or removes are a page's corrected answers, kept apart from the
//! model's as every analysis's are; [`edit`] makes one change to them.

use serde::{Deserialize, Serialize};
use thiserror::Error;
use ts_rs::TS;

use crate::{
    AnalysisSchema, ExportFormat, Field, FieldAnswer, FieldKind, FieldValue, bibliography,
};

pub mod checks;
pub mod context;
pub mod joined;

/// The repeating group of a records analysis: its only field, when that is a group. `None`
/// for an analysis answered once per document.
pub fn group(schema: &AnalysisSchema) -> Option<&Field> {
    match schema.fields.as_slice() {
        [field] if matches!(field.kind, FieldKind::Entries { .. }) => Some(field),
        _ => None,
    }
}

/// Whether an analysis of these fields reads page by page, one row per entry.
pub fn is_records(schema: &AnalysisSchema) -> bool {
    group(schema).is_some()
}

/// The formats an analysis of these fields starts with, given the researcher's `usual` ones:
/// rows are read in a spreadsheet, added to them; a bibliography has its own, as a table of
/// contents does.
pub fn starting_formats(schema: &AnalysisSchema, usual: &[ExportFormat]) -> Vec<ExportFormat> {
    if bibliography::is_bibliography(schema) {
        return bibliography::STARTING_FORMATS.to_vec();
    }
    let mut formats = usual.to_vec();
    if is_records(schema) && !formats.contains(&ExportFormat::Xlsx) {
        formats.push(ExportFormat::Xlsx);
    }
    formats
}

/// The group's columns, in order; none for an analysis that is not records.
pub fn columns(schema: &AnalysisSchema) -> &[Field] {
    match group(schema).map(|g| &g.kind) {
        Some(FieldKind::Entries { fields }) => fields,
        _ => &[],
    }
}

/// A page's rows in its answers, in reading order; none when the page has none, or the
/// analysis is not records.
pub fn rows<'a>(schema: &AnalysisSchema, answers: &'a [FieldAnswer]) -> &'a [Vec<FieldAnswer>] {
    let Some(group) = group(schema) else {
        return &[];
    };
    answers
        .iter()
        .find(|a| a.key == group.key)
        .map(|a| a.value.entries())
        .unwrap_or(&[])
}

/// One change to a page's rows, as the review makes it: the page's answers as the researcher
/// left them, with this change, become its corrected answers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum RowEdit {
    /// A cell typed anew: the text of a text or choice column (empty for none), a list's items
    /// separated by semicolons.
    Cell {
        row: u32,
        key: String,
        value: String,
    },
    /// An empty row put in at `at`, from 0; at the number of rows, after the last.
    Add {
        at: u32,
    },
    Remove {
        row: u32,
    },
    /// The value completed beside a cell removed (#54); the cell as written stays.
    DropInferred {
        row: u32,
        key: String,
    },
    /// The page's first row marked as the rest of the page before's last entry, or not, on a
    /// page read with the page before (#54).
    Continues {
        value: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RowError {
    #[error("This analysis has no rows: its fields hold no repeating group")]
    NotRecords,
    #[error("The page has no row {0}")]
    NoRow(u32),
    #[error("The rows have no column \"{0}\"")]
    NoColumn(String),
    #[error("\"{value}\" is not one of the choices for \"{label}\"")]
    NotAChoice { value: String, label: String },
    #[error("This page was not read with the page before")]
    NoPageBefore,
}

impl RowError {
    /// A stable id the interface translates.
    pub fn code(&self) -> &'static str {
        match self {
            Self::NotRecords => "records.not_records",
            Self::NoRow(_) => "records.no_row",
            Self::NoColumn(_) => "records.no_column",
            Self::NotAChoice { .. } => "records.not_a_choice",
            Self::NoPageBefore => "records.no_page_before",
        }
    }
}

/// A page's answers with one change to its rows. `answers` are the page's as the researcher
/// left them (corrected, else the model's); the result has the group's answer alone, its rows
/// in their new order, each cell written as its column reads it: text trimmed, a choice spelled
/// as the column lists it, a list's items trimmed and without repeats.
pub fn edit(
    schema: &AnalysisSchema,
    answers: &[FieldAnswer],
    change: &RowEdit,
) -> Result<Vec<FieldAnswer>, RowError> {
    let group = group(schema).ok_or(RowError::NotRecords)?;
    let columns = columns(schema);
    let mut rows: Vec<Vec<FieldAnswer>> = rows(schema, answers)
        .iter()
        .map(|row| complete(columns, row))
        .collect();
    // What the page was read with stays; a first row added or removed is no longer the one
    // that continued the page before.
    let mut context = answers
        .iter()
        .find(|a| a.key == group.key)
        .and_then(|a| a.context.clone());
    let first_changed = matches!(change, RowEdit::Add { at: 0 } | RowEdit::Remove { row: 0 });
    if let (Some(context), true) = (context.as_mut(), first_changed) {
        context.continues = false;
    }
    match change {
        RowEdit::Cell { row, key, value } => {
            let column = columns
                .iter()
                .find(|c| &c.key == key)
                .ok_or_else(|| RowError::NoColumn(key.clone()))?;
            let cells = rows.get_mut(*row as usize).ok_or(RowError::NoRow(*row))?;
            let written = cell(column, value)?;
            if let Some(answer) = cells.iter_mut().find(|a| &a.key == key) {
                answer.value = written;
            }
        }
        RowEdit::Add { at } => {
            let at = (*at as usize).min(rows.len());
            rows.insert(at, complete(columns, &[]));
        }
        RowEdit::Remove { row } => {
            if (*row as usize) >= rows.len() {
                return Err(RowError::NoRow(*row));
            }
            rows.remove(*row as usize);
        }
        RowEdit::DropInferred { row, key } => {
            let cells = rows.get_mut(*row as usize).ok_or(RowError::NoRow(*row))?;
            let cell = cells
                .iter_mut()
                .find(|a| &a.key == key)
                .ok_or_else(|| RowError::NoColumn(key.clone()))?;
            cell.inferred = None;
        }
        RowEdit::Continues { value } => {
            let context = context.as_mut().ok_or(RowError::NoPageBefore)?;
            if rows.is_empty() {
                return Err(RowError::NoRow(0));
            }
            context.continues = *value;
        }
    }
    let reason = answers
        .iter()
        .find(|a| a.key == group.key)
        .and_then(|a| a.reason.clone());
    Ok(vec![FieldAnswer {
        key: group.key.clone(),
        value: FieldValue::Entries(rows),
        reason,
        inferred: None,
        context,
    }])
}

/// Which of a corrected page's rows the researcher changed: one flag per row of `corrected`,
/// true for a row typed into or added, false for one of the model's rows left as it was.
///
/// The rows are lined up with the model's by their cells, not their places, so a row removed
/// above does not mark those below it: the longest run of rows the same in both, in the same
/// order, are the model's; every other corrected row is the researcher's. Two rows are the
/// same when every column holds the same value and the same value completed beside it (a
/// missing cell is empty; reasons do not count), so a completed value removed marks its row. A removed row leaves no row to mark. Rows never change order in the review, so
/// lining them up in order loses nothing.
pub fn corrected_rows(
    schema: &AnalysisSchema,
    model: &[FieldAnswer],
    corrected: &[FieldAnswer],
) -> Vec<bool> {
    let columns = columns(schema);
    let cells = |row: &[FieldAnswer]| -> Vec<(FieldValue, Option<String>)> {
        complete(columns, row)
            .into_iter()
            .map(|a| (a.value, a.inferred.map(|i| i.value)))
            .collect()
    };
    let before: Vec<Vec<(FieldValue, Option<String>)>> =
        rows(schema, model).iter().map(|r| cells(r)).collect();
    let after: Vec<Vec<(FieldValue, Option<String>)>> =
        rows(schema, corrected).iter().map(|r| cells(r)).collect();
    // The longest common run, as a table of its lengths from each pair of places to the end.
    let (n, m) = (after.len(), before.len());
    let mut longest = vec![vec![0usize; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            longest[i][j] = if after[i] == before[j] {
                longest[i + 1][j + 1] + 1
            } else {
                longest[i + 1][j].max(longest[i][j + 1])
            };
        }
    }
    let mut changed = vec![true; n];
    let (mut i, mut j) = (0, 0);
    while i < n && j < m {
        if after[i] == before[j] {
            changed[i] = false;
            i += 1;
            j += 1;
        } else if longest[i + 1][j] >= longest[i][j + 1] {
            i += 1;
        } else {
            j += 1;
        }
    }
    changed
}

/// A row with one answer per column, in the columns' order: a column the row lacks is empty.
pub(crate) fn complete(columns: &[Field], row: &[FieldAnswer]) -> Vec<FieldAnswer> {
    columns
        .iter()
        .map(|column| {
            row.iter()
                .find(|a| a.key == column.key)
                .cloned()
                .unwrap_or_else(|| FieldAnswer {
                    key: column.key.clone(),
                    value: empty(column),
                    reason: None,
                    inferred: None,
                    context: None,
                })
        })
        .collect()
}

pub(crate) fn empty(column: &Field) -> FieldValue {
    match column.kind {
        FieldKind::List { .. } | FieldKind::Choices { .. } => FieldValue::List(Vec::new()),
        _ => FieldValue::Text(String::new()),
    }
}

/// A cell as typed, as its column reads it.
pub(crate) fn cell(column: &Field, typed: &str) -> Result<FieldValue, RowError> {
    let choose = |value: &str, values: &[String]| {
        values
            .iter()
            .find(|v| v.trim().to_lowercase() == value.trim().to_lowercase())
            .map(|v| v.trim().to_string())
            .ok_or_else(|| RowError::NotAChoice {
                value: value.trim().to_string(),
                label: column.label.trim().to_string(),
            })
    };
    let items = || -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for item in typed.split([';', '\n']).map(str::trim) {
            if !item.is_empty() && !out.iter().any(|o| o.to_lowercase() == item.to_lowercase()) {
                out.push(item.to_string());
            }
        }
        out
    };
    Ok(match &column.kind {
        FieldKind::Text | FieldKind::Entries { .. } | FieldKind::Cited { .. } => {
            FieldValue::Text(typed.trim().to_string())
        }
        FieldKind::Choice { .. } if typed.trim().is_empty() => FieldValue::Text(String::new()),
        FieldKind::Choice { values } => FieldValue::Text(choose(typed, values)?),
        FieldKind::List { max } => {
            let mut items = items();
            if let Some(max) = max {
                items.truncate(*max as usize);
            }
            FieldValue::List(items)
        }
        FieldKind::Choices { values } => FieldValue::List(
            items()
                .iter()
                .map(|item| choose(item, values))
                .collect::<Result<_, _>>()?,
        ),
    })
}

#[cfg(test)]
mod tests;
