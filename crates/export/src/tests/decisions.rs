//! A quick decision's table (#494): one row for a register of three pages, each question's
//! answer combined across its pages, with the probabilities beside it; a page that failed
//! counts for nothing. The JSON keeps each page's probabilities as the model gave them.

use std::collections::BTreeMap;

use kalamu_core::decision::ChoiceOption;
use kalamu_core::{Decision, PieceRef, Probabilities, Question, QuestionKind, QuestionSet};

use super::*;

fn questions() -> QuestionSet {
    let mut set = QuestionSet {
        questions: vec![
            Question {
                key: String::new(),
                instructions: "Is this page handwritten?".into(),
                kind: QuestionKind::YesNo {
                    yes: None,
                    no: None,
                },
            },
            Question {
                key: "kind".into(),
                instructions: "What kind of document is it?".into(),
                kind: QuestionKind::Choice {
                    options: ["letter", "register"]
                        .map(|id| ChoiceOption {
                            id: id.into(),
                            description: String::new(),
                        })
                        .to_vec(),
                },
            },
            Question {
                key: "legible".into(),
                instructions: "How legible is it?".into(),
                kind: QuestionKind::Scale {
                    levels: ["Barely", "In part", "Fully"].map(String::from).to_vec(),
                },
            },
        ],
    };
    set.assign_keys();
    set
}

fn answered(yes: f64, register: f64, legible: [f64; 3]) -> Vec<Decision> {
    vec![
        Decision {
            key: "is_this_page_handwritten".into(),
            answer: Probabilities::YesNo { yes },
        },
        Decision {
            key: "kind".into(),
            answer: Probabilities::Choice {
                options: BTreeMap::from([
                    ("letter".to_string(), 1.0 - register),
                    ("register".to_string(), register),
                ]),
            },
        },
        Decision {
            key: "legible".into(),
            answer: Probabilities::Scale {
                levels: legible.to_vec(),
            },
        },
    ]
}

fn part(piece: PieceRef, decisions: Vec<Decision>, failed: Option<&str>) -> ExportPart {
    ExportPart {
        decisions,
        piece,
        text: String::new(),
        segments: vec![],
        corrected: false,
        reviewed: false,
        rows_corrected: Vec::new(),
        fields: vec![],
        regions: vec![],
        failed: failed.map(String::from),
        drawn_dpi: None,
        read_at: None,
        corrected_at: None,
        researcher: Default::default(),
    }
}

fn decided(parts: Vec<ExportPart>) -> ExportDocument {
    let mut doc = document(
        Task::QuickDecision,
        source("registre, 1932.pdf", InputKind::Pdf),
        parts,
    );
    doc.setup.options.questions = Some(questions());
    doc
}

fn register() -> ExportDocument {
    decided(vec![
        part(
            PieceRef::page(1),
            answered(0.25, 0.75, [0.0, 0.5, 0.5]),
            None,
        ),
        part(
            PieceRef::page(2),
            answered(0.875, 0.5, [0.0, 0.0, 1.0]),
            None,
        ),
        part(
            PieceRef::page(3),
            Vec::new(),
            Some("The service did not answer"),
        ),
    ])
}

#[test]
fn a_question_called_file_keeps_both_columns_distinct() {
    let mut doc = register();
    let mut set = questions();
    set.questions[0].key = "file".into();
    doc.setup.options.questions = Some(set);
    let table = crate::decisions::table(&doc);
    assert_eq!(&table.headings[..3], [".file", "file", "file.yes"]);
}

#[test]
fn a_quick_decision_matches_golden_files() {
    check("decision.csv", &run(ExportFormat::Csv, &register()));
    check("decision.json", &run(ExportFormat::Json, &register()));
    // The workbook holds the CSV's table, every cell text.
    check_workbook("decision.xlsx.json", &run(ExportFormat::Xlsx, &register()));
}

/// Windows of a recording count by their length: three minutes outweigh one.
#[test]
fn windows_count_by_their_length() {
    let window = |start_ms: u64, end_ms: u64| PieceRef::Segment {
        index: 0,
        start_ms,
        end_ms,
    };
    let doc = decided(vec![
        part(
            window(0, 180_000),
            answered(0.1, 1.0, [1.0, 0.0, 0.0]),
            None,
        ),
        part(
            window(180_000, 240_000),
            answered(0.1, 0.0, [1.0, 0.0, 0.0]),
            None,
        ),
    ]);
    let csv = String::from_utf8(run(ExportFormat::Csv, &doc)).unwrap_or_default();
    let row = csv.lines().nth(1).unwrap_or_default();
    // Register three quarters likely, letter one quarter: register is the answer.
    assert!(row.contains(",register,0.2500,0.7500,"), "{row}");
}

/// A question no page answered leaves its cells empty rather than guessing.
#[test]
fn a_question_no_page_answered_is_left_empty() {
    let doc = decided(vec![part(
        PieceRef::page(1),
        Vec::new(),
        Some("The service did not answer"),
    )]);
    let csv = String::from_utf8(run(ExportFormat::Csv, &doc)).unwrap_or_default();
    let row = csv.lines().nth(1).unwrap_or_default();
    assert_eq!(row, r#""registre, 1932.pdf",,,,,,,,,,"#);
}
