//! The researcher's consent to send their files to a provider: every way work is made or
//! started for a provider off this computer is refused without it, nothing recorded and
//! nothing sent, and goes on with it; engines on this computer are never asked about.

use kalamu_catalog::Catalog;
use kalamu_core::{JobSettings, PassageAsk, Reach, ReadingTarget, RegionAsk};

use super::own::{Own, SERVER, servers};
use super::workflow::{extract_then_analyse, job_of};
use super::*;
use crate::consent::testing::Told;

/// The fixture, whose provider is a company's service, and what the researcher agreed to:
/// everything, until [`Told::only`] says otherwise.
fn asking() -> (Fixture, Arc<Told>) {
    fixture_asking(None)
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

/// The provider refused, after checking it is the refusal for want of consent, under the id
/// both shells word.
fn refused<T: std::fmt::Debug>(result: Result<T, EngineError>) -> ProviderId {
    match result {
        Err(e @ EngineError::Consent { .. }) => {
            assert_eq!(e.code(), "provider.consent");
            let EngineError::Consent { provider, .. } = e else {
                unreachable!()
            };
            provider
        }
        other => panic!("not refused for want of consent: {other:?}"),
    }
}

/// Whether `result` is anything but the refusal for want of consent.
fn passed<T>(result: &Result<T, EngineError>) -> bool {
    !matches!(result, Err(EngineError::Consent { .. }))
}

#[tokio::test]
async fn a_new_job_is_refused_without_consent_and_nothing_is_recorded() {
    let (f, told) = asking();
    let scan = f.pdf("lettre.pdf", 1);
    told.only(&[]);
    let provider = refused(
        f.engine
            .create_job(cloud_job(Task::TextExtraction, vec![scan.clone()])),
    );
    assert_eq!(provider, ProviderId::new("fake"));
    assert!(f.store.list_jobs().unwrap_or_default().is_empty());
    assert_eq!(f.fake.calls(), 0);

    // Agreed to, the same job is made.
    told.only(&["fake"]);
    assert!(
        f.engine
            .create_job(cloud_job(Task::TextExtraction, vec![scan]))
            .is_ok()
    );
}

/// The step that combines a table of contents' pages sends too: its provider is asked about as well.
#[tokio::test]
async fn a_new_job_is_refused_without_consent_to_the_step_that_combines() {
    let (f, told) = asking();
    let own = Own::new(Reach::Network, "http://192.168.1.20:11434", false);
    f.engine.set_catalog(
        (*f.engine.current_catalog())
            .clone()
            .with_servers(&servers("http://192.168.1.20:11434")),
    );
    f.engine.set_providers(vec![f.fake.clone(), own]);
    told.only(&["fake"]);
    let mut new = cloud_job(Task::TextExtraction, vec![f.pdf("lettre.pdf", 1)]);
    new.setups[0].merge = Some(kalamu_core::MergeModel {
        provider: ProviderId::new(SERVER),
        model: "gemma3:12b".into(),
    });
    assert_eq!(refused(f.engine.create_job(new)), ProviderId::new(SERVER));
    assert!(f.store.list_jobs().unwrap_or_default().is_empty());
}

/// Looking for the pages of a bibliography sends nothing and asks for nothing; reading them does.
#[tokio::test]
async fn a_bibliography_is_looked_for_without_consent_and_read_with_it() {
    let (f, told) = asking();
    let notes = f.dir.path().join("notes.txt");
    std::fs::write(
        &notes,
        "Bibliographie\nSow, F. (2021). Femmes et savoirs.\n",
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let notes = kalamu_media::inspect(&notes, None).unwrap_or_else(|e| panic!("{e}"));
    let mut request = cloud_job(Task::Analysis, vec![notes.clone()]);
    request.setups[0].preset_id = Some("analysis.references".into());
    told.only(&[]);
    assert!(f.engine.bibliography_pages(&notes).is_ok());
    refused(f.engine.create_job(request.clone()));
    assert!(f.store.list_jobs().unwrap_or_default().is_empty());

    // Agreed to, then withdrawn: a job made is not started.
    told.only(&["fake"]);
    let job = f
        .engine
        .create_job(request)
        .unwrap_or_else(|e| panic!("{e}"));
    told.only(&[]);
    refused(f.engine.start(job.id));
    assert_eq!(f.fake.calls(), 0);
}

/// The dictionary's proposals and a screening are jobs made for a project: asked as any job.
#[tokio::test]
async fn a_job_made_for_a_project_is_refused_without_consent() {
    let (f, told) = asking();
    let names = f.dir.path().join("names.txt");
    std::fs::write(&names, "Amadou Hampâté Bâ\nA. H. Bâ\n").unwrap_or_else(|e| panic!("{e}"));
    let names = kalamu_media::inspect(&names, None).unwrap_or_else(|e| panic!("{e}"));
    let mut request = cloud_job(Task::Analysis, vec![names]);
    request.setups[0].preset_id = Some(kalamu_prompts::DICTIONARY_MERGES.to_string());
    told.only(&[]);
    refused(
        f.engine
            .create_job_for(request, Some(kalamu_core::ProjectId::new())),
    );
    assert!(f.store.list_jobs().unwrap_or_default().is_empty());
}

#[tokio::test]
async fn a_job_is_refused_on_start_resume_and_retry_once_consent_is_withdrawn() {
    let (f, told) = asking();
    f.fake
        .fail(2, vec![ProviderError::Transient("busy".into()); 3]);
    let job = f.new_job(vec![f.pdf("entretien.pdf", 2)], &["fake-model"]);
    assert_eq!(f.run(job.id).await, JobStatus::CompletedWithErrors);
    let calls = f.fake.calls();

    // Withdrawn, as a server's is when its address changes.
    told.only(&[]);
    refused(f.engine.retry_failed(job.id));
    let pieces = f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(
        count(&pieces, PieceStatus::Failed),
        1,
        "a refused retry puts nothing back"
    );
    refused(f.engine.start(job.id));
    refused(f.engine.check_consent_job(job.id));
    assert_eq!(f.fake.calls(), calls);
    assert!(!f.engine.is_running(job.id));

    // Given again, the retry reads the page that failed.
    told.all();
    let mut events = f.engine.subscribe();
    f.engine
        .retry_failed(job.id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(finished(&mut events, job.id).await, JobStatus::Completed);
    assert_eq!(f.fake.calls(), calls + 1);
}

/// A job made by an older version, or brought in a project file, was never asked: it is made
/// already, and starting it is refused.
#[tokio::test]
async fn a_job_made_before_consent_was_asked_cannot_start() {
    let (f, told) = asking();
    let job = f.new_job(vec![f.pdf("lettre.pdf", 1)], &["fake-model"]);
    told.only(&[]);
    refused(f.engine.start(job.id));
    assert_eq!(f.fake.calls(), 0);
    assert_eq!(
        f.store.job(job.id).map(|j| j.status).ok(),
        Some(JobStatus::Pending)
    );
    // A job whose every answer is in the cache sends nothing more: nothing to agree to.
    told.all();
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    told.only(&[]);
    assert!(f.engine.check_consent_job(job.id).is_ok());
}

#[tokio::test]
async fn a_workflow_run_is_refused_without_consent_and_its_next_steps_held() {
    let (f, told) = asking();
    let scan = f.pdf("registre.pdf", 1);
    told.only(&[]);
    refused(f.engine.start_run(StartRun {
        workflow: extract_then_analyse(false, "fake-model"),
        name: "Registre".into(),
        sources: vec![scan.clone()],
        project: None,
        collection: None,
    }));
    assert!(f.store.list_jobs().unwrap_or_default().is_empty());
    assert!(f.engine.run_views().unwrap_or_default().is_empty());
    assert_eq!(f.fake.calls(), 0);

    // A run started with consent, waiting at its review: going on without it is refused, the
    // go-ahead not recorded and the next step's job not made.
    told.all();
    let view = f
        .run_workflow(extract_then_analyse(true, "fake-model"), vec![scan])
        .await;
    assert!(view.steps[1].job.is_none(), "{view:?}");
    job_of(&view, 0);
    let calls = f.fake.calls();
    told.only(&[]);
    refused(f.engine.approve_step(view.run.id, 0));
    refused(f.engine.check_consent_run(view.run.id));
    let after = f
        .engine
        .run_view(view.run.id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(after.steps[1].job.is_none());
    assert_eq!(f.fake.calls(), calls);

    told.all();
    assert!(f.engine.approve_step(view.run.id, 0).is_ok());
}

#[tokio::test]
async fn a_passage_or_a_region_read_again_is_refused_without_consent() {
    let (f, told) = asking();
    let job = f.new_job(vec![f.pdf("entretien.pdf", 1)], &["fake-model"]);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    let calls = f.fake.calls();
    let passage = PassageAsk {
        id: "p1".into(),
        job_id: job.id,
        setup_id: job.setups[0].id,
        source_id: job.sources[0].id,
        index: 0,
        before: String::new(),
        passage: "fake-model".into(),
        after: String::new(),
        at: 0,
        provider: ProviderId::new("fake"),
        model: "fake-model".into(),
        preset_id: None,
    };
    let region = RegionAsk {
        id: "r1".into(),
        job_id: job.id,
        source_id: job.sources[0].id,
        page: 1,
        half: None,
        x: 0.1,
        y: 0.1,
        width: 0.5,
        height: 0.2,
        region_id: "drawn-1".into(),
        target: ReadingTarget::Region,
        provider: ProviderId::new("fake"),
        model: "fake-model".into(),
        preset_id: None,
    };
    told.only(&[]);
    refused(f.engine.ask_passage(passage.clone()).await);
    refused(f.engine.ask_region_reading(region.clone()).await);
    assert_eq!(f.fake.calls(), calls);

    // Agreed to, neither is refused for want of consent.
    told.all();
    assert!(passed(&f.engine.ask_passage(passage).await));
    assert!(passed(&f.engine.ask_region_reading(region).await));
}

#[tokio::test]
async fn the_rest_of_a_sample_and_a_comparison_are_refused_without_consent() {
    let (f, told) = asking();
    let mut request = cloud_job(Task::TextExtraction, vec![f.pdf("bulletin.pdf", 4)]);
    request.settings = JobSettings {
        sample_pages: Some(1),
        ..Default::default()
    };
    let sample = f
        .engine
        .create_job(request)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.run(sample.id).await, JobStatus::Completed);
    let compare = |model: &str| crate::CompareRequest {
        job: sample.id,
        provider: ProviderId::new("fake"),
        model: model.into(),
        preset_id: None,
        options: None,
        sources: None,
        name: "Comparaison".into(),
    };

    told.only(&[]);
    refused(
        f.engine
            .rest_of_sample(sample.id, sample.setups[0].id, "Reste".into()),
    );
    refused(f.engine.compare_job(compare("pro")));
    assert_eq!(
        f.store.list_jobs().unwrap_or_default().len(),
        1,
        "nothing made"
    );

    told.all();
    assert!(
        f.engine
            .rest_of_sample(sample.id, sample.setups[0].id, "Reste".into())
            .is_ok()
    );
    assert!(f.engine.compare_job(compare("pro")).is_ok());
}

/// An engine whose providers are the fake service and a server of the researcher's own at
/// `address`, with what the researcher agreed to.
fn with_server(reach: Reach, address: &str) -> (Arc<Engine>, Arc<Own>, tempfile::TempDir) {
    let own = Own::new(reach, address, false);
    let store = Arc::new(SqliteStore::in_memory().unwrap_or_else(|_| panic!("store")));
    let dir = tempfile::tempdir().unwrap_or_else(|_| panic!("tempdir"));
    // Built bare: `test_engine` would agree to everything.
    let engine = Engine::new(
        store,
        vec![Fake::new(), own.clone()],
        Catalog::bundled().with_servers(&servers(address)),
        PromptLibrary::in_memory(),
        Arc::new(Keys),
        EngineConfig {
            concurrency: 1,
            max_attempts: 2,
            ..test_config(dir.path())
        },
    );
    (engine, own, dir)
}

fn on_the_server(dir: &std::path::Path) -> NewJob {
    let path = dir.join("entretien.pdf");
    std::fs::write(&path, kalamu_media::sample_pdf(&[(595.0, 842.0)], false))
        .unwrap_or_else(|e| panic!("{e}"));
    let scan = kalamu_media::inspect(&path, None).unwrap_or_else(|e| panic!("{e}"));
    NewJob {
        setups: vec![SetupRequest {
            question_set: None,
            provider: ProviderId::new(SERVER),
            model: "gemma3:12b".into(),
            preset_id: None,
            label: None,
            options: Default::default(),
            merge: None,
        }],
        ..cloud_job(Task::TextExtraction, vec![scan])
    }
}

/// Nothing leaves the computer: nothing to agree to, even with no consent recorded at all.
#[tokio::test]
async fn a_server_on_this_computer_is_never_asked_about() {
    let (engine, own, dir) = with_server(Reach::ThisComputer, "http://localhost:11434");
    Told::everything(&engine).only(&[]);
    assert!(engine.unconsented(vec![ProviderId::new(SERVER)]).is_empty());
    let job = engine
        .create_job(on_the_server(dir.path()))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(run_to_end(&engine, job.id).await, JobStatus::Completed);
    assert_eq!(own.calls.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn a_server_elsewhere_on_the_network_is_refused_without_consent() {
    let (engine, own, dir) = with_server(Reach::Network, "http://192.168.1.20:11434");
    let told = Told::everything(&engine);
    told.only(&["fake"]);
    assert_eq!(
        engine.unconsented(vec![
            ProviderId::new("fake"),
            ProviderId::new(SERVER),
            ProviderId::new(SERVER),
        ]),
        vec![ProviderId::new(SERVER)]
    );
    assert_eq!(
        refused(engine.create_job(on_the_server(dir.path()))),
        ProviderId::new(SERVER)
    );
    assert_eq!(own.calls.load(Ordering::SeqCst), 0);
    told.only(&[SERVER]);
    assert!(engine.create_job(on_the_server(dir.path())).is_ok());
}

/// A shell that forgot to hand the engine its consents sends nothing off this computer.
#[tokio::test]
async fn an_engine_handed_no_consents_refuses_every_provider_off_this_computer() {
    let (engine, own, dir) = with_server(Reach::Network, "http://192.168.1.20:11434");
    assert_eq!(
        refused(engine.create_job(on_the_server(dir.path()))),
        ProviderId::new(SERVER)
    );
    refused(engine.check_consent(&[ProviderId::new("fake")]));
    assert_eq!(own.calls.load(Ordering::SeqCst), 0);
}

/// A server since removed can be sent nothing: the work that names it is refused as unknown,
/// which the shells word as the server removed, before consent is looked at.
#[tokio::test]
async fn work_for_a_provider_the_engine_does_not_know_is_refused_as_unknown() {
    let (f, told) = asking();
    told.only(&[]);
    let gone = ProviderId::new("own-00000000");
    assert!(matches!(
        f.engine
            .check_consent(&[ProviderId::new("fake"), gone.clone()]),
        Err(EngineError::UnknownProvider(_))
    ));
    assert!(f.engine.unconsented(vec![gone]).is_empty());
}

/// The command line's `--allow-send`: consent for one run, held by who gave it and recorded
/// nowhere. The shells' question, what the researcher has yet to agree to, keeps listing it.
#[tokio::test]
async fn consent_for_now_lets_work_pass_while_it_is_held_and_is_never_recorded() {
    let (f, told) = asking();
    let scan = f.pdf("lettre.pdf", 1);
    told.only(&[]);
    let fake = ProviderId::new("fake");
    let agreed = f.engine.consent_for_now(&[fake.clone(), fake.clone()]);
    let again = f.engine.consent_for_now(std::slice::from_ref(&fake));
    assert_eq!(f.engine.unconsented(vec![fake.clone()]), vec![fake.clone()]);
    let job = f
        .engine
        .create_job(cloud_job(Task::TextExtraction, vec![scan.clone()]))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.run(job.id).await, JobStatus::Completed);

    // Held twice, it stands until the last lets go.
    drop(agreed);
    assert!(f.engine.check_consent(std::slice::from_ref(&fake)).is_ok());
    drop(again);
    refused(f.engine.check_consent(std::slice::from_ref(&fake)));
    refused(
        f.engine
            .create_job(cloud_job(Task::TextExtraction, vec![scan])),
    );
}

#[tokio::test]
async fn an_answer_from_the_search_s_passages_is_refused_without_consent_to_send_files() {
    use crate::meaning::answer::tests::{Answerer, asking, prepared};
    use crate::meaning::tests::ask;

    let cloud = Answerer::new("answers", Reach::Cloud);
    let f = prepared(&cloud).await;
    let found = f
        .meaning
        .search(f.project, ask("mosque"))
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    // The project's own consent, to its embedding model, stands; the answer's model is
    // another provider, asked about as any that is sent files.
    f.files.only(&[]);
    let refused = f
        .meaning
        .answer(f.project, asking(&found, "answers"))
        .await
        .err()
        .unwrap_or_else(|| panic!("answered without consent"));
    assert_eq!(refused.code(), "provider.consent");
    assert!(matches!(
        refused,
        crate::MeaningError::Consent { ref provider, .. } if provider.as_str() == "answers"
    ));
    assert_eq!(cloud.calls(), 0);

    f.files.only(&["answers"]);
    assert!(
        f.meaning
            .answer(f.project, asking(&found, "answers"))
            .await
            .is_ok()
    );
    assert_eq!(cloud.calls(), 1);
}

#[tokio::test]
async fn a_synthesis_across_interviews_and_a_brief_are_refused_without_consent() {
    use crate::meaning::answer::tests::{Answerer, prepared};

    let cloud = Answerer::new("answers", Reach::Cloud);
    let f = prepared(&cloud).await;
    let engine = f.meaning.engine.clone();
    let synthesis = || crate::ThemeSynthesisRequest {
        project_id: f.project,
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
        provider: ProviderId::new("answers"),
        model: "answers-1".into(),
        counter_reading: false,
    };
    let brief = || crate::NextInterviewRequest {
        project_id: f.project,
        read_from: crate::ReadFrom::Project,
        research_question: None,
        guide: None,
        covered_themes: vec![("Land".into(), 1)],
        absent_guide_themes: Vec::new(),
        unexplored_leads: Vec::new(),
        language: None,
        provider: ProviderId::new("answers"),
        model: "answers-1".into(),
    };
    f.files.only(&[]);
    // The estimate sends nothing and is not refused; the call is.
    assert!(engine.estimate_theme_synthesis(&synthesis()).is_ok());
    refused(engine.synthesise_theme("ask", synthesis()).await);
    refused(engine.next_interview_brief("ask", brief()).await);
    assert_eq!(cloud.calls(), 0);

    f.files.only(&["answers"]);
    assert!(passed(&engine.synthesise_theme("ask", synthesis()).await));
    assert!(passed(&engine.next_interview_brief("ask", brief()).await));
    // Each was sent, however its stand-in's answer was then read.
    assert!(cloud.calls() >= 2, "{}", cloud.calls());
}
