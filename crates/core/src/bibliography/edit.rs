//! One change the researcher makes to a document's references. It is made in the page's corrected
//! answers, beside the model's own, and says which row it is about, so nothing the model read is
//! lost: a reference left out is kept with a mark, two read as one are cut and the first keeps
//! its number and its key, and two joined are each a row still.

use serde::{Deserialize, Serialize};
use thiserror::Error;
use ts_rs::TS;

use super::gathered::{PageRows, places};
use super::{ReferencePart, column, is_bibliography, keys, names};
use crate::analysis::{PageContext, answer_text};
use crate::records::context::{Before, RowNote};
use crate::records::{RowError, cell, columns, complete, group, rows};
use crate::{AnalysisSchema, Field, FieldAnswer, FieldValue, Timestamp};

/// The row a change is about: its page's place among the document's pieces, and its own on the
/// page, from 0. A reference is named by its first row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReferenceAt {
    pub index: u32,
    pub row: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum ReferenceEdit {
    /// A value typed, by its column's key: empty for none, names and other lists separated by
    /// semicolons. The reference's whole value, also where it is in several rows; the printed
    /// words are the row's alone.
    Set { key: String, value: String },
    /// A value typed taken back: the model's again.
    PutBack { key: String },
    /// Kept out of the files, or put back in them.
    LeaveOut { value: bool },
    /// Read against its page, or to read still.
    Check { value: bool },
    /// The rest of the reference before it, read as one of its own.
    Join,
    /// A reference of its own, taken for the rest of the one before.
    Separate,
    /// Two references read as one: the second begins with these of its printed words.
    Split { second: String },
    /// A reference the model missed, as printed, put in at the row named: at the number of rows,
    /// after the last.
    Add { printed: String },
    /// One the researcher added, taken out.
    Remove,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ReferenceEditError {
    #[error("These answers are not a bibliography")]
    NotABibliography,
    #[error("This page was not read")]
    NotRead,
    #[error("There is no such reference")]
    NoReference,
    #[error("There is no reference before this one to join it to")]
    NothingBefore,
    #[error("This reference is not joined to the one before")]
    NotJoined,
    #[error("The second reference's first words are not among the printed ones")]
    WordsNotFound,
    #[error("A reference needs its printed words")]
    NoWords,
    #[error("Only a reference you added can be removed: leave this one out")]
    NotAdded,
    #[error(transparent)]
    Row(#[from] RowError),
}

impl ReferenceEditError {
    /// A stable id the interface translates.
    pub fn code(&self) -> &'static str {
        match self {
            Self::NotABibliography => "reference.not_a_bibliography",
            Self::NotRead => "reference.not_read",
            Self::NoReference => "reference.none",
            Self::NothingBefore => "reference.nothing_before",
            Self::NotJoined => "reference.not_joined",
            Self::WordsNotFound => "reference.words_not_found",
            Self::NoWords => "reference.no_words",
            Self::NotAdded => "reference.not_added",
            Self::Row(e) => e.code(),
        }
    }
}

/// The page named in `at` with one change to its references: its corrected answers, or none when
/// the change leaves it as the model read it, nothing said of its references. `pages` are the
/// document's, as the researcher left them; `model` that page's own answers, which a value put
/// back is read from.
pub fn edit(
    schema: &AnalysisSchema,
    pages: &[PageRows],
    model: &[FieldAnswer],
    at: ReferenceAt,
    change: &ReferenceEdit,
    now: Timestamp,
) -> Result<Option<Vec<FieldAnswer>>, ReferenceEditError> {
    let (Some(group), true) = (group(schema), is_bibliography(schema)) else {
        return Err(ReferenceEditError::NotABibliography);
    };
    let here = pages
        .iter()
        .position(|p| p.index == at.index)
        .ok_or(ReferenceEditError::NoReference)?;
    let page = &pages[here];
    let answers = page.answers.ok_or(ReferenceEditError::NotRead)?;
    let columns = columns(schema);
    let at_row = at.row as usize;
    let mut changed = Page {
        rows: page
            .rows(schema)
            .iter()
            .map(|row| complete(columns, row))
            .collect(),
        notes: page.notes(schema),
    };
    let grouped = answers.iter().find(|a| a.key == group.key);
    let mut context = grouped
        .and_then(|a| a.context.as_deref().cloned())
        .unwrap_or(PageContext {
            before: Before::Alone,
            continues: false,
            left_out: 0,
            rows: Vec::new(),
            only_checked: false,
        });
    // The reference's rows, for what is said of a reference rather than of a row.
    let entries = places(schema, pages);
    let first_of = |row: usize| entries.iter().find(|e| e[0] == (here, row));
    match change {
        ReferenceEdit::Set { key, value } => {
            let column = named(columns, key)?;
            let whole = column.part != Some(ReferencePart::Printed);
            let entry = first_of(at_row);
            if whole && entry.is_none() {
                return Err(ReferenceEditError::NoReference);
            }
            let written = cell(column, value)?;
            let alone = !whole || entry.is_some_and(|e| e.len() == 1);
            let read = changed.read(schema, model, at_row, column)?;
            let mut row = changed.row(at_row)?;
            let as_read = alone && read.as_ref() == Some(&written);
            row.put(key, written, !as_read);
        }
        ReferenceEdit::PutBack { key } => {
            let column = named(columns, key)?;
            let read = changed
                .read(schema, model, at_row, column)?
                .unwrap_or_else(|| crate::records::empty(column));
            changed.row(at_row)?.put(key, read, false);
        }
        ReferenceEdit::LeaveOut { value } => {
            first_of(at_row).ok_or(ReferenceEditError::NoReference)?;
            changed.row(at_row)?.note.left_out = *value;
        }
        ReferenceEdit::Check { value } => {
            first_of(at_row).ok_or(ReferenceEditError::NoReference)?;
            changed.row(at_row)?.note.checked = *value;
        }
        ReferenceEdit::Join => {
            first_of(at_row).ok_or(ReferenceEditError::NoReference)?;
            if at_row > 0 {
                changed.row(at_row)?.note.continues = true;
            } else {
                here.checked_sub(1)
                    .filter(|before| !pages[*before].rows(schema).is_empty())
                    .ok_or(ReferenceEditError::NothingBefore)?;
                context.continues = true;
            }
        }
        ReferenceEdit::Separate => {
            changed.row(at_row)?;
            if first_of(at_row).is_some() {
                return Err(ReferenceEditError::NotJoined);
            }
            if at_row > 0 {
                changed.row(at_row)?.note.continues = false;
            } else {
                context.continues = false;
            }
        }
        ReferenceEdit::Split { second } => changed.split(schema, at_row, second, now)?,
        ReferenceEdit::Add { printed } => {
            let printed = printed.trim();
            if printed.is_empty() {
                return Err(ReferenceEditError::NoWords);
            }
            let at_row = at_row.min(changed.rows.len());
            // Between a reference and its rest there is no place for another.
            let inside = at_row < changed.rows.len() && first_of(at_row).is_none();
            if inside {
                return Err(ReferenceEditError::NoReference);
            }
            let mut row = complete(columns, &[]);
            if let Some(column) = column(schema, ReferencePart::Printed)
                && let Some(answer) = row.iter_mut().find(|a| a.key == column.key)
            {
                answer.value = FieldValue::Text(printed.to_string());
            }
            let key = keys::base_of_printed(schema, &row, printed);
            let note = changed.new_note(key, now);
            changed.rows.insert(at_row, row);
            changed.notes.insert(at_row, note);
        }
        ReferenceEdit::Remove => {
            if changed.row(at_row)?.note.added.is_none() {
                return Err(ReferenceEditError::NotAdded);
            }
            changed.rows.remove(at_row);
            changed.notes.remove(at_row);
            if at_row == 0 {
                context.continues = false;
                if let Some(first) = changed.notes.first_mut() {
                    first.continues = false;
                }
            }
        }
    }
    let read = model.iter().find(|a| a.key == group.key);
    let continued = read.and_then(|a| a.context.as_ref());
    let as_read = context.continues == continued.is_some_and(|c| c.continues)
        && changed.as_read(schema, model);
    if as_read && !changed.notes.iter().any(|note| note.checked) {
        return Ok(None);
    }
    context.only_checked = as_read;
    context.rows = changed.notes;
    Ok(Some(vec![FieldAnswer {
        key: group.key.clone(),
        value: FieldValue::Entries(changed.rows),
        reason: grouped.and_then(|a| a.reason.clone()),
        inferred: None,
        context: Some(Box::new(context)),
    }]))
}

fn named<'a>(columns: &'a [Field], key: &str) -> Result<&'a Field, RowError> {
    columns
        .iter()
        .find(|c| c.key == key)
        .ok_or_else(|| RowError::NoColumn(key.to_string()))
}

/// A page's rows, each with what is kept of it.
struct Page {
    rows: Vec<Vec<FieldAnswer>>,
    notes: Vec<RowNote>,
}

struct Row<'a> {
    cells: &'a mut Vec<FieldAnswer>,
    note: &'a mut RowNote,
}

impl Row<'_> {
    fn put(&mut self, key: &str, value: FieldValue, typed: bool) {
        if let Some(answer) = self.cells.iter_mut().find(|a| a.key == key) {
            answer.value = value;
        }
        self.note.typed.retain(|k| k != key);
        if typed {
            self.note.typed.push(key.to_string());
        }
    }
}

impl Page {
    fn row(&mut self, at: usize) -> Result<Row<'_>, ReferenceEditError> {
        match (self.rows.get_mut(at), self.notes.get_mut(at)) {
            (Some(cells), Some(note)) => Ok(Row { cells, note }),
            _ => Err(ReferenceEditError::NoReference),
        }
    }

    /// What the model read in a row's column; `None` for a row the researcher added.
    fn read(
        &self,
        schema: &AnalysisSchema,
        model: &[FieldAnswer],
        at: usize,
        column: &Field,
    ) -> Result<Option<FieldValue>, ReferenceEditError> {
        let note = self.notes.get(at).ok_or(ReferenceEditError::NoReference)?;
        if note.added.is_some() {
            return Ok(None);
        }
        let row = (note.number as usize)
            .checked_sub(1)
            .and_then(|n| rows(schema, model).get(n));
        Ok(row.map(|row| {
            row.iter()
                .find(|a| a.key == column.key)
                .map_or_else(|| crate::records::empty(column), |a| a.value.clone())
        }))
    }

    /// Whether the rows are those the model read, with nothing said of them but that they were
    /// checked.
    fn as_read(&self, schema: &AnalysisSchema, model: &[FieldAnswer]) -> bool {
        let columns = columns(schema);
        let read = rows(schema, model);
        let kept = |note: &RowNote| {
            note.added.is_none() && note.typed.is_empty() && !note.left_out && !note.continues
        };
        self.rows.len() == read.len()
            && self.notes.iter().all(kept)
            && std::iter::zip(&self.rows, read).all(|(row, read)| *row == complete(columns, read))
    }

    fn new_note(&self, key: String, now: Timestamp) -> RowNote {
        let last = self.notes.iter().map(|n| n.number).max().unwrap_or(0);
        RowNote {
            number: last + 1,
            key,
            added: Some(now),
            ..RowNote::default()
        }
    }

    /// Cuts a row in two where the second reference begins. Each value goes with the words that
    /// print it; one printed in both, or in neither, stays with the first.
    fn split(
        &mut self,
        schema: &AnalysisSchema,
        at: usize,
        second: &str,
        now: Timestamp,
    ) -> Result<(), ReferenceEditError> {
        let printed = column(schema, ReferencePart::Printed)
            .ok_or(ReferenceEditError::WordsNotFound)?
            .key
            .clone();
        let row = self.row(at)?;
        let words = answer_text(row.cells, &printed);
        let second = second.trim();
        let cut = if words.trim_end().ends_with(second) {
            words.trim_end().len() - second.len()
        } else {
            words
                .find(second)
                .ok_or(ReferenceEditError::WordsNotFound)?
        };
        let (first, second) = (words[..cut].trim(), words[cut..].trim());
        if first.is_empty() || second.is_empty() {
            return Err(ReferenceEditError::WordsNotFound);
        }
        let (in_first, in_second) = (letters(first), letters(second));
        let goes = |text: &str| {
            let text = letters(text);
            !text.is_empty() && !in_first.contains(&text) && in_second.contains(&text)
        };
        let columns = columns(schema);
        let mut new = complete(columns, &[]);
        for ((column, cell), taken) in columns.iter().zip(row.cells.iter_mut()).zip(&mut new) {
            if cell.key == printed {
                cell.value = FieldValue::Text(first.to_string());
                taken.value = FieldValue::Text(second.to_string());
                continue;
            }
            // What the model was unsure of, it said of the two together.
            if column.part == Some(ReferencePart::Doubt) {
                continue;
            }
            match &mut cell.value {
                FieldValue::List(items) => {
                    // A name goes by its family name, the given names standing before it or
                    // after it in print.
                    let (moved, kept) = items
                        .drain(..)
                        .partition(|item| goes(&names::read(item).family));
                    *items = kept;
                    taken.value = FieldValue::List(moved);
                }
                FieldValue::Text(text) if goes(text) => {
                    taken.value = FieldValue::Text(std::mem::take(text));
                }
                _ => {}
            }
        }
        row.note.checked = false;
        let key = keys::base_of_printed(schema, &new, second);
        let note = self.new_note(key, now);
        self.rows.insert(at + 1, new);
        self.notes.insert(at + 1, note);
        Ok(())
    }
}

fn letters(text: &str) -> String {
    super::doubts::folded(text)
}
