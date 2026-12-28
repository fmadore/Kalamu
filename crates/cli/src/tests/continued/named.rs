//! Documents named one by one: what the researcher decided nothing of goes forward because it
//! is named, what they set aside does not, and the next selection of every document kept knows
//! what was given in between.

use kalamu_core::DecidedBy;

use super::*;

#[tokio::test(flavor = "multi_thread")]
async fn a_document_named_goes_forward_whether_it_was_decided_or_not() {
    let mut d = Desk::new().await;
    let named = [
        "--document",
        "kept.png",
        "--document",
        "waiting.png",
        "--document",
        "aside.png",
    ];
    let shown = d.shown(&named).await;
    let rows = shown["documents"].as_array().unwrap();
    assert_eq!(rows.len(), 3, "those named and no other");
    assert_eq!(becomes(&shown, "kept.png"), "read_by_the_job");
    // Nothing was decided of it, which stays so: it is read because it was named.
    let waiting = row(&shown, "waiting.png");
    assert_eq!(waiting.outcome.as_str(), "read_by_the_job");
    assert_eq!(waiting.decision, None);
    assert_eq!(waiting.decided_by, Some(DecidedBy::Named));
    // One set aside is never read, named or not.
    assert_eq!(row(&shown, "aside.png").outcome, Outcome::SetAside);
    let counts = &shown["counts"];
    for (what, n) in [
        ("documents", 3),
        ("kept", 2),
        ("kept_by_hand", 0),
        ("named", 1),
        ("set_aside", 1),
        ("undecided", 0),
        ("reads", 2),
    ] {
        assert_eq!(counts[what], n, "{what}: {counts}");
    }

    let (job, record) = d.gone_on(&named).await;
    assert_eq!(job.sources.len(), 2);
    assert!(record.named);
    assert_eq!(record.documents.len(), 3);
    let (_, lines) = printed(d.cli(&["projects", "continued", PROJECT])).await;
    assert_eq!(lines[0]["selection"]["named"], true);

    // The next selection of every document kept: the one given in between is not given again,
    // and those never given are new, not gone and come back.
    let shown = d.shown(&[]).await;
    assert_eq!(becomes(&shown, "kept.png"), "read_by_an_earlier_job");
    assert_eq!(becomes(&shown, "note.txt"), "read_by_the_job");
    let since = &shown["since"];
    assert_eq!(since["handoff_id"], record.id.to_string());
    let removed = since["removed"].as_array().unwrap();
    assert_eq!(removed.len(), 1, "{since}");
    assert_eq!(removed[0]["title"], "waiting");
    assert_eq!(removed[0]["why"], "undecided");
}

/// A selection of every document kept, then one of a document named, then every one again: what
/// is new is told from the last selection of them all, and nothing is read twice.
#[tokio::test(flavor = "multi_thread")]
async fn what_was_named_in_between_is_neither_new_nor_read_twice() {
    let mut d = Desk::new().await;
    let (_, whole) = d.gone_on(&[]).await;
    let (_, named) = d.gone_on(&["--document", "later.txt"]).await;
    assert_eq!(named.earlier, Some(whole.id));
    d.done(&["projects", "decide", PROJECT, "keep", "later.txt"])
        .await;
    let calls = d.model.calls();
    let shown = d.shown(&[]).await;
    let since = &shown["since"];
    assert_eq!(since["handoff_id"], whole.id.to_string());
    assert_eq!(since["added"].as_array().unwrap().len(), 0, "{since}");
    let Outcome::ReadBefore { job_id, .. } = row(&shown, "later.txt").outcome else {
        panic!("{:?}", row(&shown, "later.txt").outcome);
    };
    assert_eq!(job_id, named.job_id);
    assert_eq!(shown["counts"]["reads"], 0);
    assert_eq!(d.model.calls(), calls);
}
