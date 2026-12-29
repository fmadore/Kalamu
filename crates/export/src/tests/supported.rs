//! A publication's findings, each with the passages that show it (`FieldKind::Cited` asked as
//! answers, #670): the memo that says the answer before its passages, one row per answer and
//! passage, and the exceptions, which leave nothing asked out of both tables. The fixture is an
//! article read from four scanned pages, one of which could not be read: a finding confirmed by
//! the researcher, one whose attribution they corrected, one that quotes words the text does not
//! hold beside words it does, one no passage shows, and one they wrote themselves; its page 3 was
//! corrected after the analysis.

use kalamu_core::analysis::cited::{self, CitedEdit, CitedText};
use kalamu_core::provenance::{ProvenanceDerived, ProvenanceDocument};
use kalamu_core::snapshot::{PartText, TimedPart, build_with_turns};
use kalamu_core::{Anchor, DocumentId, JobId, PieceRef, ProjectId, SourceFile};

use super::cited::{files, rows};
use super::*;

const DOUBLED: &str = "Les mosquées ont doublé en dix ans dans la banlieue de Dakar.";
const COMMITTEE: &str = "Le comité de quartier décide de l’imam, et non la confrérie.";
const REPORTED: &str = "Sylla (2015) l’avait observé à Thiès avant nous.";

fn field(label: &str, kind: FieldKind) -> Field {
    Field {
        key: String::new(),
        label: label.into(),
        instructions: String::new(),
        kind,
        reason: false,
        no_dictionary: false,
        part: None,
    }
}

fn schema() -> AnalysisSchema {
    let mut schema = AnalysisSchema {
        fields: vec![
            field("Type", FieldKind::Text),
            field(
                "Findings",
                FieldKind::Cited {
                    fields: vec![
                        field("Finding", FieldKind::Text),
                        field(
                            "Whose",
                            FieldKind::Choice {
                                values: vec![
                                    "The authors' own".into(),
                                    "Reported from others".into(),
                                ],
                            },
                        ),
                        field("Reported from", FieldKind::Text),
                    ],
                    max: Some(8),
                    answer: true,
                },
            ),
        ],
    };
    schema.assign_keys();
    schema
}

/// A change made to the findings, on the answers as they were left.
fn changed(
    schema: &AnalysisSchema,
    answers: &[FieldAnswer],
    change: &CitedEdit,
    text: CitedText<'_>,
) -> Vec<FieldAnswer> {
    cited::edit_in(&schema.fields, answers, "findings", change, Some(text))
        .unwrap_or_else(|e| panic!("{e}"))
}

fn article() -> ExportDocument {
    let schema = schema();
    let pages = [1, 3, 4].map(PieceRef::page);
    let texts = [DOUBLED, COMMITTEE, REPORTED];
    let read: Vec<_> = pages
        .iter()
        .zip(texts)
        .map(|(piece, text)| TimedPart {
            text: PartText {
                piece,
                text,
                reviewed: true,
                corrected: false,
                failed: false,
            },
            segments: &[],
        })
        .collect();
    let built = build_with_turns(Task::TextExtraction, &read);
    let text = CitedText {
        text: &built.text,
        parts: &built.parts,
        turns: &built.turns,
    };
    let finding = |finding: &str, quotes: serde_json::Value| {
        serde_json::json!({
            "finding": finding, "whose": "The authors' own", "reported_from": "",
            "quotes": quotes,
        })
    };
    let mut model = schema
        .read_answer(&serde_json::json!({
            "type": "Article",
            "findings": [
                finding("Les mosquées ont doublé en dix ans.",
                    serde_json::json!([{"turn": 1, "words": DOUBLED}])),
                finding("Le comité de quartier choisit l’imam.",
                    serde_json::json!([{"turn": 2, "words": COMMITTEE},
                                       {"turn": 2, "words": "les femmes n’y siègent pas"}])),
                finding("Le même essor s’observe à Thiès.",
                    serde_json::json!([{"turn": 3, "words": REPORTED}])),
                finding("Les fidèles financent les travaux.",
                    serde_json::json!([{"turn": 1, "words": "les fidèles paient tout"}])),
                finding("=Les imams sont formés à l’étranger.", serde_json::json!([])),
            ],
        }))
        .unwrap_or_else(|e| panic!("{e}"));
    cited::cite(&schema.fields, &mut model, text);

    // The first confirmed; the third put down to its author; and one of the researcher's own.
    let says = |key: &str, value: &str| CitedEdit::Answer {
        entry: 2,
        key: key.into(),
        value: value.into(),
    };
    let left = [
        CitedEdit::Confirm {
            entry: 0,
            confirmed: true,
        },
        says("whose", "Reported from others"),
        says("reported_from", "Sylla 2015"),
        CitedEdit::AddEntry {
            answers: [("finding".into(), "L’essor vient du quartier.".into())].into(),
            start: None,
            end: None,
        },
    ]
    .iter()
    .fold(model.clone(), |answers, change| {
        changed(&schema, &answers, change, text)
    });

    let mut source = source("ba-2019.txt", InputKind::Text);
    source.sha256 = kalamu_core::fingerprint::sha256_hex(built.text.as_bytes());
    let original = SourceFile {
        path: r"C:\biblio\ba-2019.pdf".into(),
        ..source.clone()
    };
    let mut doc = document(
        Task::Analysis,
        source,
        vec![ExportPart {
            decisions: Vec::new(),
            piece: PieceRef::Whole,
            text: schema.render(&left),
            segments: vec![],
            corrected: true,
            reviewed: false,
            rows_corrected: Vec::new(),
            fields: left,
            regions: vec![],
            failed: None,
            drawn_dpi: None,
            read_at: Some(Timestamp(1_796_300_000_000)),
            corrected_at: None,
            researcher: Default::default(),
        }],
    );
    doc.setup.prompt.preset_id = Some("analysis.literature_evidence".into());
    doc.setup.prompt.preset_name = "Evidence for a literature review".into();
    doc.setup.prompt.schema = Some(schema.clone());
    doc.provenance.prompt.schema = Some(schema);
    doc.provenance.corrected = vec![1];
    doc.provenance.source.derived_from = Some(ProvenanceDerived {
        snapshot_id: "5f0c7a2e-0000-4000-8000-000000000003".into(),
        job_id: JobId(uuid_nil()),
        setup_id: SetupId(uuid_nil()),
        source_id: SourceId(uuid_nil()),
        task: Task::TextExtraction,
        original_path: Some(original.path),
        frozen_at: Timestamp(0),
        pieces: 3,
        reviewed: 3,
        corrected: 0,
        missing: vec![2],
        unit: None,
    });
    doc.provenance.documents = vec![ProvenanceDocument {
        project_id: ProjectId(uuid_nil()),
        project_name: Some("Banlieues".into()),
        document_id: DocumentId(uuid_nil()),
        title: Some("Les comités de mosquée".into()),
        kept_here: None,
        citation_key: Some("ba2019".into()),
        description: Default::default(),
    }];
    doc.cited.model = model;
    doc.cited.changed = vec![Anchor {
        part: 1,
        ..built_anchor(&doc)
    }];
    doc
}

/// Where the second finding's passage stands, on page 3.
fn built_anchor(doc: &ExportDocument) -> Anchor {
    let findings = doc.parts[0].fields.iter().find(|a| a.key == "findings");
    let value = findings.and_then(|a| a.value.cited());
    value.map_or_else(Anchor::default, |v| v.entries[1].evidence[0].anchor.clone())
}

#[test]
fn a_publications_answers_match_golden_files() {
    let doc = article();
    check("literature-evidence.md", &run(ExportFormat::Markdown, &doc));
    check("literature-evidence.txt", &run(ExportFormat::Txt, &doc));
    check("literature-evidence.json", &run(ExportFormat::Json, &doc));
    for file in files(ExportFormat::Csv, &doc) {
        check(&format!("literature-evidence.{}", file.suffix), &file.bytes);
        assert!(!file.only_over, "each says something: {}", file.suffix);
    }
}

#[test]
fn every_answer_is_in_one_table_or_the_other_and_what_was_not_read_is_said() {
    let doc = article();
    let written = files(ExportFormat::Csv, &doc);
    let (passages, exceptions) = (rows(&written[1].bytes), rows(&written[2].bytes));
    let cells = |rows: &[std::collections::HashMap<String, String>], names: [&str; 3]| {
        rows.iter()
            .map(|row| names.map(|name| row[name].clone()))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        cells(&passages, ["entry", "review_status", "text_changed"]),
        [
            ["Les mosquées ont doublé en dix ans.", "confirmed", "false"],
            [
                "Le comité de quartier choisit l’imam.",
                "not_reviewed",
                "true"
            ],
            ["Le même essor s’observe à Thiès.", "not_reviewed", "false"],
        ]
    );
    assert_eq!(
        cells(&exceptions, ["entry", "problem", "where"]),
        [
            [
                "Le comité de quartier choisit l’imam.",
                "some_not_in_text",
                ""
            ],
            ["L’essor vient du quartier.", "none_left", ""],
            ["Les fidèles financent les travaux.", "not_in_text", ""],
            // Never read as a formula by a spreadsheet.
            ["'=Les imams sont formés à l’étranger.", "no_passage", ""],
            ["", "not_read", "piece 2 of 4"],
        ]
    );
    for row in passages.iter().chain(&exceptions) {
        assert_eq!(row["citation_key"], "ba2019");
        assert_eq!(row["text_sha256"], doc.source.sha256);
        assert_eq!(row["model"], "gemini-3.8-flash");
    }
    // The same rows in the JSON result, with nothing where a cell is empty.
    let json: serde_json::Value =
        serde_json::from_slice(&run(ExportFormat::Json, &doc)).unwrap_or_default();
    let of = |list: &str| json[list].as_array().map_or(0, Vec::len);
    assert_eq!((of("quotations"), of("exceptions")), (3, 5));
    assert_eq!(json["quotations"][1]["text_changed"], true);
    assert!(json["quotations"][0].get("model_answer").is_none());
    assert_eq!(
        json["quotations"][2]["model_answer"],
        "Whose: The authors' own · Reported from: —"
    );
}

/// With every answer shown by a passage and everything read, the exceptions hold only their
/// headings: written over an earlier table, and never beside a job that has none.
#[test]
fn exceptions_with_nothing_to_say_only_take_the_place_of_earlier_ones() {
    let mut doc = article();
    doc.provenance.source.derived_from = None;
    for answers in [&mut doc.parts[0].fields, &mut doc.cited.model] {
        for answer in answers.iter_mut() {
            if let FieldValue::Cited(value) = &mut answer.value {
                value.entries.truncate(1);
                value.unsupported.clear();
                (value.left_out, value.dropped) = (0, 0);
            }
        }
    }
    let written = files(ExportFormat::Csv, &doc);
    let only_over: Vec<_> = written
        .iter()
        .map(|f| (f.suffix.as_str(), f.only_over))
        .collect();
    assert_eq!(
        only_over,
        [
            ("csv", false),
            ("quotations.csv", false),
            ("exceptions.csv", true)
        ]
    );
    assert_eq!(rows(&written[2].bytes).len(), 0);
}
