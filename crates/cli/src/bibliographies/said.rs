//! What `kalamu-cli references` prints: each document with how many references it has and what
//! became of them, each reference by its key, and a file written with what its format could not
//! hold of them.

use std::path::{Path, PathBuf};

use kalamu_core::bibliography::{DocumentReferences, ReferenceCounts, ReferenceLosses};
use kalamu_core::records::columns;
use kalamu_core::{CitedReference, ReferencePart};
use kalamu_export::references::json as as_json;
use kalamu_shell::bibliographies::{WrittenBibliography, counts};
use kalamu_shell::exports::TableNotWritten;
use serde_json::{Value, json};

use super::Read;
use crate::exit::CliError;
use crate::output::Out;
use crate::projects::say_written;

/// Every document of the job, then its references that `shown` keeps; how many in all when
/// there are several documents.
pub(super) fn list(
    read: &Read<'_>,
    documents: &[DocumentReferences],
    shown: impl Fn(&CitedReference) -> bool,
    out: Out,
) {
    for document in documents {
        let unread = document.unread.iter().map(|page| {
            let reason = page.reason.as_deref();
            json!({ "page": page.piece.label(), "reason": reason })
        });
        let mut line = format!("{}: {}", document.source.file_name, state(&document.counts));
        for page in &document.unread {
            let why = page.reason.as_deref().unwrap_or("not read yet");
            line.push_str(&format!("; page {}: {why}", page.piece.label()));
        }
        out.say(
            line,
            json!({
                "event": "bibliography",
                "job": read.job.id,
                "setup": read.setup,
                "file": document.source.file_name,
                "file_key": document.key,
                "counts": document.counts,
                "not_read": unread.collect::<Vec<Value>>(),
            }),
        );
        for (reference, of) in document.references.iter().zip(as_json(document)) {
            if shown(reference) {
                say(read, reference, of, None, out);
            }
        }
    }
    if documents.len() > 1 || out.json {
        let all = counts(documents);
        out.say(
            format!("{} document(s): {}", documents.len(), state(&all)),
            json!({ "event": "bibliographies", "documents": documents.len(), "counts": all }),
        );
    }
}

/// The references that are no longer as they were, said as they are now, but for one that only
/// moved down its page after another was added or cut; those that are no longer one of their
/// own, with what was `done` to them.
pub(super) fn changed(
    read: &Read<'_>,
    before: &[DocumentReferences],
    after: &[DocumentReferences],
    done: &str,
    out: Out,
) {
    let mut same = true;
    let unplaced = |mut of: Value| {
        if let Some(of) = of.as_object_mut() {
            of.remove("positions");
        }
        of
    };
    let was: Vec<Value> = before.iter().flat_map(as_json).map(unplaced).collect();
    let keys = |documents: &[DocumentReferences]| -> Vec<String> {
        let each = documents.iter().flat_map(|d| &d.references);
        each.map(|r| r.key.clone()).collect()
    };
    let now = keys(after);
    for gone in keys(before).into_iter().filter(|key| !now.contains(key)) {
        same = false;
        out.say(
            format!("{gone}: {done}"),
            json!({ "event": "cited_reference_gone", "key": gone }),
        );
    }
    for document in after {
        for (reference, of) in document.references.iter().zip(as_json(document)) {
            if !was.contains(&unplaced(of.clone())) {
                same = false;
                say(read, reference, of, Some("changed"), out);
            }
        }
    }
    if same {
        out.note("Nothing to change: they were so already.");
    }
}

/// One reference: its key, its pages, what stands of it and its printed words, then what there
/// is to check.
fn say(read: &Read<'_>, reference: &CitedReference, of: Value, done: Option<&str>, out: Out) {
    let mut pages = reference.pages();
    pages.dedup();
    let word = if pages.len() == 1 { "page" } else { "pages" };
    let mut line = format!("  {}  ({word} {}", reference.key, pages.join(", "));
    let marks = [
        (reference.left_out, "left out"),
        (reference.checked, "checked"),
        (reference.corrected(), "corrected"),
    ];
    for (_, mark) in marks.iter().filter(|(marked, _)| *marked) {
        line.push_str(&format!(", {mark}"));
    }
    line.push_str(&format!(")  {}", reference.printed()));
    let typed: Vec<String> = typed(read, reference).collect();
    if !typed.is_empty() {
        line.push_str(&format!("\n      as corrected: {}", typed.join("; ")));
    }
    if reference.to_check {
        let reasons = reference.reasons(&read.schema);
        line.push_str(&format!("\n      to check: {}", reasons.join("; ")));
    }
    if let Some(done) = done {
        line = format!("{done}: {}", line.trim_start());
    }
    let mut machine = json!({
        "event": "cited_reference",
        "job": read.job.id,
        "setup": read.setup,
    });
    if let Some(done) = done {
        machine["done"] = json!(done);
    }
    if let (Some(machine), Value::Object(of)) = (machine.as_object_mut(), of) {
        machine.extend(of);
    }
    out.say(line, machine);
}

/// The values typed by the researcher, each after its column's name; the printed words are in
/// the line already.
fn typed<'r>(
    read: &'r Read<'_>,
    reference: &'r CitedReference,
) -> impl Iterator<Item = String> + 'r {
    let typed = reference
        .cells
        .iter()
        .filter(|cell| cell.typed && cell.part != Some(ReferencePart::Printed));
    let columns = columns(&read.schema);
    typed.filter_map(|cell| {
        let column = columns.iter().find(|column| column.key == cell.key)?;
        let value = match cell.value.joined() {
            none if none.trim().is_empty() => "none".to_string(),
            value => value,
        };
        Some(format!("{}: {value}", column.label.trim()))
    })
}

/// The files written, or why none was; how many references they hold, and what the format could
/// not hold of them.
pub(super) fn written(
    read: &Read<'_>,
    file: &Path,
    written: Result<WrittenBibliography, TableNotWritten>,
    out: Out,
) -> Result<(), CliError> {
    let mut said = None;
    let files: Result<Vec<(PathBuf, bool)>, TableNotWritten> = written.map(|w| {
        said = Some((w.counts, w.lost));
        w.files
    });
    say_written(file, files, out)?;
    let Some((counts, lost)) = said else {
        return Ok(());
    };
    out.say(
        format!("{} in the file, of {}", counts.included, state(&counts)),
        json!({
            "event": "references_written",
            "job": read.job.id,
            "setup": read.setup,
            "file": file,
            "counts": counts,
            "lost": lost,
        }),
    );
    let losses = losses(&lost);
    if !losses.is_empty() {
        out.note(format!(
            "What the file could not hold as it was read, and the table beside it does: {}.",
            losses.join("; ")
        ));
    }
    Ok(())
}

/// How many references there are, and what became of them.
fn state(counts: &ReferenceCounts) -> String {
    let mut words = format!("{} reference(s)", counts.found);
    let said = [
        (counts.left_out, "left out"),
        (counts.to_check, "to check"),
        (counts.corrected, "corrected"),
        (counts.pages_without, "page(s) with none"),
        (counts.pages_not_read, "page(s) not read"),
    ];
    for (count, what) in said.iter().filter(|(count, _)| *count > 0) {
        words.push_str(&format!(", {count} {what}"));
    }
    words
}

/// What a format could not hold, a sentence for each kind.
fn losses(lost: &ReferenceLosses) -> Vec<String> {
    let said = [
        (
            lost.unclassified,
            "of no kind of work the format tells apart: written as its most general one",
        ),
        (
            lost.unknown_authors,
            "whose authors are a dash that nothing explains: written without them",
        ),
        (
            lost.untitled,
            "without a title: the printed words are in the note",
        ),
        (
            lost.year_letters,
            "with a letter after the year (2019a), which is no part of a date",
        ),
        (
            lost.access_dates,
            "whose date of consultation is not written as the format takes one",
        ),
        (
            lost.names_with_comma,
            "with an organisation, or a name in one piece, that holds a comma: a program may take \
             it for a person's",
        ),
        (
            lost.own_columns,
            "with values in columns of your own, which are no part of a reference",
        ),
    ];
    let said = said.iter().filter(|(count, _)| *count > 0);
    said.map(|(count, what)| format!("{count} {what}"))
        .collect()
}
