use std::collections::HashSet;

use super::*;

fn input(text: &str) -> HandoffInput {
    HandoffInput {
        from: InputFrom::File,
        file_name: "a.txt".into(),
        sha256: sha256_hex(text.as_bytes()),
        missing: Vec::new(),
        prepared: None,
    }
}

fn reads(text: &str) -> Outcome {
    Outcome::Reads {
        source_id: SourceId::new(),
        input: input(text),
    }
}

fn row(title: &str, decision: Option<TagDecision>, outcome: Outcome) -> HandoffDocument {
    HandoffDocument {
        document_id: DocumentId::new(),
        title: title.into(),
        file_name: format!("{title}.pdf"),
        sha256: sha256_hex(title.as_bytes()),
        decision,
        decided_by: decision
            .filter(|d| *d != TagDecision::Both)
            .map(|_| DecidedBy::Hand),
        asked: None,
        changed: false,
        outcome,
    }
}

fn kept(title: &str, text: &str) -> HandoffDocument {
    row(title, Some(TagDecision::Keep), reads(text))
}

fn pipeline(version: &str) -> HandoffPipeline {
    HandoffPipeline {
        id: "p1".into(),
        name: "Evidence".into(),
        task: Task::Analysis,
        saved_at: Timestamp(0),
        version: version.into(),
        setups: vec![HandoffSetup {
            provider: ProviderId::new("fake"),
            model: "fake-model".into(),
            prompt_name: "Evidence".into(),
            prompt: "abc".into(),
            leaves: true,
            combines: false,
        }],
    }
}

fn handoff(documents: Vec<HandoffDocument>, version: &str) -> Handoff {
    Handoff {
        id: HandoffId::new(),
        project_id: ProjectId::new(),
        approved_at: Timestamp(1),
        job_id: JobId::new(),
        job_name: "Evidence".into(),
        collection: None,
        reads: HandoffReads::Texts,
        question: None,
        sorts: Vec::new(),
        pipeline: pipeline(version),
        earlier: None,
        named: false,
        documents,
    }
}

fn shown<'a>(documents: &'a [HandoffDocument], pipeline: &'a HandoffPipeline) -> Shown<'a> {
    Shown {
        reads: HandoffReads::Texts,
        question: None,
        sorts: &[],
        pipeline,
        total_usd: Some(1.25),
        documents,
    }
}

/// Every source of an earlier job was read.
fn all_read(_: JobId, _: SourceId) -> EarlierRead {
    EarlierRead::Read
}

#[test]
fn each_document_is_counted_once_by_its_decision_and_once_by_what_becomes_of_it() {
    let failed = || {
        Some(AskedOf::Failed {
            job_id: JobId::new(),
        })
    };
    let mut by_sort = kept("b", "b");
    by_sort.decided_by = Some(DecidedBy::Sort {
        memo_id: MemoId::new(),
    });
    by_sort.changed = true;
    let mut unread = row("c", None, Outcome::Undecided);
    unread.asked = failed();
    let mut kept_unread = row(
        "d",
        Some(TagDecision::Keep),
        Outcome::CannotRead {
            why: CannotReadWhy::NoText,
        },
    );
    kept_unread.asked = failed();
    let mut suggested = row("h", None, Outcome::Undecided);
    suggested.asked = Some(AskedOf::Answer {
        job_id: JobId::new(),
        value: "Likely".into(),
    });
    // Answered too, but what waits there is a conflict, not a suggestion.
    let mut both = row("f", Some(TagDecision::Both), Outcome::Undecided);
    both.asked = suggested.asked.clone();
    let documents = [
        kept("a", "a"),
        by_sort,
        unread,
        kept_unread,
        row("e", Some(TagDecision::SetAside), Outcome::SetAside),
        both,
        row(
            "g",
            Some(TagDecision::Keep),
            Outcome::NoReadingChosen {
                readings: Vec::new(),
            },
        ),
        suggested,
    ];
    let n = HandoffCounts::of(&documents);
    assert_eq!(
        n,
        HandoffCounts {
            documents: 8,
            kept: 4,
            kept_by_hand: 3,
            named: 0,
            set_aside: 1,
            set_aside_by_hand: 1,
            undecided: 3,
            suggested: 1,
            contradictory: 1,
            reads: 2,
            read_before: 0,
            not_chosen: 1,
            cannot_read: 1,
            question_failed: 2,
            changed: 1,
        }
    );
    assert_eq!(n.kept + n.set_aside + n.undecided, n.documents);
    assert_eq!(n.reads + n.read_before + n.left_behind(), n.kept);
}

#[test]
fn a_later_run_says_what_came_what_went_and_what_reads_otherwise() {
    let (same, corrected, gone, aside) = (
        kept("same", "one"),
        kept("corrected", "two"),
        kept("gone", "three"),
        kept("aside", "four"),
    );
    let earlier = handoff(
        vec![same.clone(), corrected.clone(), gone.clone(), aside.clone()],
        "v1",
    );
    let mut now = vec![
        HandoffDocument {
            outcome: reads("one"),
            ..same.clone()
        },
        HandoffDocument {
            outcome: reads("two, corrected"),
            ..corrected.clone()
        },
        HandoffDocument {
            decision: Some(TagDecision::SetAside),
            outcome: Outcome::SetAside,
            ..aside.clone()
        },
        kept("new", "five"),
    ];
    let said = compare(&earlier.clone().into(), "v1", false, all_read, &mut now);
    assert_eq!(said.added, [now[3].document_id]);
    assert_eq!(said.changed, [corrected.document_id]);
    assert_eq!(said.unchanged, [same.document_id]);
    let removed: Vec<_> = said
        .removed
        .iter()
        .map(|r| (r.title.as_str(), r.why))
        .collect();
    assert_eq!(
        removed,
        [("aside", RemovedWhy::SetAside), ("gone", RemovedWhy::Gone)]
    );
    assert!(!said.pipeline_changed);

    // The unchanged one was read by the earlier job, which is said; the others are read now.
    let Outcome::ReadBefore {
        job_id,
        source_id,
        waiting: false,
        ..
    } = &now[0].outcome
    else {
        panic!("{:?}", now[0].outcome);
    };
    let Outcome::Reads { source_id: was, .. } = &same.outcome else {
        unreachable!();
    };
    assert_eq!((*job_id, source_id), (earlier.job_id, was));
    assert_eq!(HandoffCounts::of(&now).reads, 2);

    // A third run is compared with the second, which knows who read the unchanged one.
    let second = handoff(now.clone(), "v1");
    let third = compare(&second.clone().into(), "v1", false, all_read, &mut now[..1]);
    assert_eq!(third.unchanged, [same.document_id]);
    assert_eq!(second.given()[&same.document_id].0, earlier.job_id);
}

/// What came of the earlier job is asked source by source: one it has yet to read is left to
/// it, one it could not read goes again.
#[test]
fn a_document_the_earlier_job_could_not_read_goes_again() {
    let (failed, waiting) = (kept("failed", "one"), kept("waiting", "two"));
    let earlier = handoff(vec![failed.clone(), waiting.clone()], "v1");
    let source = |d: &HandoffDocument| match d.outcome {
        Outcome::Reads { source_id, .. } => source_id,
        _ => unreachable!(),
    };
    let it_failed = source(&failed);
    let mut now = vec![failed.clone(), waiting.clone()];
    let said = compare(
        &earlier.clone().into(),
        "v1",
        false,
        |job, source| {
            assert_eq!(job, earlier.job_id);
            if source == it_failed {
                EarlierRead::Unread
            } else {
                EarlierRead::Waiting
            }
        },
        &mut now,
    );
    assert_eq!(said.unread, [failed.document_id]);
    assert_eq!(said.unchanged, [waiting.document_id]);
    assert!(matches!(now[0].outcome, Outcome::Reads { .. }));
    assert!(matches!(
        now[1].outcome,
        Outcome::ReadBefore { waiting: true, .. }
    ));
}

/// Given again only when asked, or when the pipeline asks something else.
#[test]
fn unchanged_documents_go_again_when_asked_or_when_the_pipeline_asks_otherwise() {
    let document = kept("a", "one");
    let earlier = handoff(vec![document.clone()], "v1");
    for (version, again) in [("v1", true), ("v2", false)] {
        let mut now = [document.clone()];
        let said = compare(&earlier.clone().into(), version, again, all_read, &mut now);
        assert_eq!(said.unchanged, [document.document_id]);
        assert_eq!(said.pipeline_changed, version == "v2");
        assert!(matches!(now[0].outcome, Outcome::Reads { .. }), "{version}");
    }
}

/// Documents named one by one (#675), one of them with no decision, are a selection of their
/// own, and the next selection of every document kept knows what they were given.
#[test]
fn documents_named_one_by_one_are_known_to_the_runs_after() {
    let (read, missing, undecided) = (
        kept("read", "one"),
        kept("missing", "two"),
        row("undecided", None, reads("three")),
    );
    let whole = handoff(vec![read.clone()], "v1");
    let named = Handoff {
        named: true,
        documents: vec![
            missing.clone(),
            HandoffDocument {
                decided_by: Some(DecidedBy::Named),
                ..undecided.clone()
            },
        ],
        ..handoff(Vec::new(), "v2")
    };
    let n = named.summary().counts;
    assert_eq!((n.documents, n.kept, n.kept_by_hand, n.named), (2, 2, 1, 1));

    // The pipeline asks otherwise since the first run, and not since the second: what the
    // first was given goes again, what the second was given does not.
    let earlier = Earlier {
        last: whole.clone(),
        named: vec![named.clone()],
    };
    let mut now = [
        read.clone(),
        missing.clone(),
        row("undecided", None, Outcome::Undecided),
    ];
    now[2].document_id = undecided.document_id;
    let said = compare(&earlier, "v2", false, all_read, &mut now);
    assert_eq!(said.handoff_id, whole.id);
    assert!(said.pipeline_changed);
    assert_eq!(said.unchanged, [read.document_id, missing.document_id]);
    assert!(matches!(now[0].outcome, Outcome::Reads { .. }));
    assert!(matches!(now[1].outcome, Outcome::ReadBefore { job_id, .. } if job_id == named.job_id));
    assert_eq!(said.removed[0].why, RemovedWhy::Undecided);

    // One document named: the others are neither gone nor new.
    let alone = earlier.only(&HashSet::from([missing.document_id]));
    let said = compare(&alone, "v2", false, all_read, &mut [missing.clone()]);
    assert_eq!(said.unchanged, [missing.document_id]);
    assert!(said.removed.is_empty() && !said.pipeline_changed);
}

/// Each thing shown before approving changes the digest; the sources' ids, made anew each time
/// the selection is gathered, do not.
#[test]
fn the_digest_follows_what_was_shown() {
    let p = pipeline("v1");
    let documents = vec![
        kept("a", "one"),
        row("b", None, Outcome::Undecided),
        row("c", Some(TagDecision::SetAside), Outcome::SetAside),
    ];
    let first = digest(&shown(&documents, &p));
    let seen = |change: &dyn Fn(&mut Vec<HandoffDocument>)| {
        let mut documents = documents.clone();
        change(&mut documents);
        digest(&shown(&documents, &p))
    };
    assert_eq!(seen(&|d| d[0].outcome = reads("one")), first);

    assert_ne!(seen(&|d| d[0].outcome = reads("one, corrected")), first);
    assert_ne!(
        seen(&|d| {
            d[1].decision = Some(TagDecision::SetAside);
            d[1].outcome = Outcome::SetAside;
        }),
        first
    );
    assert_ne!(
        seen(&|d| {
            d[2].decided_by = Some(DecidedBy::Sort {
                memo_id: MemoId::new(),
            });
        }),
        first
    );
    assert_ne!(seen(&|d| d[0].changed = true), first);
    assert_ne!(
        seen(&|d| {
            d.pop();
        }),
        first
    );

    let other = pipeline("v2");
    assert_ne!(digest(&shown(&documents, &other)), first);
    let mut here = pipeline("v1");
    here.setups[0].leaves = false;
    assert_ne!(digest(&shown(&documents, &here)), first);
    let files = Shown {
        reads: HandoffReads::Files,
        ..shown(&documents, &p)
    };
    assert_ne!(digest(&files), first);
    let dearer = Shown {
        total_usd: Some(2.5),
        ..shown(&documents, &p)
    };
    assert_ne!(digest(&dearer), first);
}

#[test]
fn a_record_is_read_back_as_it_was_written() {
    let mut document = kept("a", "one");
    document.asked = Some(AskedOf::Decision {
        job_id: JobId::new(),
        said: Said::YesNo {
            answer: true,
            yes: 0.93,
            sure: 0.93,
        },
    });
    let record = handoff(vec![document, row("b", None, Outcome::Undecided)], "v1");
    let json = serde_json::to_string(&record).unwrap();
    assert_eq!(serde_json::from_str::<Handoff>(&json).unwrap(), record);
    // One document of a large project says no more than it has to.
    let undecided = serde_json::to_value(&record.documents[1]).unwrap();
    let said: Vec<&String> = undecided.as_object().unwrap().keys().collect();
    assert_eq!(
        said,
        ["document_id", "file_name", "outcome", "sha256", "title"]
    );
}

/// A correction never reads an earlier correction, and what reads pages is given pages.
#[test]
fn what_a_pipeline_is_given_follows_its_task() {
    assert_eq!(text_tasks(Task::Analysis), TEXT_TASKS);
    assert!(!text_tasks(Task::TextCorrection).contains(&Task::TextCorrection));
    assert_eq!(text_tasks(Task::TextCorrection).len(), TEXT_TASKS.len() - 1);
    for task in Task::ALL {
        let offered = HandoffReads::offered(task);
        assert_eq!(
            offered.contains(&HandoffReads::Texts),
            task.reads_source(crate::InputKind::Text),
            "{task:?}"
        );
        assert!(offered.contains(&HandoffReads::Files));
    }
}
