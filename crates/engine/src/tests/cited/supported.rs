//! Questions about a publication, each answer with the passages that show it (#670), over an
//! article or a book review read from scanned pages: a source only discussed and a finding of
//! someone else's stand beside their passages, corrected and confirmed by the researcher with
//! the model's own answer still said; a page corrected after the analysis marks the passages it
//! reached and rewrites nothing; and pages that repeat a passage, words the scan lost, parts that
//! overlap and a part not read give no place the text does not have, nor one passage twice.

use kalamu_core::PieceRef;
use kalamu_core::analysis::cited::{CitedEdit, windows};

use super::*;

const PRESET: &str = "analysis.literature_evidence";

fn reading(f: &Interviews, source: SourceFile) -> Job {
    f.engine
        .create_job(NewJob {
            name: "État de l'art".into(),
            task: Task::Analysis,
            sources: vec![source],
            setups: vec![setup("interviewer", "interviewer-1", Some(PRESET), None)],
            settings: Default::default(),
            output: OutputSettings {
                formats: vec![ExportFormat::Json, ExportFormat::Csv],
                destination: f.folder(),
                ..Default::default()
            },
        })
        .unwrap_or_else(|e| panic!("{e}"))
}

/// What the preset asks, answered with these sources and findings.
fn answered(sources: serde_json::Value, findings: serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "type": "Journal article",
        "central_argument": [],
        "sources_and_data": sources,
        "findings": findings,
        "limitations": [],
    })
}

/// The rows the JSON result lists as `quotations` or `exceptions`, as the tables written beside
/// the CSV do.
fn rows(f: &Interviews, job: &Job, list: &str) -> Vec<serde_json::Value> {
    let outputs = f.engine.outputs(job.id).unwrap_or_default();
    let json = outputs
        .iter()
        .find(|p| p.ends_with(".json") && !p.ends_with("provenance.json"))
        .and_then(|p| std::fs::read(p).ok())
        .unwrap_or_default();
    let json: serde_json::Value = serde_json::from_slice(&json).unwrap_or_default();
    json[list].as_array().cloned().unwrap_or_default()
}

/// The job's files written again, as they are after a correction.
fn written_again(f: &Interviews, job: &Job) {
    f.engine
        .export(job.id, job.setups[0].id, job.sources[0].id)
        .unwrap_or_else(|e| panic!("{e}"));
}

const DEBATED: &str = "Les sondages d’opinion dominent l’étude de la participation.";
const INTERVIEWED: &str = "Nous avons mené quarante entretiens à Dakar en 2018.";
const REPORTED: &str = "Sylla (2015) montre que les mosquées ont doublé en dix ans.";

/// An article that debates surveys and rests on interviews, and the review of a book: a model
/// that takes the first for the authors' own source, and the finding for their own.
#[tokio::test]
async fn what_is_only_discussed_or_someone_elses_is_seen_beside_its_passage_and_corrected() {
    let f = interviews();
    let read = f
        .scan_read(
            "ba-2019.pdf",
            &[&format!("{DEBATED}\n\n{INTERVIEWED}"), REPORTED],
        )
        .await;
    f.model.script(&[answered(
        serde_json::json!([
            {"source": "Des sondages d'opinion", "kind": "Survey or statistics",
             "role": "Used by the authors", "quotes": [{"turn": 1, "words": DEBATED}]},
            {"source": "Quarante entretiens à Dakar, 2018", "kind": "Interviews",
             "role": "Used by the authors", "quotes": [{"turn": 2, "words": INTERVIEWED}]},
        ]),
        serde_json::json!([
            {"finding": "Les mosquées ont doublé en dix ans.", "whose": "The authors' own",
             "reported_from": "", "quotes": [{"turn": 3, "words": REPORTED}]},
        ]),
    )]);
    let job = reading(&f, f.freeze(&read));
    assert_eq!(f.run(job.id).await, JobStatus::Completed);

    // Each answer beside the words that show, or belie, it: on its page, the text's own.
    let before = rows(&f, &job, "quotations");
    let seen: Vec<_> = before
        .iter()
        .map(|row| (&row["details"], &row["quotation"], &row["page"]))
        .collect();
    assert_eq!(
        seen,
        [
            (
                &serde_json::json!("Kind: Survey or statistics · Role: Used by the authors"),
                &serde_json::json!(DEBATED),
                &serde_json::json!("1")
            ),
            (
                &serde_json::json!("Kind: Interviews · Role: Used by the authors"),
                &serde_json::json!(INTERVIEWED),
                &serde_json::json!("1")
            ),
            (
                &serde_json::json!("Whose: The authors' own"),
                &serde_json::json!(REPORTED),
                &serde_json::json!("2")
            ),
        ]
    );
    assert!(
        before
            .iter()
            .all(|row| row["review_status"] == "not_reviewed")
    );

    // Corrected, then confirmed.
    let edit = |key: &str, change: CitedEdit| {
        f.engine
            .edit_cited(job.id, job.setups[0].id, job.sources[0].id, 0, key, &change)
            .unwrap_or_else(|e| panic!("{e}"));
    };
    let says = |entry, key: &str, value: &str| CitedEdit::Answer {
        entry,
        key: key.into(),
        value: value.into(),
    };
    edit("sources_and_data", says(0, "role", "Only discussed"));
    edit("findings", says(0, "whose", "Reported from others"));
    edit("findings", says(0, "reported_from", "Sylla 2015"));
    edit(
        "findings",
        CitedEdit::Confirm {
            entry: 0,
            confirmed: true,
        },
    );
    written_again(&f, &job);
    let after = rows(&f, &job, "quotations");
    let told: Vec<_> = after
        .iter()
        .map(|row| {
            let cell = |name: &str| row[name].as_str().unwrap_or_default().to_string();
            [
                cell("answer_by"),
                cell("model_answer"),
                cell("review_status"),
            ]
        })
        .collect();
    assert_eq!(
        told,
        [
            ["corrected", "Role: Used by the authors", "not_reviewed"],
            ["model", "", "not_reviewed"],
            [
                "corrected",
                "Whose: The authors' own · Reported from: —",
                "confirmed"
            ],
        ]
    );
    // Told apart from one export to the next by what a correction does not change.
    for (row, then) in after.iter().zip(&before) {
        assert_eq!(row["answer_id"], then["answer_id"]);
        assert_eq!(row["passage_id"], then["passage_id"]);
        assert!(row["answer_id"].is_string() && row["passage_id"].is_string());
    }
    assert_eq!(
        rows(&f, &job, "exceptions"),
        Vec::<serde_json::Value>::new()
    );
}

/// The page a passage stands on is corrected once the analysis is made: that passage says so,
/// the others do not, and the answers and the text they were made from stay as they were.
#[tokio::test]
async fn a_page_corrected_since_marks_the_passages_it_reached_and_rewrites_nothing() {
    let f = interviews();
    let read = f.scan_read("ba-2019.pdf", &[INTERVIEWED, REPORTED]).await;
    f.model.script(&[answered(
        serde_json::json!([
            {"source": "Quarante entretiens", "kind": "Interviews", "role": "Used by the authors",
             "quotes": [{"turn": 1, "words": INTERVIEWED}]},
        ]),
        serde_json::json!([
            {"finding": "Les mosquées ont doublé.", "whose": "Reported from others",
             "reported_from": "Sylla 2015", "quotes": [{"turn": 2, "words": REPORTED}]},
        ]),
    )]);
    let job = reading(&f, f.freeze(&read));
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    let source = job.sources[0].id;
    let review = || {
        f.engine
            .cited_source(job.id, source)
            .unwrap_or_else(|e| panic!("{e}"))
    };
    let first = review();
    assert_eq!(first.changed, Vec::new());
    // Each passage's page, and where the extraction's review opens it.
    assert_eq!(first.pages, [Some(1), Some(2)]);
    assert_eq!(first.opens, [Some(0), Some(1)]);
    let answers = f.fields(&job, 0);
    let changed = |rows: &[serde_json::Value]| -> Vec<bool> {
        rows.iter()
            .map(|row| row["text_changed"].as_bool().unwrap_or_default())
            .collect()
    };
    assert_eq!(changed(&rows(&f, &job, "quotations")), [false, false]);

    f.correct_page(
        &read,
        1,
        "Sylla (2015) montre que les mosquées ont triplé en dix ans.",
    );
    let now = review();
    let reported = &cited(&answers, "findings").entries[0].evidence[0];
    assert_eq!(now.changed, std::slice::from_ref(&reported.anchor));
    assert_eq!((&now.text, &now.sha256), (&first.text, &first.sha256));
    assert_eq!(f.fields(&job, 0), answers, "no answer is written again");
    written_again(&f, &job);
    let quotations = rows(&f, &job, "quotations");
    assert_eq!(changed(&quotations), [false, true]);
    assert_eq!(quotations[1]["quotation"], REPORTED);

    // Put back as it was, the text says the same again.
    f.correct_page(&read, 1, REPORTED);
    assert_eq!(review().changed, Vec::new());
    // Its job deleted, there is nothing to hold the passages against: the frozen text stands.
    f.correct_page(&read, 1, "Sylla (2015) montre autre chose.");
    f.engine
        .delete_job(read.id)
        .unwrap_or_else(|e| panic!("{e}"));
    let alone = review();
    assert_eq!(alone.changed, Vec::new());
    assert_eq!(alone.pages, first.pages);
    assert_eq!(alone.opens, Vec::new());
    assert_eq!(f.fields(&job, 0), answers);
}

/// The pretend model reads 250 tokens, 1,000 characters by the catalogue's measure.
const TOKENS: u32 = 250;
const RECALLED: &str = "La pêche recule depuis 1990 dans tout le delta.";

/// A journal's running head on each of six pages, the same sentence in the abstract and in the
/// conclusion, and enough beside them to be read in parts.
fn volume() -> Vec<String> {
    (1..=6)
        .map(|page| {
            let mut paragraphs = vec!["REVUE DU FLEUVE, n° 12".to_string()];
            if page == 1 || page == 6 {
                paragraphs.push(RECALLED.into());
            }
            paragraphs.extend(
                (1..=5).map(|n| format!("Page {page}, alinéa {n} : les pirogues et les filets.")),
            );
            paragraphs.join("\n\n")
        })
        .collect()
}

#[tokio::test]
async fn repeated_lost_and_unread_passages_give_no_false_place_and_no_passage_twice() {
    let f = interviews_reading(TOKENS);
    let pages = volume();
    let pages: Vec<&str> = pages.iter().map(String::as_str).collect();
    let source = f.freeze(&f.scan_read("revue-1998.pdf", &pages).await);
    let text = f
        .engine
        .quotable_text(&source)
        .unwrap_or_else(|e| panic!("{e:?}"));
    let parts = windows::plan(&text.sizes(), &windows::TurnWindows::new(TOKENS * 4))
        .unwrap_or_else(|e| panic!("{e:?}"))
        .unwrap_or_else(|| panic!("the text fits"));
    assert!(parts.len() >= 3, "{parts:?}");
    // A paragraph two parts read, repeated at the start of the second.
    let shared = parts[1].0;
    assert!(shared <= parts[0].1, "{parts:?}");
    let twice = text.numbered.lines().nth(shared as usize - 1);
    let twice = twice.and_then(|line| line.split_once("] ")).map(|(_, w)| w);
    let twice = twice.unwrap_or_else(|| panic!("turn {shared}"));

    // Every part gives the paragraph two of them read, the sentence of pages 1 and 6 without
    // saying where, and words the scan does not have; the last part is refused.
    *f.model.fail.lock().unwrap_or_else(|p| p.into_inner()) = Some("Page 6, alinéa 5".into());
    let part = answered(
        serde_json::json!([]),
        serde_json::json!([
            {"finding": "La pêche recule.", "whose": "The authors' own", "reported_from": "",
             "quotes": [{"turn": shared, "words": twice}, {"words": RECALLED},
                        {"turn": 2, "words": "La peche recu1e depuis I990"}]},
            {"finding": "Les filets changent.", "whose": "The authors' own", "reported_from": "",
             "quotes": [{"turn": 3, "words": "les filets de nylon"}]},
        ]),
    );
    let together = answered(
        serde_json::json!([]),
        serde_json::json!([
            {"finding": "La pêche recule.", "whose": "The authors' own", "reported_from": "",
             "quotes": ["Q1", "Q2", "Q1", "Q9"]},
        ]),
    );
    let mut script = vec![part; parts.len() - 1];
    script.push(together);
    f.model.script(&script);
    let job = reading(&f, source);
    assert_eq!(f.run(job.id).await, JobStatus::CompletedWithErrors);

    let whole = f
        .engine
        .source_pieces(job.id, job.sources[0].id)
        .unwrap_or_default()
        .into_iter()
        .find(|v| v.piece == PieceRef::Whole)
        .unwrap_or_else(|| panic!("no answer for the whole text"));
    let findings = cited(&whole.ai_fields, "findings");
    assert_eq!(findings.entries.len(), 1, "{findings:?}");
    let evidence = &findings.entries[0].evidence;
    let quotes: Vec<&str> = evidence.iter().map(|e| e.quote.as_str()).collect();
    assert_eq!(quotes, [twice, RECALLED], "each passage once");
    // Each stands where the text has it, on that page.
    let characters: Vec<char> = text.text.chars().collect();
    for e in evidence {
        let at = &characters[e.anchor.start as usize..e.anchor.end as usize];
        assert_eq!(at.iter().collect::<String>(), e.quote);
        let page = &text.parts[e.anchor.part as usize].piece;
        assert_eq!(e.page.as_ref(), Some(page));
    }
    // Words two pages have, and no page named: its place is said to be unsure.
    assert_eq!((evidence[0].unsure, evidence[1].unsure), (false, true));

    // What has no place is in no row of the passages: it is among the exceptions, each once, with
    // the part no model read.
    let quotations = rows(&f, &job, "quotations");
    assert_eq!(quotations.len(), 2);
    assert_eq!(quotations[1]["place_unsure"], true);
    let exceptions = rows(&f, &job, "exceptions");
    let told: Vec<(&str, &str)> = exceptions
        .iter()
        .map(|row| {
            let cell = |name: &str| row[name].as_str().unwrap_or_default();
            (cell("problem"), cell("quoted"))
        })
        .collect();
    assert_eq!(
        told,
        [
            ("some_not_in_text", "\"La peche recu1e depuis I990\""),
            ("not_in_text", "\"les filets de nylon\""),
            ("not_read", ""),
        ]
    );
    let place = exceptions[2]["where"].as_str().unwrap_or_default();
    assert!(
        place.starts_with(&format!("part {} (page", parts.len())),
        "{place}"
    );
}

/// What the project's *To check* list says of an analysis whose answers no passage shows, or
/// whose passage stands in several places: until each is put back or confirmed, reviewed or not.
#[tokio::test]
async fn answers_without_a_passage_and_passages_in_several_places_are_listed_to_check() {
    let f = interviews();
    let read = f
        .scan_read("revue-1998.pdf", &[RECALLED, DEBATED, RECALLED])
        .await;
    let finding = |finding: &str, quotes: serde_json::Value| {
        serde_json::json!({"finding": finding, "whose": "The authors' own",
                           "reported_from": "", "quotes": quotes})
    };
    f.model.script(&[answered(
        serde_json::json!([]),
        serde_json::json!([
            finding("La pêche recule.", serde_json::json!([{"words": RECALLED}])),
            finding("Les filets changent.", serde_json::json!([])),
        ]),
    )]);
    let job = reading(&f, f.freeze(&read));
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    let source = &job.sources[0];
    let to_check = || {
        let queue = f
            .engine
            .review_queue(&kalamu_core::ReviewScope {
                documents: 1,
                targets: vec![kalamu_core::ReviewTarget {
                    document_id: Default::default(),
                    document: "Revue".into(),
                    job_id: job.id,
                    source_id: source.id,
                    setup_id: job.setups[0].id,
                    preferred: false,
                }],
                ..Default::default()
            })
            .unwrap_or_else(|e| panic!("{e}"));
        (
            queue.items.first().map(|i| i.signals.clone()),
            queue.counts.reasons.passages,
        )
    };
    let passages = |left_out, unsure| kalamu_core::Signal::Passages { left_out, unsure };
    let not_reviewed = kalamu_core::Signal::NotReviewed;
    assert_eq!(
        to_check(),
        (Some(vec![passages(1, 1), not_reviewed.clone()]), 1)
    );

    let edit = |change: CitedEdit| {
        f.engine
            .edit_cited(job.id, job.setups[0].id, source.id, 0, "findings", &change)
            .unwrap_or_else(|e| panic!("{e}"));
    };
    edit(CitedEdit::Confirm {
        entry: 0,
        confirmed: true,
    });
    assert_eq!(
        to_check(),
        (Some(vec![passages(1, 0), not_reviewed.clone()]), 1)
    );
    edit(CitedEdit::PutBack { left_out: 0 });
    assert_eq!(to_check(), (Some(vec![not_reviewed]), 0));
}
