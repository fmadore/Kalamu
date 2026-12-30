//! A project's descriptions written through an export profile: the columns the researcher chose,
//! in their order and under their headings, lists, missing values and line breaks as the profile
//! says. From what is stored only: no model is called, and another profile only writes again.
//! Columns that read a document's result are filled by [`crate::resulted`].

use std::collections::HashMap;

use kalamu_core::{
    CollectionId, CsvCells, Document, DocumentId, ExportProfile, Labels, ProfileValue,
    ProjectError, ProjectId, Table, Timestamp,
};
use serde::Serialize;
use serde::ser::SerializeMap;

use crate::described::{Listed, described, failed};
use crate::{AnswerMatrix, Projects};

/// Which of a project's documents a profile writes, and in which of their readings.
#[derive(Debug, Clone, Copy)]
pub enum ProfiledOf<'a> {
    /// All of them, or those of a collection, in the project's order; each in the reading the
    /// researcher prefers, or its only one.
    Listed(Option<CollectionId>),
    /// Those a comparison table shows, in its order and in the readings it shows.
    Shown(&'a AnswerMatrix),
}

impl From<Option<CollectionId>> for ProfiledOf<'_> {
    fn from(collection: Option<CollectionId>) -> Self {
        Self::Listed(collection)
    }
}

impl<'a> From<&'a AnswerMatrix> for ProfiledOf<'a> {
    fn from(matrix: &'a AnswerMatrix) -> Self {
        Self::Shown(matrix)
    }
}

/// What a column holds for one document.
pub(crate) enum Cell {
    Text(String),
    List(Vec<String>),
    Missing,
}

impl Cell {
    /// A text, or missing when empty.
    pub(crate) fn text(s: String) -> Self {
        if s.is_empty() {
            Self::Missing
        } else {
            Self::Text(s)
        }
    }

    /// A list, or missing when empty.
    pub(crate) fn list(items: Vec<String>) -> Self {
        if items.is_empty() {
            Self::Missing
        } else {
            Self::List(items)
        }
    }
}

fn cell(
    value: &ProfileValue,
    document: &Document,
    collections: &[String],
    project: &str,
    parts: &[crate::Described],
) -> Cell {
    let text = |s: &str| {
        if s.is_empty() {
            Cell::Missing
        } else {
            Cell::Text(s.to_string())
        }
    };
    let list = |items: &[String]| {
        if items.is_empty() {
            Cell::Missing
        } else {
            Cell::List(items.to_vec())
        }
    };
    let part = |field| parts.iter().find(|p| p.field == field);
    match value {
        ProfileValue::DocumentId => Cell::Text(document.id.to_string()),
        ProfileValue::Title => text(&document.title),
        ProfileValue::FileName => text(&document.source.file_name),
        ProfileValue::Path => text(&document.source.path),
        ProfileValue::Project => text(project),
        ProfileValue::Collections => list(collections),
        ProfileValue::CitationKey => {
            text(crate::described::citation_key(document).unwrap_or_default())
        }
        ProfileValue::Tags => list(&document.tags),
        ProfileValue::Part { field } => part(*field).map_or(Cell::Missing, |p| text(&p.value)),
        ProfileValue::From { field } => part(*field).map_or(Cell::Missing, |p| text(p.by.as_str())),
        ProfileValue::Fixed { text: fixed } => text(fixed),
        // Read from the document's result, by `Projects::result_cell`.
        ProfileValue::Status { .. }
        | ProfileValue::Model { .. }
        | ProfileValue::Text { .. }
        | ProfileValue::Answer { .. }
        | ProfileValue::Labelled { .. } => Cell::Missing,
    }
}

/// A value's line breaks, and the spaces around them, made one space; the spaces inside a line
/// stay as they are.
fn on_one_line(value: &str) -> String {
    value
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// One JSON row, its keys in the profile's order.
struct Row<'a>(Vec<(&'a str, serde_json::Value)>);

impl Serialize for Row<'_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (heading, value) in &self.0 {
            map.serialize_entry(heading, value)?;
        }
        map.end()
    }
}

#[derive(Serialize)]
struct ProfiledOut<'a> {
    format: &'static str,
    version: u32,
    profile: &'a str,
    project: String,
    project_name: &'a str,
    exported_at: Timestamp,
    columns: Vec<&'a str>,
    rows: Vec<Row<'a>>,
}

impl Projects {
    /// Each document written, one row of the profile's cells.
    fn profiled_rows(
        &self,
        project: ProjectId,
        of: ProfiledOf<'_>,
        profile: &ExportProfile,
        labels: &Labels,
    ) -> Result<(Listed, Vec<Vec<Cell>>), ProjectError> {
        let listed = match of {
            ProfiledOf::Listed(collection) => self.listed(project, collection)?,
            ProfiledOf::Shown(matrix) => {
                let mut listed = self.listed(project, None)?;
                let mut all: HashMap<DocumentId, _> = std::mem::take(&mut listed.documents)
                    .into_iter()
                    .map(|(document, names)| (document.id, (document, names)))
                    .collect();
                let rows = matrix.rows.iter();
                listed.documents = rows
                    .filter_map(|row| all.remove(&row.document_id))
                    .collect();
                listed
            }
        };
        // The job store is read only when a column needs a result.
        let results = if profile.columns.iter().any(|c| c.value.reads_result()) {
            let ids: Vec<_> = listed.documents.iter().map(|(d, _)| d.id).collect();
            let results = self.results_of(project, &ids)?;
            Some(match of {
                ProfiledOf::Listed(_) => results,
                ProfiledOf::Shown(matrix) => results.those_shown(matrix),
            })
        } else {
            None
        };
        let mut rows = Vec::with_capacity(listed.documents.len());
        for (d, names) in &listed.documents {
            let parts = described(d, &listed.project.source_defaults);
            let mut row = Vec::with_capacity(profile.columns.len());
            for c in &profile.columns {
                let read = match &results {
                    Some(results) => self.result_cell(results, &c.value, d.id, labels)?,
                    None => None,
                };
                let cell =
                    read.unwrap_or_else(|| cell(&c.value, d, names, &listed.project.name, &parts));
                row.push(match cell {
                    Cell::Text(t) if profile.join_lines => Cell::Text(on_one_line(&t)),
                    Cell::List(items) if profile.join_lines => {
                        Cell::List(items.iter().map(|i| on_one_line(i)).collect())
                    }
                    other => other,
                });
            }
            rows.push(row);
        }
        Ok((listed, rows))
    }

    /// The documents of a project, of a collection or shown in a comparison table, through a
    /// profile, as a table for a spreadsheet: its headings, then one row per document, lists
    /// joined with its separator and missing values written as it says. `labels` are the project dictionary's, for the
    /// columns that write through them; empty when none does. The `export` crate writes it as
    /// CSV.
    pub fn profiled_table<'a>(
        &self,
        project: ProjectId,
        of: impl Into<ProfiledOf<'a>>,
        profile: &ExportProfile,
        labels: &Labels,
    ) -> Result<Table, ProjectError> {
        let (_, rows) = self.profiled_rows(project, of.into(), profile, labels)?;
        // A profile says what each cell holds, often for another tool's import (a catalogue's
        // CSV import), which would take an added apostrophe as part of the value.
        Ok(Table {
            cells: CsvCells::AsWritten,
            headings: profile.columns.iter().map(|c| c.heading.clone()).collect(),
            rows: rows
                .into_iter()
                .map(|row| {
                    row.into_iter()
                        .map(|cell| match cell {
                            Cell::Text(t) => t,
                            Cell::List(items) => items.join(&profile.list_separator),
                            Cell::Missing => profile.missing.clone(),
                        })
                        .collect()
                })
                .collect(),
        })
    }

    /// The same as JSON: each row an object under the profile's headings, in its order, lists
    /// kept as arrays and missing values `null`.
    pub fn export_profiled_json<'a>(
        &self,
        project: ProjectId,
        of: impl Into<ProfiledOf<'a>>,
        profile: &ExportProfile,
        labels: &Labels,
    ) -> Result<String, ProjectError> {
        let (listed, rows) = self.profiled_rows(project, of.into(), profile, labels)?;
        let headings: Vec<&str> = profile.columns.iter().map(|c| c.heading.as_str()).collect();
        let out = ProfiledOut {
            format: "kalamu-profiled-descriptions",
            version: 1,
            profile: &profile.name,
            project: project.to_string(),
            project_name: &listed.project.name,
            exported_at: Timestamp::now(),
            columns: headings.clone(),
            rows: rows
                .into_iter()
                .map(|row| {
                    Row(headings
                        .iter()
                        .zip(row)
                        .map(|(h, cell)| {
                            let value = match cell {
                                Cell::Text(t) => serde_json::Value::String(t),
                                Cell::List(items) => items.into(),
                                Cell::Missing => serde_json::Value::Null,
                            };
                            (*h, value)
                        })
                        .collect())
                })
                .collect(),
        };
        serde_json::to_string_pretty(&out).map_err(failed)
    }
}
