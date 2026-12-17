//! A job's set-ups on a server that holds one model at a time (#375): the order the engine
//! sends their pieces in, model by model where the provider says changing model is costly and
//! source after source otherwise; how the model runs, asked once after its first answer; and
//! the time each page took, in provenance and New job's estimate.

use kalamu_catalog::{Catalog, Dialect, IMAGE_SIDES, OwnModel, OwnServer, OwnServers};
use kalamu_core::{AnswerTiming, LoadPlace, MergeStep, ModelLoad, Reach};

use super::own::SERVER;
use super::*;

/// A server of one's own that reads every page as its model's name and the page's number,
/// says the time each answer took, and remembers which model each call asked for.
struct Swapper {
    costly: bool,
    /// The model of each call, in the order the calls came.
    order: Mutex<Vec<String>>,
    /// Calls of the model `large` that fail before it answers.
    large_fails: Mutex<usize>,
}

impl Swapper {
    fn new(costly: bool) -> Arc<Self> {
        Arc::new(Self {
            costly,
            order: Mutex::new(Vec::new()),
            large_fails: Mutex::new(0),
        })
    }

    fn order(&self) -> Vec<String> {
        self.order.lock().unwrap_or_else(|p| p.into_inner()).clone()
    }
}

#[async_trait]
impl Provider for Swapper {
    fn id(&self) -> ProviderId {
        ProviderId::new(SERVER)
    }

    fn needs_key(&self) -> bool {
        false
    }

    fn reach(&self) -> Reach {
        Reach::ThisComputer
    }

    fn changing_model_is_costly(&self) -> bool {
        self.costly
    }

    async fn loaded(&self, _key: &ApiKey) -> Option<Vec<ModelLoad>> {
        // The first model half in the graphics memory, any other on the processor alone.
        Some(vec![
            ModelLoad::new("small", 4_000, 2_000, Some(16_384), None),
            ModelLoad::new("large", 9_000, 0, Some(16_384), None),
        ])
    }

    fn accepted_inputs(&self, _task: Task) -> &'static [&'static str] {
        &["image/png", "image/jpeg"]
    }

    async fn process(
        &self,
        _key: &ApiKey,
        request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        let first = {
            let mut order = self.order.lock().unwrap_or_else(|p| p.into_inner());
            let first = order.last().is_none_or(|last| last != request.model);
            order.push(request.model.to_string());
            first
        };
        let fails = request.model == "large" && {
            let mut left = self.large_fails.lock().unwrap_or_else(|p| p.into_inner());
            let fails = *left > 0;
            *left = left.saturating_sub(1);
            fails
        };
        if fails {
            return Err(ProviderError::Other("the model's runner stopped".into()));
        }
        let number = match &request.input.piece {
            kalamu_core::PieceRef::Page { number, .. } => *number,
            _ => 0,
        };
        Ok(ProcessOutput {
            text: format!("{} page {number}", request.model),
            // A model changed is loaded first: nine seconds more.
            timing: Some(AnswerTiming {
                total_ms: if first { 13_000 } else { 4_000 },
                load_ms: if first { 9_000 } else { 2 },
                reading_ms: 1_000,
                writing_ms: 2_998,
            }),
            ..ProcessOutput::default()
        })
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        Ok(vec!["small".into(), "large".into()])
    }
}

fn model(id: &str) -> OwnModel {
    OwnModel {
        id: id.into(),
        reads_pages: true,
        fills_forms: true,
        transcribes_audio: false,
        context: 16_384,
        max_output: 4_096,
        input_per_mtok: None,
        output_per_mtok: None,
        tried_at: None,
        digest: None,
        think: None,
        think_values: None,
        // As drawn: making each page smaller takes seconds in a debug build.
        image_max_side: *IMAGE_SIDES.end(),
        embeds: None,
        decides: false,
        decides_pictures: false,
    }
}

struct Bench {
    engine: Arc<Engine>,
    swapper: Arc<Swapper>,
    store: Arc<SqliteStore>,
    dir: tempfile::TempDir,
}

fn bench(costly: bool, concurrency: usize) -> Bench {
    let store = Arc::new(SqliteStore::in_memory().unwrap_or_else(|_| panic!("store")));
    let dir = tempfile::tempdir().unwrap_or_else(|_| panic!("tempdir"));
    let swapper = Swapper::new(costly);
    let servers = OwnServers {
        servers: vec![OwnServer {
            id: ProviderId::new(SERVER),
            name: "Office PC".into(),
            address: "http://localhost:11434".into(),
            dialect: Dialect::Ollama,
            key: false,
            at_once: 1,
            models: vec![model("small"), model("large")],
            another_computer: false,
            memory_gb: None,
        }],
    };
    let engine = Engine::new(
        store.clone(),
        vec![Fake::new(), swapper.clone()],
        Catalog::bundled().with_servers(&servers),
        PromptLibrary::in_memory(),
        Arc::new(Keys),
        EngineConfig {
            concurrency,
            max_attempts: 2,
            base_delay: Duration::from_millis(5),
            app_version: "test".into(),
            listening_cache: dir.path().join("listening"),
            snapshots: dir.path().join("snapshots"),
            ..EngineConfig::default()
        },
    );
    Bench {
        engine,
        swapper,
        store,
        dir,
    }
}

impl Bench {
    /// One-page photographs' stand-ins: `n` documents of one page each, each different.
    fn documents(&self, n: usize) -> Vec<SourceFile> {
        (0..n)
            .map(|i| {
                let path = self.dir.path().join(format!("letter-{i}.pdf"));
                // Each a page of its own size, so none is served from another's answer.
                let bytes = kalamu_media::sample_pdf(&[(595.0 + i as f32, 842.0)], false);
                std::fs::write(&path, bytes).unwrap_or_else(|_| panic!("write pdf"));
                kalamu_media::inspect(&path, None).unwrap_or_else(|_| panic!("inspect"))
            })
            .collect()
    }

    fn job(&self, task: Task, sources: Vec<SourceFile>, setups: Vec<SetupRequest>) -> Job {
        self.engine
            .create_job(NewJob {
                name: "Letters".into(),
                task,
                sources,
                setups,
                settings: Default::default(),
                output: OutputSettings {
                    formats: vec![ExportFormat::Txt, ExportFormat::Json],
                    ..Default::default()
                },
            })
            .unwrap_or_else(|e| panic!("create job: {e}"))
    }

    /// Runs `id` to its end, and returns how each model ran, as the engine said.
    async fn finished(&self, id: JobId) -> (JobStatus, Vec<ModelLoad>) {
        self.until_finished(id, false).await
    }

    /// Starts `id`, or with `retry` its failed pieces again, and waits for its end.
    async fn until_finished(&self, id: JobId, retry: bool) -> (JobStatus, Vec<ModelLoad>) {
        let mut events = self.engine.subscribe();
        let mut loads = Vec::new();
        let started = if retry {
            self.engine.retry_failed(id)
        } else {
            self.engine.start(id)
        };
        started.unwrap_or_else(|e| panic!("start: {e}"));
        loop {
            match tokio::time::timeout(Duration::from_secs(10), events.recv()).await {
                Ok(Ok(ProgressEvent::JobFinished { job_id, status })) if job_id == id => {
                    // The asks run on tasks of their own: a moment for the last to say.
                    while let Ok(Ok(ProgressEvent::ModelLoaded { load, .. })) =
                        tokio::time::timeout(Duration::from_millis(200), events.recv()).await
                    {
                        loads.push(load);
                    }
                    return (status, loads);
                }
                Ok(Ok(ProgressEvent::ModelLoaded { load, job_id, .. })) if job_id == id => {
                    loads.push(load);
                }
                Ok(Ok(_)) => {}
                other => panic!("no JobFinished event: {other:?}"),
            }
        }
    }
}

fn setup(model: &str) -> SetupRequest {
    SetupRequest {
        question_set: None,
        provider: ProviderId::new(SERVER),
        model: model.into(),
        preset_id: None,
        label: None,
        options: Default::default(),
        merge: None,
    }
}

/// Two set-ups on a server that loads one model at a time, over three documents of one page:
/// model by model, every file of each written, the same answers whatever the order.
#[tokio::test]
async fn a_comparison_on_a_server_that_swaps_models_is_sent_model_by_model() {
    let b = bench(true, 2);
    let job = b.job(
        Task::TextExtraction,
        b.documents(3),
        vec![setup("small"), setup("large")],
    );
    let (status, loads) = b.finished(job.id).await;
    assert_eq!(status, JobStatus::Completed);
    assert_eq!(
        b.swapper.order(),
        ["small", "small", "small", "large", "large", "large"]
    );
    for i in 0..3 {
        for model in ["small", "large"] {
            let text =
                std::fs::read_to_string(b.dir.path().join(format!("letter-{i}.{model}.txt")))
                    .unwrap_or_default();
            assert!(
                text.contains(&format!("{model} page 1")),
                "{i} {model}: {text}"
            );
        }
    }
    // Every piece recorded, both models', and every one finished.
    let pieces = b.store.pieces(job.id).unwrap_or_default();
    assert_eq!(pieces.len(), 6);
    assert_eq!(count(&pieces, PieceStatus::Done), 6);

    // How each model ran, asked once after its first answer.
    let mut said: Vec<(String, LoadPlace)> =
        loads.iter().map(|l| (l.model.clone(), l.place)).collect();
    said.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(
        said,
        [
            ("large".to_string(), LoadPlace::Processor),
            ("small".to_string(), LoadPlace::Partly)
        ]
    );

    // Where the time went, in provenance: each model loaded once, for whichever page came first.
    let mut loaded = 0;
    for i in 0..3 {
        let provenance: serde_json::Value = serde_json::from_slice(
            &std::fs::read(
                b.dir
                    .path()
                    .join(format!("letter-{i}.small.provenance.json")),
            )
            .unwrap_or_default(),
        )
        .unwrap_or_default();
        assert_eq!(provenance["timing"]["pieces"], 1, "{provenance}");
        loaded += provenance["timing"]["loaded"].as_u64().unwrap_or(9);
    }
    assert_eq!(loaded, 1);

    // And how long a page takes, in New job's estimate, the loading apart.
    let estimate = b.engine.estimate(&EstimateRequest {
        task: Task::TextExtraction,
        sources: b.documents(1),
        setups: vec![setup("small")],
        sample_pages: None,
        sample_spread: false,
    });
    let pace = estimate.rows[0]
        .pace
        .unwrap_or_else(|| panic!("no pace: {:?}", estimate.rows));
    assert_eq!(pace.pages, 3);
    assert!((pace.seconds - 4.0).abs() < 0.01, "{}", pace.seconds);
    assert_eq!(pace.loading_seconds, Some(9.0));
    // A model that read no page yet says nothing.
    let none = b.engine.estimate(&EstimateRequest {
        task: Task::Analysis,
        sources: b.documents(1),
        setups: vec![setup("small")],
        sample_pages: None,
        sample_spread: false,
    });
    assert!(none.rows.iter().all(|r| r.pace.is_none()));
}

/// Where changing model costs nothing, the order is as it always was: source after source, each
/// source's set-ups in turn, so two models alternate at every document.
#[tokio::test]
async fn a_provider_that_does_not_say_is_sent_source_after_source() {
    let b = bench(false, 1);
    let job = b.job(
        Task::TextExtraction,
        b.documents(3),
        vec![setup("small"), setup("large")],
    );
    let (status, _) = b.finished(job.id).await;
    assert_eq!(status, JobStatus::Completed);
    assert_eq!(
        b.swapper.order(),
        ["small", "large", "small", "large", "small", "large"]
    );
    assert_eq!(b.engine.passes(&job).len(), 1);
}

/// The passes a job is sent in: one per model of a provider that says changing model is costly,
/// the set-ups of a provider that does not say with the first; one for a job with one model; a
/// table of contents combined by another model waiting for its pass's end.
#[tokio::test]
async fn the_passes_follow_the_models_of_a_costly_provider_alone() {
    let b = bench(true, 1);
    let fake = |model: &str| SetupRequest {
        question_set: None,
        provider: ProviderId::new("fake"),
        ..setup(model)
    };
    let mixed = b.job(
        Task::TextExtraction,
        b.documents(1),
        vec![
            setup("small"),
            fake("flash"),
            setup("large"),
            setup("small"),
        ],
    );
    let ids: Vec<SetupId> = mixed.setups.iter().map(|s| s.id).collect();
    let passes = b.engine.passes(&mixed);
    assert_eq!(passes.len(), 2);
    assert_eq!(
        passes[0].sending,
        [ids[0], ids[1], ids[3]].into_iter().collect()
    );
    assert_eq!(passes[1].sending, [ids[2]].into_iter().collect());
    assert!(passes.iter().all(|p| p.merge_later.is_empty()));

    let one = b.job(Task::TextExtraction, b.documents(1), vec![setup("small")]);
    assert_eq!(b.engine.passes(&one).len(), 1);

    // A table of contents: its job as it would be made, its combining step on another model.
    let mut contents = one.clone();
    contents.task = Task::Contents;
    let prompt = contents.setups[0].prompt.clone();
    contents.setups[0].merge = Some(MergeStep {
        provider: ProviderId::new(SERVER),
        model: "large".into(),
        prompt: prompt.clone(),
    });
    let passes = b.engine.passes(&contents);
    assert_eq!(passes.len(), 1);
    assert_eq!(
        passes[0].merge_later,
        [contents.setups[0].id].into_iter().collect()
    );
    // Combined by the same model, or by a provider that serves every model at once: as before.
    contents.setups[0].merge = Some(MergeStep {
        provider: ProviderId::new("fake"),
        model: "flash".into(),
        prompt,
    });
    assert!(b.engine.passes(&contents)[0].merge_later.is_empty());
}

/// A page of the second model that failed is read again on *Retry failed pages*: only it, by its
/// own model, the first model's pages finished and not sent again.
#[tokio::test]
async fn a_failed_page_of_the_second_pass_is_read_again_alone() {
    let b = bench(true, 1);
    *b.swapper
        .large_fails
        .lock()
        .unwrap_or_else(|p| p.into_inner()) = 5;
    let job = b.job(
        Task::TextExtraction,
        b.documents(2),
        vec![setup("small"), setup("large")],
    );
    let (status, _) = b.finished(job.id).await;
    assert_eq!(status, JobStatus::CompletedWithErrors);
    let pieces = b.store.pieces(job.id).unwrap_or_default();
    assert_eq!(
        count(&pieces, PieceStatus::Done),
        2,
        "the first model's pages"
    );
    let sent = b.swapper.order().len();
    assert!(b.swapper.order()[..2].iter().all(|m| m == "small"));

    *b.swapper
        .large_fails
        .lock()
        .unwrap_or_else(|p| p.into_inner()) = 0;
    let (status, _) = b.until_finished(job.id, true).await;
    assert_eq!(status, JobStatus::Completed);
    assert_eq!(b.swapper.order()[sent..], ["large", "large"]);
    let pieces = b.store.pieces(job.id).unwrap_or_default();
    assert_eq!(count(&pieces, PieceStatus::Done), 4);
}
