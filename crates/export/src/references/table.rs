//! References as a table, one row each, and as the JSON result lists them: where each was read,
//! what it holds as the researcher left it, and why it should be looked at. A reference left
//! out is there and says so, and a page that could not be read is a row of its own, so that
//! what it cites is never taken for nothing.
//!
//! The names a dash stands for are beside what is printed, never in its place: in a column of
//! their own (`<column> (inferred)`), with the key of the reference that gives them.

use kalamu_core::bibliography::{DocumentReferences, Listed, column};
use kalamu_core::{AnalysisSchema, CitedReference, CsvCells, Field, ReferencePart, Table, records};
use serde_json::{Map, Value, json};

/// The parts a dash can stand for the names of.
const REPEATED: [ReferencePart; 2] = [ReferencePart::Authors, ReferencePart::Editors];

/// The references of one document or of several, read with `schema`: their own keys and the
/// documents' in columns of their own.
pub fn table(documents: &[DocumentReferences], schema: &AnalysisSchema) -> Table {
    let columns = records::columns(schema);
    let named = documents.iter().any(|d| d.key.is_some());
    let labelled = documents.iter().any(|d| d.source.has_page_labels());
    let repeated: Vec<&Field> = REPEATED
        .into_iter()
        .filter_map(|part| column(schema, part))
        .collect();
    let mut headings: Vec<String> = vec!["key".into(), "file".into()];
    if named {
        headings.push("file_key".into());
    }
    headings.push("pages".into());
    if labelled {
        headings.push("page_labels".into());
    }
    headings.push("positions".into());
    headings.extend(columns.iter().map(|c| c.label.clone()));
    headings.extend(repeated.iter().map(|c| format!("{} (inferred)", c.label)));
    headings.extend(
        [
            "inferred_from",
            "included",
            "to_check",
            "reasons",
            "checked",
            "corrected",
            "not_read",
        ]
        .map(String::from),
    );
    let label = |part| column(schema, part).map_or(part_name(part), |c| c.label.clone());

    let mut rows = Vec::new();
    for document in documents {
        let file = document.source.file_name.clone();
        let key = document.key.clone().unwrap_or_default();
        for listed in document.in_order() {
            let mut row = Vec::with_capacity(headings.len());
            match listed {
                Listed::Reference(reference) => {
                    row.extend([reference.key.clone(), file.clone()]);
                    if named {
                        row.push(key.clone());
                    }
                    row.push(reference.pages().join("; "));
                    if labelled {
                        row.push(page_labels(document, reference).join("; "));
                    }
                    let positions = reference.positions();
                    let positions: Vec<String> = positions.iter().map(u32::to_string).collect();
                    row.push(positions.join("; "));
                    row.extend(columns.iter().map(|c| value(reference, c)));
                    let mut from = Vec::new();
                    for column in &repeated {
                        let names = reference
                            .repeated
                            .iter()
                            .find(|r| Some(r.part) == column.part);
                        row.push(names.map(|r| r.names.join("; ")).unwrap_or_default());
                        from.extend(names.map(|r| format!("{}: {}", column.label, r.from)));
                    }
                    row.push(from.join("; "));
                    let doubts = reference.doubts.iter().map(|d| d.words(label));
                    row.extend([
                        (!reference.left_out).to_string(),
                        reference.to_check.to_string(),
                        doubts.collect::<Vec<_>>().join("; "),
                        reference.checked.to_string(),
                        reference.corrected().to_string(),
                        String::new(),
                    ]);
                }
                Listed::Unread(page) => {
                    row.extend([String::new(), file.clone()]);
                    if named {
                        row.push(key.clone());
                    }
                    row.push(page.piece.label());
                    if labelled {
                        row.push(document.source.page_label(&page.piece).unwrap_or_default());
                    }
                    row.resize(headings.len() - 1, String::new());
                    row.push(crate::not_read(page.reason.as_deref().unwrap_or_default()));
                }
            }
            rows.push(row);
        }
    }
    Table {
        headings,
        rows,
        cells: CsvCells::Guarded,
    }
}

fn part_name(part: ReferencePart) -> String {
    part.as_str().to_string()
}

fn value(reference: &CitedReference, column: &Field) -> String {
    if column.part == Some(ReferencePart::Printed) {
        return reference.printed();
    }
    let cell = reference.cells.iter().find(|c| c.key == column.key);
    cell.map(|c| c.value.joined()).unwrap_or_default()
}

/// The labels the researcher gave the pages of a reference, each once.
fn page_labels(document: &DocumentReferences, reference: &CitedReference) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for row in &reference.rows {
        if let Some(label) = document.source.page_label(&row.piece)
            && !out.contains(&label)
        {
            out.push(label);
        }
    }
    out
}

/// A document's references as objects: each part of a reference under the name Kalamu gives it
/// whatever the researcher calls its column, and their own columns beside them by key.
pub(crate) fn json(document: &DocumentReferences) -> Vec<Value> {
    document
        .references
        .iter()
        .map(|reference| {
            let mut out = Map::new();
            out.insert("key".into(), json!(reference.key));
            out.insert("file".into(), json!(document.source.file_name));
            if let Some(key) = &document.key {
                out.insert("file_key".into(), json!(key));
            }
            out.insert("pages".into(), json!(reference.pages()));
            let labels = page_labels(document, reference);
            if !labels.is_empty() {
                out.insert("page_labels".into(), json!(labels));
            }
            out.insert("positions".into(), json!(reference.positions()));
            let (mut parts, mut fields) = (Map::new(), Map::new());
            parts.insert("printed".into(), json!(reference.printed()));
            for cell in &reference.cells {
                match cell.part {
                    Some(part) => parts.insert(part_name(part), json!(cell.value)),
                    None => fields.insert(cell.key.clone(), json!(cell.value)),
                };
            }
            out.insert("parts".into(), json!(parts));
            if !fields.is_empty() {
                out.insert("fields".into(), json!(fields));
            }
            if !reference.repeated.is_empty() {
                out.insert("inferred".into(), json!(reference.repeated));
            }
            out.insert("included".into(), json!(!reference.left_out));
            out.insert("to_check".into(), json!(reference.to_check));
            out.insert("reasons".into(), json!(reference.doubts));
            out.insert("checked".into(), json!(reference.checked));
            out.insert("corrected".into(), json!(reference.corrected()));
            Value::Object(out)
        })
        .collect()
}
