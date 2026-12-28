//! What an analysis that cites its text gives a spreadsheet beside its answers: one row per
//! answer and passage (`<name>.quotations.csv`), and the answers with no passage to show, with
//! what was not read (`<name>.exceptions.csv`), so that nothing asked is missing from both. The
//! JSON result lists the same rows. An answer and a passage keep their identifiers from one
//! export to the next ([`kalamu_core::analysis::cited::links`]).

use kalamu_core::analysis::cited::links::{Answer, Answers};
use kalamu_core::analysis::cited::rows::{
    Cells, answer_cells, passage_cells, problem_cells, table, text,
};
use kalamu_core::{ExportDocument, ExportPart, Field, Table};
use serde_json::{Map, Value, json};

/// The headings of the table of passages. The first ten have been there since the table was:
/// what is added comes after them.
const PASSAGES: [&str; 22] = [
    "file",
    "field",
    "entry",
    "speaker",
    "start",
    "end",
    "quotation",
    "turn",
    "page",
    "added_by",
    "details",
    "answer_by",
    "model_answer",
    "review_status",
    "place_unsure",
    "text_changed",
    "citation_key",
    "model",
    "read_at",
    "answer_id",
    "passage_id",
    "text_sha256",
];

const EXCEPTIONS: [&str; 15] = [
    "file",
    "field",
    "entry",
    "problem",
    "quoted",
    "where",
    "details",
    "answer_by",
    "model_answer",
    "review_status",
    "citation_key",
    "model",
    "read_at",
    "answer_id",
    "text_sha256",
];

/// What was not read, among the problems of the exceptions: a part of the text a model could not
/// be asked about, or a piece the text itself lacks.
const NOT_READ: &str = "not_read";

/// One row per passage kept, in the order of the fields and their entries: the field, the entry
/// (its first field: a theme's name, an answer), who said it, when, the passage as the text has
/// it, its turn, the page it stands on when the text was read from pages, and who chose it; then
/// what else the entry says, whose answer it is, how far the researcher vouches for it, and what
/// each is known by.
pub(crate) fn passages(doc: &ExportDocument, fields: &[Field]) -> Table {
    table(&PASSAGES, &passage_rows(doc, fields))
}

/// The answers no passage shows, those for which the model also quoted words the text does not
/// hold, and what was not read; no row when there is nothing of the kind.
pub(crate) fn exceptions(doc: &ExportDocument, fields: &[Field]) -> Table {
    table(&EXCEPTIONS, &exception_rows(doc, fields))
}

/// The same rows for the JSON result, each an object by the tables' headings.
pub(crate) fn json(doc: &ExportDocument, fields: &[Field]) -> (Vec<Value>, Vec<Value>) {
    let objects = |rows: Vec<Cells>| {
        rows.into_iter()
            .map(|row| {
                row.into_iter()
                    .filter(|(_, value)| !value.is_null())
                    .map(|(heading, value)| (heading.to_owned(), value))
                    .collect::<Map<_, _>>()
                    .into()
            })
            .collect()
    };
    (
        objects(passage_rows(doc, fields)),
        objects(exception_rows(doc, fields)),
    )
}

/// The parts that were read, each with what tells its reading from another of the same text.
fn read(doc: &ExportDocument) -> impl Iterator<Item = (&ExportPart, String)> {
    let read = doc.parts.iter().filter(|part| part.failed.is_none());
    read.map(|part| {
        let at = part.read_at.map(|at| at.0).unwrap_or_default();
        (part, format!("{} {at}", doc.setup.model))
    })
}

fn answers<'a>(
    doc: &'a ExportDocument,
    fields: &'a [Field],
    part: &'a ExportPart,
    reading: &'a str,
) -> Vec<Answer<'a>> {
    let model = &doc.cited.model;
    let answers = Answers {
        fields,
        left: &part.fields,
        model: if model.is_empty() {
            &part.fields
        } else {
            model
        },
        text_sha256: &doc.source.sha256,
        reading,
        reviewed: part.reviewed,
        changed: &doc.cited.changed,
    };
    answers.all()
}

fn passage_rows(doc: &ExportDocument, fields: &[Field]) -> Vec<Cells> {
    let mut rows = Vec::new();
    for (part, reading) in read(doc) {
        for answer in answers(doc, fields, part, &reading) {
            for passage in &answer.passages {
                let mut row = of_answer(doc, part, &answer);
                row.extend(passage_cells(passage));
                rows.push(row);
            }
        }
    }
    rows
}

fn exception_rows(doc: &ExportDocument, fields: &[Field]) -> Vec<Cells> {
    let mut rows = Vec::new();
    for (part, reading) in read(doc) {
        for answer in answers(doc, fields, part, &reading) {
            let Some(problem) = problem_cells(&answer) else {
                continue;
            };
            let mut row = of_answer(doc, part, &answer);
            row.extend(problem);
            rows.push(row);
        }
    }
    let not_read = |place: String| {
        let mut row = of_document(doc);
        row.push(("problem", json!(NOT_READ)));
        row.push(("where", text(place)));
        row
    };
    let parts = doc.parts.iter().filter_map(|part| part.failed.clone());
    rows.extend(parts.map(not_read));
    // What the text read lacks itself: a page or a part of a recording that could not be read,
    // or was not yet, when it was frozen.
    if let Some(from) = &doc.provenance.source.derived_from {
        let all = from.pieces as usize + from.missing.len();
        let missing = from.missing.iter().map(|n| format!("piece {n} of {all}"));
        rows.extend(missing.map(not_read));
    }
    rows
}

/// The cells every row has: the document's.
fn of_document(doc: &ExportDocument) -> Cells {
    let mut keys: Vec<&str> = Vec::new();
    for key in doc
        .provenance
        .documents
        .iter()
        .filter_map(|document| document.citation_key.as_deref())
    {
        if !keys.contains(&key) {
            keys.push(key);
        }
    }
    vec![
        ("file", json!(doc.source.file_name)),
        ("citation_key", text(keys.join("; "))),
        ("model", json!(doc.setup.model)),
        ("text_sha256", json!(doc.source.sha256)),
    ]
}

/// The document's cells and those of one of its answers.
fn of_answer(doc: &ExportDocument, part: &ExportPart, answer: &Answer<'_>) -> Cells {
    let mut row = of_document(doc);
    row.extend(answer_cells(answer, part.read_at));
    row
}
