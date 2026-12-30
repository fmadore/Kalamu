//! A document of two projects, one of them kept on this computer: what the other one sends of
//! its texts outside a job (a synthesis, a brief, an answer from its passages, its search by
//! meaning prepared), or sums up in one (its dictionary's proposals), is refused as soon as some
//! of it was read from that document, and what was read from its other documents goes on.

use kalamu_core::test_support::WatchedStore;
use kalamu_core::{Document, ProjectStore};

use super::*;
use crate::{CrossPassage, NextInterviewRequest, ReadFrom, SharedDocument, ThemeSynthesisRequest};

/// *Entretiens*, kept, and *Presse*, which is not, with one document in both (`shared`) and one
/// in *Presse* alone (`own`), each read by a job of *Presse*'s.
struct Shared {
    k: Kept,
    open: ProjectId,
    shared: SourceFile,
    own: SourceFile,
    job: Job,
}

async fn shared() -> Shared {
    let k = kept();
    k.f.priced();
    let (shared, own) = (k.f.pdf("entretien.pdf", 1), k.f.pdf("journal.pdf", 2));
    k.add(&shared);
    let open = k
        .projects
        .create("Presse", "")
        .unwrap_or_else(|e| panic!("{e}"))
        .id;
    let job =
        k.f.new_job(vec![shared.clone(), own.clone()], &["priced-model"]);
    assert_eq!(k.f.run(job.id).await, JobStatus::Completed);
    k.projects
        .link_job(open, job.id, None)
        .unwrap_or_else(|e| panic!("{e}"));
    k.keep(true);
    Shared {
        k,
        open,
        shared,
        own,
        job,
    }
}

impl Shared {
    fn read(&self, sources: &[&SourceFile]) -> ReadFrom {
        ReadFrom::Results(sources.iter().map(|s| (self.job.id, s.id)).collect())
    }

    fn synthesis(&self, read_from: ReadFrom) -> ThemeSynthesisRequest {
        ThemeSynthesisRequest {
            project_id: self.open,
            read_from,
            theme: "Land".into(),
            passages: vec![CrossPassage {
                document_name: "Awa".into(),
                speaker: Some("Awa".into()),
                turn: Some(1),
                quote: "The land was shared.".into(),
                description: None,
            }],
            language: None,
            provider: ProviderId::new("fake"),
            model: "priced-model".into(),
            counter_reading: false,
        }
    }

    fn brief(&self, read_from: ReadFrom) -> NextInterviewRequest {
        NextInterviewRequest {
            project_id: self.open,
            read_from,
            research_question: None,
            guide: None,
            covered_themes: vec![("Land".into(), 1)],
            absent_guide_themes: Vec::new(),
            unexplored_leads: Vec::new(),
            language: None,
            provider: ProviderId::new("fake"),
            model: "priced-model".into(),
        }
    }

    /// The document in both projects, as *Presse* has it.
    fn document(&self) -> Document {
        let documents = self.k.f.store.documents(self.open).unwrap_or_default();
        documents
            .into_iter()
            .find(|d| d.source.sha256 == self.shared.sha256)
            .unwrap_or_else(|| panic!("in the project"))
    }
}

/// The document both projects have, as the refusal names it with the kept project.
fn named<T: std::fmt::Debug>(result: Result<T, EngineError>) -> SharedDocument {
    match result {
        Err(e @ EngineError::KeptHere { .. }) => {
            assert_eq!(e.code(), "project.kept_here");
            let said = e.to_string();
            assert!(
                said.contains("also in “Entretiens”, which is kept"),
                "{said}"
            );
            let EngineError::KeptHere { document, .. } = e else {
                unreachable!()
            };
            document.unwrap_or_else(|| panic!("no document named: {said}"))
        }
        other => panic!("not refused as kept on this computer: {other:?}"),
    }
}

#[tokio::test]
async fn a_synthesis_or_a_brief_read_from_a_kept_project_s_document_is_refused_in_another() {
    let s = shared().await;
    let engine = &s.k.f.engine;
    let calls = s.k.f.fake.calls();
    let both = SharedDocument {
        title: s.document().title,
        others: 0,
    };
    for from in [
        s.read(&[&s.shared]),
        s.read(&[&s.own, &s.shared]),
        // Not said what it was read from: every document of the project.
        ReadFrom::Project,
    ] {
        let asked = s.synthesis(from.clone());
        assert_eq!(named(engine.estimate_theme_synthesis(&asked)), both);
        assert_eq!(named(engine.synthesise_theme("ask", asked).await), both);
        let asked = s.brief(from);
        assert_eq!(named(engine.estimate_next_interview(&asked)), both);
        assert_eq!(named(engine.next_interview_brief("ask", asked).await), both);
    }
    assert_eq!(s.k.f.fake.calls(), calls, "nothing sent");

    // What was read from the project's other document goes on, and all of it once lifted.
    let own = s.read(&[&s.own]);
    assert!(
        engine
            .synthesise_theme("ask", s.synthesis(own.clone()))
            .await
            .is_ok()
    );
    assert!(
        engine
            .next_interview_brief("ask", s.brief(own))
            .await
            .is_ok()
    );
    assert_eq!(s.k.f.fake.calls(), calls + 2);
    s.k.keep(false);
    let all = s.synthesis(ReadFrom::Project);
    assert!(engine.synthesise_theme("ask", all).await.is_ok());
}

/// Taken out of the open project once its themes were gathered: the result read from it is told
/// by itself.
#[tokio::test]
async fn a_result_whose_document_left_the_project_is_still_told() {
    let s = shared().await;
    s.k.projects
        .delete_documents(s.open, &[s.document().id])
        .unwrap_or_else(|e| panic!("{e}"));
    let found = named(
        s.k.f
            .engine
            .estimate_theme_synthesis(&s.synthesis(s.read(&[&s.shared]))),
    );
    assert_eq!(found.title, "entretien.pdf");
}

/// A result whose job was deleted since is tied to no document any more, and says no more which
/// file it was read from: it may have been any of the project's.
#[tokio::test]
async fn a_result_of_a_job_deleted_since_is_refused_as_the_project_s_documents_are() {
    let s = shared().await;
    let engine = &s.k.f.engine;
    let read = s.read(&[&s.own]);
    assert!(
        engine
            .estimate_theme_synthesis(&s.synthesis(read.clone()))
            .is_ok()
    );
    s.k.f
        .store
        .delete_job(s.job.id)
        .unwrap_or_else(|e| panic!("{e}"));
    let found = named(engine.estimate_theme_synthesis(&s.synthesis(read.clone())));
    assert_eq!(found.title, s.document().title);

    // Without the shared document in it, nothing of the project's is a kept project's.
    s.k.projects
        .delete_documents(s.open, &[s.document().id])
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(engine.estimate_theme_synthesis(&s.synthesis(read)).is_ok());
}

/// The names of an open project's dictionary, read from all of its documents: refused before the
/// job is made, and when a job made before is started, retried or resumed.
#[tokio::test]
async fn a_dictionary_s_proposals_are_refused_once_one_of_its_documents_is_kept() {
    let s = shared().await;
    let engine = &s.k.f.engine;
    let names = "Amadou Hampâté Bâ\nA. H. Bâ\n".to_string();
    let texts = engine
        .text_sources(&[("names.txt".into(), names)])
        .unwrap_or_else(|e| panic!("{e}"));
    let mut request = cloud_job(Task::Analysis, texts.clone());
    request.setups[0].preset_id = Some(kalamu_prompts::DICTIONARY_MERGES.to_string());
    named(engine.check_kept_project(s.open, &request.setups[0]));

    // Asked before the project was kept.
    s.k.keep(false);
    engine
        .check_kept_project(s.open, &request.setups[0])
        .unwrap_or_else(|e| panic!("{e}"));
    let job = |project: ProjectId| {
        let made = engine
            .create_job_for(request.clone(), Some(project))
            .unwrap_or_else(|e| panic!("{e}"));
        let asked = kalamu_core::ProposalRequest {
            id: kalamu_core::ProposalRequest::new_id(),
            project_id: project,
            namespace: "people".into(),
            collection: None,
            job_id: made.id,
            groups: vec![kalamu_core::ProposalGroup {
                sha256: texts[0].sha256.clone(),
                rows: Vec::new(),
            }],
            rows: 2,
            created_at: kalamu_core::Timestamp::now(),
        };
        kalamu_core::DictionaryStore::put_request(s.k.f.store.as_ref(), &asked)
            .unwrap_or_else(|e| panic!("{e}"));
        made.id
    };
    let of_the_open = job(s.open);
    let calls = s.k.f.fake.calls();
    s.k.keep(true);
    named(engine.start(of_the_open));
    named(engine.retry_failed(of_the_open));

    // A kept project's own names are its own, whatever its documents.
    s.k.keep(false);
    let of_the_kept = job(s.k.project);
    s.k.keep(true);
    refused(engine.start(of_the_kept));
    assert_eq!(s.k.f.fake.calls(), calls, "nothing sent");
}

/// Kept while a call waits to be tried again: it is not sent a second time.
#[tokio::test]
async fn a_synthesis_is_not_tried_again_once_its_document_is_kept() {
    use crate::meaning::answer::tests::{Answerer, catalog};

    let s = shared().await;
    s.k.keep(false);
    let answers = Answerer::new("answers", Reach::Cloud);
    answers.fail_slowly(
        Duration::from_millis(100),
        vec![ProviderError::Transient("busy".into())],
    );
    s.k.f.engine.set_catalog(catalog(&["answers"]));
    s.k.f.engine.set_providers(vec![answers.clone()]);
    let asked = ThemeSynthesisRequest {
        provider: ProviderId::new("answers"),
        model: "answers-1".into(),
        ..s.synthesis(s.read(&[&s.shared]))
    };
    let (answer, ()) = tokio::join!(s.k.f.engine.synthesise_theme("ask", asked), async {
        while answers.calls() == 0 {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        s.k.keep(true);
    });
    named(answer);
    assert_eq!(answers.calls(), 1);
}

/// Texts taken from one job's results are followed back to it: the job is read once for them
/// all, and a job on them is refused when any was read from a kept document.
#[tokio::test]
async fn texts_taken_from_one_job_are_followed_back_by_reading_it_once() {
    let inner = Arc::new(SqliteStore::in_memory().unwrap_or_else(|_| panic!("store")));
    let read = Arc::new(AtomicUsize::new(0));
    let count = read.clone();
    let store = Arc::new(WatchedStore::new(inner.clone(), move |call| {
        if call == "job" {
            count.fetch_add(1, Ordering::SeqCst);
        }
        Ok(())
    }));
    let fake = Fake::new();
    let dir = tempfile::tempdir().unwrap_or_else(|_| panic!("tempdir"));
    let engine = test_engine(
        store,
        vec![fake.clone()],
        Catalog::bundled(),
        test_config(dir.path()),
    );
    let projects = Projects::new(inner.clone(), inner.clone());
    engine.set_source_documents(Arc::new(projects.clone()));
    let f = Fixture {
        engine,
        fake,
        store: inner,
        dir,
    };
    let pages: Vec<SourceFile> = (0..6)
        .map(|n| f.pdf(&format!("lettre-{n}.pdf"), n + 1))
        .collect();
    let job = f.new_job(pages.clone(), &["fake-model"]);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    let texts = f
        .engine
        .snapshot(job.id, job.setups[0].id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(texts.len(), 6);
    let keep = |source: &SourceFile| {
        let project = projects
            .create("Entretiens", "")
            .and_then(|made| projects.set_kept_here(made.id, true))
            .unwrap_or_else(|e| panic!("{e}"));
        projects
            .add_documents(project.id, vec![source.clone()], None)
            .unwrap_or_else(|e| panic!("{e}"));
    };
    // Another letter is kept: none of these is, and each is followed to its page.
    keep(&f.pdf("ailleurs.pdf", 9));
    let before = read.load(Ordering::SeqCst);
    let new = cloud_job(Task::Translation, texts);
    f.engine
        .check_kept_new(&new, None)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(read.load(Ordering::SeqCst) - before, 1);
    keep(&pages[5]);
    refused(f.engine.check_kept_new(&new, None));
    assert_eq!(read.load(Ordering::SeqCst) - before, 2);
}
