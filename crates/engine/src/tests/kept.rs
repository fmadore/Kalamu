//! Projects kept on this computer (#282): every way work is made or started for a kept
//! project's documents refuses a set-up that would send them off the computer, with a plain
//! message naming the project; engines on this computer go on reading them.

use kalamu_catalog::Catalog;
use kalamu_core::{JobSettings, ProjectId, Reach};
use kalamu_projects::Projects;

use super::own::{Own, SERVER, servers};
use super::workflow::{extract_then_analyse, job_of};
use super::*;

mod asked;
mod decision;
mod pages;
mod paired;
mod runs;
mod shared;

/// The fixture (whose provider is a company's service) with its projects given to the engine,
/// and one project, *Entretiens*, not kept yet.
struct Kept {
    f: Fixture,
    projects: Projects,
    project: ProjectId,
}

fn kept() -> Kept {
    let f = fixture();
    let projects = Projects::new(f.store.clone(), f.store.clone());
    f.engine.set_source_documents(Arc::new(projects.clone()));
    let project = projects
        .create("Entretiens", "")
        .unwrap_or_else(|e| panic!("{e}"))
        .id;
    Kept {
        f,
        projects,
        project,
    }
}

impl Kept {
    fn keep(&self, kept: bool) {
        self.projects
            .set_kept_here(self.project, kept)
            .unwrap_or_else(|e| panic!("{e}"));
    }

    fn add(&self, source: &SourceFile) {
        self.projects
            .add_documents(self.project, vec![source.clone()], None)
            .unwrap_or_else(|e| panic!("{e}"));
    }

    fn link(&self, job: JobId) {
        self.projects
            .link_job(self.project, job, None)
            .unwrap_or_else(|e| panic!("{e}"));
    }
}

/// A job of `sources` read by the fake provider, a company's service.
fn cloud_job(task: Task, sources: Vec<SourceFile>) -> NewJob {
    NewJob {
        name: "Entretien".into(),
        task,
        sources,
        setups: vec![SetupRequest {
            question_set: None,
            provider: ProviderId::new("fake"),
            model: "fake-model".into(),
            preset_id: None,
            label: None,
            options: Default::default(),
            merge: None,
        }],
        settings: Default::default(),
        output: OutputSettings {
            formats: vec![ExportFormat::Txt, ExportFormat::Json],
            ..Default::default()
        },
    }
}

/// The refusal's sentence, after checking it is the kept project's refusal.
fn refused<T: std::fmt::Debug>(result: Result<T, EngineError>) -> String {
    match result {
        Err(e @ EngineError::KeptHere { .. }) => {
            assert_eq!(e.code(), "project.kept_here");
            let said = e.to_string();
            assert!(
                said.contains("“Entretiens” is kept on this computer"),
                "{said}"
            );
            said
        }
        other => panic!("not refused as kept on this computer: {other:?}"),
    }
}

/// The pages of a kept document's bibliography are looked for on this computer, and read only
/// by an engine on it.
#[tokio::test]
async fn a_kept_document_s_bibliography_is_looked_for_and_never_sent() {
    let k = kept();
    let article = k.f.pdf("article.pdf", 3);
    k.add(&article);
    k.keep(true);
    assert!(k.f.engine.bibliography_pages(&article).is_ok());
    let mut request = cloud_job(Task::Analysis, vec![article]);
    request.setups[0].preset_id = Some("analysis.references".into());
    request.sources[0].chosen_pages = vec![kalamu_core::PageRange { first: 3, last: 3 }];
    refused(k.f.engine.create_job(request));
    assert!(k.f.store.list_jobs().unwrap_or_default().is_empty());
    assert_eq!(k.f.fake.calls(), 0);
}

#[tokio::test]
async fn new_job_on_a_kept_project_s_documents_is_refused_with_a_cloud_set_up() {
    let k = kept();
    let interview = k.f.pdf("entretien.pdf", 1);
    k.add(&interview);
    k.keep(true);
    let said = refused(
        k.f.engine
            .create_job(cloud_job(Task::TextExtraction, vec![interview.clone()])),
    );
    assert!(said.contains("Choose an engine on this computer"), "{said}");
    assert!(k.f.store.list_jobs().unwrap_or_default().is_empty());

    // The same bytes elsewhere, under another name, are the same document.
    let copy = k.f.dir.path().join("copie.pdf");
    std::fs::copy(&interview.path, &copy).unwrap_or_else(|e| panic!("{e}"));
    let copy = kalamu_media::inspect(&copy, None).unwrap_or_else(|e| panic!("{e}"));
    refused(
        k.f.engine
            .create_job(cloud_job(Task::TextExtraction, vec![copy])),
    );

    // Lifted, the same job is made.
    k.keep(false);
    assert!(
        k.f.engine
            .create_job(cloud_job(Task::TextExtraction, vec![interview]))
            .is_ok()
    );
}

/// Records read with the page before (#54) send each page with an entry of the page before:
/// no new way out, refused with the job, made or resumed, as every job is.
#[tokio::test]
async fn records_read_with_the_page_before_are_refused_for_a_kept_project() {
    let k = kept();
    let register = k.f.pdf("registre.pdf", 2);
    let records = |sources: Vec<SourceFile>| {
        let mut new = cloud_job(Task::Analysis, sources);
        new.setups[0].preset_id = Some("analysis.register".into());
        new.setups[0].options.page_before = true;
        new
    };
    let job =
        k.f.engine
            .create_job(records(vec![register.clone()]))
            .unwrap_or_else(|e| panic!("{e}"));
    assert!(job.setups[0].options.page_before);
    k.add(&register);
    k.link(job.id);
    k.keep(true);
    refused(k.f.engine.create_job(records(vec![register])));
    refused(k.f.engine.start(job.id));
    assert_eq!(k.f.fake.calls(), 0, "nothing sent");
}

#[tokio::test]
async fn new_job_opened_from_a_kept_project_is_refused_before_its_files_are_documents() {
    let k = kept();
    k.keep(true);
    // A file added in New job joins the project only once the job is made.
    let fresh = k.f.pdf("nouveau.pdf", 1);
    refused(k.f.engine.create_job_for(
        cloud_job(Task::TextExtraction, vec![fresh.clone()]),
        Some(k.project),
    ));
    // The check the shell asks before consent says the same.
    refused(k.f.engine.check_kept_new(
        &cloud_job(Task::TextExtraction, vec![fresh]),
        Some(k.project),
    ));
}

#[tokio::test]
async fn the_dictionary_s_proposals_for_a_kept_project_are_refused() {
    // The dictionary sends the names its analyses listed, in a text of their own that is no
    // document: its job is made for the project by name.
    let k = kept();
    k.keep(true);
    let names = k.f.dir.path().join("names.txt");
    std::fs::write(&names, "Amadou Hampâté Bâ\nA. H. Bâ\n").unwrap_or_else(|e| panic!("{e}"));
    let names = kalamu_media::inspect(&names, None).unwrap_or_else(|e| panic!("{e}"));
    let mut request = cloud_job(Task::Analysis, vec![names]);
    request.setups[0].preset_id = Some(kalamu_prompts::DICTIONARY_MERGES.to_string());
    refused(k.f.engine.create_job_for(request, Some(k.project)));
}

#[tokio::test]
async fn a_job_of_a_kept_and_an_open_project_s_documents_is_refused() {
    let k = kept();
    let interview = k.f.pdf("entretien.pdf", 1);
    k.add(&interview);
    let open = k
        .projects
        .create("Presse", "")
        .unwrap_or_else(|e| panic!("{e}"));
    let newspaper = k.f.pdf("journal.pdf", 2);
    k.projects
        .add_documents(open.id, vec![newspaper.clone()], None)
        .unwrap_or_else(|e| panic!("{e}"));
    k.keep(true);
    refused(k.f.engine.create_job(cloud_job(
        Task::TextExtraction,
        vec![newspaper.clone(), interview],
    )));
    assert!(
        k.f.engine
            .create_job(cloud_job(Task::TextExtraction, vec![newspaper]))
            .is_ok(),
        "the open project's documents alone"
    );
}

#[tokio::test]
async fn an_older_job_is_refused_on_resume_and_retry_once_its_documents_are_kept() {
    let k = kept();
    k.f.fake
        .fail(2, vec![ProviderError::Transient("busy".into()); 3]);
    let job =
        k.f.new_job(vec![k.f.pdf("entretien.pdf", 2)], &["fake-model"]);
    k.link(job.id);
    assert_eq!(k.f.run(job.id).await, JobStatus::CompletedWithErrors);
    let calls = k.f.fake.calls();

    k.keep(true);
    refused(k.f.engine.retry_failed(job.id));
    let pieces = k.f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(
        count(&pieces, PieceStatus::Failed),
        1,
        "a refused retry puts nothing back"
    );
    refused(k.f.engine.start(job.id));
    assert_eq!(k.f.fake.calls(), calls);
    refused(k.f.engine.check_kept_job(job.id));
}

/// Keeping a project, or putting a running job in one that is kept, stops what the job still had
/// to send: what is in flight is kept, and other jobs go on.
#[tokio::test]
async fn a_running_job_stops_once_its_documents_are_kept() {
    let k = kept();
    k.f.fake.slow_ms.store(20, Ordering::SeqCst);
    let interviews =
        k.f.new_job(vec![k.f.pdf("entretiens.pdf", 60)], &["fake-model"]);
    let letters =
        k.f.new_job(vec![k.f.pdf("lettres.pdf", 60)], &["fake-model"]);
    let papers =
        k.f.new_job(vec![k.f.pdf("journal.pdf", 12)], &["fake-model"]);
    k.link(interviews.id);
    let start = |job: &Job| {
        let events = k.f.engine.subscribe();
        k.f.engine.start(job.id).unwrap_or_else(|e| panic!("{e}"));
        events
    };
    let (mut first, mut second, mut third) = (start(&interviews), start(&letters), start(&papers));
    while k.f.fake.calls() < 6 {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    k.f.engine.pause_kept_jobs();
    k.keep(true);
    k.f.engine.pause_kept_jobs();
    assert_eq!(finished(&mut first, interviews.id).await, JobStatus::Paused);
    // The other job's file joins the project only now.
    k.link(letters.id);
    k.f.engine.pause_kept_jobs();
    assert_eq!(finished(&mut second, letters.id).await, JobStatus::Paused);
    assert_eq!(finished(&mut third, papers.id).await, JobStatus::Completed);
    for job in [&interviews, &letters] {
        let pieces = k.f.store.pieces(job.id).unwrap_or_default();
        assert!(count(&pieces, PieceStatus::Pending) > 0, "stopped part-way");
        assert_eq!(
            count(&pieces, PieceStatus::Done) + count(&pieces, PieceStatus::Pending),
            60,
            "the calls in flight are kept"
        );
        refused(k.f.engine.start(job.id));
    }
}

#[tokio::test]
async fn a_job_made_first_and_linked_to_a_kept_project_afterwards_cannot_start() {
    let k = kept();
    k.keep(true);
    // Made outside the project, of a file no project holds: nothing refuses it yet.
    let job = k.f.new_job(vec![k.f.pdf("lettre.pdf", 1)], &["fake-model"]);
    // Linking sends nothing and is allowed; starting would send, and is refused.
    k.link(job.id);
    refused(k.f.engine.start(job.id));
    assert_eq!(k.f.fake.calls(), 0);
    assert_eq!(
        k.f.store.job(job.id).map(|j| j.status).ok(),
        Some(JobStatus::Pending)
    );
}

#[tokio::test]
async fn a_workflow_run_for_a_kept_project_is_refused_and_its_next_steps_held() {
    let k = kept();
    let scan = k.f.pdf("registre.pdf", 1);
    k.add(&scan);
    k.keep(true);
    refused(k.f.engine.start_run(StartRun {
        workflow: extract_then_analyse(false, "fake-model"),
        name: "Registre".into(),
        sources: vec![k.f.pdf("autre.pdf", 1)],
        project: Some(k.project),
        collection: None,
    }));
    refused(k.f.engine.start_run(StartRun {
        workflow: extract_then_analyse(false, "fake-model"),
        name: "Registre".into(),
        sources: vec![scan.clone()],
        project: None,
        collection: None,
    }));

    // A run started before the project was kept, waiting at its review: going on is refused.
    k.keep(false);
    let view =
        k.f.run_workflow(extract_then_analyse(true, "fake-model"), vec![scan])
            .await;
    assert!(view.steps[1].job.is_none(), "{view:?}");
    job_of(&view, 0);
    k.keep(true);
    refused(k.f.engine.approve_step(view.run.id, 0));
    refused(k.f.engine.check_kept_run(view.run.id));
    assert!(
        k.f.engine
            .run_view(view.run.id)
            .unwrap_or_else(|e| panic!("{e}"))
            .steps[1]
            .job
            .is_none()
    );
}

/// What the interface asks before it offers a model for a job's review or its sample's next
/// step: the kept project the work would touch, by link, by the same bytes, or by a text
/// frozen from it; none for a source of no kept project, and none once the lock is lifted.
#[tokio::test]
async fn a_job_says_which_kept_project_its_work_would_touch() {
    let k = kept();
    let interview = k.f.pdf("entretien.pdf", 1);
    // Two pages: other bytes than the interview's.
    let other = k.f.pdf("autre.pdf", 2);
    let job =
        k.f.new_job(vec![interview.clone(), other.clone()], &["fake-model"]);
    let named = |source: Option<SourceId>| {
        k.f.engine
            .job_kept_here(job.id, source)
            .unwrap_or_else(|e| panic!("{e}"))
            .map(|p| p.name)
    };
    // Nothing kept: nothing to say.
    assert_eq!(named(None), None);

    // The interview, by its bytes, becomes a kept project's document.
    k.add(&interview);
    k.keep(true);
    let interview_id = job.sources[0].id;
    let other_id = job.sources[1].id;
    assert_eq!(named(None).as_deref(), Some("Entretiens"));
    assert_eq!(named(Some(interview_id)).as_deref(), Some("Entretiens"));
    assert_eq!(
        named(Some(other_id)),
        None,
        "the other file is no kept project's"
    );
    let found =
        k.f.engine
            .job_kept_here(job.id, None)
            .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(found.map(|p| p.id), Some(k.project));

    // A text frozen from its result is followed back to it.
    k.keep(false);
    assert_eq!(k.f.run(job.id).await, JobStatus::Completed);
    let texts =
        k.f.engine
            .snapshot_sources(job.id, job.setups[0].id, None)
            .unwrap_or_else(|e| panic!("{e}"));
    let analysis = k.f.new_job_for(Task::Analysis, texts, &["fake-model"]);
    k.keep(true);
    assert_eq!(
        k.f.engine
            .job_kept_here(analysis.id, None)
            .unwrap_or_else(|e| panic!("{e}"))
            .map(|p| p.name)
            .as_deref(),
        Some("Entretiens")
    );

    // Lifted: nothing.
    k.keep(false);
    assert_eq!(named(None), None);
}

/// What New job and a workflow's start ask of files chosen from anywhere: the kept project
/// they hold the bytes of, or that a text frozen from them leads back to; none for others, and
/// none once the lock is lifted.
#[tokio::test]
async fn files_chosen_from_anywhere_say_which_kept_project_they_belong_to() {
    let k = kept();
    let interview = k.f.pdf("entretien.pdf", 1);
    let other = k.f.pdf("autre.pdf", 2);
    let named = |sources: &[SourceFile]| {
        k.f.engine
            .sources_kept_here(sources)
            .unwrap_or_else(|e| panic!("{e}"))
            .map(|p| p.name)
    };
    assert_eq!(
        named(std::slice::from_ref(&interview)),
        None,
        "nothing kept"
    );
    k.add(&interview);
    k.keep(true);
    // The same file, chosen again from its folder: its bytes say whose it is.
    assert_eq!(
        named(&[other.clone(), interview.clone()]).as_deref(),
        Some("Entretiens")
    );
    assert_eq!(named(std::slice::from_ref(&other)), None);
    assert_eq!(named(&[]), None);

    // A text frozen from a job that read it leads back to it.
    k.keep(false);
    let job = k.f.new_job(vec![interview.clone()], &["fake-model"]);
    assert_eq!(k.f.run(job.id).await, JobStatus::Completed);
    let texts =
        k.f.engine
            .snapshot_sources(job.id, job.setups[0].id, None)
            .unwrap_or_else(|e| panic!("{e}"));
    k.keep(true);
    assert_eq!(named(&texts).as_deref(), Some("Entretiens"));

    k.keep(false);
    assert_eq!(named(&[interview]), None, "lifted");
}

#[tokio::test]
async fn screening_a_kept_project_s_texts_is_refused() {
    // The screening dialog freezes each document's text from its result and makes a job of
    // those texts: they are followed back to the documents they were read from.
    let k = kept();
    let job =
        k.f.new_job(vec![k.f.pdf("entretien.pdf", 1)], &["fake-model"]);
    k.link(job.id);
    assert_eq!(k.f.run(job.id).await, JobStatus::Completed);
    let texts =
        k.f.engine
            .snapshot_sources(job.id, job.setups[0].id, None)
            .unwrap_or_else(|e| panic!("{e}"));
    assert!(texts[0].derived_from.is_some());
    k.keep(true);
    let mut screening = cloud_job(Task::Analysis, texts);
    screening.setups[0].preset_id = Some("analysis.screening".into());
    refused(k.f.engine.create_job(screening));
}

#[tokio::test]
async fn the_rest_of_a_sample_and_a_comparison_on_a_kept_project_are_refused() {
    let k = kept();
    let mut request = cloud_job(Task::TextExtraction, vec![k.f.pdf("bulletin.pdf", 4)]);
    request.settings = JobSettings {
        sample_pages: Some(1),
        ..Default::default()
    };
    let sample =
        k.f.engine
            .create_job(request)
            .unwrap_or_else(|e| panic!("{e}"));
    k.link(sample.id);
    assert_eq!(k.f.run(sample.id).await, JobStatus::Completed);
    k.keep(true);
    refused(
        k.f.engine
            .rest_of_sample(sample.id, sample.setups[0].id, "Reste".into()),
    );
    refused(k.f.engine.compare_job(crate::CompareRequest {
        job: sample.id,
        provider: ProviderId::new("fake"),
        model: "fake-model".into(),
        preset_id: None,
        options: None,
        sources: None,
        name: "Comparaison".into(),
    }));
}

#[tokio::test]
async fn a_finished_job_of_a_kept_project_is_compared_with_no_cloud_model() {
    let k = kept();
    let scan = k.f.pdf("lettre.pdf", 2);
    let earlier =
        k.f.engine
            .create_job(cloud_job(Task::TextExtraction, vec![scan.clone()]))
            .unwrap_or_else(|e| panic!("{e}"));
    k.link(earlier.id);
    assert_eq!(k.f.run(earlier.id).await, JobStatus::Completed);
    let request = crate::CompareRequest {
        job: earlier.id,
        provider: ProviderId::new("fake"),
        model: "pro".into(),
        preset_id: None,
        options: None,
        sources: Some(vec![scan.id]),
        name: "Comparaison".into(),
    };
    // Open, it may be compared.
    assert!(k.f.engine.compare_estimate(&request).is_ok());
    k.keep(true);
    let said = refused(k.f.engine.compare_job(request));
    assert!(said.contains("fake"), "{said}");
    assert_eq!(
        k.f.store.list_jobs().unwrap_or_default().len(),
        1,
        "nothing made"
    );
}

/// An engine whose providers are the fake service and a server of the researcher's own at
/// `address`, with its projects given, and one kept project holding a scan.
struct Own2 {
    engine: Arc<Engine>,
    projects: Projects,
    own: Arc<Own>,
    dir: tempfile::TempDir,
    scan: SourceFile,
}

fn with_server(reach: Reach, address: &str) -> Own2 {
    let own = Own::new(reach, address, false);
    with_provider(own.clone(), own, address)
}

/// The kept project's bench with `server` as the engine's provider of the researcher's server;
/// `own` counts the calls of the stand-in, when it is the one.
fn with_provider(server: Arc<dyn kalamu_core::Provider>, own: Arc<Own>, address: &str) -> Own2 {
    let store = Arc::new(SqliteStore::in_memory().unwrap_or_else(|_| panic!("store")));
    let dir = tempfile::tempdir().unwrap_or_else(|_| panic!("tempdir"));
    let engine = test_engine(
        store.clone(),
        vec![Fake::new(), server],
        Catalog::bundled().with_servers(&servers(address)),
        EngineConfig {
            concurrency: 1,
            max_attempts: 2,
            ..test_config(dir.path())
        },
    );
    let projects = Projects::new(store.clone(), store);
    engine.set_source_documents(Arc::new(projects.clone()));
    let path = dir.path().join("entretien.pdf");
    std::fs::write(&path, kalamu_media::sample_pdf(&[(595.0, 842.0)], false))
        .unwrap_or_else(|e| panic!("{e}"));
    let scan = kalamu_media::inspect(&path, None).unwrap_or_else(|e| panic!("{e}"));
    let project = projects
        .create("Entretiens", "")
        .unwrap_or_else(|e| panic!("{e}"));
    projects
        .add_documents(project.id, vec![scan.clone()], None)
        .unwrap_or_else(|e| panic!("{e}"));
    projects
        .set_kept_here(project.id, true)
        .unwrap_or_else(|e| panic!("{e}"));
    Own2 {
        engine,
        projects,
        own,
        dir,
        scan,
    }
}

fn on_the_server(sources: Vec<SourceFile>) -> NewJob {
    NewJob {
        setups: vec![SetupRequest {
            question_set: None,
            provider: ProviderId::new(SERVER),
            model: "pages-only".into(),
            preset_id: None,
            label: None,
            options: Default::default(),
            merge: None,
        }],
        ..cloud_job(Task::TextExtraction, sources)
    }
}

#[tokio::test]
async fn a_server_on_this_computer_reads_a_kept_project_and_provenance_says_it_is_kept() {
    let s = with_server(Reach::ThisComputer, "http://localhost:11434");
    let job = s
        .engine
        .create_job(on_the_server(vec![s.scan.clone()]))
        .unwrap_or_else(|e| panic!("an engine on this computer: {e}"));
    let project = s.projects.list().unwrap_or_default()[0].project.id;
    s.projects
        .link_job(project, job.id, None)
        .unwrap_or_else(|e| panic!("{e}"));
    let mut events = s.engine.subscribe();
    s.engine.start(job.id).unwrap_or_else(|e| panic!("{e}"));
    loop {
        match tokio::time::timeout(Duration::from_secs(10), events.recv()).await {
            Ok(Ok(ProgressEvent::JobFinished { status, .. })) => {
                assert_eq!(status, JobStatus::Completed);
                break;
            }
            Ok(Ok(_)) => {}
            other => panic!("no JobFinished event: {other:?}"),
        }
    }
    assert_eq!(s.own.calls.load(Ordering::SeqCst), 1);
    let provenance: serde_json::Value = serde_json::from_slice(
        &std::fs::read(s.dir.path().join("entretien.provenance.json")).unwrap_or_default(),
    )
    .unwrap_or_default();
    let document = &provenance["documents"][0];
    assert_eq!(document["project_name"], "Entretiens");
    assert!(document["kept_here"].is_number(), "{provenance}");

    // The company's service beside it is refused all the same.
    refused(
        s.engine
            .create_job(cloud_job(Task::TextExtraction, vec![s.scan.clone()])),
    );
}

#[tokio::test]
async fn an_answer_from_a_kept_project_s_passages_is_refused_a_model_off_this_computer() {
    use crate::meaning::answer::tests::{Answerer, asking, catalog};
    use crate::meaning::tests::{ask, fixture_with};

    let cloud = Answerer::new("answers", Reach::Cloud);
    let here = Answerer::new("nearby", Reach::ThisComputer);
    let providers: Vec<Arc<dyn kalamu_core::Provider>> = vec![cloud.clone(), here.clone()];
    let f = fixture_with(3, providers, catalog(&["answers", "nearby"]));
    let projects = Projects::new(f.store.clone(), f.store.clone());
    f.meaning
        .engine
        .set_source_documents(Arc::new(projects.clone()));
    f.choose("cloud");
    f.meaning
        .consent(f.project)
        .unwrap_or_else(|e| panic!("{e}"));
    f.prepare().await.unwrap_or_else(|e| panic!("{e}"));
    let found = f
        .meaning
        .search(f.project, ask("mosque"))
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    // Kept once the passages were found: the answer's model is asked again.
    projects
        .set_kept_here(f.project, true)
        .unwrap_or_else(|e| panic!("{e}"));

    let refused = f
        .meaning
        .answer(f.project, asking(&found, "answers"))
        .await
        .err()
        .unwrap_or_else(|| panic!("a cloud model answered a kept project"));
    assert_eq!(refused.code(), "project.kept_here");
    assert!(refused.to_string().contains("Presse"), "{refused}");
    assert_eq!(cloud.calls(), 0);

    // A model on this computer answers it.
    let answer = f
        .meaning
        .answer(f.project, asking(&found, "nearby"))
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(!answer.answered);
    assert_eq!(here.calls(), 1);
}

/// The passages found come from a document a kept project has too: a model off this computer is
/// refused them, its estimate as its answer, and one on it is not.
#[tokio::test]
async fn an_answer_from_passages_of_a_document_kept_elsewhere_is_refused_too() {
    use crate::meaning::answer::tests::{Answerer, asking, catalog};
    use crate::meaning::tests::{ask, fixture_with};
    use kalamu_core::ProjectStore;

    let cloud = Answerer::new("answers", Reach::Cloud);
    let here = Answerer::new("nearby", Reach::ThisComputer);
    let providers: Vec<Arc<dyn kalamu_core::Provider>> = vec![cloud.clone(), here.clone()];
    let f = fixture_with(3, providers, catalog(&["answers", "nearby"]));
    let projects = Projects::new(f.store.clone(), f.store.clone());
    f.meaning
        .engine
        .set_source_documents(Arc::new(projects.clone()));
    let report = f.store.documents(f.project).unwrap_or_default();
    let kept = projects
        .create("Entretiens", "")
        .and_then(|made| projects.set_kept_here(made.id, true))
        .unwrap_or_else(|e| panic!("{e}"));
    projects
        .add_documents(kept.id, vec![report[0].source.clone()], None)
        .unwrap_or_else(|e| panic!("{e}"));
    f.choose("offline");
    f.prepare().await.unwrap_or_else(|e| panic!("{e}"));
    let found = f
        .meaning
        .search(f.project, ask("mosque"))
        .await
        .unwrap_or_else(|e| panic!("{e}"));

    let to_cloud = asking(&found, "answers");
    let estimate = f.meaning.answer_estimate(f.project, &to_cloud).err();
    let answer = f.meaning.answer(f.project, to_cloud).await.err();
    for refused in [estimate, answer] {
        let refused = refused.unwrap_or_else(|| panic!("not refused"));
        assert_eq!(refused.code(), "project.kept_here");
        let said = refused.to_string();
        assert!(said.contains("“Report” is also in “Entretiens”"), "{said}");
    }
    assert_eq!(cloud.calls(), 0);
    let near = asking(&found, "nearby");
    assert!(f.meaning.answer(f.project, near).await.is_ok());
}

#[tokio::test]
async fn a_server_elsewhere_on_the_network_is_refused_for_a_kept_project() {
    let s = with_server(Reach::Network, "http://192.168.1.20:11434");
    let said = refused(s.engine.create_job(on_the_server(vec![s.scan.clone()])));
    assert!(
        said.contains("Office Mac"),
        "named as the researcher named it: {said}"
    );
    assert_eq!(s.own.calls.load(Ordering::SeqCst), 0);
}

/// The researcher's server as the shell builds it (`headless::servers::configs`): Ollama at an
/// SSH tunnel's end on this computer, with *This address leads to another computer* ticked or
/// not (#502).
fn tunnel(ticked: bool) -> kalamu_providers::own::ServerConfig {
    kalamu_providers::own::ServerConfig {
        id: ProviderId::new(SERVER),
        name: "Office Mac".into(),
        address: "http://localhost:11435".into(),
        dialect: kalamu_core::Dialect::Ollama,
        key: false,
        at_once: 1,
        models: vec![kalamu_providers::own::ModelConfig {
            id: "embeddinggemma:latest".into(),
            context: 2_048,
        }],
        another_computer: ticked,
    }
}

#[tokio::test]
async fn a_server_through_a_tunnel_said_to_lead_to_another_computer_is_refused_a_kept_project() {
    // The real provider, never asked: the job is refused before anything is sent.
    let ticked = Arc::new(kalamu_providers::own::OwnServer::new(
        kalamu_providers::client(),
        tunnel(true),
    ));
    assert_eq!(
        kalamu_core::Provider::reach(ticked.as_ref()),
        Reach::Network
    );
    let s = with_provider(
        ticked,
        Own::new(Reach::Network, "http://localhost:11435", false),
        "http://localhost:11435",
    );
    let said = refused(s.engine.create_job(on_the_server(vec![s.scan.clone()])));
    assert!(said.contains("Office Mac"), "{said}");

    // Unticked, the same address is this computer, and the kept project's job is made.
    let unticked = Arc::new(kalamu_providers::own::OwnServer::new(
        kalamu_providers::client(),
        tunnel(false),
    ));
    let s = with_provider(
        unticked,
        Own::new(Reach::ThisComputer, "http://localhost:11435", false),
        "http://localhost:11435",
    );
    assert!(
        s.engine
            .create_job(on_the_server(vec![s.scan.clone()]))
            .is_ok()
    );
}

#[tokio::test]
async fn a_tunnels_embedding_model_said_to_lead_elsewhere_is_refused_a_kept_projects_text() {
    use crate::meaning::tests::{ask, fixture};

    let f = fixture(2);
    let projects = Projects::new(f.store.clone(), f.store.clone());
    f.meaning
        .engine
        .set_source_documents(Arc::new(projects.clone()));
    projects
        .set_kept_here(f.project, true)
        .unwrap_or_else(|e| panic!("{e}"));
    for ticked in [true, false] {
        // The embedder and the catalogue's model, as the shell hands them in.
        f.meaning
            .set_server_embedders(kalamu_providers::own::embedders(
                kalamu_providers::client(),
                &[tunnel(ticked)],
            ));
        let mut list = super::own::servers("http://localhost:11435");
        list.servers[0].another_computer = ticked;
        list.servers[0].models = vec![kalamu_catalog::OwnModel {
            embeds: Some(64),
            max_output: 0,
            context: 2_048,
            ..list.servers[0].models[0].clone()
        }];
        list.servers[0].models[0].id = "embeddinggemma:latest".into();
        list.servers[0].models[0].reads_pages = false;
        list.servers[0].models[0].fills_forms = false;
        let catalog = Catalog::bundled().with_servers(&list);
        let model = catalog
            .embedding_model(&ProviderId::new(SERVER), "embeddinggemma:latest")
            .unwrap_or_else(|| panic!("listed"))
            .clone();
        assert_eq!(model.local, !ticked);
        let mut models = f.meaning.models();
        models.retain(|m| m.provider != ProviderId::new(SERVER));
        models.push(model);
        f.meaning.set_models(models);
        f.meaning
            .choose(f.project, &ProviderId::new(SERVER), "embeddinggemma:latest")
            .unwrap_or_else(|e| panic!("{e}"));
        if ticked {
            // Consent or not, refused before anything is sent.
            f.meaning
                .consent(f.project)
                .unwrap_or_else(|e| panic!("{e}"));
            let refused = f.meaning.check(f.project).err().unwrap_or_else(|| panic!());
            assert_eq!(refused.code(), "project.kept_here");
            assert!(matches!(
                f.meaning.search(f.project, ask("mosque")).await,
                Err(crate::meaning::MeaningError::KeptHere { .. })
            ));
        } else {
            // This computer: the kept project's text may go to it (nothing is sent here).
            let ready = f.meaning.check(f.project);
            assert!(ready.is_ok(), "{:?}", ready.err());
        }
    }
}

#[tokio::test]
async fn a_servers_embedding_model_reads_a_kept_project_on_this_computer_only() {
    use crate::meaning::tests::{ask, fixture};
    use kalamu_core::test_support::FakeEmbedder;
    use kalamu_core::{EmbedLimits, EmbeddingModel};

    let f = fixture(2);
    let projects = Projects::new(f.store.clone(), f.store.clone());
    f.meaning
        .engine
        .set_source_documents(Arc::new(projects.clone()));
    projects
        .set_kept_here(f.project, true)
        .unwrap_or_else(|e| panic!("{e}"));
    // Two servers of the researcher's own, handed in as the shell hands them: one on this
    // computer, one on the network.
    let server = |id: &str, reach: Reach| {
        let embedder = Arc::new(FakeEmbedder::local(
            id,
            EmbedLimits {
                texts: 2,
                chars: 1000,
            },
        ));
        embedder.set_reach(reach);
        embedder
    };
    let here = server("own-11111111", Reach::ThisComputer);
    let away = server("own-22222222", Reach::Network);
    f.meaning
        .set_server_embedders(vec![here.clone(), away.clone()]);
    let model = |provider: &str, local: bool| EmbeddingModel {
        id: "embeddinggemma:latest".into(),
        provider: ProviderId::new(provider),
        name: "embeddinggemma:latest".into(),
        dimensions: vec![64],
        max_chars: 1000,
        input_price: None,
        local,
        multilingual: false,
    };
    let mut models = f.meaning.models();
    models.extend([model("own-11111111", true), model("own-22222222", false)]);
    f.meaning.set_models(models);
    let choose = |provider: &str| {
        f.meaning
            .choose(
                f.project,
                &ProviderId::new(provider),
                "embeddinggemma:latest",
            )
            .unwrap_or_else(|e| panic!("{e}"))
    };

    // On the network: refused, consent or not, before anything is sent.
    choose("own-22222222");
    f.meaning
        .consent(f.project)
        .unwrap_or_else(|e| panic!("{e}"));
    let refused = f.meaning.check(f.project).err().unwrap_or_else(|| panic!());
    assert_eq!(refused.code(), "project.kept_here");
    assert!(matches!(
        f.meaning.search(f.project, ask("mosque")).await,
        Err(crate::meaning::MeaningError::KeptHere { .. })
    ));
    assert!(away.calls().is_empty());

    // On this computer: no consent asked, the text prepared and searched.
    choose("own-11111111");
    f.prepare().await.unwrap_or_else(|e| panic!("{e}"));
    assert!(f.meaning.search(f.project, ask("mosque")).await.is_ok());
    assert!(!here.calls().is_empty());
    assert!(away.calls().is_empty());
}

#[tokio::test]
async fn compare_job_refuses_an_uncached_earlier_cloud_setup_for_a_kept_project() {
    let k = kept();
    let local = Own::new(Reach::ThisComputer, "http://localhost:11434", false);
    let catalog = (*k.f.engine.current_catalog())
        .clone()
        .with_servers(&servers("http://localhost:11434"));
    k.f.engine.set_catalog(catalog);
    k.f.engine.set_providers(vec![k.f.fake.clone(), local]);

    let interview = k.f.pdf("entretien.pdf", 2);
    let earlier =
        k.f.engine
            .create_job(cloud_job(Task::TextExtraction, vec![interview.clone()]))
            .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(k.f.run(earlier.id).await, JobStatus::Completed);

    // Clear the cache entry of page 2 so the earlier cloud set-up would have to send it again.
    let pieces = k.f.store.pieces(earlier.id).unwrap_or_default();
    assert_eq!(pieces.len(), 2);
    k.f.store
        .upsert_piece(&kalamu_core::PieceState {
            status: PieceStatus::Failed,
            cache_key: None,
            ..pieces[1].clone()
        })
        .unwrap_or_else(|e| panic!("{e}"));

    k.add(&interview);
    k.link(earlier.id);
    k.keep(true);

    // Even when the new set-up runs locally, an uncached earlier cloud piece is refused.
    refused(k.f.engine.compare_job(crate::CompareRequest {
        job: earlier.id,
        provider: ProviderId::new(SERVER),
        model: "gemma3:12b".into(),
        preset_id: None,
        options: None,
        sources: None,
        name: "Comparison".into(),
    }));
}

/// An earlier answer that another job would have asked again, for what it lacks (here a table),
/// is taken as it is once the project is kept on this computer: compared with an engine on it,
/// nothing leaves.
#[tokio::test]
async fn a_kept_project_s_earlier_answers_are_compared_as_they_are() {
    let k = kept();
    let local = Own::new(Reach::ThisComputer, "http://localhost:11434", false);
    let catalog = (*k.f.engine.current_catalog())
        .clone()
        .with_servers(&servers("http://localhost:11434"));
    k.f.engine.set_catalog(catalog);
    k.f.engine
        .set_providers(vec![k.f.fake.clone(), local.clone()]);
    let place = "[tbl-0.html](tbl-0.html)";
    *k.f.fake.says.lock().unwrap_or_else(|p| p.into_inner()) = Some(place);
    let interview = k.f.pdf("entretien.pdf", 2);
    let earlier = k.f.new_job(vec![interview.clone()], &["fake-model"]);
    assert_eq!(k.f.run(earlier.id).await, JobStatus::Completed);
    let request = crate::CompareRequest {
        job: earlier.id,
        provider: ProviderId::new(SERVER),
        model: "pages-only".into(),
        preset_id: None,
        options: None,
        sources: None,
        name: "Comparison".into(),
    };
    let from_the_cache = || {
        let estimate = k.f.engine.compare_estimate(&request);
        let estimate = estimate.unwrap_or_else(|e| panic!("{e}"));
        (estimate.cached_pieces, estimate.read_again_pieces)
    };
    assert_eq!(from_the_cache(), (0, 2), "asked again while it may be");

    k.add(&interview);
    k.link(earlier.id);
    k.keep(true);
    assert_eq!(from_the_cache(), (2, 0));
    let compared = k.f.engine.compare_job(request.clone());
    let compared = compared.unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(k.f.run(compared.id).await, JobStatus::Completed);
    assert_eq!(k.f.fake.calls(), 2, "nothing sent once kept");
    assert_eq!(local.calls.load(Ordering::SeqCst), 2);
    let pieces = k.f.store.pieces(compared.id).unwrap_or_default();
    let as_read = pieces
        .iter()
        .filter(|p| p.setup_id == compared.setups[0].id)
        .filter_map(|p| k.f.store.finished_result(p).ok().flatten());
    let texts: Vec<String> = as_read.map(|r| r.output.text).collect();
    assert_eq!(texts, [place, place]);
}

#[tokio::test]
async fn cross_interview_calls_refuse_kept_project_and_pseudonymised_snapshot_hides_original_names()
{
    let k = kept();
    let interview = k.f.pdf("entretien.pdf", 1);
    k.add(&interview);
    let earlier =
        k.f.engine
            .create_job(cloud_job(Task::TextExtraction, vec![interview.clone()]))
            .unwrap_or_else(|e| panic!("{e}"));
    k.link(earlier.id);
    assert_eq!(k.f.run(earlier.id).await, JobStatus::Completed);

    // Freeze a pseudonymised copy before locking the project: zero original names reach fake provider.
    let pseudo =
        k.f.engine
            .snapshot_pseudonymised(
                earlier.id,
                earlier.setups[0].id,
                interview.id,
                "Person A-pseudonymised.txt".into(),
                "[00:00:05] Speaker 1: I met [Person A] in Kankan.".into(),
                "hash-1".into(),
                std::collections::BTreeMap::from([(
                    "Speaker 1".into(),
                    kalamu_core::SpeakerRole::Interlocutor,
                )]),
            )
            .unwrap_or_else(|e| panic!("{e}"));
    assert!(
        pseudo
            .derived_from
            .as_ref()
            .is_some_and(|d| d.pseudonymised)
    );
    let pseudo_text = std::fs::read_to_string(&pseudo.path).unwrap_or_default();
    assert!(!pseudo_text.contains("Awa"));
    assert!(pseudo_text.contains("[Person A]"));

    // Locking the project refuses cross-interview synthesis, next-interview brief, AND jobs on pseudonymised copies.
    k.keep(true);
    refused(
        k.f.engine
            .create_job(cloud_job(Task::Analysis, vec![pseudo.clone()])),
    );
    // A pseudonymised copy of a plain-text source (`TextOf::Own`) carries `origin_sha256` and is
    // refused too.
    let pseudo_own =
        k.f.engine
            .snapshot_pseudonymised_own(
                &interview,
                "entretien-pseudonymised.txt".into(),
                "I met [Person A] in Kankan.".into(),
            )
            .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        pseudo_own.origin_sha256.as_deref(),
        Some(interview.sha256.as_str())
    );
    refused(
        k.f.engine
            .create_job(cloud_job(Task::Analysis, vec![pseudo_own])),
    );

    // Freshness of a pseudonymised snapshot tracks the upstream text hash, not the replaced bytes.
    k.keep(false);
    let analysis_job =
        k.f.engine
            .create_job(cloud_job(Task::Analysis, vec![pseudo]))
            .unwrap_or_else(|e| panic!("{e}"));
    let states =
        k.f.engine
            .derived_states(analysis_job.id)
            .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(states.len(), 1);
    assert_eq!(states[0].freshness, crate::Freshness::Current);

    // Editing the upstream transcript flips the pseudonymised snapshot to Changed.
    k.f.engine
        .save_correction(kalamu_core::Correction {
            job_id: earlier.id,
            setup_id: earlier.setups[0].id,
            source_id: interview.id,
            index: 0,
            text: Some("Edited transcript text".into()),
            fields: None,
            reviewed: true,
            updated_at: kalamu_core::Timestamp::now(),
        })
        .unwrap_or_else(|e| panic!("{e}"));
    let states_after =
        k.f.engine
            .derived_states(analysis_job.id)
            .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(states_after[0].freshness, crate::Freshness::Changed);

    k.keep(true);
    refused(
        k.f.engine
            .estimate_theme_synthesis(&crate::ThemeSynthesisRequest {
                project_id: k.project,
                read_from: crate::ReadFrom::Project,
                theme: "Land".into(),
                passages: vec![crate::CrossPassage {
                    document_name: "Awa".into(),
                    speaker: Some("Awa".into()),
                    turn: Some(1),
                    quote: "The land was shared.".into(),
                    description: None,
                }],
                language: None,
                provider: ProviderId::new("fake"),
                model: "fake-model".into(),
                counter_reading: false,
            }),
    );
    refused(
        k.f.engine
            .estimate_next_interview(&crate::NextInterviewRequest {
                project_id: k.project,
                read_from: crate::ReadFrom::Project,
                research_question: None,
                guide: None,
                covered_themes: vec![("Land".into(), 1)],
                absent_guide_themes: Vec::new(),
                unexplored_leads: Vec::new(),
                language: None,
                provider: ProviderId::new("fake"),
                model: "fake-model".into(),
            }),
    );
}
