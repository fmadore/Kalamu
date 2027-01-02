//! A reviewed selection gathered for a pipeline (#671): whose each decision is, what a question
//! asked of the documents said of each, and the text each would be read in, none ever chosen
//! for the researcher.

use kalamu_core::decision::{
    Group, GroupCounts, Question, QuestionKind, QuestionRead, Said, Together,
};
use kalamu_core::{
    AskedOf, DecidedBy, DocumentId, InputFrom, JobId, QuestionSet, SourceId, TagDecision,
};

use super::*;
use crate::{DecisionsSaid, ReadIn, Reviewed};

fn words() -> DecisionWords {
    let every = [("Kept", "Set aside"), ("Gardé", "Écarté")];
    DecisionWords::new(every[0], &every)
}

fn sorted(job_id: JobId, question: &str) -> SortRecord {
    SortRecord {
        job_id,
        job_name: "Box 1932".into(),
        question_set: "Archive pages".into(),
        by: vec![RecordedQuestion {
            key: "handwritten".into(),
            text: question.into(),
            option: None,
            levels: None,
            keep_at: 0.8,
            set_aside_below: 0.3,
            counts: GroupCounts::default(),
        }],
        together: Together::Every,
        counts: GroupCounts {
            kept: 1,
            check: 0,
            set_aside: 1,
        },
        models: vec!["gemini-decision-2".into()],
        overwrite_by_hand: false,
        clear_check: false,
        measured: None,
        agreement: None,
    }
}

fn placed(document: DocumentId, group: Group) -> FilePlaced {
    FilePlaced {
        document,
        file_name: "page.png".into(),
        group,
    }
}

impl Fixture {
    fn project_of(&self, sources: &[SourceFile]) -> (ProjectId, Vec<DocumentId>) {
        let p = self.projects.create("Archives", "").unwrap().id;
        let docs = self
            .projects
            .add_documents(p, sources.to_vec(), None)
            .unwrap();
        (p, docs)
    }

    fn piece(&self, job: &Job, source: SourceId, status: PieceStatus) {
        self.store
            .upsert_piece(&PieceState {
                job_id: job.id,
                setup_id: job.setups[0].id,
                source_id: source,
                index: 0,
                piece: PieceRef::Whole,
                status,
                cache_key: None,
                error: None,
                reason: None,
                attempts: 1,
                updated_at: Timestamp::now(),
                alone: false,
            })
            .unwrap();
    }

    /// A quick decision's job asking `questions` of `sources`, read at `detail`.
    fn deciding(&self, sources: Vec<SourceFile>, questions: &[&str], detail: &str) -> Job {
        // Jobs are told apart by when they were made.
        std::thread::sleep(std::time::Duration::from_millis(3));
        let mut job = self.job(Task::QuickDecision, Vec::new());
        self.store.delete_job(job.id).unwrap();
        job.sources = sources;
        job.setups[0].options.resolution = Some(detail.into());
        job.setups[0].options.questions = Some(QuestionSet {
            questions: questions
                .iter()
                .enumerate()
                .map(|(i, q)| Question {
                    key: format!("q{i}"),
                    instructions: (*q).into(),
                    kind: QuestionKind::YesNo {
                        yes: None,
                        no: None,
                    },
                })
                .collect(),
        });
        self.store.create_job(&job).unwrap();
        job
    }
}

fn of(reviewed: &Reviewed, document: DocumentId) -> Option<(TagDecision, Option<DecidedBy>)> {
    reviewed.decisions(&words()).0.get(&document).copied()
}

#[test]
fn a_decision_is_the_researchers_by_hand_or_by_the_thresholds_that_gave_it() {
    let f = fixture();
    let (p, docs) = f.project_of(&[
        f.file("a.png", "a"),
        f.file("b.png", "b"),
        f.file("c.png", "c"),
        f.file("d.png", "d"),
        f.file("e.png", "e"),
    ]);
    let (first, second) = (JobId::new(), JobId::new());
    let apply = |job, question: &str, files: &[FilePlaced]| {
        f.projects
            .apply_sort(p, &sorted(job, question), files, &words())
            .unwrap()
            .memo
            .unwrap()
    };
    // The first record decides two, one of which the second decides again; the third document is
    // kept by hand, and the fourth carries both decisions.
    let earlier = apply(
        first,
        "Is it a letter?",
        &[placed(docs[0], Group::Kept), placed(docs[1], Group::Kept)],
    );
    let later = apply(
        second,
        "Is it handwritten?",
        &[placed(docs[1], Group::SetAside)],
    );
    f.projects
        .decide(p, &docs[2..3], Decide::Keep, &words())
        .unwrap();
    f.projects.tag_documents(p, &docs[3..4], "Kept").unwrap();
    f.projects.tag_documents(p, &docs[3..4], "Écarté").unwrap();

    let reviewed = f.projects.reviewed(p, None).unwrap();
    let by = |memo_id| Some(DecidedBy::Sort { memo_id });
    assert_eq!(
        of(&reviewed, docs[0]),
        Some((TagDecision::Keep, by(earlier)))
    );
    assert_eq!(
        of(&reviewed, docs[1]),
        Some((TagDecision::SetAside, by(later)))
    );
    assert_eq!(
        of(&reviewed, docs[2]),
        Some((TagDecision::Keep, Some(DecidedBy::Hand)))
    );
    assert_eq!(of(&reviewed, docs[3]), Some((TagDecision::Both, None)));
    assert_eq!(of(&reviewed, docs[4]), None);
    let (_, sorts) = reviewed.decisions(&words());
    assert_eq!(
        sorts.iter().map(|s| s.memo_id).collect::<Vec<_>>(),
        [earlier, later]
    );
    assert_eq!(sorts[1].job_id, second);
    assert!(sorts[1].text.contains("0.80"), "{}", sorts[1].text);
    assert!(
        !sorts[1].text.contains(&docs[1].to_string()),
        "the thresholds, not the list of documents: {}",
        sorts[1].text
    );

    // Decided by hand since, a document is no longer the thresholds'; a record none of these
    // documents' decisions comes from is not told.
    f.projects
        .decide(p, &docs[1..2], Decide::SetAside, &words())
        .unwrap();
    let reviewed = f.projects.reviewed(p, None).unwrap();
    assert_eq!(
        of(&reviewed, docs[1]),
        Some((TagDecision::SetAside, Some(DecidedBy::Hand)))
    );
    let (_, sorts) = reviewed.decisions(&words());
    assert_eq!(sorts.len(), 1);
    assert_eq!(sorts[0].memo_id, earlier);
}

#[test]
fn a_collection_is_a_selection_of_its_own() {
    let f = fixture();
    let (p, docs) = f.project_of(&[f.file("a.png", "a"), f.file("b.png", "b")]);
    let letters = f.projects.create_collection(p, "Letters").unwrap();
    f.projects
        .add_to_collection(p, letters.id, &docs[1..])
        .unwrap();
    f.projects.decide(p, &docs, Decide::Keep, &words()).unwrap();
    let reviewed = f.projects.reviewed(p, Some(letters.id)).unwrap();
    assert_eq!(reviewed.documents().len(), 1);
    assert_eq!(reviewed.documents()[0].id, docs[1]);
    assert_eq!(reviewed.collection().as_ref().unwrap().name, "Letters");
    assert_eq!(of(&reviewed, docs[0]), None, "not in it");
    // A collection of another project is refused.
    let elsewhere = f.projects.create("Elsewhere", "").unwrap().id;
    assert!(f.projects.reviewed(elsewhere, Some(letters.id)).is_err());
}

/// A question asked twice: answered, answered again otherwise, failed, waiting, and failed the
/// second time after an answer the first.
#[test]
fn a_question_says_what_was_answered_what_failed_and_what_waits() {
    let f = fixture();
    let sources: Vec<SourceFile> = ["a", "b", "c", "d", "e", "f"]
        .map(|n| f.file(&format!("{n}.txt"), n))
        .to_vec();
    let (p, docs) = f.project_of(&sources);
    let first = f.screening(
        vec![sources[0].clone(), sources[1].clone(), sources[4].clone()],
        &["Relevant", "Unsure", "Not relevant"],
    );
    std::thread::sleep(std::time::Duration::from_millis(3));
    // The second job was stopped with one document left to read.
    let second = f.screening(
        vec![
            sources[1].clone(),
            sources[2].clone(),
            sources[3].clone(),
            sources[4].clone(),
        ],
        &["Relevant"],
    );
    f.piece(&second, sources[2].id, PieceStatus::Failed);
    f.piece(&second, sources[3].id, PieceStatus::Pending);
    f.piece(&second, sources[4].id, PieceStatus::Failed);
    f.store
        .set_job_status(second.id, JobStatus::Paused)
        .unwrap();
    f.projects
        .link_jobs(p, &[first.id, second.id], None)
        .unwrap();

    let reviewed = f.projects.reviewed(p, None).unwrap();
    let questions = reviewed.questions();
    assert_eq!(questions.len(), 1, "asked alike twice");
    let asked = &questions[0];
    assert_eq!(asked.question.text, "Women traders at the market");
    assert_eq!(asked.question.job_id, second.id);
    assert_eq!(asked.question.first_asked, first.created_at);
    assert_eq!(
        asked.by,
        [
            (second.id, second.setups[0].id),
            (first.id, first.setups[0].id)
        ]
    );
    let answers = reviewed.answers(asked, &DecisionsSaid::new());
    let said = |i: usize| answers.get(&docs[i]).map(|a| a.of.clone());
    let answer = |job: &Job, value: &str| {
        Some(AskedOf::Answer {
            job_id: job.id,
            value: value.into(),
        })
    };
    assert_eq!(said(0), answer(&first, "Relevant"));
    assert_eq!(said(1), answer(&second, "Relevant"), "the newest counts");
    assert_eq!(said(2), Some(AskedOf::Failed { job_id: second.id }));
    assert_eq!(said(3), Some(AskedOf::Waiting { job_id: second.id }));
    assert_eq!(
        said(4),
        answer(&first, "Not relevant"),
        "an answer stands before a later failure"
    );
    assert_eq!(said(5), None, "never asked");
    assert_eq!(answers[&docs[4]].source.id, sources[4].id);

    // Stopped for good, what was left is no longer waited for.
    f.store
        .set_job_status(second.id, JobStatus::Cancelled)
        .unwrap();
    let reviewed = f.projects.reviewed(p, None).unwrap();
    let answers = reviewed.answers(&reviewed.questions()[0], &DecisionsSaid::new());
    assert_eq!(answers[&docs[3]].of, AskedOf::Failed { job_id: second.id });
}

#[test]
fn a_quick_decision_asked_again_alike_is_one_question() {
    let f = fixture();
    let sources: Vec<SourceFile> = ["a", "b", "c"]
        .map(|n| f.file(&format!("{n}.png"), n))
        .to_vec();
    let (p, docs) = f.project_of(&sources);
    let both = ["Is it a letter?", "Is it handwritten?"];
    let first = f.deciding(sources[..2].to_vec(), &both, "high");
    let again = f.deciding(sources[1..].to_vec(), &both, "high");
    let finer = f.deciding(sources[..1].to_vec(), &both[1..], "low");
    f.projects
        .link_jobs(p, &[first.id, again.id, finer.id], None)
        .unwrap();
    let reviewed = f.projects.reviewed(p, None).unwrap();
    let asked = reviewed.questions();
    let texts: Vec<(&str, JobId, usize)> = asked
        .iter()
        .map(|q| (q.question.text.as_str(), q.question.job_id, q.by.len()))
        .collect();
    assert_eq!(
        texts,
        [
            ("Is it handwritten?", finer.id, 1),
            ("Is it a letter?", again.id, 2),
            ("Is it handwritten?", again.id, 2),
        ],
        "the one asked last first, a job's in its order"
    );

    // What the engine read of each: a file blocked gives no answer.
    let yes = |yes: f64| Said::YesNo {
        answer: yes >= 0.5,
        yes,
        sure: yes.max(1.0 - yes),
    };
    let read = |said: Option<Said>| {
        vec![QuestionRead {
            key: "q0".into(),
            said,
            piece: None,
        }]
    };
    let place = |job: &Job, source: &SourceFile| (job.id, job.setups[0].id, source.id);
    let said: DecisionsSaid = [
        (place(&first, &sources[0]), read(Some(yes(0.9)))),
        (place(&first, &sources[1]), read(Some(yes(0.2)))),
        (place(&again, &sources[1]), read(Some(yes(0.4)))),
        (place(&again, &sources[2]), read(None)),
    ]
    .into();
    let answers = reviewed.answers(&asked[1], &said);
    let probability = |i: usize| match &answers[&docs[i]].of {
        AskedOf::Decision {
            job_id,
            said: Said::YesNo { yes, .. },
        } => (*job_id, *yes),
        other => panic!("{other:?}"),
    };
    assert_eq!(probability(0), (first.id, 0.9));
    assert_eq!(probability(1), (again.id, 0.4));
    assert_eq!(answers[&docs[2]].of, AskedOf::Failed { job_id: again.id });
}

#[test]
fn a_document_s_text_is_the_reading_preferred_or_the_only_one() {
    let f = fixture();
    let sources: Vec<SourceFile> = ["read", "twice", "unread", "corrected"]
        .map(|n| f.file(&format!("{n}.pdf"), n))
        .to_vec();
    let (p, docs) = f.project_of(&sources);
    let extraction = f.job(
        Task::TextExtraction,
        vec![sources[0].clone(), sources[1].clone(), sources[3].clone()],
    );
    let again = f.job(Task::TextExtraction, vec![sources[1].clone()]);
    let correction = f.job(Task::TextCorrection, vec![sources[3].clone()]);
    f.projects
        .link_jobs(p, &[extraction.id, again.id, correction.id], None)
        .unwrap();
    let from = |job: &Job, source: &SourceFile| InputFrom::Reading {
        job_id: job.id,
        setup_id: job.setups[0].id,
        source_id: source.id,
        job_name: job.name.clone(),
        task: job.task,
        model: job.setups[0].model.clone(),
    };
    let reviewed = f.projects.reviewed(p, None).unwrap();
    let analysis = |i: usize| reviewed.text_of(docs[i], Task::Analysis);
    assert_eq!(analysis(0), ReadIn::Text(from(&extraction, &sources[0])));
    assert_eq!(
        analysis(1),
        ReadIn::Several(vec![
            from(&extraction, &sources[1]),
            from(&again, &sources[1])
        ])
    );
    assert_eq!(analysis(2), ReadIn::Nothing);
    assert_eq!(analysis(3), ReadIn::Text(from(&correction, &sources[3])));
    // A correction is given what was read of the pages, never its own earlier work.
    assert_eq!(
        reviewed.text_of(docs[3], Task::TextCorrection),
        ReadIn::Text(from(&extraction, &sources[3]))
    );
    assert_eq!(reviewed.read_by(docs[0]), [ProviderId::new("gemini")]);
    assert_eq!(reviewed.read_by(docs[2]), Vec::<ProviderId>::new());

    f.projects
        .set_preferred(
            p,
            docs[1],
            Task::TextExtraction,
            Some((again.id, again.setups[0].id)),
        )
        .unwrap();
    let reviewed = f.projects.reviewed(p, None).unwrap();
    assert_eq!(
        reviewed.text_of(docs[1], Task::Analysis),
        ReadIn::Text(from(&again, &sources[1]))
    );
}

/// An answer read from a text file's own words, which has been read into text since: the
/// question was asked of another text than the document's now.
#[test]
fn an_answer_says_when_its_document_is_read_otherwise_now() {
    let f = fixture();
    let mut own = f.file("notes.txt", "a");
    own.kind = InputKind::Text;
    let (p, docs) = f.project_of(std::slice::from_ref(&own));
    let asked = f.screening(vec![own.clone()], &["Relevant"]);
    f.projects.link_job(p, asked.id, None).unwrap();
    let again = |f: &Fixture| {
        let reviewed = f.projects.reviewed(p, None).unwrap();
        let questions = reviewed.questions();
        reviewed.answers(&questions[0], &DecisionsSaid::new())[&docs[0]].read_again
    };
    assert!(!again(&f));
    let corrected = f.job(Task::TextCorrection, vec![own]);
    f.projects.link_job(p, corrected.id, None).unwrap();
    assert!(again(&f));
}
