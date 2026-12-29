//! An analysis whose fields cite the text, as a researcher uses it: a Markdown memo (each
//! field under its heading, each entry's quotations as block quotes with the speaker and the
//! time), and the tables of its passages and of what has none ([`evidence`]), beside the
//! analysis's own. All read the corrected answers: an entry or a quotation the researcher
//! removed is not there. The JSON result keeps every quotation's anchor, turn and times in its
//! fields, and names the snapshot read. A document with no cited field is written by the other
//! modules exactly as before.

use kalamu_core::analysis::cited::{self, CitedEntry, Evidence};
use kalamu_core::{ExportDocument, Field, FieldAnswer, FieldKind, Task};
use serde_json::{Value, json};

pub(crate) mod evidence;

/// The analysis's fields, when one of them cites the text; `None` for every other document.
pub(crate) fn fields(doc: &ExportDocument) -> Option<&[Field]> {
    let schema = doc.setup.prompt.schema.as_ref()?;
    (doc.task == Task::Analysis && cited::has_cited(&schema.fields)).then_some(&schema.fields)
}

/// The text read, for the JSON result: the snapshot's id (none for a text file given directly)
/// and the hash of the text the anchors count in.
pub(crate) fn snapshot(doc: &ExportDocument) -> Value {
    json!({
        "id": doc.source.derived_from.as_ref().map(|d| d.snapshot_id.clone()),
        "sha256": doc.source.sha256,
    })
}

/// A quotation's speaker and time as the memo writes them: `Awa, [00:04:12]`; a passage of a
/// document read from pages, its page: `page 3`.
fn said_by(evidence: &Evidence) -> String {
    let time = evidence
        .start_ms
        .map(|ms| format!("[{}]", kalamu_core::result::clock(ms)));
    let page = evidence
        .page
        .as_ref()
        .map(|p| format!("page {}", p.label()));
    [evidence.speaker.clone(), time, page]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(", ")
}

/// Said of a quotation the researcher added from the text, which no model gave.
const ADDED: &str = "added by the researcher";

/// A quotation as a block quote, with who said it and when below it, and whether the researcher
/// added it.
fn block_quote(evidence: &Evidence) -> String {
    let mut out: Vec<String> = evidence
        .quote
        .lines()
        .map(|l| format!("> {}", l.trim()))
        .collect();
    let mut by = said_by(evidence);
    if evidence.added {
        by = [by, ADDED.into()]
            .into_iter()
            .filter(|b| !b.is_empty())
            .collect::<Vec<_>>()
            .join(" · ");
    }
    if !by.is_empty() {
        out.push(">".into());
        out.push(format!("> — {by}"));
    }
    out.join("\n")
}

/// One answer of an entry's own fields, or of the document's, as a paragraph.
fn paragraph(field: &Field, answer: &FieldAnswer) -> String {
    let value = answer.value.joined();
    match field.kind {
        FieldKind::Text => value,
        _ => named(field, &value),
    }
}

/// A value after its field's name.
fn named(field: &Field, value: &str) -> String {
    format!("**{}:** {value}", field.label.trim())
}

/// One entry: with two fields or more, the first as its heading and the others below it, then
/// its quotations; with one field (a quotation's reason), the quotations first and the field
/// after them; with none, its quotations alone. An entry that is an answer (`answers`) says it
/// first, as a paragraph, then its other fields by their names, then the passages that show it.
fn entry(own: &[Field], entry: &CitedEntry, answers: bool) -> String {
    let answer = |field: &Field| entry.answers.iter().find(|a| a.key == field.key);
    let mut quotes: Vec<String> = entry.evidence.iter().map(block_quote).collect();
    if quotes.is_empty() {
        quotes.push(format!("*{}*", cited::NO_QUOTATION));
    } else if entry.confirmed {
        quotes.push(format!("*{}*", cited::CONFIRMED));
    }
    let mut blocks = Vec::new();
    match own {
        [first, rest @ ..] if answers => {
            blocks.extend(answer(first).map(|a| a.value.joined()));
            blocks.extend(rest.iter().filter_map(|field| {
                let value = answer(field)?.value.joined();
                (!value.trim().is_empty()).then(|| named(field, &value))
            }));
            blocks.extend(quotes);
        }
        [] => blocks.extend(quotes),
        [only] => {
            blocks.extend(quotes);
            blocks.extend(answer(only).map(|a| paragraph(only, a)));
        }
        [first, rest @ ..] => {
            let heading = answer(first).map(|a| a.value.joined()).unwrap_or_default();
            blocks.push(format!("### {heading}"));
            blocks.extend(
                rest.iter()
                    .filter_map(|f| answer(f).map(|a| paragraph(f, a))),
            );
            blocks.extend(quotes);
        }
    }
    blocks.retain(|b| !b.trim().is_empty());
    blocks.join("\n\n")
}

/// The memo: the header every Markdown file has, then each field under its heading, cited
/// fields entry by entry, and what was left out at the end of each; a field with nothing to
/// say has no heading.
pub(crate) fn markdown(doc: &ExportDocument, fields: &[Field]) -> String {
    let mut out = format!(
        "# {}\n\n*{} · {} · prompt: {}*\n",
        doc.source.file_name,
        doc.provenance.read_by(),
        doc.setup.model,
        doc.setup.prompt.preset_name
    );
    for part in &doc.parts {
        if let Some(reason) = &part.failed {
            out.push_str(&format!("\n{}\n", crate::not_read(reason)));
            continue;
        }
        for field in fields {
            let Some(answer) = part.fields.iter().find(|a| a.key == field.key) else {
                continue;
            };
            let mut blocks = vec![format!("## {}", field.label.trim())];
            match (&field.kind, answer.value.cited()) {
                (FieldKind::Cited { fields, answer, .. }, Some(value)) => {
                    blocks.extend(value.entries.iter().map(|e| entry(fields, e, *answer)));
                    blocks.extend(cited::left_out_note(value).map(|n| format!("*{n}*")));
                }
                // Under its own heading, a field's value alone.
                _ => blocks.push(answer.value.joined()),
            }
            if let Some(reason) = &answer.reason {
                blocks.push(format!("*Reason: {reason}*"));
            }
            blocks.retain(|b| !b.trim().is_empty());
            // A heading with nothing under it (no guide, so no guide theme left out) is left
            // out with its field.
            if blocks.len() < 2 {
                continue;
            }
            out.push('\n');
            out.push_str(&blocks.join("\n\n"));
            out.push('\n');
        }
    }
    out
}
