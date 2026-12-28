//! The two files the table writes, of the documents shown and no other: the comparison, one row
//! per document, and the evidence, one row per answer and passage of the fields that cite the
//! text. They are joined by the document's own identifier, which is always there and always its
//! own, never by a citation key, which a document may lack or share.
//!
//! An empty cell says nothing by itself, so the comparison says beside it which fields were
//! asked and not answered, which that version of the prompt never asked, and which have answers
//! that no passage shows.

use kalamu_core::analysis::cited::links::{Answer, Answers, BETWEEN};
use kalamu_core::analysis::cited::rows::{
    Cells, answer_cells, passage_cells, problem_cells, table, text,
};
use kalamu_core::analysis::cited::said_by;
use kalamu_core::{
    CsvCells, Field, FieldAnswer, FieldKind, FieldValue, Table, TagDecision, Timestamp,
};
use serde_json::json;

use super::{
    AnswerMatrix, MatrixAnalysis, MatrixCell, MatrixColumn, MatrixReading, MatrixRow, MatrixState,
};

/// What the evidence says of each row beyond its answer and its passage.
const EVIDENCE: [&str; 29] = [
    "document_id",
    "document",
    "file",
    "citation_key",
    "field",
    "entry",
    "details",
    "speaker",
    "start",
    "end",
    "quotation",
    "turn",
    "page",
    "added_by",
    "place_unsure",
    "text_changed",
    "answer_by",
    "model_answer",
    "review_status",
    "problem",
    "quoted",
    "analysis",
    "prompt_fingerprint",
    "model",
    "read_at",
    "job_id",
    "text_sha256",
    "answer_id",
    "passage_id",
];

/// Between the things one cell lists.
const AND: &str = "; ";

impl AnswerMatrix {
    /// The comparison: a row per document shown, what it is, then for each analysis shown whether
    /// it was read, the answers in the columns shown, what those that are not there mean, and
    /// what read them. Guarded: the cells hold what a model wrote.
    pub fn comparison(&self) -> Table {
        let analyses: Vec<&MatrixAnalysis> = self.analyses_shown().collect();
        let names = names(&analyses);
        let mut headings: Vec<String> = DOCUMENT.map(String::from).into();
        for (analysis, name) in analyses.iter().zip(&names) {
            // Several analyses side by side: each heading says whose it is.
            let of = |heading: &str| match analyses.len() {
                1 => heading.to_string(),
                _ => format!("{name}: {heading}"),
            };
            headings.push(of(STATE));
            for (column, label) in labels(analysis) {
                headings.push(of(&label));
                if column.field.reason {
                    headings.push(of(&format!("{label} (reason)")));
                }
            }
            headings.extend(READING.map(of));
        }
        headings.extend(PLACED.map(String::from));
        let rows = self.rows.iter().map(|row| {
            let mut cells = vec![
                row.document_id.to_string(),
                row.title.clone(),
                row.authors_whole.clone(),
                row.year.clone().unwrap_or_default(),
                row.citation_key.clone().unwrap_or_default(),
            ];
            for ((analysis, name), reading) in analyses.iter().zip(&names).zip(&row.readings) {
                cells.push(state(reading));
                for (at, column) in shown(analysis) {
                    let answer = match reading.cells.get(at) {
                        Some(MatrixCell::Answer { answer, .. }) => Some(answer),
                        _ => None,
                    };
                    cells.push(answer.map(|a| cell(&column.field, a)).unwrap_or_default());
                    if column.field.reason {
                        cells.push(answer.and_then(|a| a.reason.clone()).unwrap_or_default());
                    }
                }
                cells.extend(read_as(name, analysis, reading));
            }
            cells.extend([
                decision(row.decision).to_string(),
                row.tags.join(AND),
                row.file_name.clone(),
            ]);
            cells
        });
        Table {
            rows: rows.collect(),
            headings,
            cells: CsvCells::Guarded,
        }
    }

    /// The evidence: a row per answer and passage in the columns shown whose answers cite the
    /// text, and one for each answer no passage shows, with why. Its answers and passages are
    /// known by the identifiers their analysis's own export gives them.
    pub fn evidence(&self) -> Table {
        let analyses: Vec<&MatrixAnalysis> = self.analyses_shown().collect();
        let names = names(&analyses);
        let mut rows: Vec<Cells> = Vec::new();
        for row in &self.rows {
            for ((analysis, name), reading) in analyses.iter().zip(&names).zip(&row.readings) {
                let fields: Vec<Field> = shown(analysis)
                    .filter(
                        |(at, _)| matches!(reading.cells.get(*at), Some(cell) if answered(cell)),
                    )
                    .map(|(_, column)| column.field.clone())
                    .collect();
                let about = about(row, name, reading);
                reading.each_answer(&fields, |answer, read_at| {
                    let of_answer = |more: Cells| {
                        let mut cells = about.clone();
                        cells.extend(answer_cells(answer, read_at));
                        cells.extend(more);
                        cells
                    };
                    if let Some(problem) = problem_cells(answer) {
                        rows.push(of_answer(problem));
                    }
                    for passage in &answer.passages {
                        rows.push(of_answer(passage_cells(passage)));
                    }
                });
            }
        }
        table(&EVIDENCE, &rows)
    }

    /// Whether any column shown cites its text: without one there is no evidence to write.
    pub fn cites(&self) -> bool {
        let mut columns = self.analyses_shown().flat_map(shown);
        columns.any(|(_, column)| matches!(column.field.kind, FieldKind::Cited { .. }))
    }
}

/// What a document is, first in the comparison.
const DOCUMENT: [&str; 5] = ["document_id", "document", "authors", "year", "citation_key"];

/// What became of it, before its answers: read or not, and what is to be known of a reading.
const STATE: &str = "state";

/// What the cells left empty mean, and what read the document, after its answers.
const READING: [&str; 10] = [
    "no_answer",
    "not_asked",
    "without_passage",
    "missing",
    "review_status",
    "analysis",
    "prompt_fingerprint",
    "model",
    "read_at",
    "job_id",
];

/// How the researcher placed it, last.
const PLACED: [&str; 3] = ["decision", "tags", "file"];

fn state(reading: &MatrixReading) -> String {
    let states = reading.states.iter();
    states
        .filter(|s| !matches!(s, MatrixState::ToReview | MatrixState::Reviewed))
        .map(|s| s.as_str())
        .collect::<Vec<_>>()
        .join(AND)
}

fn read_as(name: &str, analysis: &MatrixAnalysis, reading: &MatrixReading) -> [String; 10] {
    let of = |said: fn(&super::MatrixSource) -> String| reading.of.as_ref().map(said);
    let missing = reading.missing.iter().map(|n| format!("page {n}"));
    let missing = missing.chain(reading.parts_failed.iter().map(|n| format!("part {n}")));
    let review = if reading.is(MatrixState::Reviewed) {
        "reviewed"
    } else if reading.is(MatrixState::ToReview) {
        "not_reviewed"
    } else {
        ""
    };
    let fields = |which: fn(&MatrixCell) -> bool| {
        let said = labels(analysis)
            .into_iter()
            .zip(shown(analysis))
            .filter(|(_, (at, _))| reading.cells.get(*at).is_some_and(which))
            .map(|((_, label), _)| label);
        said.collect::<Vec<_>>().join(AND)
    };
    [
        fields(|cell| matches!(cell, MatrixCell::NoAnswer)),
        fields(|cell| matches!(cell, MatrixCell::NotAsked)),
        fields(without_passage),
        missing.collect::<Vec<_>>().join(AND),
        review.to_string(),
        name.to_string(),
        of(|s| s.version.clone()).unwrap_or_default(),
        of(|s| s.model.clone()).unwrap_or_default(),
        reading
            .read_at
            .map(|at| at.utc_date_time())
            .unwrap_or_default(),
        of(|s| s.job_id.to_string()).unwrap_or_default(),
    ]
}

fn answered(cell: &MatrixCell) -> bool {
    matches!(cell, MatrixCell::Answer { .. })
}

/// Whether a field that cites its text has an answer that no passage shows.
fn without_passage(cell: &MatrixCell) -> bool {
    let MatrixCell::Answer { answer, .. } = cell else {
        return false;
    };
    answer.value.cited().is_some_and(|cited| {
        !cited.unsupported.is_empty() || cited.entries.iter().any(|e| e.evidence.is_empty())
    })
}

/// What each evidence row says of the document and of its reading.
fn about(row: &MatrixRow, name: &str, reading: &MatrixReading) -> Cells {
    let of = reading.of.as_ref();
    vec![
        ("document_id", json!(row.document_id.to_string())),
        ("document", json!(row.title)),
        ("file", json!(row.file_name)),
        (
            "citation_key",
            text(row.citation_key.clone().unwrap_or_default()),
        ),
        ("analysis", json!(name)),
        ("prompt_fingerprint", json!(of.map(|s| s.version.as_str()))),
        ("model", json!(of.map(|s| s.model.as_str()))),
        ("job_id", json!(of.map(|s| s.job_id.to_string()))),
        (
            "text_sha256",
            json!(reading.source().map(|s| s.sha256.as_str())),
        ),
    ]
}

impl MatrixReading {
    /// Each answer of a reading that stands in those of `fields` that cite their text, with its
    /// passages, as its analysis's own export identifies them, and when it was given.
    pub fn each_answer(
        &self,
        fields: &[Field],
        mut each: impl FnMut(&Answer<'_>, Option<Timestamp>),
    ) {
        let (Some(behind), Some(of)) = (&self.behind, &self.of) else {
            return;
        };
        let at = self.read_at.map(|at| at.0).unwrap_or_default();
        let answers = Answers {
            fields,
            left: &behind.left,
            model: match behind.model.is_empty() {
                true => &behind.left,
                false => &behind.model,
            },
            text_sha256: &behind.source.sha256,
            reading: &format!("{} {at}", of.model),
            reviewed: of.reviewed,
            changed: &self.changed_passages,
        };
        for answer in answers.all() {
            each(&answer, self.read_at);
        }
    }
}

/// The columns shown of an analysis, each with its place among its readings' cells.
fn shown(analysis: &MatrixAnalysis) -> impl Iterator<Item = (usize, &MatrixColumn)> {
    analysis.columns.iter().enumerate().filter(|(_, c)| c.shown)
}

/// The columns shown of an analysis under their labels, with their keys where two would be
/// headed alike.
fn labels(analysis: &MatrixAnalysis) -> Vec<(&MatrixColumn, String)> {
    let label = |column: &MatrixColumn| column.field.label.trim().to_string();
    let all: Vec<String> = shown(analysis).map(|(_, column)| label(column)).collect();
    shown(analysis)
        .map(|(_, column)| {
            let own = label(column);
            let ours = DOCUMENT
                .iter()
                .chain(&READING)
                .chain(&PLACED)
                .chain([&STATE]);
            let alone = all.iter().filter(|other| **other == own).count() == 1
                && !ours.into_iter().any(|heading| *heading == own);
            match alone {
                true => (column, own),
                false => (column, format!("{own} ({})", column.field.key)),
            }
        })
        .collect()
}

/// The analyses' names, each with the researcher's question where it asks one, and with its
/// newest version where two would still be named alike.
fn names(analyses: &[&MatrixAnalysis]) -> Vec<String> {
    let name = |analysis: &MatrixAnalysis| match &analysis.question {
        Some(question) => format!("{}: {question}", analysis.name),
        None => analysis.name.clone(),
    };
    let all: Vec<String> = analyses.iter().map(|a| name(a)).collect();
    let named = analyses.iter().zip(&all);
    named
        .map(|(analysis, own)| {
            let version = analysis.versions.first();
            match version.filter(|_| all.iter().filter(|other| *other == own).count() > 1) {
                Some(version) => format!("{own} ({})", version.fingerprint),
                None => own.clone(),
            }
        })
        .collect()
}

fn decision(decision: Option<TagDecision>) -> &'static str {
    match decision {
        Some(TagDecision::Keep) => "keep",
        Some(TagDecision::SetAside) => "set_aside",
        Some(TagDecision::Both) => "both",
        None => "",
    }
}

/// An answer as a cell of the comparison: a field that cites its text as its entries, one per
/// line, each with what else it says and where its passages stand, the passages themselves being
/// the evidence's; any other as on one line.
fn cell(field: &Field, answer: &FieldAnswer) -> String {
    let (FieldKind::Cited { fields: own, .. }, FieldValue::Cited(value)) =
        (&field.kind, &answer.value)
    else {
        return answer.value.joined();
    };
    let lines = value.entries.iter().map(|entry| {
        let mut said = Vec::new();
        for (at, field) in own.iter().enumerate() {
            let Some(answer) = entry.answers.iter().find(|a| a.key == field.key) else {
                continue;
            };
            let value = answer.value.joined();
            match (value.trim().is_empty(), at) {
                (true, _) => {}
                (false, 0) => said.push(value),
                (false, _) => said.push(format!("{}: {value}", field.label.trim())),
            }
        }
        // An entry with no field of its own is its passages.
        if own.is_empty() {
            said.extend(entry.evidence.iter().map(|e| format!("\"{}\"", e.quote)));
        }
        let mut places: Vec<String> = Vec::new();
        for place in entry.evidence.iter().map(said_by) {
            if !place.is_empty() && !places.contains(&place) {
                places.push(place);
            }
        }
        let mut line = said.join(BETWEEN);
        if !places.is_empty() {
            line.push_str(&format!(" ({})", places.join(AND)));
        }
        line
    });
    lines.collect::<Vec<_>>().join("\n")
}
