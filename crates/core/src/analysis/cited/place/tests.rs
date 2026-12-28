//! Where a quotation is said to stand, in the texts a literature review is made of: the same
//! words on several pages, a heading repeated on each, a page badly read, and a quotation given
//! twice. Never a page the words are not on, never one passed for sure when it is not.

use serde_json::json;

use super::super::tests::{doc, transcript};
use super::*;
use crate::analysis::cited::{CitedValue, cite};
use crate::snapshot::{Built, PartText, TimedPart, build_with_turns};
use crate::{AnalysisSchema, Field, FieldKind, Task};

/// An article read from its scan: the same sentence in its abstract (page 1), its body (page 3)
/// and its conclusion (page 4), one word misread on page 2.
fn article() -> Built {
    let texts = [
        "Commerce et réseaux\n\nCet article repose sur quarante entretiens avec des commerçants.",
        "L’enquête de 1998 est souvent citée.\n\nLes c0mmerçants ont parlé de leurs \
         dettes.\n\nVoir le tableau 2.",
        "La méthode est simple.\n\nCet article repose sur quarante entretiens avec des \
         commerçants.",
        "Conclusion\n\nCet article repose sur quarante entretiens avec des commerçants.",
    ];
    let pieces: Vec<PieceRef> = (1..=4).map(PieceRef::page).collect();
    let parts: Vec<TimedPart<'_>> = pieces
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
    build_with_turns(Task::TextExtraction, &parts)
}

const REPEATED: &str = "quarante entretiens avec des commerçants";

fn claim(turn: Option<u32>, words: &str) -> Claim {
    Claim {
        turn,
        end_turn: None,
        words: words.into(),
    }
}

fn found(built: &Built, turn: Option<u32>, words: &str) -> Option<(Option<PieceRef>, bool)> {
    place(doc(built), &claim(turn, words)).map(|e| (e.page, e.unsure))
}

fn page(number: u32) -> Option<PieceRef> {
    Some(PieceRef::page(number))
}

#[test]
fn words_on_several_pages_stand_where_the_model_said_and_are_unsure_when_it_said_wrong() {
    let built = article();
    // Two passages a page, three on the second: the third page's are the sixth and the seventh.
    assert_eq!(built.turns.len(), 9);
    assert_eq!(found(&built, Some(7), REPEATED), Some((page(3), false)));
    // The other passage of the same page: the page is the one it named.
    assert_eq!(found(&built, Some(6), REPEATED), Some((page(3), false)));
    // A page that does not hold them: the nearest that does, said to be unsure.
    assert_eq!(found(&built, Some(5), REPEATED), Some((page(3), true)));
    assert_eq!(found(&built, Some(3), REPEATED), Some((page(1), true)));
    // No number, or one past the text: the first, unsure too.
    for turn in [None, Some(0), Some(99)] {
        assert_eq!(found(&built, turn, REPEATED), Some((page(1), true)));
    }
    // Words that stand once are where they stand, whatever number they were given.
    assert_eq!(
        found(&built, Some(9), "L'enquête de 1998"),
        Some((page(2), false))
    );
}

#[test]
fn a_phrase_said_twice_in_a_recording_is_unsure_when_neither_turn_was_named() {
    let built = transcript();
    let said =
        |turn| place(doc(&built), &claim(turn, "on ne savait pas")).map(|e| (e.turn, e.unsure));
    assert_eq!(said(Some(4)), Some((4, false)));
    assert_eq!(said(Some(3)), Some((2, true)), "as near as the fourth");
    assert_eq!(said(None), Some((2, true)));
}

/// The central argument and the sources of an article, as a researcher's own fields ask them.
fn questions() -> AnalysisSchema {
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
        fields: vec![field(
            "Sources used",
            FieldKind::Cited {
                fields: vec![field("Answer", FieldKind::Text)],
                max: Some(5),
                answer: true,
            },
        )],
    };
    schema.assign_keys();
    schema
}

fn answered(built: &Built, entries: serde_json::Value) -> CitedValue {
    let schema = questions();
    let mut answers = schema
        .read_answer(&json!({ "sources_used": entries }))
        .unwrap_or_else(|e| panic!("{e}"));
    cite(&schema.fields, &mut answers, doc(built));
    answers[0].value.cited().cloned().unwrap_or_default()
}

#[test]
fn a_passage_given_twice_is_one_and_one_inside_another_is_the_longer() {
    let built = article();
    let value = answered(
        &built,
        json!([{ "answer": "Forty interviews", "quotes": [
            // Named wrong, then right: one passage, and sure.
            { "turn": 5, "words": REPEATED },
            { "turn": 7, "words": REPEATED },
            { "turn": 7, "words": "Cet article repose sur quarante entretiens avec des commerçants." },
            // The same words on another page are another passage.
            { "turn": 9, "words": REPEATED },
        ]}]),
    );
    let evidence = &value.entries[0].evidence;
    let pages: Vec<_> = evidence
        .iter()
        .map(|e| (e.page.clone(), e.unsure))
        .collect();
    assert_eq!(pages, [(page(3), false), (page(4), false)]);
    assert!(evidence[0].quote.starts_with("Cet article repose"));
    assert_eq!(value.left_out, 0);
}

#[test]
fn words_the_scan_lost_have_no_page_and_the_answer_is_kept_apart_with_them() {
    let built = article();
    let value = answered(
        &built,
        json!([
            { "answer": "Interviews", "quotes": [
                { "turn": 7, "words": REPEATED },
                // Put right by the model: the text holds « c0mmerçants ».
                { "turn": 4, "words": "Les commerçants ont parlé de leurs dettes." },
            ]},
            { "answer": "Account books", "quotes": [
                { "turn": 4, "words": "Les commerçants ont parlé de leurs dettes." },
                { "turn": 4, "words": "Les commerçants ont parlé de leurs dettes." },
            ]},
            // An answer with nothing to show it.
            { "answer": "A national survey", "quotes": [] },
        ]),
    );
    assert_eq!((value.left_out, value.dropped, value.numbered), (3, 2, 3));
    let kept = &value.entries[0];
    assert_eq!((kept.id, kept.evidence.len()), (1, 1));
    assert_eq!(
        kept.rejected,
        ["Les commerçants ont parlé de leurs dettes."]
    );
    let apart: Vec<_> = value
        .unsupported
        .iter()
        .map(|u| (u.id, u.answers[0].value.joined(), u.rejected.len()))
        .collect();
    assert_eq!(
        apart,
        [
            (2, "Account books".to_string(), 1),
            (3, "A national survey".to_string(), 0)
        ]
    );
}
