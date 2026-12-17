//! A cached answer cut off at its longest answer (#413): neither *Reads up to* nor the longest
//! answer is in the cache key, and an answer cut off is read again only when the model would be
//! asked for a longer answer than the one it was cut at, its new answer kept beside the first.

use kalamu_catalog::Catalog;
use kalamu_core::RequestSetting;

use super::*;

const CUTTER: &str = "cutter";
const MODEL: &str = "cutting-model";
/// The longest answer below which every page is cut off.
const WHOLE_FROM: u32 = 1_000;

/// A provider, any provider: it reads every page whole when asked for at least
/// [`WHOLE_FROM`] tokens, and cuts it off at its limit otherwise, recording the limit it was
/// sent as a provider records it.
struct Cutter {
    calls: AtomicUsize,
}

#[async_trait]
impl Provider for Cutter {
    fn id(&self) -> ProviderId {
        ProviderId::new(CUTTER)
    }

    fn accepted_inputs(&self, _task: Task) -> &'static [&'static str] {
        &["application/pdf"]
    }

    async fn process(
        &self,
        _key: &ApiKey,
        request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let number = match &request.input.piece {
            kalamu_core::PieceRef::Page { number, .. } => *number,
            _ => 0,
        };
        let limit = request.tuning.max_output_tokens.unwrap_or(0);
        Ok(ProcessOutput {
            text: format!("page {number} read with {limit}"),
            usage: Usage {
                input_tokens: 1000,
                output_tokens: u64::from(limit.min(WHOLE_FROM)),
                ..Usage::default()
            },
            truncated: limit < WHOLE_FROM,
            ..ProcessOutput::default()
        })
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        Ok(vec![MODEL.into()])
    }

    fn request_settings(
        &self,
        _task: Task,
        _model: &str,
        tuning: &kalamu_core::Tuning,
    ) -> Vec<RequestSetting> {
        tuning
            .max_output_tokens
            .iter()
            .map(|max| RequestSetting::new("max_tokens", max))
            .collect()
    }
}

struct Bench {
    engine: Arc<Engine>,
    cutter: Arc<Cutter>,
    store: Arc<SqliteStore>,
    dir: tempfile::TempDir,
}

/// The bundled catalogue with the cutter's model, reading `reads` tokens and answering
/// `longest` at most.
fn catalog(reads: u32, longest: u32) -> Catalog {
    let mut catalog = Catalog::bundled();
    let mut model = catalog
        .models
        .iter()
        .find(|m| m.id == "gemini-3.8-flash")
        .cloned()
        .unwrap_or_else(|| panic!("a model to copy"));
    model.provider = ProviderId::new(CUTTER);
    model.id = MODEL.into();
    model.reasoning = None;
    model.limits.max_input_tokens = Some(reads);
    model.limits.max_output_tokens = Some(longest);
    catalog.models.push(model);
    catalog
}

fn bench(longest: u32) -> Bench {
    let store = Arc::new(SqliteStore::in_memory().unwrap_or_else(|_| panic!("store")));
    let cutter = Arc::new(Cutter {
        calls: AtomicUsize::new(0),
    });
    let dir = tempfile::tempdir().unwrap_or_else(|_| panic!("tempdir"));
    let engine = Engine::new(
        store.clone(),
        vec![Fake::new(), cutter.clone()],
        catalog(32_768, longest),
        PromptLibrary::in_memory(),
        Arc::new(Keys),
        EngineConfig {
            concurrency: 1,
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
        cutter,
        store,
        dir,
    }
}

impl Bench {
    fn calls(&self) -> usize {
        self.cutter.calls.load(Ordering::SeqCst)
    }

    /// A job reading the same two pages, in a folder of its own so its files stand apart.
    async fn read(&self, name: &str) -> Job {
        let folder = self.dir.path().join(name);
        std::fs::create_dir_all(&folder).unwrap_or_else(|e| panic!("{e}"));
        let path = self.dir.path().join("letters.pdf");
        if !path.exists() {
            let bytes = kalamu_media::sample_pdf(&[(595.0, 842.0); 2], false);
            std::fs::write(&path, bytes).unwrap_or_else(|e| panic!("{e}"));
        }
        let source = kalamu_media::inspect(&path, None).unwrap_or_else(|e| panic!("{e}"));
        let job = self
            .engine
            .create_job(NewJob {
                name: name.into(),
                task: Task::TextExtraction,
                sources: vec![source],
                setups: vec![SetupRequest {
                    question_set: None,
                    provider: ProviderId::new(CUTTER),
                    model: MODEL.into(),
                    preset_id: None,
                    label: None,
                    options: Default::default(),
                    merge: None,
                }],
                settings: Default::default(),
                output: OutputSettings {
                    formats: vec![ExportFormat::Txt],
                    destination: OutputDestination::Folder(folder.display().to_string()),
                    ..Default::default()
                },
            })
            .unwrap_or_else(|e| panic!("create job: {e}"));
        let mut events = self.engine.subscribe();
        self.engine
            .start(job.id)
            .unwrap_or_else(|e| panic!("start: {e}"));
        loop {
            match tokio::time::timeout(Duration::from_secs(10), events.recv()).await {
                Ok(Ok(ProgressEvent::JobFinished { job_id, status })) if job_id == job.id => {
                    assert_eq!(status, JobStatus::Completed);
                    return job;
                }
                Ok(Ok(_)) => {}
                other => panic!("no JobFinished event: {other:?}"),
            }
        }
    }

    /// Each page's answer as the job holds it, and whether it was cut off.
    fn answers(&self, job: &Job) -> Vec<(String, bool)> {
        let mut pieces = self.store.pieces(job.id).unwrap_or_default();
        pieces.sort_by_key(|p| p.index);
        pieces
            .iter()
            .map(|p| {
                let found = self
                    .store
                    .finished_result(p)
                    .ok()
                    .flatten()
                    .unwrap_or_else(|| panic!("no answer for {p:?}"));
                (found.output.text, found.output.truncated)
            })
            .collect()
    }

    fn statuses(&self, job: &Job) -> Vec<PieceStatus> {
        self.store
            .pieces(job.id)
            .unwrap_or_default()
            .iter()
            .map(|p| p.status)
            .collect()
    }

    fn set_limits(&self, reads: u32, longest: u32) {
        self.engine.set_catalog(catalog(reads, longest));
    }
}

fn cut(page: u32, limit: u32) -> (String, bool) {
    (format!("page {page} read with {limit}"), true)
}

fn whole(page: u32, limit: u32) -> (String, bool) {
    (format!("page {page} read with {limit}"), false)
}

#[tokio::test]
async fn with_the_same_limits_a_cut_off_answer_comes_from_the_cache() {
    let b = bench(500);
    let first = b.read("first").await;
    assert_eq!(b.calls(), 2);
    assert_eq!(b.answers(&first), vec![cut(1, 500), cut(2, 500)]);

    let again = b.read("again").await;
    assert_eq!(b.calls(), 2, "nothing sent again");
    assert_eq!(b.answers(&again), vec![cut(1, 500), cut(2, 500)]);
    assert!(b.statuses(&again).iter().all(|s| *s == PieceStatus::Cached));
}

#[tokio::test]
async fn a_cut_off_answer_is_read_again_with_a_longer_answer_and_kept_beside_the_first() {
    let b = bench(500);
    let first = b.read("first").await;
    assert_eq!(b.calls(), 2);

    b.set_limits(32_768, 8_192);
    let longer = b.read("longer").await;
    assert_eq!(b.calls(), 4, "each cut-off page read again");
    assert_eq!(b.answers(&longer), vec![whole(1, 8_192), whole(2, 8_192)]);
    // The first job keeps the answers it was given.
    assert_eq!(b.answers(&first), vec![cut(1, 500), cut(2, 500)]);

    // The same longer answer asked again comes from the cache.
    let again = b.read("again").await;
    assert_eq!(b.calls(), 4);
    assert_eq!(b.answers(&again), vec![whole(1, 8_192), whole(2, 8_192)]);

    // A smaller limit than the one it was cut at is served the first answer.
    b.set_limits(32_768, 400);
    let smaller = b.read("smaller").await;
    assert_eq!(b.calls(), 4);
    assert_eq!(b.answers(&smaller), vec![cut(1, 500), cut(2, 500)]);

    // Resumed, the job read again finds its pages finished and sends nothing.
    b.set_limits(32_768, 8_192);
    b.engine
        .start(longer.id)
        .unwrap_or_else(|e| panic!("start: {e}"));
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(b.calls(), 4);
}

#[tokio::test]
async fn a_whole_answer_comes_from_the_cache_whatever_the_longest_answer() {
    let b = bench(2_000);
    let first = b.read("first").await;
    assert_eq!(b.answers(&first), vec![whole(1, 2_000), whole(2, 2_000)]);

    b.set_limits(32_768, 8_192);
    let again = b.read("again").await;
    assert_eq!(b.calls(), 2, "a whole answer is not read again");
    assert_eq!(b.answers(&again), vec![whole(1, 2_000), whole(2, 2_000)]);
}

#[tokio::test]
async fn a_changed_reads_up_to_is_answered_from_the_cache() {
    let b = bench(500);
    b.read("first").await;
    b.set_limits(8_192, 500);
    let again = b.read("again").await;
    assert_eq!(b.calls(), 2, "Reads up to changes no answer given");
    assert_eq!(b.answers(&again), vec![cut(1, 500), cut(2, 500)]);
}

#[tokio::test]
async fn the_rest_of_a_sample_counts_a_page_to_read_again_as_paid() {
    let b = bench(500);
    let first = b.read("first").await;
    let setup = first.setups[0].id;
    let cached = |b: &Bench| {
        b.engine
            .rest_estimate(first.id, setup)
            .map(|r| r.cached_pages)
            .unwrap_or_else(|e| panic!("{e}"))
    };
    assert_eq!(cached(&b), 2);
    b.set_limits(32_768, 8_192);
    assert_eq!(cached(&b), 0, "each cut-off page will be read again");
}

#[tokio::test]
async fn a_longer_cached_answer_is_still_found_after_the_first_job_is_deleted_and_cleared() {
    let b = bench(500);
    let first = b.read("first").await;
    b.set_limits(32_768, 8_192);
    let longer = b.read("longer").await;
    assert_eq!(b.calls(), 4);
    assert_eq!(b.answers(&longer), vec![whole(1, 8_192), whole(2, 8_192)]);

    // Delete the first (cut-off) job and clear unused results so only the longer cache slots remain.
    b.store
        .delete_job(first.id)
        .unwrap_or_else(|e| panic!("{e}"));
    let cleared = b.store.prune_results().unwrap_or_else(|e| panic!("{e}"));
    assert!(cleared.results >= 2, "cut-off root results were removed");

    // A third job at the same higher limit still hits the longer cached results.
    let third = b.read("third").await;
    assert_eq!(b.calls(), 4, "no paid re-read after clearing root results");
    assert_eq!(b.answers(&third), vec![whole(1, 8_192), whole(2, 8_192)]);
}
