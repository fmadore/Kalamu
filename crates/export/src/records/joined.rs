//! Records whose entries run over a page break set out one row per entry (#54): the row a page
//! break cut and the one that continues it on the next page joined, with both pages named. A
//! table beside the first, which keeps every row as it stands on its page; written for every
//! register read with the page before, so it never lags behind a mark the researcher took away.
//!
//! Joining says nothing new: a text cell is its parts in the pages' order, with a space between
//! them and nothing mended (a word cut by the break stays in two), a value the pages repeat
//! written once; a list is its items, each once; two different choices are both given. An entry
//! continues only where the page says so and the page before was read and has a last row.

use kalamu_core::{CsvCells, ExportDocument, Field, FieldAnswer, FieldKind, FieldValue, Table};
use serde_json::{Value, json};

use super::{continues, corrected, inferred_columns, inferred_page, rows};

/// Where a row stands: the document's part, and its place on that page from 0.
type Place = (usize, usize);

/// The rows of each entry, in reading order; one place for an entry on one page.
fn entries(doc: &ExportDocument) -> Vec<Vec<Place>> {
    let mut out: Vec<Vec<Place>> = Vec::new();
    for (at, part) in doc.parts.iter().enumerate() {
        if part.failed.is_some() {
            continue;
        }
        for index in 0..rows(doc, part).len() {
            let place = (at, index);
            let before = at.checked_sub(1).and_then(|before| {
                let last = rows(doc, &doc.parts[before]).len().checked_sub(1)?;
                (doc.parts[before].failed.is_none()).then_some((before, last))
            });
            match out.last_mut() {
                Some(entry)
                    if before.is_some()
                        && entry.last().copied() == before
                        && continues(doc, at, index).is_some() =>
                {
                    entry.push(place);
                }
                _ => out.push(vec![place]),
            }
        }
    }
    out
}

fn answer<'a>(doc: &'a ExportDocument, (at, index): Place, key: &str) -> Option<&'a FieldAnswer> {
    rows(doc, &doc.parts[at])
        .get(index)?
        .iter()
        .find(|a| a.key == key)
}

/// `parts` in their order, the empty ones and the repeated ones left out.
fn once(parts: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for part in parts {
        let part = part.trim();
        if !part.is_empty() && !out.iter().any(|o| o.to_lowercase() == part.to_lowercase()) {
            out.push(part.to_string());
        }
    }
    out
}

/// One column of an entry, its parts put together.
fn value(doc: &ExportDocument, entry: &[Place], column: &Field) -> FieldValue {
    let answers = || {
        entry
            .iter()
            .filter_map(|p| answer(doc, *p, &column.key))
            .map(|a| &a.value)
    };
    match column.kind {
        FieldKind::List { .. } | FieldKind::Choices { .. } => {
            FieldValue::List(once(answers().flat_map(|v| match v {
                FieldValue::List(items) => items.clone(),
                other => vec![other.joined()],
            })))
        }
        FieldKind::Choice { .. } => {
            FieldValue::Text(once(answers().map(FieldValue::joined)).join("; "))
        }
        _ => FieldValue::Text(once(answers().map(FieldValue::joined)).join(" ")),
    }
}

/// The reasons a column's answers gave, each once.
fn reason(doc: &ExportDocument, entry: &[Place], column: &Field) -> String {
    once(
        entry
            .iter()
            .filter_map(|p| answer(doc, *p, &column.key)?.reason.clone()),
    )
    .join("; ")
}

fn labels(doc: &ExportDocument, entry: &[Place]) -> Vec<String> {
    entry
        .iter()
        .map(|(at, _)| doc.parts[*at].piece.label())
        .collect()
}

fn page_labels(doc: &ExportDocument, entry: &[Place]) -> Vec<String> {
    entry
        .iter()
        .map(|(at, _)| {
            doc.source
                .page_label(&doc.parts[*at].piece)
                .unwrap_or_default()
        })
        .collect()
}

/// The table: `pages` and `positions` name every row an entry is made of, in the same order,
/// so each can be found again in the table kept page by page.
pub(crate) fn table(doc: &ExportDocument, columns: &[Field]) -> Table {
    let labelled = doc.source.has_page_labels();
    let inferred = inferred_columns(doc, columns);
    let mut headings: Vec<String> = vec!["file".into(), "pages".into()];
    if labelled {
        headings.push("page_labels".into());
    }
    headings.push("positions".into());
    for column in columns {
        headings.push(column.label.clone());
        if column.reason {
            headings.push(format!("{} (reason)", column.label));
        }
    }
    headings.extend(
        inferred
            .iter()
            .map(|column| format!("{} (inferred)", column.label)),
    );
    headings.extend(["inferred_from", "corrected", "reviewed", "not_read"].map(String::from));
    let width = headings.len();

    let row = |entry: &[Place]| {
        let mut row = vec![doc.source.file_name.clone(), labels(doc, entry).join("; ")];
        if labelled {
            row.push(once(page_labels(doc, entry)).join("; "));
        }
        let positions: Vec<String> = entry.iter().map(|(_, i)| (i + 1).to_string()).collect();
        row.push(positions.join("; "));
        for column in columns {
            row.push(value(doc, entry, column).joined());
            if column.reason {
                row.push(reason(doc, entry, column));
            }
        }
        let mut from = Vec::new();
        for column in &inferred {
            let found: Vec<_> = entry
                .iter()
                .filter_map(|p| Some((p.0, answer(doc, *p, &column.key)?.inferred.as_ref()?)))
                .collect();
            row.push(once(found.iter().map(|(_, v)| v.value.clone())).join(" "));
            from.extend(found.iter().map(|(at, v)| {
                format!(
                    "{}: page {}, “{}”",
                    column.label,
                    inferred_page(doc, *at, v.from),
                    v.words
                )
            }));
        }
        row.push(from.join("; "));
        let parts = || entry.iter().map(|(at, i)| (&doc.parts[*at], *i));
        row.push(parts().any(|(part, i)| corrected(part, i)).to_string());
        row.push(parts().all(|(part, _)| part.reviewed).to_string());
        row.push(String::new());
        row
    };

    // The entries in order, with each page that could not be read in its place among them.
    let mut entries = entries(doc).into_iter().peekable();
    let mut out = Vec::new();
    for (at, part) in doc.parts.iter().enumerate() {
        if let Some(why) = &part.failed {
            let mut row = vec![String::new(); width];
            row[0] = doc.source.file_name.clone();
            row[1] = part.piece.label();
            if labelled {
                row[2] = doc.source.page_label(&part.piece).unwrap_or_default();
            }
            row[width - 3] = "false".into();
            row[width - 2] = "false".into();
            row[width - 1] = crate::not_read(why);
            out.push(row);
        }
        while let Some(entry) = entries.next_if(|e| e.first().is_some_and(|p| p.0 == at)) {
            out.push(row(&entry));
        }
    }
    Table {
        headings,
        rows: out,
        cells: CsvCells::Guarded,
    }
}

/// The entries joined over a page break, for the JSON result: each with the pages and places of
/// its rows and its cells put together. The rows themselves stay as they are beside them.
pub(crate) fn json_entries(doc: &ExportDocument, columns: &[Field]) -> Vec<Value> {
    entries(doc)
        .iter()
        .filter(|entry| entry.len() > 1)
        .map(|entry| {
            let fields: serde_json::Map<String, Value> = columns
                .iter()
                .map(|c| (c.key.clone(), json!(value(doc, entry, c))))
                .collect();
            json!({
                "file": doc.source.file_name,
                "pages": labels(doc, entry),
                "positions": entry.iter().map(|(_, i)| i + 1).collect::<Vec<_>>(),
                "fields": fields,
            })
        })
        .collect()
}
