//! Records (#171) set out as a table: one row per entry across the document's pages, the file,
//! the page and the entry's place on it first, then the group's columns as the researcher named
//! them, from the corrected rows. A page that could not be read stands as one row of its own,
//! saying so, so its entries are never taken for none.
//!
//! `corrected` is a row's own: true for a row the researcher typed into or added
//! ([`ExportPart::rows_corrected`]), false for the model's rows around it. `reviewed` is the
//! page's, as the review marks a page.
//!
//! Records read with the page before (#54) add what was inferred, never in place of what is
//! written: a `<column> (inferred)` column after the columns for each text column, the words
//! each value was inferred from with their page (`inferred_from`), and the page whose last entry
//! a row continues (`continues`). A table read without it is as it was. Their entries cut by a
//! page break are joined in a table of their own beside it ([`joined`]).

use kalamu_core::analysis::answer_text;
use kalamu_core::records::context::InferredFrom;
use kalamu_core::{
    CsvCells, ExportDocument, ExportPart, Field, FieldAnswer, FieldKind, Table, Task, records,
};
use serde_json::{Value, json};

pub(crate) mod exceptions;
pub(crate) mod joined;

/// The group's columns, for a records analysis; `None` for every other document.
pub(crate) fn columns(doc: &ExportDocument) -> Option<&[Field]> {
    let schema = doc.setup.prompt.schema.as_ref()?;
    (doc.task == Task::Analysis && records::is_records(schema)).then(|| records::columns(schema))
}

/// A page's rows, in reading order.
fn rows<'a>(doc: &ExportDocument, part: &'a ExportPart) -> &'a [Vec<FieldAnswer>] {
    doc.setup
        .prompt
        .schema
        .as_ref()
        .map_or(&[], |schema| records::rows(schema, &part.fields))
}

/// Whether the researcher typed into or added a page's row `index`.
fn corrected(part: &ExportPart, index: usize) -> bool {
    part.rows_corrected.get(index).copied().unwrap_or(false)
}

/// The text columns a set-up read with the page before may have inferred values for; none
/// for any other set-up, whose table is unchanged.
fn inferred_columns<'a>(doc: &ExportDocument, columns: &'a [Field]) -> Vec<&'a Field> {
    if !doc.setup.options.page_before {
        return Vec::new();
    }
    columns
        .iter()
        .filter(|c| matches!(c.kind, FieldKind::Text))
        .collect()
}

/// The label of the page before part `at`, as the export names pages.
fn page_before_label(doc: &ExportDocument, at: usize) -> Option<String> {
    at.checked_sub(1)
        .and_then(|i| doc.parts.get(i))
        .map(|p| p.piece.label())
}

/// The page a row's inferred words stand on: the page before, or the row's own.
fn inferred_page(doc: &ExportDocument, at: usize, from: InferredFrom) -> String {
    match from {
        InferredFrom::PageBefore => page_before_label(doc, at).unwrap_or_default(),
        InferredFrom::ThisPage => doc.parts[at].piece.label(),
    }
}

/// The page whose last entry the row `index` of part `at` continues, when it does.
fn continues(doc: &ExportDocument, at: usize, index: usize) -> Option<String> {
    let part = &doc.parts[at];
    let group = doc.setup.prompt.schema.as_ref().and_then(records::group)?;
    let continued = part
        .fields
        .iter()
        .find(|a| a.key == group.key)
        .and_then(|a| a.context.as_ref())
        .is_some_and(|c| c.continues);
    (continued && index == 0)
        .then(|| page_before_label(doc, at))
        .flatten()
}

/// The table for a spreadsheet: guarded, as every task's is.
pub(crate) fn table(doc: &ExportDocument, columns: &[Field]) -> Table {
    let mut headings: Vec<String> = ["file", "page", "position"].map(String::from).to_vec();
    // The researcher's page labels (#52) beside the number, when any page has one.
    let labels = doc.source.has_page_labels();
    if labels {
        headings.insert(2, "page_label".into());
    }
    for column in columns {
        headings.push(column.label.clone());
        if column.reason {
            headings.push(format!("{} (reason)", column.label));
        }
    }
    let inferred = inferred_columns(doc, columns);
    for column in &inferred {
        headings.push(format!("{} (inferred)", column.label));
    }
    if doc.setup.options.page_before {
        headings.extend(["inferred_from", "continues"].map(String::from));
    }
    headings.extend(["corrected", "reviewed", "not_read"].map(String::from));
    let added = if doc.setup.options.page_before {
        inferred.len() + 2
    } else {
        0
    };
    let mut out = Vec::new();
    for (at, part) in doc.parts.iter().enumerate() {
        let mut start = vec![doc.source.file_name.clone(), part.piece.label()];
        if labels {
            start.push(doc.source.page_label(&part.piece).unwrap_or_default());
        }
        if let Some(reason) = &part.failed {
            let mut row = start.clone();
            row.push(String::new());
            row.extend(
                columns
                    .iter()
                    .flat_map(|c| std::iter::repeat_n(String::new(), if c.reason { 2 } else { 1 })),
            );
            row.extend(std::iter::repeat_n(String::new(), added));
            row.extend(["false".into(), "false".into(), crate::not_read(reason)]);
            out.push(row);
            continue;
        }
        for (i, entry) in rows(doc, part).iter().enumerate() {
            let mut row = start.clone();
            row.push((i + 1).to_string());
            for column in columns {
                row.push(answer_text(entry, &column.key));
                if column.reason {
                    let reason = entry.iter().find(|a| a.key == column.key);
                    row.push(reason.and_then(|a| a.reason.clone()).unwrap_or_default());
                }
            }
            if doc.setup.options.page_before {
                let mut from = Vec::new();
                for column in &inferred {
                    let value = entry
                        .iter()
                        .find(|a| a.key == column.key)
                        .and_then(|a| a.inferred.as_ref());
                    row.push(value.map(|v| v.value.clone()).unwrap_or_default());
                    if let Some(v) = value {
                        from.push(format!(
                            "{}: page {}, “{}”",
                            column.label,
                            inferred_page(doc, at, v.from),
                            v.words
                        ));
                    }
                }
                row.push(from.join("; "));
                row.push(continues(doc, at, i).unwrap_or_default());
            }
            row.extend([
                corrected(part, i).to_string(),
                part.reviewed.to_string(),
                String::new(),
            ]);
            out.push(row);
        }
    }
    Table {
        headings,
        rows: out,
        cells: CsvCells::Guarded,
    }
}

/// Every row as an object, for the JSON result: its file, page and place on the page, and its
/// cells by column key, exactly as the researcher left them.
pub(crate) fn json_rows(doc: &ExportDocument) -> Vec<Value> {
    let mut out = Vec::new();
    for (at, part) in doc.parts.iter().enumerate() {
        if part.failed.is_some() {
            continue;
        }
        for (i, entry) in rows(doc, part).iter().enumerate() {
            let fields: serde_json::Map<String, Value> = entry
                .iter()
                .map(|a| (a.key.clone(), json!(a.value)))
                .collect();
            let mut row = json!({
                "file": doc.source.file_name,
                "page": part.piece.label(),
                "position": i + 1,
                "fields": fields,
                "corrected": corrected(part, i),
                "reviewed": part.reviewed,
            });
            let reasons: serde_json::Map<String, Value> = entry
                .iter()
                .filter_map(|a| Some((a.key.clone(), json!(a.reason.as_ref()?))))
                .collect();
            if let Some(label) = doc.source.page_label(&part.piece) {
                row["page_label"] = json!(label);
            }
            if !reasons.is_empty() {
                row["reasons"] = json!(reasons);
            }
            let inferred: serde_json::Map<String, Value> = entry
                .iter()
                .filter_map(|a| {
                    let v = a.inferred.as_ref()?;
                    Some((
                        a.key.clone(),
                        json!({
                            "value": v.value,
                            "from": v.from,
                            "page": inferred_page(doc, at, v.from),
                            "words": v.words,
                        }),
                    ))
                })
                .collect();
            if !inferred.is_empty() {
                row["inferred"] = json!(inferred);
            }
            if let Some(page) = continues(doc, at, i) {
                row["continues"] = json!(page);
            }
            out.push(row);
        }
    }
    out
}
