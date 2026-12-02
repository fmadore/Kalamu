//! A photograph's preparation (#53): kept for the next job, frozen into each job, and in the
//! cache key of the prepared page alone: an unchanged preparation costs nothing, a changed one
//! reads only its page again.

use kalamu_core::{PieceRef, Preparation, PreparedPage};

use super::ordered::pages;
use super::*;

/// The model's answers in a job's pieces, by index, as stored.
fn answers(p: &super::ordered::Pages, job: JobId) -> Vec<String> {
    let mut pieces = p.store.pieces(job).unwrap_or_default();
    pieces.sort_by_key(|s| s.index);
    pieces
        .iter()
        .map(|s| {
            p.store
                .finished_result(s)
                .ok()
                .flatten()
                .map(|r| r.output.text)
                .unwrap_or_default()
        })
        .collect()
}

fn calls(p: &super::ordered::Pages) -> usize {
    p.eye.calls.load(Ordering::SeqCst)
}

#[tokio::test]
async fn an_unchanged_preparation_costs_nothing_and_a_changed_one_reads_only_its_page() {
    let p = pages();
    let files = p.images(&["f1.png", "f2.png", "f3.png"]);
    let made = p
        .engine
        .image_document("Register", &files)
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(made.source.prepared.is_empty(), "nothing prepared yet");

    let first = p.job(made.source.clone());
    assert_eq!(p.run(first.id).await, JobStatus::Completed);
    assert_eq!(calls(&p), 3);
    let photographed = answers(&p, first.id);

    // Page 2 turned a quarter and cropped: kept for the next job, by its file.
    let turned = Preparation {
        turns: 1,
        crop: Some([0, 500, 10_000, 9_500]),
        fold: None,
    };
    let kept = p
        .engine
        .save_preparation(&made.source, 2, turned)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        kept,
        vec![PreparedPage {
            sha256: files[1].sha256.clone(),
            frame: 1,
            preparation: turned
        }]
    );
    // The interface's copy is not trusted: the job reads the database.
    let mut sent = made.source.clone();
    sent.prepared.clear();
    let second = p.job(sent);
    assert_eq!(second.sources[0].prepared, kept, "frozen into the job");
    assert_eq!(p.run(second.id).await, JobStatus::Completed);
    assert_eq!(calls(&p), 4, "only the prepared page is read again");
    let prepared = answers(&p, second.id);
    assert_eq!(prepared[0], photographed[0]);
    assert_ne!(prepared[1], photographed[1], "another picture was sent");
    assert_eq!(prepared[2], photographed[2]);

    // provenance.json says what was done to which page, and from which file.
    let base = format!("Register.{}", second.setups[0].label);
    let provenance: serde_json::Value =
        serde_json::from_str(&p.read(&format!("{base}.provenance.json")))
            .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(provenance["prepared"][0]["page"], 2);
    assert_eq!(provenance["prepared"][0]["file_name"], "f2.png");
    assert_eq!(provenance["prepared"][0]["preparation"]["turns"], 1);
    assert!(
        provenance["preprocessing"]
            .as_array()
            .is_some_and(|a| a.iter().any(|v| v == "prepared_pages")),
        "{provenance}"
    );

    // The same preparation again, in another job and another document: nothing is sent.
    let again = p.job(made.source.clone());
    assert_eq!(p.run(again.id).await, JobStatus::Completed);
    assert_eq!(calls(&p), 4, "an unchanged preparation costs nothing");
    let alone = p.job(files[1].clone());
    assert_eq!(alone.sources[0].prepared, kept, "the photograph read alone");
    assert_eq!(p.run(alone.id).await, JobStatus::Completed);
    assert_eq!(calls(&p), 4);

    // A fold of its own: the page becomes two, both new; the others are not read.
    let split = Preparation {
        fold: Some(4_000),
        ..turned
    };
    p.engine
        .save_preparation(&made.source, 2, split)
        .unwrap_or_else(|e| panic!("{e}"));
    let folded = p.job(made.source.clone());
    assert_eq!(p.run(folded.id).await, JobStatus::Completed);
    assert_eq!(calls(&p), 6, "the two halves of page 2");
    let pieces: Vec<PieceRef> = {
        let mut s = p.store.pieces(folded.id).unwrap_or_default();
        s.sort_by_key(|s| s.index);
        s.into_iter().map(|s| s.piece).collect()
    };
    assert_eq!(pieces.len(), 4);
    assert_eq!(
        pieces[1],
        PieceRef::Page {
            number: 2,
            half: Some(kalamu_core::PageHalf::Left)
        }
    );

    // The earlier job keeps the preparation it was made with.
    let stored = p.store.job(second.id).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(stored.sources[0].prepared[0].preparation, turned);

    // As photographed: forgotten, and the page's first answer found again in the cache.
    let none = p
        .engine
        .save_preparation(&made.source, 2, Preparation::default())
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(none.is_empty());
    let back = p.job(made.source.clone());
    assert!(back.sources[0].prepared.is_empty());
    assert_eq!(p.run(back.id).await, JobStatus::Completed);
    assert_eq!(calls(&p), 6, "read as photographed before");
    assert_eq!(answers(&p, back.id), photographed);
}

#[tokio::test]
async fn a_page_is_shown_as_photographed_and_a_preparation_it_cannot_have_is_refused() {
    let p = pages();
    let files = p.images(&["g1.png"]);
    let view = p
        .engine
        .page_to_prepare(&files[0], 1)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!((view.page.page, view.page.pages), (1, 1));
    assert_eq!(view.page.width, 700);
    assert_eq!(view.page.preparation, None);
    assert!(!view.page.split_as_photographed, "not split unless asked");
    assert_eq!(view.mime, "image/jpeg");

    let refused = p.engine.save_preparation(
        &files[0],
        1,
        Preparation {
            fold: Some(100),
            ..Preparation::default()
        },
    );
    assert!(
        matches!(refused, Err(EngineError::Preparation(_))),
        "{refused:?}"
    );
    assert!(p.engine.page_to_prepare(&files[0], 2).is_err(), "no page 2");

    let turned = Preparation {
        turns: 3,
        ..Preparation::default()
    };
    p.engine
        .save_preparation(&files[0], 1, turned)
        .unwrap_or_else(|e| panic!("{e}"));
    let view = p
        .engine
        .page_to_prepare(&files[0], 1)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(view.page.preparation, Some(turned));
    // Inspected again, the photograph says it is prepared.
    let path = p.dir.path().join("g1.png");
    let inspected = p.engine.inspect(&[path]);
    let (source, _) = inspected[0].as_ref().unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(source.prepared.len(), 1);
}
