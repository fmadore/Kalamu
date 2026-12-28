//! CSL JSON, as Zotero's *CSL JSON* export writes it: a list of items, each with its type, its
//! names split into family and given (a corporate author as one `literal`), its date as parts.
//! Zotero writes no attachment's file there, so its references are matched by title; an
//! attachment it does list is an item of its own (type `document`, Zotero's address as its id,
//! its file's name as its title and nothing else), which is not a reference and is passed over.
//!
//! The file must be JSON, or nothing in it can be trusted; each item is then read on its own,
//! and one in a shape Kalamu cannot read is set aside with its place and why.

use kalamu_core::reference::{date_of, kept, names_of};
use serde_json::{Map, Value};

use crate::{
    Bibliography, BibliographyFormat, Reference, ReferenceError, SetAside, SetAsideReason, bare_doi,
};

/// A CSL JSON text read: a list of items, or one item alone.
pub fn read(text: &str) -> Result<Bibliography, ReferenceError> {
    let value: Value =
        serde_json::from_str(text).map_err(|e| ReferenceError::NotJson(e.to_string()))?;
    let items = match value {
        Value::Array(items) => items,
        Value::Object(item) if is_item(&item) => vec![Value::Object(item)],
        _ => return Err(ReferenceError::NotCsl),
    };
    let mut references = Vec::new();
    let mut set_aside = Vec::new();
    for (i, item) in items.iter().enumerate() {
        let place = u32::try_from(i + 1).unwrap_or(u32::MAX);
        let aside = |key: Option<String>, reason| SetAside {
            place,
            line: None,
            key,
            reason,
        };
        let Some(item) = item.as_object() else {
            set_aside.push(aside(None, SetAsideReason::NotAnItem));
            continue;
        };
        if is_attachment(item) {
            continue;
        }
        match reference(item, place) {
            Ok(r) if r.title.is_none() && r.authors.is_empty() && r.editors.is_empty() => {
                set_aside.push(aside(r.key, SetAsideReason::Empty));
            }
            Ok(r) => references.push(r),
            Err(field) => set_aside.push(aside(
                key_of(item),
                SetAsideReason::Field {
                    field: field.to_string(),
                },
            )),
        }
    }
    Ok(Bibliography {
        format: BibliographyFormat::CslJson,
        references,
        set_aside,
    })
}

/// Whether one object alone is an item rather than something else that is JSON.
fn is_item(item: &Map<String, Value>) -> bool {
    item.contains_key("type") || item.contains_key("title")
}

/// Whether an item is one of Zotero's attachments rather than a reference: a `document` with
/// Zotero's address as its id and nothing but a title, the attachment's name (#I6 of the
/// 1.13.0 test pass, where six references read as twelve).
fn is_attachment(item: &Map<String, Value>) -> bool {
    item.get("type").and_then(Value::as_str) == Some("document")
        && item
            .get("id")
            .and_then(Value::as_str)
            .is_some_and(|id| id.contains("://"))
        && item.get("title").is_some_and(Value::is_string)
        && item
            .keys()
            .all(|k| matches!(k.as_str(), "id" | "type" | "title"))
}

/// The item's citation key: `citation-key`, else an `id` that is not Zotero's address of it.
fn key_of(item: &Map<String, Value>) -> Option<String> {
    let text = |v: &Value| match v {
        Value::String(s) => kept(s),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    };
    item.get("citation-key").and_then(text).or_else(|| {
        item.get("id")
            .and_then(text)
            .filter(|id| !id.contains("://"))
    })
}

/// One item, or the name of the field whose shape cannot be read.
fn reference(item: &Map<String, Value>, place: u32) -> Result<Reference, &'static str> {
    let text = |field: &'static str| -> Result<Option<String>, &'static str> {
        match item.get(field) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::String(s)) => Ok(kept(s)),
            Some(Value::Number(n)) => Ok(Some(n.to_string())),
            Some(_) => Err(field),
        }
    };
    Ok(Reference {
        place,
        key: key_of(item),
        kind: text("type")?.unwrap_or_default(),
        title: text("title")?,
        short_title: text("title-short")?,
        authors: names_of(item, "author").ok_or("author")?,
        editors: names_of(item, "editor").ok_or("editor")?,
        date: date_of(item.get("issued")).ok_or("issued")?,
        container: text("container-title")?,
        volume: text("volume")?,
        issue: text("issue")?,
        pages: text("page")?,
        publisher: text("publisher")?,
        publisher_place: text("publisher-place")?,
        doi: text("DOI")?.as_deref().and_then(bare_doi),
        url: text("URL")?,
        archive: text("archive")?,
        archive_location: text("archive_location")?,
        call_number: text("call-number")?,
        files: Vec::new(),
        item: Some(crate::item::without_places(item)),
    })
}
