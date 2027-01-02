//! Preparation runs and questions through the engine, with the fake embedder over a real job
//! database and vector index: consent, keys and readiness checked first, a run stopped part-way
//! going on without embedding anything twice, a rate limit retried, a refused key recorded, and
//! the cost of runs and questions kept.

#![allow(clippy::unwrap_used)]

use std::sync::Arc;
use std::time::Duration;

use kalamu_core::test_support::FakeEmbedder;
use kalamu_core::{
    ApiKey, Document, DocumentId, DocumentLink, EmbedLimits, EmbeddingLog, EmbeddingModel,
    EmbeddingRunState, InputKind, Job, JobId, JobSettings, JobStatus, JobStore, OutputSettings,
    PieceRef, PieceState, PieceStatus, ProcessOutput, Project, ProjectId, ProjectStore,
    PromptSnapshot, ProviderError, ProviderId, Setup, SetupId, SetupOptions, SourceFile, SourceId,
    StoredResult, Task, Timestamp,
};
use kalamu_prompts::PromptLibrary;
use kalamu_search::{MeaningRequest, ResultPolicy, ReviewFilter, Search};
use kalamu_store::{SqliteIndex, SqliteStore, SqliteVectors};

use super::*;
use crate::{EngineConfig, KeySource};

/// A key for the cloud embedder only.
struct Keys;

impl KeySource for Keys {
    fn key(&self, provider: &ProviderId) -> Option<ApiKey> {
        (provider.as_str() == "cloud").then(|| ApiKey::new("test"))
    }
}

fn model(provider: &str, local: bool) -> EmbeddingModel {
    EmbeddingModel {
        id: format!("{provider}-embed"),
        provider: ProviderId::new(provider),
        name: format!("{provider} embed"),
        dimensions: vec![64, 32],
        max_chars: 2000,
        input_price: (!local).then_some(0.15),
        local,
        multilingual: true,
    }
}

const LIMITS: EmbedLimits = EmbedLimits {
    texts: 2,
    chars: 2000,
};

pub(crate) struct Fixture {
    pub(crate) meaning: Arc<Meaning>,
    pub(crate) cloud: Arc<FakeEmbedder>,
    pub(crate) local: Arc<FakeEmbedder>,
    pub(crate) store: Arc<SqliteStore>,
    pub(crate) project: ProjectId,
    /// The providers the researcher agreed to send their files to: every one, until a test
    /// says otherwise. An answer from the passages asks it beside the project's own consent.
    pub(crate) files: Arc<crate::consent::testing::Told>,
}

pub(crate) fn fixture(pages: usize) -> Fixture {
    fixture_with(pages, Vec::new(), kalamu_catalog::Catalog::bundled())
}

/// [`fixture`], with providers that answer questions and the catalogue that lists them.
pub(crate) fn fixture_with(
    pages: usize,
    providers: Vec<Arc<dyn kalamu_core::Provider>>,
    catalog: kalamu_catalog::Catalog,
) -> Fixture {
    fixture_over(pages, providers, catalog, |vectors| vectors)
}

/// [`fixture_with`], its runs writing their vectors through what `over` makes of the index.
fn fixture_over(
    pages: usize,
    providers: Vec<Arc<dyn kalamu_core::Provider>>,
    catalog: kalamu_catalog::Catalog,
    over: impl FnOnce(Arc<dyn VectorIndex>) -> Arc<dyn VectorIndex>,
) -> Fixture {
    let store = Arc::new(SqliteStore::in_memory().unwrap());
    let engine = Engine::new(
        store.clone(),
        providers,
        catalog,
        PromptLibrary::in_memory(),
        Arc::new(Keys),
        EngineConfig {
            max_attempts: 3,
            base_delay: Duration::from_millis(5),
            ..EngineConfig::default()
        },
    );
    let files = crate::consent::testing::Told::everything(&engine);
    let vectors = Arc::new(SqliteVectors::in_memory().unwrap());
    let search = Arc::new(
        Search::new(
            store.clone(),
            store.clone(),
            Arc::new(SqliteIndex::in_memory().unwrap()),
        )
        .with_vectors(vectors.clone()),
    );
    let cloud = Arc::new(FakeEmbedder::cloud("cloud", LIMITS));
    let local = Arc::new(FakeEmbedder::local("offline", LIMITS));
    // A provider with no key saved.
    let nokey = Arc::new(FakeEmbedder::cloud("nokey", LIMITS));
    let meaning = Meaning::new(
        engine,
        search,
        over(vectors),
        store.clone(),
        vec![cloud.clone(), local.clone(), nokey],
        vec![
            model("cloud", false),
            model("offline", true),
            model("nokey", false),
            // Its embedder is missing: not offered.
            model("absent", false),
        ],
    );
    let project = project_with_pages(&store, pages);
    Fixture {
        meaning,
        cloud,
        local,
        store,
        project,
        files,
    }
}

/// A project of one document, a report of `pages` pages.
fn project_with_pages(store: &SqliteStore, pages: usize) -> ProjectId {
    let project = Project {
        id: ProjectId::new(),
        name: "Presse".into(),
        description: String::new(),
        archived: false,
        source_defaults: Default::default(),
        kept_here: None,
        created_at: Timestamp(1),
        updated_at: Timestamp(1),
    };
    store.put_project(&project).unwrap();
    read_document(store, project.id, "report", pages);
    project.id
}

/// Adds to `project` a document, `what` it is, whose extraction read `pages` pages, each about
/// a different subject.
pub(crate) fn read_document(
    store: &SqliteStore,
    project: ProjectId,
    what: &str,
    pages: usize,
) -> DocumentId {
    let source = SourceFile {
        id: SourceId::new(),
        path: format!("archive/{what}.pdf"),
        file_name: format!("{what}.pdf"),
        sha256: what.into(),
        size_bytes: 1,
        modified_ms: None,
        kind: InputKind::Pdf,
        page_count: Some(pages as u32),
        duration_ms: None,
        split_spreads: false,
        even_out_volume: false,
        dense_pages: None,
        title: None,
        derived_from: None,
        pages: Vec::new(),
        prepared: Vec::new(),
        origin_sha256: None,
        origin_path: None,
        chosen_pages: Vec::new(),
        imported: None,
        imported_ocr: None,
        read_as: None,
    };
    let document = Document {
        id: DocumentId::new(),
        project_id: project,
        title: what[..1].to_uppercase() + &what[1..],
        source: source.clone(),
        created_at: Timestamp(1),
        tags: Vec::new(),
        source_description: Default::default(),
        reference: None,
    };
    store.put_document(&document).unwrap();
    let setup = Setup {
        id: SetupId::new(),
        label: "Model".into(),
        provider: ProviderId::new("fake"),
        model: "m".into(),
        prompt: PromptSnapshot {
            preset_id: None,
            preset_name: "P".into(),
            template: String::new(),
            text: String::new(),
            user_prompt: String::new(),
            schema: None,
        },
        options: SetupOptions::default(),
        merge: None,
        pages_cap: None,
        windows: None,
    };
    let job = Job {
        id: JobId::new(),
        name: "Extraction".into(),
        task: Task::TextExtraction,
        created_at: Timestamp(1),
        sources: vec![source.clone()],
        setups: vec![setup.clone()],
        settings: JobSettings::default(),
        output: OutputSettings::default(),
        status: JobStatus::Completed,
    };
    store.create_job(&job).unwrap();
    for i in 0..pages {
        let key = format!("{}-{i}", job.id);
        store
            .put_result(&StoredResult {
                cache_key: key.clone(),
                provider: ProviderId::new("fake"),
                model: "m".into(),
                output: ProcessOutput {
                    text: format!(
                        "Page {i} of the {what} tells of subject number {i}, the mosque, the \
                         school and the market of the town in the year 19{i:02}."
                    ),
                    ..ProcessOutput::default()
                },
                request: Vec::new(),
                cost_usd: None,
                duration_ms: 1,
                created_at: Timestamp(1),
                read_on: None,
            })
            .unwrap();
        store
            .upsert_piece(&PieceState {
                job_id: job.id,
                setup_id: setup.id,
                source_id: source.id,
                index: i as u32,
                piece: PieceRef::page(i as u32 + 1),
                status: PieceStatus::Done,
                cache_key: Some(key),
                error: None,
                reason: None,
                attempts: 1,
                updated_at: Timestamp(1),
                alone: false,
            })
            .unwrap();
    }
    store
        .put_link(&DocumentLink {
            document_id: document.id,
            job_id: job.id,
            source_id: source.id,
            linked_at: Timestamp(1),
        })
        .unwrap();
    document.id
}

pub(crate) fn ask(query: &str) -> MeaningRequest {
    MeaningRequest {
        query: query.into(),
        collection: None,
        tag: None,
        task: None,
        review: ReviewFilter::Any,
        results: ResultPolicy::Preferred,
        include_media: false,
    }
}

impl Fixture {
    pub(crate) fn choose(&self, provider: &str) {
        self.meaning
            .choose(
                self.project,
                &ProviderId::new(provider),
                &format!("{provider}-embed"),
            )
            .unwrap();
    }

    pub(crate) async fn prepare(&self) -> Result<EmbeddingRun, MeaningError> {
        let ready = self.meaning.check(self.project)?;
        self.meaning.clone().run(ready).await
    }
}

#[tokio::test]
async fn nothing_is_sent_without_a_model_consent_a_key_or_the_model_downloaded() {
    let f = fixture(3);
    assert!(matches!(
        f.meaning.check(f.project),
        Err(MeaningError::NoModel)
    ));
    let offered: Vec<String> = f.meaning.models().into_iter().map(|m| m.id).collect();
    assert_eq!(offered, ["cloud-embed", "offline-embed", "nokey-embed"]);
    assert!(matches!(
        f.meaning
            .choose(f.project, &ProviderId::new("absent"), "absent-embed"),
        Err(MeaningError::UnknownModel(_))
    ));

    // A cloud model: refused until the researcher agrees, the question too.
    f.choose("cloud");
    let status = f.meaning.status(f.project).unwrap();
    assert_eq!(status.counts.as_ref().unwrap().chunks, 3);
    assert!(status.estimated_cost_usd.unwrap() > 0.0);
    assert_eq!(status.choice.unwrap().space.dimensions, 64);
    assert!(matches!(
        f.meaning.check(f.project),
        Err(MeaningError::NoConsent(_))
    ));
    assert!(matches!(
        f.meaning.search(f.project, ask("mosque")).await,
        Err(MeaningError::NoConsent(_))
    ));

    f.choose("nokey");
    assert!(matches!(
        f.meaning.check(f.project),
        Err(MeaningError::MissingKey(_))
    ));
    assert_eq!(
        f.meaning.status(f.project).unwrap().blocked.as_deref(),
        Some("provider.missing_key")
    );

    f.choose("offline");
    f.local.set_missing(true);
    let err = f.meaning.check(f.project).err().unwrap();
    assert_eq!(err.code(), "provider.not_installed");
    assert!(f.cloud.calls().is_empty() && f.local.calls().is_empty());

    // A local model needs no consent: nothing leaves the computer.
    f.local.set_missing(false);
    let run = f.prepare().await.unwrap();
    assert_eq!(run.state, EmbeddingRunState::Done);
    assert_eq!((run.chunks, run.tokens, run.cost_usd), (3, 0, None));
    assert!(f.local.calls().iter().all(|c| !c.keyed));
}

#[tokio::test]
async fn a_run_records_its_cost_and_a_question_adds_its_own() {
    let f = fixture(5);
    f.choose("cloud");
    f.meaning.consent(f.project).unwrap();
    let run = f.prepare().await.unwrap();
    assert_eq!(run.state, EmbeddingRunState::Done);
    assert_eq!(run.chunks, 5);
    assert!(run.tokens > 0);
    let expected = run.tokens as f64 * 0.15 / 1_000_000.0;
    assert!((run.cost_usd.unwrap() - expected).abs() < 1e-12);
    // Three calls of at most two texts.
    assert_eq!(f.cloud.calls().len(), 3);
    assert!(
        f.cloud
            .calls()
            .iter()
            .all(|c| c.keyed && c.texts.len() <= 2)
    );

    let view = f
        .meaning
        .search(f.project, ask("subject number 3"))
        .await
        .unwrap();
    assert_eq!(view.documents.len(), 1);
    assert_eq!(view.documents[0].passages[0].hit.index, 3);
    let status = f.meaning.status(f.project).unwrap();
    let choice = status.choice.unwrap();
    assert_eq!(choice.queries, 1);
    assert!(choice.query_tokens > 0);
    assert_eq!(status.counts.unwrap().chunks, 0);
    assert!(status.prepared_at.is_some());
    assert!(status.spent_usd.unwrap() > run.cost_usd.unwrap());
    assert_eq!(f.store.embedding_runs(f.project).unwrap().len(), 1);
    // The map needs five documents; one is not enough.
    let map = f.meaning.map(f.project).unwrap();
    assert!(map.points.is_empty());
    assert_eq!(map.placed, 1);
}

#[tokio::test]
async fn a_run_paused_part_way_goes_on_without_embedding_anything_twice() {
    let f = fixture(10);
    f.choose("cloud");
    f.meaning.consent(f.project).unwrap();
    let meaning = Arc::downgrade(&f.meaning);
    let project = f.project;
    f.cloud.after_call(move |n| {
        if n == 2
            && let Some(m) = meaning.upgrade()
        {
            m.pause(project);
        }
    });
    let mut progress = f.meaning.subscribe();
    let first = f.prepare().await.unwrap();
    assert_eq!(first.state, EmbeddingRunState::Paused);
    assert_eq!(first.chunks, 4);
    let mut last = None;
    while let Ok(p) = progress.try_recv() {
        last = Some(p);
    }
    let last = last.unwrap();
    assert_eq!((last.done, last.total), (4, 10));
    assert_eq!(
        f.meaning.status(f.project).unwrap().counts.unwrap().chunks,
        6
    );

    let second = f.prepare().await.unwrap();
    assert_eq!(second.state, EmbeddingRunState::Done);
    assert_eq!(second.chunks, 6);
    let mut sent = f.cloud.passages();
    assert_eq!(sent.len(), 10);
    sent.sort();
    sent.dedup();
    assert_eq!(sent.len(), 10, "no chunk sent twice");
    let runs = f.store.embedding_runs(f.project).unwrap();
    assert_eq!(runs.len(), 2);
}

/// The month's ceiling reached by a batch's cost stops the run before the next batch: what was
/// embedded is kept, said in the run's own words, and the next run goes on from there.
#[tokio::test]
async fn a_run_stops_at_the_months_ceiling_and_goes_on_from_there() {
    let f = fixture(10);
    f.choose("cloud");
    f.meaning.consent(f.project).unwrap();
    // Above nothing spent, so the first batch is sent; its cost reaches it.
    f.meaning
        .engine
        .set_spending_rules(crate::spending::SpendingRules {
            month_ceiling_usd: Some(1e-12),
            ..Default::default()
        });
    let stopped = f.prepare().await;
    assert_eq!(stopped.err().unwrap().code(), "meaning.month_ceiling");
    assert_eq!(f.cloud.calls().len(), 1);
    let runs = f.store.embedding_runs(f.project).unwrap();
    assert_eq!(runs[0].state, EmbeddingRunState::Failed);
    assert_eq!(runs[0].chunks, 2, "what was embedded is kept");

    f.meaning
        .engine
        .set_spending_rules(crate::spending::SpendingRules::default());
    let second = f.prepare().await.unwrap();
    assert_eq!(second.state, EmbeddingRunState::Done);
    assert_eq!(second.chunks, 8);
    let mut sent = f.cloud.passages();
    sent.sort();
    sent.dedup();
    assert_eq!(sent.len(), 10, "no chunk sent twice");
}

#[tokio::test]
async fn a_rate_limit_is_waited_out_and_a_refused_key_ends_the_run() {
    let f = fixture(2);
    f.choose("cloud");
    f.meaning.consent(f.project).unwrap();
    // More limits in a row than a batch has attempts: waited out, never counted as failures,
    // as a job's pages wait them out.
    let limited = || ProviderError::RateLimited {
        retry_after: Some(Duration::from_millis(1)),
        message: "slow down".into(),
    };
    let attempts = f.meaning.engine.config.max_attempts as usize;
    f.cloud.fail_with((0..attempts + 2).map(|_| limited()));
    let run = f.prepare().await.unwrap();
    assert_eq!((run.state, run.chunks), (EmbeddingRunState::Done, 2));

    // Another project, with a key the provider refuses.
    let f = fixture(2);
    f.choose("cloud");
    f.meaning.consent(f.project).unwrap();
    f.cloud.fail_with([ProviderError::Auth("bad key".into())]);
    let err = f.prepare().await.unwrap_err();
    assert_eq!(err.code(), "provider.auth");
    let runs = f.store.embedding_runs(f.project).unwrap();
    assert_eq!(runs[0].state, EmbeddingRunState::Failed);
    assert_eq!(runs[0].error.as_deref(), Some("provider.auth"));
    assert_eq!(runs[0].chunks, 0);
    // Nothing kept from it: the next run embeds all.
    assert_eq!(
        f.meaning.status(f.project).unwrap().counts.unwrap().chunks,
        2
    );
}

#[tokio::test]
async fn a_second_run_does_not_start_beside_the_first_and_runs_left_running_are_interrupted() {
    let f = fixture(2);
    f.choose("offline");
    let ready = f.meaning.check(f.project).unwrap();
    assert!(matches!(
        f.meaning.check(f.project),
        Err(MeaningError::AlreadyRunning)
    ));
    // Said while it runs, for the app to ask before it closes.
    assert_eq!(f.meaning.preparing(), [f.project]);
    f.meaning.clone().run(ready).await.unwrap();
    assert!(f.meaning.preparing().is_empty());
    assert!(f.meaning.check(f.project).is_ok());

    let mut run = f.store.embedding_runs(f.project).unwrap()[0].clone();
    run.state = EmbeddingRunState::Running;
    f.store.update_run(&run).unwrap();
    assert_eq!(f.meaning.recover().unwrap(), 1);
}

#[tokio::test]
async fn a_project_kept_on_this_computer_sends_neither_its_text_nor_a_question_elsewhere() {
    let f = fixture(3);
    let projects = kalamu_projects::Projects::new(f.store.clone(), f.store.clone());
    f.meaning
        .engine
        .set_source_documents(Arc::new(projects.clone()));
    projects.set_kept_here(f.project, true).unwrap();

    // Even with consent given before the project was kept.
    f.choose("cloud");
    f.meaning.consent(f.project).unwrap();
    let refused = f.meaning.check(f.project).err().unwrap();
    assert_eq!(refused.code(), "project.kept_here");
    assert!(refused.to_string().contains("Presse"), "{refused}");
    assert!(matches!(
        f.meaning.search(f.project, ask("mosque")).await,
        Err(MeaningError::KeptHere { .. })
    ));
    assert!(f.cloud.calls().is_empty());

    // A model on this computer prepares and answers as before.
    f.choose("offline");
    let run = f.prepare().await.unwrap();
    assert_eq!(run.state, EmbeddingRunState::Done);
    assert!(f.meaning.search(f.project, ask("mosque")).await.is_ok());

    // Lifted, the cloud model may be used again.
    projects.set_kept_here(f.project, false).unwrap();
    f.choose("cloud");
    assert!(!matches!(
        f.meaning.check(f.project),
        Err(MeaningError::KeptHere { .. })
    ));
}

/// A document of the project that a kept project has too: a preparation that would send its text
/// is refused before its first call, and the run's record names the document and that project.
#[tokio::test]
async fn a_document_a_kept_project_has_too_is_not_sent_to_prepare_another_s_search() {
    let f = fixture(2);
    let projects = kalamu_projects::Projects::new(f.store.clone(), f.store.clone());
    f.meaning
        .engine
        .set_source_documents(Arc::new(projects.clone()));
    let interview = read_document(&f.store, f.project, "interview", 3);
    let source = |id: DocumentId| {
        let documents = f.store.documents(f.project).unwrap();
        documents.into_iter().find(|d| d.id == id).unwrap().source
    };
    let kept = projects.create("Entretiens", "").unwrap().id;
    projects
        .add_documents(kept, vec![source(interview)], None)
        .unwrap();
    projects.set_kept_here(kept, true).unwrap();

    f.choose("cloud");
    f.meaning.consent(f.project).unwrap();
    let refused = f.prepare().await.err().unwrap();
    assert_eq!(refused.code(), "project.kept_here");
    let said = refused.to_string();
    assert!(
        said.contains("“Interview” is also in “Entretiens”, which is kept on this computer"),
        "{said}"
    );
    assert!(f.cloud.calls().is_empty(), "not even the report's pages");
    let run = f.store.embedding_runs(f.project).unwrap()[0].clone();
    assert_eq!(run.state, EmbeddingRunState::Failed);
    assert_eq!(run.error.as_deref(), Some("project.kept_here"));
    assert_eq!(run.detail.as_deref(), Some("“Interview”, “Entretiens”"));

    // Taken out of the project, the rest is prepared; a question of it goes to the same model.
    projects.delete_documents(f.project, &[interview]).unwrap();
    let run = f.prepare().await.unwrap();
    assert_eq!((run.state, run.chunks), (EmbeddingRunState::Done, 2));
    assert!(f.meaning.search(f.project, ask("mosque")).await.is_ok());
}

/// The project is kept while its text is being prepared: what was embedded is kept, and the next
/// batch is not sent.
#[tokio::test]
async fn a_project_kept_while_its_text_is_prepared_sends_no_more_of_it() {
    let f = fixture(6);
    let projects = kalamu_projects::Projects::new(f.store.clone(), f.store.clone());
    f.meaning
        .engine
        .set_source_documents(Arc::new(projects.clone()));
    f.choose("cloud");
    f.meaning.consent(f.project).unwrap();
    let project = f.project;
    f.cloud.after_call(move |_| {
        projects.set_kept_here(project, true).unwrap();
    });
    let refused = f.prepare().await.err().unwrap();
    assert_eq!(refused.code(), "project.kept_here");
    assert_eq!(f.cloud.calls().len(), 1);
    let runs = f.store.embedding_runs(f.project).unwrap();
    assert_eq!(runs[0].state, EmbeddingRunState::Failed);
    assert_eq!(runs[0].chunks, 2, "what was embedded is kept");
}

/// Kept while a batch, or a question, waits for a rate limit to pass: it is not sent again.
#[tokio::test]
async fn a_project_kept_while_its_text_waits_its_turn_sends_none_of_it() {
    let f = fixture(6);
    let projects = kalamu_projects::Projects::new(f.store.clone(), f.store.clone());
    f.meaning
        .engine
        .set_source_documents(Arc::new(projects.clone()));
    f.choose("cloud");
    f.meaning.consent(f.project).unwrap();
    let limited = || {
        f.cloud.fail_with([ProviderError::RateLimited {
            retry_after: Some(Duration::from_millis(200)),
            message: "slow down".into(),
        }]);
    };
    let kept_meanwhile = async || {
        while f.cloud.failures_left() > 0 {
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
        projects.set_kept_here(f.project, true).unwrap();
    };
    limited();
    let (refused, ()) = tokio::join!(f.prepare(), kept_meanwhile());
    assert_eq!(refused.err().unwrap().code(), "project.kept_here");
    assert!(f.cloud.calls().is_empty());
    let run = f.store.embedding_runs(f.project).unwrap()[0].clone();
    assert_eq!(run.state, EmbeddingRunState::Failed);
    assert_eq!(run.error.as_deref(), Some("project.kept_here"));

    projects.set_kept_here(f.project, false).unwrap();
    f.prepare().await.unwrap();
    let sent = f.cloud.calls().len();
    limited();
    let question = f.meaning.search(f.project, ask("mosque"));
    let (refused, ()) = tokio::join!(question, kept_meanwhile());
    assert!(matches!(refused, Err(MeaningError::KeptHere { .. })));
    assert_eq!(f.cloud.calls().len(), sent);
}

#[tokio::test]
async fn consent_for_now_lets_one_run_send_and_is_never_recorded() {
    let f = fixture(3);
    f.choose("cloud");
    // Nothing chosen to agree to before a model.
    let other = fixture(1);
    assert!(matches!(
        other.meaning.consent_for_now(other.project),
        Err(MeaningError::NoModel)
    ));

    let agreed = f.meaning.consent_for_now(f.project).unwrap();
    let run = f.prepare().await.unwrap();
    assert_eq!(run.state, EmbeddingRunState::Done);
    assert!(f.meaning.search(f.project, ask("mosque")).await.is_ok());
    let sent = f.cloud.calls().len();
    assert!(sent > 0);
    // Recorded nowhere: the project's choice still says no consent was given.
    let choice = f.meaning.status(f.project).unwrap().choice.unwrap();
    assert!(choice.consented_at.is_none());

    let projects = kalamu_projects::Projects::new(f.store.clone(), f.store.clone());
    f.meaning
        .engine
        .set_source_documents(Arc::new(projects.clone()));
    // A project kept on this computer is refused whatever was agreed.
    projects.set_kept_here(f.project, true).unwrap();
    assert_eq!(
        f.meaning.check(f.project).err().unwrap().code(),
        "project.kept_here"
    );
    projects.set_kept_here(f.project, false).unwrap();

    // The next run, over the same search by meaning (the open app's outlives the command that
    // was given it), is asked again: for its text, and for a question.
    drop(agreed);
    assert!(matches!(
        f.meaning.check(f.project),
        Err(MeaningError::NoConsent(_))
    ));
    assert!(matches!(
        f.meaning.search(f.project, ask("mosque")).await,
        Err(MeaningError::NoConsent(_))
    ));
    assert_eq!(f.cloud.calls().len(), sent, "nothing more was sent");
}

/// Two commands at once in the open app: the one that ends first takes only its own consent.
#[tokio::test]
async fn consent_for_now_given_twice_lasts_until_neither_is_held() {
    let f = fixture(1);
    f.choose("cloud");
    let first = f.meaning.consent_for_now(f.project).unwrap();
    let second = f.meaning.consent_for_now(f.project).unwrap();
    f.prepare().await.unwrap();
    drop(first);
    assert!(f.meaning.search(f.project, ask("mosque")).await.is_ok());
    drop(second);
    assert!(matches!(
        f.meaning.search(f.project, ask("mosque")).await,
        Err(MeaningError::NoConsent(_))
    ));
}

/// Agreed to for the model the project had: another chosen meanwhile is asked about.
#[tokio::test]
async fn consent_for_now_is_to_the_model_it_was_given_for() {
    let f = fixture(1);
    f.choose("cloud");
    let _agreed = f.meaning.consent_for_now(f.project).unwrap();
    let other = EmbeddingModel {
        id: "other".into(),
        ..model("cloud", false)
    };
    f.meaning.set_models(vec![model("cloud", false), other]);
    f.meaning
        .choose(f.project, &ProviderId::new("cloud"), "other")
        .unwrap();
    assert!(matches!(
        f.meaning.check(f.project),
        Err(MeaningError::NoConsent(_))
    ));
}

/// A vector index whose disk gives out: it writes `left` batches of chunks, then no more.
struct GivesOut {
    inner: Arc<dyn VectorIndex>,
    left: std::sync::atomic::AtomicUsize,
}

impl VectorIndex for GivesOut {
    fn stamps(
        &self,
        space: &kalamu_core::EmbeddingSpace,
        job: JobId,
    ) -> Result<Vec<kalamu_core::ChunkStamp>, kalamu_core::StoreError> {
        self.inner.stamps(space, job)
    }
    fn put(
        &self,
        space: &kalamu_core::EmbeddingSpace,
        chunks: &[kalamu_core::ChunkVector],
    ) -> Result<(), kalamu_core::StoreError> {
        use std::sync::atomic::Ordering::SeqCst;
        if !chunks.is_empty()
            && self
                .left
                .try_update(SeqCst, SeqCst, |n| n.checked_sub(1))
                .is_err()
        {
            return Err(kalamu_core::StoreError::Full);
        }
        self.inner.put(space, chunks)
    }
    fn restamp(
        &self,
        space: &kalamu_core::EmbeddingSpace,
        key: &kalamu_core::PassageKey,
        content: &str,
        stamp: &str,
    ) -> Result<(), kalamu_core::StoreError> {
        self.inner.restamp(space, key, content, stamp)
    }
    fn remove_passages(
        &self,
        keys: &[kalamu_core::PassageKey],
    ) -> Result<(), kalamu_core::StoreError> {
        self.inner.remove_passages(keys)
    }
    fn vectors(
        &self,
        space: &kalamu_core::EmbeddingSpace,
        jobs: &[JobId],
    ) -> Result<Vec<kalamu_core::ChunkVector>, kalamu_core::StoreError> {
        self.inner.vectors(space, jobs)
    }
    fn indexed_jobs(&self) -> Result<Vec<JobId>, kalamu_core::StoreError> {
        self.inner.indexed_jobs()
    }
    fn forget_job(&self, job: JobId) -> Result<(), kalamu_core::StoreError> {
        self.inner.forget_job(job)
    }
    fn spaces(
        &self,
        jobs: &[JobId],
    ) -> Result<Vec<kalamu_core::SpaceSize>, kalamu_core::StoreError> {
        self.inner.spaces(jobs)
    }
    fn remove_space(
        &self,
        space: &kalamu_core::EmbeddingSpace,
        jobs: &[JobId],
    ) -> Result<(), kalamu_core::StoreError> {
        self.inner.remove_space(space, jobs)
    }
    fn generation(&self) -> u64 {
        self.inner.generation()
    }
}

/// Vectors that cannot be written end the run as failed, with what was embedded before kept:
/// it is not left recorded as running until the next launch.
#[tokio::test]
async fn a_run_whose_vectors_cannot_be_written_is_recorded_as_failed() {
    let f = fixture_over(6, Vec::new(), kalamu_catalog::Catalog::bundled(), |inner| {
        Arc::new(GivesOut {
            inner,
            left: std::sync::atomic::AtomicUsize::new(1),
        })
    });
    f.choose("cloud");
    f.meaning.consent(f.project).unwrap();

    let failed = f.prepare().await;
    assert!(
        matches!(
            failed,
            Err(MeaningError::Store(kalamu_core::StoreError::Full))
        ),
        "{:?}",
        failed.map(|r| r.state)
    );
    assert_eq!(f.cloud.calls().len(), 2, "stopped at the batch not written");
    let runs = f.store.embedding_runs(f.project).unwrap();
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].state, EmbeddingRunState::Failed);
    assert!(runs[0].ended_at.is_some());
    assert!(runs[0].error.is_some(), "with why");
    assert_eq!(runs[0].chunks, 2, "what was written is kept");
    // Nothing is left claimed: the project can be prepared again.
    assert!(f.meaning.check(f.project).is_ok());
}
