//! A quotation the researcher adds from a passage selected in the text: found in the text, its
//! words, turn, speaker and times the text's, marked as theirs, kept in their corrections only
//! while the text holds it there, and taken out as any. An entry confirmed, one left out put
//! back, and the number each keeps.

use serde_json::json;

use super::super::cite;
use super::super::tests::{cited_answers, doc, interview, transcript};
use super::*;
use crate::AnalysisSchema;

/// Where `words` start and end in the text, in characters, `pad` characters wider on each side.
fn span(text: &str, words: &str, pad: u32) -> (u32, u32) {
    let at = text
        .find(words)
        .unwrap_or_else(|| panic!("{words} not in the text"));
    let start = text[..at].chars().count() as u32;
    (start - pad, start + words.chars().count() as u32 + pad)
}

#[test]
fn a_passage_selected_is_added_as_the_researchers_quotation_with_the_turns_speaker_and_time() {
    let built = transcript();
    let (schema, model) = cited_answers();
    // The selection takes the space before the sentence: it is left out.
    let (start, end) = span(&built.text, "Au début, on ne savait pas.", 1);
    let add = CitedEdit::AddQuotation {
        entry: 1,
        start,
        end,
    };
    let mut added = edit_in(&schema.fields, &model, "themes", &add, Some(doc(&built)))
        .unwrap_or_else(|e| panic!("{e}"));
    let entry = &added[1]
        .value
        .cited()
        .unwrap_or_else(|| panic!("cited"))
        .entries[1];
    let mine = entry
        .evidence
        .last()
        .unwrap_or_else(|| panic!("no quotation"));
    assert_eq!(mine.quote, "Au début, on ne savait pas.");
    assert_eq!(mine.anchor.start, start + 1);
    assert_eq!((mine.turn, mine.speaker.as_deref()), (2, Some("Awa")));
    assert_eq!(mine.start_ms, Some(9_000));
    assert!(mine.added);
    assert_eq!(entry.evidence.len(), 2);
    // Added twice, it is there once.
    let again = edit_in(&schema.fields, &added, "themes", &add, Some(doc(&built)))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(again, added);

    // Kept while the text holds it there; never without the text, nor changed.
    assert_eq!(
        keeps_evidence_in(
            &schema.fields,
            &model,
            &mut added.clone(),
            Some(doc(&built))
        ),
        Ok(())
    );
    assert_eq!(
        keeps_evidence(&schema.fields, &model, &mut added.clone()),
        Err(CitedError::Invented("Themes".into()))
    );
    if let FieldValue::Cited(value) = &mut added[1].value
        && let Some(e) = value.entries[1].evidence.last_mut()
    {
        e.quote = "Au début, nous savions tout.".into();
    }
    assert_eq!(
        keeps_evidence_in(
            &schema.fields,
            &model,
            &mut added.clone(),
            Some(doc(&built))
        ),
        Err(CitedError::Invented("Themes".into()))
    );

    // Taken out as any quotation.
    let removed = edit_in(
        &schema.fields,
        &again,
        "themes",
        &CitedEdit::RemoveQuotation {
            entry: 1,
            quotation: 1,
        },
        Some(doc(&built)),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(removed, model);
}

#[test]
fn a_passage_spanning_two_turns_is_added_and_too_many_turns_or_spaces_are_refused() {
    let built = transcript();
    let (schema, model) = cited_answers();
    let (start, _) = span(&built.text, "on ne savait pas.", 0);
    let (_, end) = span(&built.text, "Et ensuite", 0);
    let across = CitedEdit::AddQuotation {
        entry: 0,
        start,
        end,
    };
    let added = edit_in(&schema.fields, &model, "themes", &across, Some(doc(&built)))
        .unwrap_or_else(|e| panic!("{e}"));
    let ev = added[1]
        .value
        .cited()
        .unwrap_or_else(|| panic!("cited"))
        .entries[0]
        .evidence
        .last()
        .unwrap_or_else(|| panic!("multi-turn quote"));
    assert_eq!(ev.turn, 2);
    assert_eq!(ev.end_turn, Some(3));
    assert_eq!(ev.speakers, ["Awa", "Interviewer"]);
    assert!(ev.added);
    // Without the text, adding fails.
    assert_eq!(
        edit_in(&schema.fields, &model, "themes", &across, None),
        Err(CitedError::NotInTurn)
    );
    // Spaces alone are no passage.
    let (blank, _) = span(&built.text, "Et ensuite", 1);
    let spaces = CitedEdit::AddQuotation {
        entry: 0,
        start: blank,
        end: blank + 1,
    };
    assert_eq!(
        edit_in(&schema.fields, &model, "themes", &spaces, Some(doc(&built))).map(|_| ()),
        Err(CitedError::NotInTurn)
    );
}

#[test]
fn a_researcher_can_add_a_new_entry_with_or_without_an_initial_quotation() {
    let built = transcript();
    let (schema, model) = cited_answers();
    let (start, end) = span(&built.text, "Et ensuite ?", 0);
    let mut answers = std::collections::BTreeMap::new();
    answers.insert("name".into(), "Relance".into());
    answers.insert("description".into(), "Question courte.".into());
    let add = CitedEdit::AddEntry {
        answers,
        start: Some(start),
        end: Some(end),
    };
    let mut updated = edit_in(&schema.fields, &model, "themes", &add, Some(doc(&built)))
        .unwrap_or_else(|e| panic!("{e}"));
    let cited = updated[1].value.cited().unwrap_or_else(|| panic!("cited"));
    assert_eq!(cited.entries.len(), 3);
    let entry = &cited.entries[2];
    assert!(entry.added);
    assert_eq!(entry.answers[0].value, FieldValue::Text("Relance".into()));
    assert_eq!(entry.evidence.len(), 1);
    assert!(entry.evidence[0].added);
    assert_eq!(
        keeps_evidence_in(&schema.fields, &model, &mut updated, Some(doc(&built))),
        Ok(())
    );
}

/// The interview's themes, the third with words the interview does not say and the fourth with
/// none at all.
fn with_left_out() -> (AnalysisSchema, Vec<FieldAnswer>) {
    let built = transcript();
    let mut schema = interview();
    if let FieldKind::Cited { max, .. } = &mut schema.fields[1].kind {
        *max = None;
    }
    let mut answers = schema
        .read_answer(&json!({
            "summary": "s",
            "themes": [
                {"name": "Devise", "description": "d",
                 "quotes": [{"turn": 4, "words": "on ne savait pas"},
                            {"turn": 4, "words": "on savait tout"}]},
                {"name": "Exil", "description": "d",
                 "quotes": [{"turn": 2, "words": "Je suis partie en 1994"}]},
                {"name": "Débuts", "description": "d",
                 "quotes": [{"turn": 2, "words": "J’ai commencé en 1998"}]},
                {"name": "Famille", "description": "d", "quotes": []},
            ],
            "keywords": [],
            "quotations": [],
        }))
        .unwrap_or_else(|e| panic!("{e}"));
    cite(&schema.fields, &mut answers, doc(&built));
    (schema, answers)
}

fn themes(answers: &[FieldAnswer]) -> &CitedValue {
    answers[1].value.cited().unwrap_or_else(|| panic!("cited"))
}

fn names(value: &CitedValue) -> Vec<(u32, String)> {
    value
        .entries
        .iter()
        .map(|e| (e.id, e.answers[0].value.joined()))
        .collect()
}

fn changed(
    schema: &AnalysisSchema,
    answers: &[FieldAnswer],
    change: &CitedEdit,
) -> Vec<FieldAnswer> {
    edit(&schema.fields, answers, "themes", change).unwrap_or_else(|e| panic!("{change:?}: {e}"))
}

#[test]
fn an_entry_is_confirmed_by_the_researcher_until_what_it_says_or_shows_changes() {
    let built = transcript();
    let (schema, model) = with_left_out();
    let confirm = |entry, confirmed| CitedEdit::Confirm { entry, confirmed };
    let confirmed = changed(&schema, &model, &confirm(0, true));
    assert!(themes(&confirmed).entries[0].is_confirmed());
    assert!(!themes(&confirmed).entries[1].is_confirmed());
    assert_eq!(
        keeps_evidence(&schema.fields, &model, &mut confirmed.clone()),
        Ok(())
    );
    // Said again, no longer; and taken off by any change to its words or its passages.
    let (start, end) = span(&built.text, "Au début, on ne savait pas.", 0);
    for change in [
        confirm(0, false),
        CitedEdit::Answer {
            entry: 0,
            key: "description".into(),
            value: "Une devise reprise".into(),
        },
        CitedEdit::AddQuotation {
            entry: 0,
            start,
            end,
        },
        CitedEdit::RemoveQuotation {
            entry: 0,
            quotation: 0,
        },
    ] {
        let after = edit_in(
            &schema.fields,
            &confirmed,
            "themes",
            &change,
            Some(doc(&built)),
        )
        .unwrap_or_else(|e| panic!("{change:?}: {e}"));
        assert!(!themes(&after).entries[0].confirmed, "{change:?}");
    }
    // Nothing to confirm in an entry whose last quotation is gone, nor kept as confirmed.
    let bare = changed(
        &schema,
        &model,
        &CitedEdit::RemoveQuotation {
            entry: 0,
            quotation: 0,
        },
    );
    let refused = edit(&schema.fields, &bare, "themes", &confirm(0, true));
    assert_eq!(refused, Err(CitedError::NothingToConfirm));
    let mut claimed = bare;
    if let FieldValue::Cited(value) = &mut claimed[1].value {
        value.entries[0].confirmed = true;
    }
    assert_eq!(keeps_evidence(&schema.fields, &model, &mut claimed), Ok(()));
    assert!(!themes(&claimed).entries[0].confirmed);
}

#[test]
fn an_answer_left_out_is_put_back_where_it_stood_with_no_quotation_until_given_one() {
    let built = transcript();
    let (schema, model) = with_left_out();
    let theirs = themes(&model);
    assert_eq!(names(theirs), [(1, "Devise".into()), (3, "Débuts".into())]);
    assert_eq!((theirs.dropped, theirs.numbered), (2, 4));

    let mut back = changed(&schema, &model, &CitedEdit::PutBack { left_out: 0 });
    let value = themes(&back);
    assert_eq!(
        names(value),
        [
            (1, "Devise".into()),
            (2, "Exil".into()),
            (3, "Débuts".into())
        ]
    );
    let entry = &value.entries[1];
    assert!(entry.evidence.is_empty() && !entry.added && !entry.is_confirmed());
    assert_eq!(entry.rejected, ["Je suis partie en 1994"]);
    assert_eq!((value.dropped, value.unsupported.len()), (1, 1));
    assert_eq!(keeps_evidence(&schema.fields, &model, &mut back), Ok(()));
    assert_eq!((themes(&back).dropped, themes(&back).left_out), (1, 2));

    // Its passage given by the researcher, and confirmed.
    let (start, end) = span(&built.text, "Au début, on ne savait pas.", 0);
    let shown = edit_in(
        &schema.fields,
        &back,
        "themes",
        &CitedEdit::AddQuotation {
            entry: 1,
            start,
            end,
        },
        Some(doc(&built)),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let confirmed = changed(
        &schema,
        &shown,
        &CitedEdit::Confirm {
            entry: 1,
            confirmed: true,
        },
    );
    assert!(themes(&confirmed).entries[1].is_confirmed());
    // No other left out there.
    assert_eq!(
        edit(
            &schema.fields,
            &back,
            "themes",
            &CitedEdit::PutBack { left_out: 1 }
        ),
        Err(CitedError::NoEntry(1))
    );

    // What was left out is the model's to say: neither invented, nor its words changed.
    let mut invented = back;
    if let FieldValue::Cited(value) = &mut invented[1].value {
        value.unsupported[0].rejected = vec!["Ma famille est restée".into()];
        value.entries[1].rejected = vec!["Je suis partie".into()];
        value.dropped = 0;
    }
    assert_eq!(
        keeps_evidence(&schema.fields, &model, &mut invented),
        Ok(())
    );
    let kept = themes(&invented);
    assert!(kept.unsupported.is_empty());
    assert_eq!(kept.entries[1].rejected, ["Je suis partie en 1994"]);
}

#[test]
fn an_entrys_number_is_its_own_whatever_is_removed_or_added() {
    let (schema, model) = with_left_out();
    let added = |answers: &[FieldAnswer], name: &str| {
        changed(
            &schema,
            answers,
            &CitedEdit::AddEntry {
                answers: [("name".to_string(), name.to_string())].into(),
                start: None,
                end: None,
            },
        )
    };
    let one = added(&model, "Le port");
    assert_eq!(names(themes(&one)).last(), Some(&(5, "Le port".into())));
    // Taken out, its number is not given again.
    let without = changed(&schema, &one, &CitedEdit::RemoveEntry { entry: 2 });
    let mut two = added(&without, "La mer");
    assert_eq!(
        names(themes(&two)),
        [
            (1, "Devise".into()),
            (3, "Débuts".into()),
            (6, "La mer".into())
        ]
    );
    assert_eq!(keeps_evidence(&schema.fields, &model, &mut two), Ok(()));
    assert_eq!(themes(&two).numbered, 6);

    // An answer kept before entries had numbers: numbered in their order at the first change.
    let mut before = model;
    if let FieldValue::Cited(value) = &mut before[1].value {
        value.numbered = 0;
        value.unsupported.clear();
        value.entries.iter_mut().for_each(|e| e.id = 0);
    }
    let read = added(&before, "Le port");
    assert_eq!(
        names(themes(&read)),
        [
            (1, "Devise".into()),
            (2, "Débuts".into()),
            (3, "Le port".into())
        ]
    );
}
