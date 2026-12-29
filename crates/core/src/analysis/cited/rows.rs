//! An answer and its passages as the cells of a row, each under its heading: the same in the
//! tables one analysis exports and in the one that brings a project's analyses together, so that
//! a row of one is found again in the other by its identifiers.

use serde_json::{Value, json};

use super::Evidence;
use super::links::{Answer, AnswerBy, BETWEEN, Passage, said};
use crate::{CsvCells, Field, FieldAnswer, Table, Timestamp};

/// A row, each cell under its heading: null where there is nothing to say.
pub type Cells = Vec<(&'static str, Value)>;

/// What an answer is: the field, the entry (its first field: a theme's name, an answer), what
/// else the entry says, whose it is, how far the researcher vouches for it, and what it is known
/// by.
pub fn answer_cells(answer: &Answer<'_>, read_at: Option<Timestamp>) -> Cells {
    let (first, rest) = answer.own.split_at(answer.own.len().min(1));
    let entry = first
        .first()
        .and_then(|field| answer.answers.iter().find(|a| a.key == field.key))
        .map(|a| a.value.joined());
    let theirs = match answer.by {
        AnswerBy::Corrected(theirs) => theirs.map(|t| corrected(answer.own, answer.answers, t)),
        AnswerBy::Model | AnswerBy::Researcher => None,
    };
    vec![
        ("field", json!(answer.field.label.trim())),
        ("entry", text(entry.unwrap_or_default())),
        ("details", text(said(rest, answer.answers))),
        ("answer_by", json!(answer.by.as_str())),
        ("model_answer", text(theirs.unwrap_or_default())),
        ("review_status", json!(answer.vouched.as_str())),
        ("read_at", json!(read_at.map(|at| at.utc_date_time()))),
        ("answer_id", json!(answer.id)),
    ]
}

/// Why an answer has no passage, or what else the model quoted for it that the text does not
/// hold; none for an answer that lacks nothing.
pub fn problem_cells(answer: &Answer<'_>) -> Option<Cells> {
    let problem = answer.problem?;
    Some(vec![
        ("problem", json!(problem.as_str())),
        ("quoted", text(quoted(answer.rejected))),
    ])
}

/// What a passage is and where it stands: who said it, when, the words as the text has them, its
/// turn, the page it stands on when the text was read from pages, who chose it, and what it is
/// known by.
pub fn passage_cells(passage: &Passage<'_>) -> Cells {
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
    let clock = |ms: &Option<u64>| json!(ms.map(crate::result::clock));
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

/// Rows as a table for a spreadsheet, each cell under its heading: guarded, since the cells hold
/// what a model wrote.
pub fn table(headings: &[&'static str], rows: &[Cells]) -> Table {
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

/// A cell's text, null when there is none.
pub fn text(cell: String) -> Value {
    if cell.is_empty() {
        Value::Null
    } else {
        json!(cell)
    }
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
