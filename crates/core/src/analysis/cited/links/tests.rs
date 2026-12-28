use serde_json::json;

use super::super::tests::{doc, transcript};
use super::*;
use crate::analysis::cited::{CitedEdit, cite, edit};
use crate::{AnalysisSchema, FieldValue};

const TEXT: &str = "0a1b";
const READING: &str = "google gemini-3.8-flash 2026-12-28T09:00:00Z";

fn schema() -> AnalysisSchema {
    let field = |label: &str, kind| Field {
        key: String::new(),
        label: label.into(),
        instructions: String::new(),
        kind,
        reason: false,
        no_dictionary: false,
        part: None,
    };
    let mut schema = AnalysisSchema {
        fields: vec![
            field("Type", FieldKind::Text),
            field(
                "Sources",
                FieldKind::Cited {
                    fields: vec![
                        field("Source", FieldKind::Text),
                        field("Use", FieldKind::Text),
                    ],
                    max: None,
                    answer: true,
                },
            ),
        ],
    };
    schema.assign_keys();
    schema
}

/// Three sources: one shown, one shown beside words the text does not hold, and one shown by
/// nothing.
fn model() -> Vec<FieldAnswer> {
    let built = transcript();
    let schema = schema();
    let mut answers = schema
        .read_answer(&json!({
            "type": "Interview",
            "sources": [
                { "source": "Memory", "use": "Used", "quotes": [
                    { "turn": 2, "words": "J’ai commencé en 1998" },
                    { "turn": 4, "words": "on ne savait pas" },
                ]},
                { "source": "A motto", "use": "", "quotes": [
                    { "turn": 4, "words": "on ne savait pas" },
                    { "turn": 4, "words": "on savait tout" },
                ]},
                { "source": "Letters", "use": "Used", "quotes": [] },
            ],
        }))
        .unwrap_or_else(|e| panic!("{e}"));
    cite(&schema.fields, &mut answers, doc(&built));
    answers
}

fn answers<'a>(
    schema: &'a AnalysisSchema,
    left: &'a [FieldAnswer],
    model: &'a [FieldAnswer],
) -> Answers<'a> {
    Answers {
        fields: &schema.fields,
        left,
        model,
        text_sha256: TEXT,
        reading: READING,
        reviewed: false,
        changed: &[],
    }
}

fn changed(schema: &AnalysisSchema, left: &[FieldAnswer], change: CitedEdit) -> Vec<FieldAnswer> {
    edit(&schema.fields, left, "sources", &change).unwrap_or_else(|e| panic!("{e}"))
}

/// What each answer is called, whose it is, how far it is vouched for, how many passages it has
/// and what it lacks.
fn told(answers: &[Answer<'_>]) -> Vec<(String, &'static str, &'static str, usize, &'static str)> {
    answers
        .iter()
        .map(|a| {
            (
                a.answers[0].value.joined(),
                a.by.as_str(),
                a.vouched.as_str(),
                a.passages.len(),
                a.problem.map_or("", |p| p.as_str()),
            )
        })
        .collect()
}

#[test]
fn each_answer_has_its_passages_and_says_what_it_lacks() {
    let (schema, model) = (schema(), model());
    let all = answers(&schema, &model, &model).all();
    assert_eq!(
        told(&all),
        [
            ("Memory".into(), "model", "not_reviewed", 2, ""),
            (
                "A motto".into(),
                "model",
                "not_reviewed",
                1,
                "some_not_in_text"
            ),
            ("Letters".into(), "model", "not_reviewed", 0, "no_passage"),
        ]
    );
    assert_eq!(all[1].rejected, ["on savait tout"]);
    // A passage two answers share is one; answers are not.
    assert_eq!(all[0].passages[1].id, all[1].passages[0].id);
    assert_ne!(all[0].passages[0].id, all[0].passages[1].id);
    let ids: std::collections::BTreeSet<&str> = all.iter().map(|a| a.id.as_str()).collect();
    assert_eq!(ids.len(), 3);
    assert!(all.iter().all(|a| a.id.len() == ID));
    // Its fields by their names, those left empty not said.
    assert_eq!(
        said(all[0].own, all[0].answers),
        "Source: Memory · Use: Used"
    );
    assert_eq!(said(all[1].own, all[1].answers), "Source: A motto");
}

#[test]
fn an_answer_keeps_its_identifier_whatever_is_corrected_and_says_what_the_model_had_given() {
    let (schema, model) = (schema(), model());
    let before = answers(&schema, &model, &model).all();
    let mut left = changed(
        &schema,
        &model,
        CitedEdit::Answer {
            entry: 1,
            key: "source".into(),
            value: "A phrase of the port".into(),
        },
    );
    left = changed(&schema, &left, CitedEdit::RemoveEntry { entry: 0 });
    left = changed(&schema, &left, CitedEdit::PutBack { left_out: 0 });
    left = changed(
        &schema,
        &left,
        CitedEdit::AddEntry {
            answers: [("source".to_string(), "Photographs".to_string())].into(),
            start: None,
            end: None,
        },
    );
    left = changed(
        &schema,
        &left,
        CitedEdit::Confirm {
            entry: 0,
            confirmed: true,
        },
    );
    let mut read = answers(&schema, &left, &model);
    read.reviewed = true;
    let after = read.all();
    assert_eq!(
        told(&after),
        [
            (
                "A phrase of the port".into(),
                "corrected",
                "confirmed",
                1,
                "some_not_in_text"
            ),
            ("Letters".into(), "model", "reviewed", 0, "none_left"),
            (
                "Photographs".into(),
                "researcher",
                "reviewed",
                0,
                "none_left"
            ),
        ]
    );
    assert_eq!(after[0].id, before[1].id);
    assert_eq!(after[1].id, before[2].id);
    let AnswerBy::Corrected(Some(theirs)) = after[0].by else {
        panic!("{:?}", after[0].by)
    };
    assert_eq!(theirs[0].value.joined(), "A motto");
    // Another reading of the same text gives other answers, and the same passages.
    read.reading = "openai gpt-6.2 2026-12-28T10:00:00Z";
    let other = read.all();
    assert_ne!(other[0].id, after[0].id);
    assert_eq!(other[0].passages, after[0].passages);
}

#[test]
fn a_passage_whose_text_has_changed_since_says_so() {
    let (schema, model) = (schema(), model());
    let memory = model[1]
        .value
        .cited()
        .map(|v| v.entries[0].evidence[0].anchor.clone());
    let moved: Vec<Anchor> = memory.into_iter().collect();
    let mut read = answers(&schema, &model, &model);
    read.changed = &moved;
    let all = read.all();
    let changed: Vec<bool> = all
        .iter()
        .flat_map(|a| a.passages.iter().map(|p| p.changed))
        .collect();
    assert_eq!(changed, [true, false, false]);
}

/// An answer kept before entries were numbered, corrected before too: told by what it says, or
/// by a passage it still holds.
#[test]
fn an_answer_kept_before_entries_had_numbers_is_told_by_what_it_says_or_shows() {
    let (schema, mut model) = (schema(), model());
    if let FieldValue::Cited(value) = &mut model[1].value {
        value.numbered = 0;
        value.unsupported.clear();
        value.entries.iter_mut().for_each(|e| e.id = 0);
    }
    let before = answers(&schema, &model, &model).all();
    let mut left = model.clone();
    if let FieldValue::Cited(value) = &mut left[1].value {
        let mut own = value.entries[1].clone();
        value.entries[1].answers[0].value = FieldValue::Text("A phrase".into());
        own.answers[0].value = FieldValue::Text("Photographs".into());
        own.evidence.clear();
        own.added = true;
        value.entries.push(own);
    }
    let after = answers(&schema, &left, &model).all();
    assert_eq!(after[0].id, before[0].id);
    assert_eq!(after[0].by, AnswerBy::Model);
    assert_eq!(after[1].id, before[1].id);
    assert!(matches!(after[1].by, AnswerBy::Corrected(Some(_))));
    assert_eq!(after[2].by, AnswerBy::Researcher);
    // Numbered since, by a change made in this version: the same identifiers.
    let numbered = changed(&schema, &left, CitedEdit::RemoveEntry { entry: 0 });
    let since = answers(&schema, &numbered, &model).all();
    assert_eq!(since[0].id, before[1].id);
}
