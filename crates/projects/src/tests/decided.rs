//! Keep and Set aside as tags over a real job database: given by hand to some documents, read
//! back in the project's view, and given to many when a quick decision is applied, which
//! records how and never overwrites a decision given by hand unless asked.

use kalamu_core::decision::{Group, GroupCounts, Together};
use kalamu_core::{DocumentId, JobId, MemoTarget};

use super::*;

fn words(english: bool) -> DecisionWords {
    let every = [("Kept", "Set aside"), ("Gardé", "Écarté")];
    DecisionWords::new(if english { every[0] } else { every[1] }, &every)
}

fn record(job_id: JobId) -> SortRecord {
    SortRecord {
        job_id,
        job_name: "Box 1932".into(),
        question_set: "Archive pages".into(),
        by: vec![RecordedQuestion {
            key: "handwritten".into(),
            text: "Is this page handwritten?".into(),
            option: None,
            levels: None,
            keep_at: 0.8,
            set_aside_below: 0.3,
            counts: GroupCounts {
                kept: 3,
                check: 0,
                set_aside: 1,
            },
        }],
        together: Together::Every,
        counts: GroupCounts {
            kept: 1,
            check: 2,
            set_aside: 1,
        },
        models: vec!["gemini-decision-2".into()],
        overwrite_by_hand: false,
        clear_check: false,
        measured: None,
        agreement: None,
    }
}

fn placed(documents: &[DocumentId], groups: &[Group]) -> Vec<FilePlaced> {
    documents
        .iter()
        .zip(groups)
        .enumerate()
        .map(|(i, (d, g))| FilePlaced {
            document: *d,
            file_name: format!("page-{i}.png"),
            group: *g,
        })
        .collect()
}

fn tags_of(f: &Fixture, project: ProjectId) -> Vec<Vec<String>> {
    f.projects
        .view(project)
        .unwrap()
        .documents
        .iter()
        .map(|d| d.document.tags.clone())
        .collect()
}

#[test]
fn a_decision_given_by_hand_leaves_one_tag_and_is_read_in_the_view() {
    let f = fixture();
    let p = f.projects.create("Archives", "").unwrap().id;
    let docs = f
        .projects
        .add_documents(p, vec![f.file("a.pdf", "a"), f.file("b.pdf", "b")], None)
        .unwrap();
    f.projects.tag_documents(p, &docs[..1], "Écarté").unwrap();
    let decided = f
        .projects
        .decide(p, &docs, Decide::Keep, &words(true))
        .unwrap();
    assert_eq!(decided.given.as_deref(), Some("Kept"));
    assert_eq!(decided.taken_off, ["Écarté"]);
    assert_eq!(decided.changed, 2);
    assert_eq!(tags_of(&f, p), [vec!["Kept"], vec!["Kept"]]);

    // The project's spelling is kept; clearing takes every decision tag off.
    f.projects.untag_documents(p, &docs[1..], "kept").unwrap();
    f.projects.tag_documents(p, &docs[1..], "letters").unwrap();
    let mut view = f.projects.view(p).unwrap();
    view.read_decisions(&words(false));
    assert_eq!(view.documents[0].decision, Some(TagDecision::Keep));
    assert_eq!(view.documents[1].decision, None);
    let cleared = f
        .projects
        .decide(p, &docs, Decide::Clear, &words(false))
        .unwrap();
    assert_eq!((cleared.given, cleared.changed), (None, 1));
    assert_eq!(
        tags_of(&f, p),
        [Vec::<String>::new(), vec!["letters".into()]]
    );

    // A document of another project is refused.
    let q = f.projects.create("Elsewhere", "").unwrap().id;
    assert!(
        f.projects
            .decide(q, &docs, Decide::Keep, &words(true))
            .is_err()
    );
}

#[test]
fn applying_tags_the_kept_and_set_aside_and_records_how() {
    let f = fixture();
    let p = f.projects.create("Archives", "").unwrap().id;
    let docs = f
        .projects
        .add_documents(
            p,
            vec![
                f.file("a.pdf", "a"),
                f.file("b.pdf", "b"),
                f.file("c.pdf", "c"),
                f.file("d.pdf", "d"),
            ],
            None,
        )
        .unwrap();
    // The third was set aside by hand after a screening; the fourth is kept by hand.
    f.projects
        .decide(p, &docs[2..3], Decide::SetAside, &words(true))
        .unwrap();
    f.projects
        .decide(p, &docs[3..], Decide::Keep, &words(false))
        .unwrap();
    let job = JobId::new();
    let groups = [Group::Kept, Group::SetAside, Group::Kept, Group::Check];
    let applied = f
        .projects
        .apply_sort(p, &record(job), &placed(&docs, &groups), &words(true))
        .unwrap();
    assert_eq!(
        (applied.kept, applied.set_aside, applied.left_by_hand),
        (1, 1, 1)
    );
    assert_eq!(applied.project_name, "Archives");
    assert_eq!(
        tags_of(&f, p),
        [
            vec!["Kept".to_string()],
            vec!["Set aside".into()],
            vec!["Set aside".into()],
            vec!["Gardé".into()]
        ]
    );
    // The record, a memo on the job.
    let memos = f.projects.memos(p, None).unwrap();
    assert_eq!(memos.len(), 1);
    assert_eq!(memos[0].target, MemoTarget::Job { job_id: job });
    assert_eq!(memos[0].title, "Quick decision: Is this page handwritten?");
    let body = &memos[0].body;
    for said in [
        "Question: Is this page handwritten? (handwritten)",
        "Kept at or above: 0.80",
        "Set aside below: 0.30",
        "Every file of the job: Kept: 1 · To check: 2 · Set aside: 1",
        "Answers from: gemini-decision-2",
        "Question set: Archive pages",
        "1 decisions given by hand left as they were",
    ] {
        assert!(body.contains(said), "{said:?} not in {body}");
    }

    // Applied again at other thresholds: the first two change, the hand decisions stay.
    let groups = [Group::SetAside, Group::Kept, Group::Kept, Group::Kept];
    let applied = f
        .projects
        .apply_sort(p, &record(job), &placed(&docs, &groups), &words(true))
        .unwrap();
    // Both hand decisions are left, the one that agrees too.
    assert_eq!(applied.left_by_hand, 2);
    let tags = tags_of(&f, p);
    assert_eq!(tags[0], ["Set aside"]);
    assert_eq!(tags[1], ["Kept"]);
    assert_eq!(tags[2], ["Set aside"]);
    assert_eq!(tags[3], ["Gardé"]);
    assert!(
        f.projects
            .decided_by_hand(p, &words(true))
            .unwrap()
            .contains(&docs[2])
    );

    // Overwriting, asked: the third is kept; to check, asked cleared, the first's goes.
    let mut overwrite = record(job);
    overwrite.overwrite_by_hand = true;
    overwrite.clear_check = true;
    let groups = [Group::Check, Group::Kept, Group::Kept, Group::Check];
    let applied = f
        .projects
        .apply_sort(p, &overwrite, &placed(&docs, &groups), &words(true))
        .unwrap();
    assert_eq!(
        (applied.kept, applied.cleared, applied.overwritten),
        (2, 2, 2)
    );
    let tags = tags_of(&f, p);
    assert!(tags[0].is_empty());
    assert_eq!(tags[2], ["Kept"]);
    assert!(tags[3].is_empty());
    assert_eq!(f.projects.memos(p, None).unwrap().len(), 3);
    // What an application gave is no longer taken for a hand decision.
    assert!(
        f.projects
            .decided_by_hand(p, &words(true))
            .unwrap()
            .is_empty()
    );
}

/// Sorts applied one straight after another, as a script does, are still read in the order
/// they were applied: each record is later than the one before, so the decision the last one
/// gave a document is never taken for one given by hand.
#[test]
fn sorts_applied_within_the_same_millisecond_keep_their_order() {
    let f = fixture();
    let p = f.projects.create("Archives", "").unwrap().id;
    let docs = f
        .projects
        .add_documents(p, vec![f.file("a.pdf", "a"), f.file("b.pdf", "b")], None)
        .unwrap();
    let job = JobId::new();
    for round in 0..40 {
        let groups = if round % 2 == 0 {
            [Group::Kept, Group::SetAside]
        } else {
            [Group::SetAside, Group::Kept]
        };
        let applied = f
            .projects
            .apply_sort(p, &record(job), &placed(&docs, &groups), &words(true))
            .unwrap();
        assert_eq!(applied.left_by_hand, 0, "round {round}");
        assert!(
            f.projects
                .decided_by_hand(p, &words(true))
                .unwrap()
                .is_empty(),
            "round {round}"
        );
    }
    let mut times: Vec<_> = f
        .projects
        .memos(p, None)
        .unwrap()
        .into_iter()
        .map(|m| m.created_at)
        .collect();
    times.sort();
    assert_eq!(times.len(), 40);
    assert!(times.windows(2).all(|pair| pair[0] < pair[1]));
}

/// A decision the researcher gives by hand is theirs even where an application gave the same.
#[test]
fn an_applied_decision_confirmed_by_hand_is_a_decision_by_hand() {
    let f = fixture();
    let p = f.projects.create("Archives", "").unwrap().id;
    let docs = f
        .projects
        .add_documents(p, vec![f.file("a.pdf", "a"), f.file("b.pdf", "b")], None)
        .unwrap();
    let job = JobId::new();
    let apply = |groups: [Group; 2]| {
        f.projects
            .apply_sort(p, &record(job), &placed(&docs, &groups), &words(true))
            .unwrap()
    };
    let by_hand = || f.projects.decided_by_hand(p, &words(true)).unwrap();
    apply([Group::Kept, Group::SetAside]);
    f.projects
        .decide(p, &docs[..1], Decide::Keep, &words(true))
        .unwrap();
    assert_eq!(by_hand().into_iter().collect::<Vec<_>>(), docs[..1]);
    let memos = f.projects.memos(p, None).unwrap();
    assert!(
        memos[0].body.contains("- confirmed by hand: page-0.png"),
        "{}",
        memos[0].body
    );
    assert!(memos[0].body.contains("- set aside: page-1.png"));
    // A later application leaves it, and the other is still the application's.
    let applied = apply([Group::SetAside, Group::Kept]);
    assert_eq!((applied.left_by_hand, applied.kept), (1, 1));
    assert_eq!(by_hand().into_iter().collect::<Vec<_>>(), docs[..1]);
}

/// Several questions: each with what it measured and its thresholds, and what they said together.
#[test]
fn a_record_of_several_questions_says_each_and_how_they_were_taken_together() {
    let f = fixture();
    let p = f.projects.create("Archives", "").unwrap().id;
    let docs = f
        .projects
        .add_documents(p, vec![f.file("a.pdf", "a")], None)
        .unwrap();
    let mut both = record(JobId::new());
    both.by.push(RecordedQuestion {
        key: "sport".into(),
        text: "Is this page about sport?".into(),
        option: Some("no".into()),
        levels: None,
        keep_at: 0.6,
        set_aside_below: 0.5,
        counts: GroupCounts {
            kept: 2,
            check: 2,
            set_aside: 0,
        },
    });
    both.by.push(RecordedQuestion {
        key: "legible".into(),
        text: "How legible is this page?".into(),
        option: None,
        levels: Some(3),
        keep_at: 2.0,
        set_aside_below: 1.5,
        counts: GroupCounts {
            kept: 4,
            check: 0,
            set_aside: 0,
        },
    });
    let apply = |record: &SortRecord| {
        f.projects
            .apply_sort(p, record, &placed(&docs, &[Group::Kept]), &words(true))
            .unwrap();
        f.projects.memos(p, None).unwrap()
    };
    let memos = apply(&both);
    assert_eq!(
        memos[0].title,
        "Quick decision (3 questions): Is this page handwritten?"
    );
    let said = "Sorted by 3 questions together: kept when every one keeps a file, set aside as \
                soon as one sets it aside\n\
                1. Is this page handwritten? (handwritten)\n   \
                Measured by: the probability of yes (for a file of several pages, its page most \
                likely to say yes)\n   \
                Kept at or above: 0.80\n   \
                Set aside below: 0.30\n   \
                Alone: Kept: 3 · To check: 0 · Set aside: 1\n\
                2. Is this page about sport? (sport)\n   \
                Option measured: no\n   \
                Measured by: the probability of no (for a file of several pages, that no page \
                says yes)\n   \
                Kept at or above: 0.60\n   \
                Set aside below: 0.50\n   \
                Alone: Kept: 2 · To check: 2 · Set aside: 0\n\
                3. How legible is this page? (legible)\n   \
                Measured by: the mean level\n   \
                Kept at or above: level 2.0 of 3\n   \
                Set aside below: level 1.5 of 3\n   \
                Alone: Kept: 4 · To check: 0 · Set aside: 0\n\
                Every file of the job: Kept: 1 · To check: 2 · Set aside: 1\n";
    assert!(memos[0].body.contains(said), "{}", memos[0].body);

    both.together = Together::Any;
    let any = apply(&both);
    let said = "kept as soon as one keeps a file, set aside when every one sets it aside";
    assert!(any.iter().any(|memo| memo.body.contains(said)));
}
