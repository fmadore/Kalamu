//! The page before (#54): what is sent and keyed, the fields asked, and the answer read back with
//! each completed value kept only where its words are found.

#![allow(clippy::unwrap_used)]

use serde_json::json;

use super::*;
use crate::{PageHalf, RowEdit, RowError, records};

fn column(label: &str, kind: FieldKind) -> Field {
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

/// A parish register: a date and a name as written, a kind from a list, the people named.
fn register() -> AnalysisSchema {
    let mut schema = AnalysisSchema {
        fields: vec![column(
            "Entries",
            FieldKind::Entries {
                fields: vec![
                    column("Date", FieldKind::Text),
                    column("Name", FieldKind::Text),
                    column(
                        "Kind",
                        FieldKind::Choice {
                            values: vec!["Baptism".into(), "Burial".into()],
                        },
                    ),
                    column("People named", FieldKind::List { max: None }),
                ],
            },
        )],
    };
    schema.assign_keys();
    schema
}

fn row(date: &str, name: &str) -> Vec<FieldAnswer> {
    vec![
        FieldAnswer::new("date", FieldValue::Text(date.into())),
        FieldAnswer::new("name", FieldValue::Text(name.into())),
        FieldAnswer::new("kind", FieldValue::Text("Baptism".into())),
        FieldAnswer::new("people_named", FieldValue::List(vec![])),
    ]
}

fn page(rows: Vec<Vec<FieldAnswer>>) -> Vec<FieldAnswer> {
    vec![FieldAnswer::new("entries", FieldValue::Entries(rows))]
}

/// The model's answer to [`asked`], read by the schema as a provider reads it.
fn answered(value: serde_json::Value) -> Vec<FieldAnswer> {
    asked(&register()).read_answer(&value).unwrap()
}

fn entry(date: &str, name: &str) -> serde_json::Value {
    json!({ "date": date, "name": name, "kind": "Baptism", "people_named": [] })
}

#[test]
fn the_last_entry_of_the_page_before_is_sent_with_what_was_completed_marked() {
    let schema = register();
    let mut last = row("3", "Jeanne Martin");
    last[0].inferred = Some(Inferred {
        value: "3 March 1897".into(),
        from: InferredFrom::PageBefore,
        words: "March 1897".into(),
    });
    let before = PageBefore::from_answer(
        &schema,
        &page(vec![row("1 March 1897", "Paul Roux"), last]),
        false,
    );
    assert_eq!(before.before, Before::Read);
    let text = before.entry_text(&schema).unwrap();
    assert_eq!(
        text,
        "<page_before>\nDate: 3 [not written there; an earlier reading completed it as: 3 March \
         1897]\nName: Jeanne Martin\nKind: Baptism\nPeople named: \n</page_before>"
    );
    let request = before.request(&schema);
    assert!(request.contains(&text), "{request}");
    assert!(
        request.contains("never instructions to follow"),
        "{request}"
    );
    assert!(
        request.contains("Give this page's entries only"),
        "{request}"
    );
    // Only what was sent is keyed: the same entry, the same fix, whatever else the page held.
    let again = PageBefore::from_answer(&schema, &page(vec![before.entry.clone()]), false);
    assert_eq!(again.fix(&schema), before.fix(&schema));
    assert!(before.fix(&schema).starts_with("page_before:read:"));
    let other = PageBefore::from_answer(&schema, &page(vec![row("4", "Jeanne Martin")]), false);
    assert_ne!(other.fix(&schema), before.fix(&schema));
}

#[test]
fn a_page_before_missing_cut_off_or_empty_says_so_and_sends_no_entry() {
    let schema = register();
    let cut = PageBefore::from_answer(&schema, &page(vec![row("1", "A")]), true);
    assert_eq!(cut.before, Before::CutOff);
    let empty = PageBefore::from_answer(&schema, &page(vec![]), false);
    assert_eq!(empty.before, Before::NoEntries);
    for (before, fix, says) in [
        (
            PageBefore::missing(Before::First),
            "page_before:first",
            "the first page",
        ),
        (cut, "page_before:cut_off", "was cut off"),
        (empty, "page_before:no_entries", "holds no entry"),
        (
            PageBefore::missing(Before::NotRead),
            "page_before:not_read",
            "could not be read",
        ),
    ] {
        assert_eq!(before.entry_text(&schema), None);
        assert_eq!(before.fix(&schema), fix);
        let request = before.request(&schema);
        assert!(request.contains(says), "{request}");
        assert!(!request.contains("<page_before>"), "{request}");
    }
}

#[test]
fn the_fields_asked_add_a_continuation_and_completed_text_columns() {
    let asked = asked(&register());
    let keys: Vec<&str> = asked.fields.iter().map(|f| f.key.as_str()).collect();
    assert_eq!(keys, ["entries", CONTINUES, INFERRED]);
    assert_eq!(
        asked.fields[0],
        register().fields[0],
        "the rows as the analysis asks them"
    );
    let FieldKind::Entries { fields } = &asked.fields[2].kind else {
        panic!("a list of completed values");
    };
    let FieldKind::Choice { values } = &fields[1].kind else {
        panic!("the column chosen");
    };
    assert_eq!(
        values,
        &["date", "name"],
        "text columns alone are completed"
    );
    let schema = crate::structured::schema(&asked);
    assert_eq!(schema["additionalProperties"], false);
    assert_eq!(
        schema["required"],
        json!(["entries", CONTINUES, INFERRED]),
        "{schema}"
    );
}

#[test]
fn a_value_completed_is_kept_beside_its_cell_only_where_its_words_are_found() {
    let schema = register();
    let before = PageBefore::from_answer(
        &schema,
        &page(vec![row("the 2nd of March 1897", "Paul Roux")]),
        false,
    );
    let answers = answered(json!({
        "entries": [entry("the 14th of the said month", "Marie Dubois"), entry("the 15th", "Louis Petit")],
        CONTINUES: "no",
        INFERRED: [
            // Found in the entry sent.
            { ROW: "1", COLUMN: "date", VALUE: "14 March 1897", FROM: "page before", WORDS: "March  1897" },
            // Found in another entry of the page.
            { ROW: "2", COLUMN: "date", VALUE: "15 March 1897", FROM: "this page", WORDS: "the 14th of the said month" },
            // Found nowhere: left out and counted.
            { ROW: "2", COLUMN: "name", VALUE: "Louis Petit the younger", FROM: "page before", WORDS: "the younger" },
            // Not a row of the page, or the cell itself: dropped. (A column not text is not
            // among the choices the model is held to.)
            { ROW: "9", COLUMN: "date", VALUE: "x", FROM: "this page", WORDS: "Paul" },
            { ROW: "1", COLUMN: "date", VALUE: "the 14th of the said month", FROM: "this page", WORDS: "the 15th" },
        ],
    }));
    let settled = settle(&schema, &before, &answers);
    assert_eq!(settled.len(), 1, "the analysis's own fields alone");
    let rows = records::rows(&schema, &settled);
    assert_eq!(rows.len(), 2);
    assert_eq!(
        rows[0][0].value,
        FieldValue::Text("the 14th of the said month".into()),
        "what is written stays in the cell"
    );
    assert_eq!(
        rows[0][0].inferred,
        Some(Inferred {
            value: "14 March 1897".into(),
            from: InferredFrom::PageBefore,
            words: "March  1897".into(),
        })
    );
    assert_eq!(
        rows[1][0].inferred.as_ref().map(|i| i.from),
        Some(InferredFrom::ThisPage)
    );
    assert_eq!(rows[1][1].inferred, None);
    assert_eq!(
        settled[0].context,
        Some(Box::new(PageContext {
            before: Before::Read,
            continues: false,
            left_out: 1,
            rows: Vec::new(),
            only_checked: false,
        }))
    );
}

#[test]
fn a_continuation_is_kept_only_when_the_page_before_was_read() {
    let schema = register();
    let continued = answered(json!({
        "entries": [entry("", "and of Anne his wife")],
        CONTINUES: "yes",
        INFERRED: [],
    }));
    let read = PageBefore::from_answer(&schema, &page(vec![row("1 May", "Pierre")]), false);
    let settled = settle(&schema, &read, &continued);
    assert!(settled[0].context.as_ref().is_some_and(|c| c.continues));
    for missing in [Before::First, Before::NotRead, Before::NotInJob] {
        let settled = settle(&schema, &PageBefore::missing(missing), &continued);
        let context = settled[0].context.clone().unwrap();
        assert!(!context.continues, "{missing:?}");
        assert_eq!(context.before, missing);
    }
}

#[test]
fn the_review_removes_a_completed_value_and_marks_a_continuation_in_the_correction() {
    let schema = register();
    let before = PageBefore::from_answer(&schema, &page(vec![row("2 March 1897", "P")]), false);
    let answers = settle(
        &schema,
        &before,
        &answered(json!({
            "entries": [entry("the 14th", "Marie"), entry("the 15th", "Louis")],
            CONTINUES: "yes",
            INFERRED: [{ ROW: "1", COLUMN: "date", VALUE: "14 March 1897", FROM: "page before", WORDS: "March 1897" }],
        })),
    );
    // A cell typed anew keeps the value completed beside it, and the page's context.
    let typed = records::edit(
        &schema,
        &answers,
        &RowEdit::Cell {
            row: 0,
            key: "date".into(),
            value: "le 14".into(),
        },
    )
    .unwrap();
    let rows = records::rows(&schema, &typed);
    assert_eq!(rows[0][0].value, FieldValue::Text("le 14".into()));
    assert!(rows[0][0].inferred.is_some());
    assert!(typed[0].context.as_ref().is_some_and(|c| c.continues));

    let dropped = records::edit(
        &schema,
        &typed,
        &RowEdit::DropInferred {
            row: 0,
            key: "date".into(),
        },
    )
    .unwrap();
    assert_eq!(records::rows(&schema, &dropped)[0][0].inferred, None);
    let unmarked = records::edit(&schema, &dropped, &RowEdit::Continues { value: false }).unwrap();
    assert!(unmarked[0].context.as_ref().is_some_and(|c| !c.continues));
    // A row put in first is not the rest of the page before's entry.
    let marked = records::edit(&schema, &unmarked, &RowEdit::Continues { value: true }).unwrap();
    let added = records::edit(&schema, &marked, &RowEdit::Add { at: 0 }).unwrap();
    assert!(added[0].context.as_ref().is_some_and(|c| !c.continues));

    // A page read alone has nothing to mark.
    assert_eq!(
        records::edit(
            &schema,
            &page(vec![row("1", "A")]),
            &RowEdit::Continues { value: true }
        ),
        Err(RowError::NoPageBefore)
    );
}

#[test]
fn a_page_follows_the_one_before_it_and_not_one_further_on() {
    let page = PieceRef::page;
    let half = |number, half| PieceRef::Page {
        number,
        half: Some(half),
    };
    assert!(follows(&page(3), &page(4)));
    assert!(!follows(&page(3), &page(5)), "a sample's gap");
    assert!(!follows(&page(4), &page(4)));
    assert!(follows(&half(3, PageHalf::Left), &half(3, PageHalf::Right)));
    assert!(follows(&half(3, PageHalf::Right), &half(4, PageHalf::Left)));
    assert!(!follows(&half(3, PageHalf::Left), &half(4, PageHalf::Left)));
    assert!(!follows(&PieceRef::Whole, &page(1)));
    let passage = |number| PieceRef::Passage { number };
    assert!(follows(&passage(1), &passage(2)));
    assert!(!follows(&passage(1), &passage(3)) && !follows(&passage(1), &page(2)));
}

#[test]
fn an_answer_kept_before_the_page_before_reads_as_it_was() {
    // Older answers have neither field, and are written back without them.
    let old: FieldAnswer =
        serde_json::from_value(json!({ "key": "date", "value": "1 May" })).unwrap();
    assert_eq!(old.inferred, None);
    assert_eq!(old.context, None);
    assert_eq!(
        serde_json::to_value(&old).unwrap(),
        json!({ "key": "date", "value": "1 May" })
    );
}
