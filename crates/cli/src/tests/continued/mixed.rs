//! Every document goes where it was shown to go, and the job reads exactly what was shown.

use kalamu_core::{AskedOf, CannotReadWhy, DecidedBy};

use super::*;

#[tokio::test(flavor = "multi_thread")]
async fn a_mixed_selection_gives_exactly_what_was_shown() {
    let mut d = Desk::new().await;
    let (jobs, calls) = (d.jobs(), d.model.calls());
    let shown = d.shown(&[]).await;
    assert_eq!(d.jobs(), jobs, "nothing is made");
    assert_eq!(d.model.calls(), calls, "nothing is sent");

    // Whose decision each carries, and beside it what the model said, never the other way round.
    let kept = row(&shown, "kept.png");
    assert_eq!(kept.decision, Some(TagDecision::Keep));
    assert!(matches!(kept.decided_by, Some(DecidedBy::Sort { .. })));
    let hand = row(&shown, "hand.png");
    assert_eq!(hand.decision, Some(TagDecision::Keep));
    assert_eq!(hand.decided_by, Some(DecidedBy::Hand));
    assert!(matches!(
        &hand.asked,
        Some(AskedOf::Decision { said, .. }) if said.words("").starts_with("no")
    ));
    assert_eq!(row(&shown, "aside.png").outcome, Outcome::SetAside);
    // A suggestion waiting for the researcher, a question that failed and one never asked are
    // each undecided, for a reason of their own.
    for file in ["waiting.png", "refused.png", "later.txt"] {
        assert_eq!(row(&shown, file).outcome, Outcome::Undecided, "{file}");
        assert_eq!(row(&shown, file).decision, None, "{file}");
    }
    assert!(matches!(
        row(&shown, "waiting.png").asked,
        Some(AskedOf::Decision { .. })
    ));
    assert!(matches!(
        row(&shown, "refused.png").asked,
        Some(AskedOf::Failed { .. })
    ));
    assert_eq!(row(&shown, "later.txt").asked, None);
    // Kept, and not to be read: one with no reading chosen, one with nothing to read.
    let Outcome::NoReadingChosen { readings } = row(&shown, "twice.png").outcome else {
        panic!("{:?}", row(&shown, "twice.png").outcome);
    };
    assert_eq!(readings.len(), 2);
    assert_eq!(
        row(&shown, "unread.png").outcome,
        Outcome::CannotRead {
            why: CannotReadWhy::NoText
        }
    );
    let counts = &shown["counts"];
    for (what, n) in [
        ("documents", 9),
        ("kept", 5),
        ("kept_by_hand", 1),
        ("set_aside", 1),
        ("undecided", 3),
        ("suggested", 1),
        ("reads", 3),
        ("not_chosen", 1),
        ("cannot_read", 1),
        ("question_failed", 1),
    ] {
        assert_eq!(counts[what], n, "{what}: {counts}");
    }
    assert_eq!(shown["question"]["text"], QUESTION);
    assert_eq!(shown["sorts"].as_array().unwrap().len(), 1);
    assert_eq!(shown["blockers"].as_array().unwrap().len(), 0, "{shown}");
    assert!(shown["total_usd"].as_f64().unwrap() > 0.0);

    // Two documents kept would be left behind: said, and nothing is made until it is agreed.
    let code = digest(&shown);
    let (ended, _) = d.go_on(&["--approve", &code]).await;
    let refused = ended.unwrap_err();
    assert_eq!(refused.code(), Code::Usage);
    assert!(
        refused.to_string().contains("2 of the documents"),
        "{refused}"
    );
    assert_eq!(d.jobs(), jobs);

    let out = d.path("results");
    let name = "Strikes, summed up";
    let (ended, lines) = d
        .go_on(&[
            "--approve",
            &code,
            "--leave-behind",
            "--out",
            &out,
            "--name",
            name,
        ])
        .await;
    assert_eq!(ended.unwrap(), Code::Done);
    let made = lines.iter().find(|l| l["event"] == "job_created").unwrap();
    assert_eq!(made["files"], 3);
    let (job, record) = d.last();
    assert_eq!(made["selection"], record.id.to_string());
    assert_eq!(job.name, name);

    // The job's sources are the inputs shown, text for text, in the project's order.
    let given: Vec<(&str, &str)> = job
        .sources
        .iter()
        .map(|s| (s.file_name.as_str(), s.sha256.as_str()))
        .collect();
    let inputs: Vec<HandoffDocument> = ["kept.png", "hand.png", "note.txt"]
        .map(|file| row(&shown, file))
        .to_vec();
    let expected: Vec<(&str, &str)> = inputs
        .iter()
        .filter_map(|r| r.outcome.input())
        .map(|i| (i.file_name.as_str(), i.sha256.as_str()))
        .collect();
    let sorted = |mut all: Vec<(&str, &str)>| {
        all.sort_unstable();
        all.into_iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect::<Vec<_>>()
    };
    assert_eq!(sorted(given), sorted(expected));
    assert_eq!(
        d.model.analysed(),
        [NOTE, "hand.png, reading 1", "kept.png, reading 1"]
    );

    // The record says what the preview said, and which source of the job each document is.
    for file in PAGES
        .map(|(name, _)| name)
        .iter()
        .chain(&["note.txt", "later.txt"])
    {
        let (then, now) = (
            row(&shown, file),
            record
                .documents
                .iter()
                .find(|r| r.file_name == *file)
                .unwrap(),
        );
        assert_eq!(then.outcome.input(), now.outcome.input(), "{file}");
        assert_eq!(then.outcome.as_str(), now.outcome.as_str(), "{file}");
        assert_eq!((then.decision, &then.asked), (now.decision, &now.asked));
        if let Outcome::Reads { source_id, .. } = now.outcome {
            assert!(job.sources.iter().any(|s| s.id == source_id), "{file}");
        }
    }

    // And each is tied to its document, where the project shows the result.
    let links = kalamu_core::ProjectStore::links(d.shell.store.as_ref(), d.project).unwrap();
    let mut tied: Vec<DocumentId> = links
        .iter()
        .filter(|l| l.job_id == job.id)
        .map(|l| l.document_id)
        .collect();
    tied.sort();
    let mut expected = ["kept.png", "hand.png", "note.txt"].map(|f| d.document(f));
    expected.sort();
    assert_eq!(tied, expected);
}

/// Two documents both called `note.txt` would be told apart by their ids; here a reading chosen
/// is what settles the one read twice.
#[tokio::test(flavor = "multi_thread")]
async fn the_reading_preferred_is_the_one_given() {
    let mut d = Desk::new().await;
    let second = d.readings[1].to_string();
    d.done(&[
        "projects",
        "prefer",
        PROJECT,
        "twice.png",
        "--task",
        "text-extraction",
        "--job",
        &second[..8],
    ])
    .await;
    let shown = d.shown(&[]).await;
    let given = row(&shown, "twice.png");
    let input = given.outcome.input().unwrap();
    assert!(
        matches!(input.from, InputFrom::Reading { job_id, .. } if job_id == d.readings[1]),
        "{input:?}"
    );
    d.gone_on(&[]).await;
    assert!(d.model.analysed().contains(&"twice.png, reading 2".into()));
}

/// The files themselves when they are asked for: the scan of every document kept, the one
/// nothing was read of included.
#[tokio::test(flavor = "multi_thread")]
async fn the_files_are_given_when_they_are_asked_for() {
    let mut d = Desk::new().await;
    let shown = d.shown(&["--read", "files"]).await;
    assert_eq!(shown["reads"], "files");
    for file in [
        "kept.png",
        "hand.png",
        "twice.png",
        "unread.png",
        "note.txt",
    ] {
        let given = row(&shown, file);
        let input = given.outcome.input().unwrap_or_else(|| panic!("{file}"));
        assert_eq!(input.from, InputFrom::File, "{file}");
        assert_eq!(input.sha256, given.sha256, "{file}");
    }
    let (job, _) = d.gone_on(&["--read", "files"]).await;
    assert_eq!(job.sources.len(), 5);
    assert!(job.sources.iter().all(|s| s.derived_from.is_none()));
}
