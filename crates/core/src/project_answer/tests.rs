#![allow(clippy::unwrap_used, clippy::expect_used)]

use serde_json::json;

use super::*;

fn passages() -> Passages {
    Passages::new(&[
        "L’association des étudiants a demandé au recteur une salle de prière.\nLe recteur a \
         promis de répondre avant la rentrée."
            .to_string(),
        "طلبت الجمعية قاعة للصلاة في الحرم الجامعي.".to_string(),
        "Le recteur a promis de répondre avant la rentrée, dit le bulletin du mois suivant."
            .to_string(),
    ])
}

fn checked(answer: serde_json::Value) -> CheckedAnswer {
    let p = passages();
    let mut fields = schema().read_answer(&answer).unwrap();
    place_all(&mut fields, &p);
    read(&fields, &p)
}

#[test]
fn the_passages_are_numbered_one_to_a_line() {
    let numbered = passages().numbered();
    let lines: Vec<&str> = numbered.lines().collect();
    assert_eq!(lines.len(), 3);
    assert!(lines[0].starts_with("[1] L’association"));
    assert!(
        lines[0].contains("salle de prière. Le recteur"),
        "{}",
        lines[0]
    );
    assert!(lines[1].starts_with("[2] طلبت"));
    assert!(request("  Pourquoi ?  ").ends_with("The researcher's question: Pourquoi ?"));
}

#[test]
fn each_quotation_is_found_in_its_passage_in_french_and_arabic() {
    let answer = checked(json!({
        "answered": "yes",
        "sentences": [
            {"sentence": "L’association a demandé une salle de prière.",
             "quotes": [{"turn": 1, "words": "a demandé au recteur une salle de prière"},
                        {"turn": 2, "words": "طلبت الجمعية قاعة للصلاة"}]},
        ],
    }));
    assert!(answer.answered);
    assert_eq!(answer.left_out, 0);
    let quotes = &answer.sentences[0].quotes;
    assert_eq!(quotes.len(), 2);
    assert_eq!(quotes[0].passage, 1);
    assert_eq!(quotes[0].quote, "a demandé au recteur une salle de prière");
    assert_eq!(quotes[0].start, 28);
    assert_eq!(quotes[1].passage, 2);
    assert_eq!(quotes[1].start, 0);
    assert_eq!(quotes[1].quote, "طلبت الجمعية قاعة للصلاة");
}

#[test]
fn words_in_two_passages_stand_where_the_model_said_and_a_wrong_number_is_set_right() {
    // The same words are in passages 1 and 3: each stays where it was named.
    let named = checked(json!({
        "answered": "yes",
        "sentences": [
            {"sentence": "Il a promis de répondre.",
             "quotes": [{"turn": 3, "words": "a promis de répondre avant la rentrée"}]},
        ],
    }));
    assert_eq!(named.sentences[0].quotes[0].passage, 3);
    // Words of passage 2 given under passage 1 are shown under 2, where they stand.
    let moved = checked(json!({
        "answered": "yes",
        "sentences": [
            {"sentence": "Une salle fut demandée.",
             "quotes": [{"turn": 1, "words": "قاعة للصلاة"}]},
        ],
    }));
    assert_eq!(moved.sentences[0].quotes[0].passage, 2);
}

#[test]
fn a_sentence_with_no_quotation_found_is_kept_apart_and_never_shown_as_checked() {
    let answer = checked(json!({
        "answered": "yes",
        "sentences": [
            {"sentence": "Le recteur a promis de répondre.",
             "quotes": [{"turn": 1, "words": "promis de répondre avant la rentrée"},
                        {"turn": 1, "words": "le recteur a refusé"}]},
            {"sentence": "Le recteur a refusé la demande.",
             "quotes": [{"turn": 3, "words": "le recteur a refusé la salle"}]},
            {"sentence": "Sans citation.", "quotes": []},
        ],
    }));
    assert_eq!(answer.sentences.len(), 1);
    assert_eq!(answer.sentences[0].quotes.len(), 1);
    assert_eq!(
        answer.unchecked,
        ["Le recteur a refusé la demande.", "Sans citation."]
    );
    assert_eq!(answer.left_out, 2);
    assert_eq!(answer.outcome, AnswerOutcome::Answered);
}

#[test]
fn an_answer_whose_quotations_all_fail_is_told_apart_from_the_models_no() {
    // #388: the model said the passages answer, but no quotation stands word for word in them:
    // nothing is shown, and the researcher is told the check failed, not that the model said no.
    let failed = checked(json!({
        "answered": "yes",
        "sentences": [
            {"sentence": "Le recteur a refusé la demande.",
             "quotes": [{"turn": 3, "words": "le recteur a refusé la salle"}]},
        ],
    }));
    assert!(failed.answered && failed.sentences.is_empty());
    assert_eq!(failed.outcome, AnswerOutcome::NoneChecked);
    assert_eq!(failed.left_out, 1);
    // The model's own no stays its own, even with a sentence it should not have written.
    let said_no = checked(json!({
        "answered": "no",
        "sentences": [{"sentence": "Peut-être.", "quotes": []}],
    }));
    assert_eq!(said_no.outcome, AnswerOutcome::ModelSaidNo);
    assert_eq!(said_no.unchecked, ["Peut-être."]);
}

/// What introduces a passage is sent with it, and none of it is the speaker's words: a
/// quotation of it is left out (#581), and one of words found in both stands in the passage.
#[test]
fn what_introduces_a_passage_is_read_and_never_quoted() {
    let sent = [
        (
            "[Entretien · Awa · turn 3] (Awa regrets that the land was sold.) ",
            "On a vendu la terre. Awa regrets that, she says.",
        ),
        (
            "[Entretien · Moussa · turn 9] ",
            "La terre, on ne la vend pas.",
        ),
    ];
    let p = Passages::introduced(sent.map(|(head, words)| (head.to_string(), words)));
    let whole = Passages::new(&sent.map(|(head, words)| format!("{head}{words}")));
    assert_eq!(
        p.numbered(),
        whole.numbered(),
        "sent as one text all the same"
    );
    let answer = json!({
        "answered": "yes",
        "sentences": [
            {"sentence": "Awa regrette la vente.",
             "quotes": [{"turn": 1, "words": "regrets that the land was sold"}]},
            {"sentence": "Awa le dit.",
             "quotes": [{"turn": 1, "words": "Awa regrets that"},
                        {"turn": 2, "words": "Entretien · Moussa"}]},
            {"sentence": "Moussa ne vend pas.",
             "quotes": [{"turn": 2, "words": "on ne la vend pas"}]},
        ],
    });
    let mut fields = schema().read_answer(&answer).unwrap();
    place_all(&mut fields, &p);
    let read_back = read(&fields, &p);
    assert_eq!(read_back.unchecked, ["Awa regrette la vente."]);
    assert_eq!(read_back.left_out, 2);
    let quoted: Vec<(u32, &str, u32)> = read_back
        .sentences
        .iter()
        .flat_map(|s| &s.quotes)
        .map(|q| (q.passage, q.quote.as_str(), q.start))
        .collect();
    assert_eq!(
        quoted,
        [(1, "Awa regrets that", 21), (2, "on ne la vend pas", 10)]
    );

    // An answer an earlier version kept, its quotations taken from the introductions too.
    let mut fields = schema().read_answer(&answer).unwrap();
    place_all(&mut fields, &whole);
    assert_eq!(read(&fields, &whole).left_out, 0);
    let old = read(&fields, &p);
    assert_eq!(old.unchecked, ["Awa regrette la vente.", "Awa le dit."]);
    assert_eq!((old.sentences.len(), old.left_out), (1, 3));
}

#[test]
fn passages_that_do_not_answer_are_said_not_to() {
    let answer = checked(json!({"answered": "no", "sentences": []}));
    assert!(!answer.answered);
    assert_eq!(answer.outcome, AnswerOutcome::ModelSaidNo);
    assert!(answer.sentences.is_empty() && answer.unchecked.is_empty());
    // A choice outside yes and no is refused, as any analysis's is.
    assert!(
        schema()
            .read_answer(&json!({"answered": "maybe", "sentences": []}))
            .is_err()
    );
}

#[test]
fn a_kept_answer_reads_the_same_once_stored() {
    let p = passages();
    let mut fields = schema()
        .read_answer(&json!({
            "answered": "yes",
            "sentences": [{"sentence": "Une salle.",
                "quotes": [{"turn": 1, "words": "une salle de prière"}]}],
        }))
        .unwrap();
    place_all(&mut fields, &p);
    let stored: Vec<FieldAnswer> =
        serde_json::from_str(&serde_json::to_string(&fields).unwrap()).unwrap();
    assert_eq!(read(&stored, &p), read(&fields, &p));
    assert_eq!(read(&stored, &p).sentences[0].quotes[0].passage, 1);
}
