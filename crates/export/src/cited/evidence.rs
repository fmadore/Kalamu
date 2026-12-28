//! What an analysis that cites its text gives a spreadsheet beside its answers: one row per
//! answer and passage (`<name>.quotations.csv`), and the answers with no passage to show, with
//! what was not read (`<name>.exceptions.csv`), so that nothing asked is missing from both. The
//! JSON result lists the same rows. An answer and a passage keep their identifiers from one
//! export to the next ([`kalamu_core::analysis::cited::links`]).

use kalamu_core::analysis::cited::Evidence;
use kalamu_core::analysis::cited::links::{Answer, AnswerBy, Answers, BETWEEN, Passage, said};
use kalamu_core::{CsvCells, ExportDocument, ExportPart, Field, FieldAnswer, Table};
use serde_json::{Map, Value, json};

/// A row, each cell under its heading: null where there is nothing to say.
type Row = Vec<(&'static str, Value)>;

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
    table(&PASSAGES, passage_rows(doc, fields))
}

/// The answers no passage shows, those for which the model also quoted words the text does not
/// hold, and what was not read; no row when there is nothing of the kind.
pub(crate) fn exceptions(doc: &ExportDocument, fields: &[Field]) -> Table {
    table(&EXCEPTIONS, exception_rows(doc, fields))
}

/// The same rows for the JSON result, each an object by the tables' headings.
pub(crate) fn json(doc: &ExportDocument, fields: &[Field]) -> (Vec<Value>, Vec<Value>) {
    let objects = |rows: Vec<Row>| {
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

/// Guarded, as every table for a spreadsheet is.
fn table(headings: &[&'static str], rows: Vec<Row>) -> Table {
    let cell = |value: Option<&Value>| match value {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Null) | None => String::new(),
        Some(value) => value.to_string(),
    };
    Table {
        rows: rows
            .iter()
            .map(|row| {
                let named = |name: &str| row.iter().find(|(h, _)| *h == name).map(|(_, v)| v);
                headings.iter().map(|name| cell(named(name))).collect()
            })
            .collect(),
        headings: headings.iter().map(|h| (*h).to_owned()).collect(),
        cells: CsvCells::Guarded,
    }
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

fn passage_rows(doc: &ExportDocument, fields: &[Field]) -> Vec<Row> {
    let mut rows = Vec::new();
    for (part, reading) in read(doc) {
        for answer in answers(doc, fields, part, &reading) {
            for passage in &answer.passages {
                let mut row = of_answer(doc, part, &answer);
                row.extend(of_passage(passage));
                rows.push(row);
            }
        }
    }
    rows
}

fn exception_rows(doc: &ExportDocument, fields: &[Field]) -> Vec<Row> {
    let mut rows = Vec::new();
    for (part, reading) in read(doc) {
        for answer in answers(doc, fields, part, &reading) {
            let Some(problem) = answer.problem else {
                continue;
            };
            let mut row = of_answer(doc, part, &answer);
            row.push(("problem", json!(problem.as_str())));
            row.push(("quoted", text(quoted(answer.rejected))));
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
fn of_document(doc: &ExportDocument) -> Row {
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

/// The cells that say what an answer is.
fn of_answer(doc: &ExportDocument, part: &ExportPart, answer: &Answer<'_>) -> Row {
    let (first, rest) = answer.own.split_at(answer.own.len().min(1));
    let entry = first
        .first()
        .and_then(|field| answer.answers.iter().find(|a| a.key == field.key))
        .map(|a| a.value.joined());
    let theirs = match answer.by {
        AnswerBy::Corrected(theirs) => theirs.map(|t| corrected(answer.own, answer.answers, t)),
        AnswerBy::Model | AnswerBy::Researcher => None,
    };
    let mut row = of_document(doc);
    row.extend([
        ("field", json!(answer.field.label.trim())),
        ("entry", text(entry.unwrap_or_default())),
        ("details", text(said(rest, answer.answers))),
        ("answer_by", json!(answer.by.as_str())),
        ("model_answer", text(theirs.unwrap_or_default())),
        ("review_status", json!(answer.vouched.as_str())),
        ("read_at", json!(part.read_at.map(|at| at.utc_date_time()))),
        ("answer_id", json!(answer.id)),
    ]);
    row
}

/// The cells that say what a passage is and where it stands.
fn of_passage(passage: &Passage<'_>) -> Row {
    let Evidence {
        quote,
        turn,
        end_turn,
        speaker,
        speakers,
        start_ms,
        end_ms,
        page,
        unsure,
        added,
        ..
    } = passage.evidence;
    let speaker = if speakers.is_empty() {
        speaker.clone().unwrap_or_default()
    } else {
        speakers.join(", ")
    };
    let turn = match end_turn {
        Some(end) if end > turn => format!("{turn}-{end}"),
        _ => turn.to_string(),
    };
    let clock = |ms: &Option<u64>| json!(ms.map(kalamu_core::result::clock));
    vec![
        ("speaker", text(speaker)),
        ("start", clock(start_ms)),
        ("end", clock(end_ms)),
        ("quotation", json!(quote)),
        ("turn", json!(turn)),
        ("page", json!(page.as_ref().map(|page| page.label()))),
        (
            "added_by",
            json!(if *added { "researcher" } else { "model" }),
        ),
        ("place_unsure", json!(unsure)),
        ("text_changed", json!(passage.changed)),
        ("passage_id", json!(passage.id)),
    ]
}

/// What the model had answered in the fields the researcher changed: `Role: Used by the
/// authors`, a dash where it had answered nothing.
fn corrected(own: &[Field], left: &[FieldAnswer], theirs: &[FieldAnswer]) -> String {
    let value = |answers: &[FieldAnswer], field: &Field| {
        let answer = answers.iter().find(|a| a.key == field.key);
        answer.map(|a| a.value.joined()).unwrap_or_default()
    };
    own.iter()
        .map(|field| (field, value(left, field), value(theirs, field)))
        .filter(|(_, now, then)| now != then)
        .map(|(field, _, then)| {
            let then = if then.trim().is_empty() { "—" } else { &then };
            format!("{}: {then}", field.label.trim())
        })
        .collect::<Vec<_>>()
        .join(BETWEEN)
}

/// Words a model gave as the text's, which are not: each between quotation marks.
fn quoted(rejected: &[String]) -> String {
    rejected
        .iter()
        .map(|words| format!("\"{words}\""))
        .collect::<Vec<_>>()
        .join(" ")
}

/// A cell's text, null when there is none.
fn text(cell: String) -> Value {
    if cell.is_empty() {
        Value::Null
    } else {
        json!(cell)
    }
}
