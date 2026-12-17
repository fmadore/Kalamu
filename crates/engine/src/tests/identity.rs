//! The exact model behind a name (#372): what a provider says of it at a run's start is kept
//! with each result read in that run, page by page, with the server as it stood; and a changed
//! digest is another model for the cache, read again and kept beside the first answer, while an
//! answer that names no digest is still served. With a cut-off answer read again longer
//! (#413), the two rules make one.

use kalamu_catalog::Catalog;
use kalamu_core::{ModelIdentity, RequestSetting, ServerRecord};

use super::*;

const PULLED: &str = "pulled";
const MODEL: &str = "pulled-model";
/// The longest answer below which every page is cut off.
const WHOLE_FROM: u32 = 1_000;

/// A provider, any provider, that says what it serves under the model's name: a digest that
/// can change between runs, as `ollama pull` changes it, and a server whose name can change.
/// It answers each page with the digest that read it, cut off below [`WHOLE_FROM`] tokens; and
/// fails the page `failing`, if any.
struct Pulled {
    calls: AtomicUsize,
    asked: AtomicUsize,
    digest: Mutex<Option<String>>,
    name: Mutex<String>,
    failing: Mutex<Option<u32>>,
}

impl Pulled {
    fn digest(&self) -> Option<String> {
        self.digest
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .clone()
    }
}

#[async_trait]
impl Provider for Pulled {
    fn id(&self) -> ProviderId {
        ProviderId::new(PULLED)
    }

    fn server(&self) -> Option<ServerRecord> {
        Some(ServerRecord {
            name: self.name.lock().unwrap_or_else(|p| p.into_inner()).clone(),
            address: "http://192.168.1.20:11434".into(),
        })
    }

    async fn identity(&self, _key: &ApiKey, _model: &str) -> Option<ModelIdentity> {
        self.asked.fetch_add(1, Ordering::SeqCst);
        self.digest().map(|digest| ModelIdentity {
            digest: Some(digest),
            server_version: Some("0.40.21".into()),
            ..ModelIdentity::default()
        })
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
        if *self.failing.lock().unwrap_or_else(|p| p.into_inner()) == Some(number) {
            return Err(ProviderError::InvalidRequest("not this page".into()));
        }
        let limit = request.tuning.max_output_tokens.unwrap_or(0);
        let digest = self.digest().unwrap_or_else(|| "none".into());
        Ok(ProcessOutput {
            text: format!("page {number} by {digest} with {limit}"),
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
    pulled: Arc<Pulled>,
    store: Arc<SqliteStore>,
    dir: tempfile::TempDir,
}

/// The bundled catalogue with the provider's model, answering `longest` tokens at most.
fn catalog(longest: u32) -> Catalog {
    let mut catalog = Catalog::bundled();
    let mut model = catalog
        .models
        .iter()
        .find(|m| m.id == "gemini-3.8-flash")
        .cloned()
        .unwrap_or_else(|| panic!("a model to copy"));
    model.provider = ProviderId::new(PULLED);
    model.id = MODEL.into();
    model.reasoning = None;
    model.limits.max_input_tokens = Some(32_768);
    model.limits.max_output_tokens = Some(longest);
    catalog.models.push(model);
    catalog
}

fn bench(digest: Option<&str>, longest: u32) -> Bench {
    let store = Arc::new(SqliteStore::in_memory().unwrap_or_else(|_| panic!("store")));
    let pulled = Arc::new(Pulled {
        calls: AtomicUsize::new(0),
        asked: AtomicUsize::new(0),
        digest: Mutex::new(digest.map(str::to_string)),
        name: Mutex::new("Office Mac".into()),
        failing: Mutex::new(None),
    });
    let dir = tempfile::tempdir().unwrap_or_else(|_| panic!("tempdir"));
    let engine = Engine::new(
        store.clone(),
        vec![Fake::new(), pulled.clone()],
        catalog(longest),
        PromptLibrary::in_memory(),
        Arc::new(Keys),
        EngineConfig {
            concurrency: 1,
            max_attempts: 1,
            base_delay: Duration::from_millis(5),
            app_version: "test".into(),
            listening_cache: dir.path().join("listening"),
            snapshots: dir.path().join("snapshots"),
            ..EngineConfig::default()
        },
    );
    Bench {
        engine,
        pulled,
        store,
        dir,
    }
}

impl Bench {
    fn calls(&self) -> usize {
        self.pulled.calls.load(Ordering::SeqCst)
    }

    fn pull(&self, digest: &str) {
        *self.pulled.digest.lock().unwrap_or_else(|p| p.into_inner()) = Some(digest.into());
    }

    fn folder(&self, name: &str) -> std::path::PathBuf {
        self.dir.path().join(name)
    }

    /// A job reading the same two pages, in a folder of its own so its files stand apart,
    /// run to its end.
    async fn read(&self, name: &str) -> Job {
        let folder = self.folder(name);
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
                    provider: ProviderId::new(PULLED),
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
        let engine = self.engine.clone();
        self.ended(job.id, move || engine.start(job.id)).await;
        job
    }

    /// Starts the job with `start` and waits for its end.
    async fn ended(&self, id: JobId, start: impl FnOnce() -> Result<(), EngineError>) -> JobStatus {
        let mut events = self.engine.subscribe();
        start().unwrap_or_else(|e| panic!("start: {e}"));
        loop {
            match tokio::time::timeout(Duration::from_secs(10), events.recv()).await {
                Ok(Ok(ProgressEvent::JobFinished { job_id, status })) if job_id == id => {
                    return status;
                }
                Ok(Ok(_)) => {}
                other => panic!("no JobFinished event: {other:?}"),
            }
        }
    }

    /// Each page's answer as the job holds it.
    fn answers(&self, job: &Job) -> Vec<String> {
        let mut pieces = self.store.pieces(job.id).unwrap_or_default();
        pieces.sort_by_key(|p| p.index);
        pieces
            .iter()
            .map(|p| {
                self.store
                    .finished_result(p)
                    .ok()
                    .flatten()
                    .unwrap_or_else(|| panic!("no answer for {p:?}"))
                    .output
                    .text
            })
            .collect()
    }

    fn provenance(&self, name: &str) -> serde_json::Value {
        let path = self.folder(name).join("letters.provenance.json");
        serde_json::from_slice(&std::fs::read(path).unwrap_or_default()).unwrap_or_default()
    }
}

fn by(digest: &str, limit: u32) -> Vec<String> {
    (1..=2)
        .map(|page| format!("page {page} by {digest} with {limit}"))
        .collect()
}

#[tokio::test]
async fn the_same_digest_is_served_from_the_cache() {
    let b = bench(Some("aa"), 2_000);
    let first = b.read("first").await;
    assert_eq!(b.calls(), 2);
    assert_eq!(b.answers(&first), by("aa", 2_000));
    assert_eq!(b.pulled.asked.load(Ordering::SeqCst), 1, "asked once a run");

    let again = b.read("again").await;
    assert_eq!(b.calls(), 2, "nothing sent again");
    assert_eq!(b.answers(&again), by("aa", 2_000));
}

#[tokio::test]
async fn a_changed_digest_is_read_again_and_kept_beside_the_first() {
    let b = bench(Some("aa"), 2_000);
    let first = b.read("first").await;
    assert_eq!(b.calls(), 2);

    b.pull("bb");
    let pulled = b.read("pulled").await;
    assert_eq!(
        b.calls(),
        4,
        "another model under the same name reads each page"
    );
    assert_eq!(b.answers(&pulled), by("bb", 2_000));
    // The first job keeps the answers it was given.
    assert_eq!(b.answers(&first), by("aa", 2_000));

    // Each model is served its own answers.
    let again = b.read("again").await;
    assert_eq!(b.calls(), 4);
    assert_eq!(b.answers(&again), by("bb", 2_000));
    b.pull("aa");
    let back = b.read("back").await;
    assert_eq!(b.calls(), 4);
    assert_eq!(b.answers(&back), by("aa", 2_000));

    // Provenance names the model that read each page.
    let provenance = b.provenance("pulled");
    let read_on = &provenance["read_on"][0];
    assert_eq!(read_on["pieces"], serde_json::json!([1, 2]));
    assert_eq!(read_on["model"]["digest"], "bb");
    assert_eq!(read_on["model"]["server_version"], "0.40.21");
    assert_eq!(read_on["server"]["name"], "Office Mac");
}

#[tokio::test]
async fn an_answer_read_before_digests_were_kept_is_served() {
    // Read when the provider said nothing of its model, as every result before #372.
    let b = bench(None, 2_000);
    let first = b.read("first").await;
    assert_eq!(b.answers(&first), by("none", 2_000));
    let kept = b
        .store
        .finished_result(&b.store.pieces(first.id).unwrap_or_default()[0])
        .ok()
        .flatten()
        .and_then(|r| r.read_on)
        .unwrap_or_else(|| panic!("the server is kept"));
    assert_eq!(kept.digest(), None);

    b.pull("bb");
    let later = b.read("later").await;
    assert_eq!(b.calls(), 2, "an answer that names no model is served");
    assert_eq!(b.answers(&later), by("none", 2_000));
}

#[tokio::test]
async fn a_cut_off_answer_and_a_changed_digest_make_one_rule() {
    let b = bench(Some("aa"), 500);
    let first = b.read("first").await;
    assert_eq!(b.answers(&first), by("aa", 500));

    // Another model, at the same limit: its own answers, cut off as the first.
    b.pull("bb");
    let pulled = b.read("pulled").await;
    assert_eq!(b.calls(), 4);
    assert_eq!(b.answers(&pulled), by("bb", 500));

    // A longer answer asked of it: read again longer, beside its own cut-off answer.
    b.engine.set_catalog(catalog(8_192));
    let longer = b.read("longer").await;
    assert_eq!(b.calls(), 6);
    assert_eq!(b.answers(&longer), by("bb", 8_192));

    // The first model, asked longer too: its own longer answers, not the other's.
    b.pull("aa");
    let first_longer = b.read("first longer").await;
    assert_eq!(b.calls(), 8);
    assert_eq!(b.answers(&first_longer), by("aa", 8_192));

    // Every answer is now there to serve, for either model.
    b.pull("bb");
    assert_eq!(b.answers(&b.read("bb again").await), by("bb", 8_192));
    b.pull("aa");
    assert_eq!(b.answers(&b.read("aa again").await), by("aa", 8_192));
    assert_eq!(b.calls(), 8);
    // The jobs before keep what they were given.
    assert_eq!(b.answers(&first), by("aa", 500));
    assert_eq!(b.answers(&pulled), by("bb", 500));
}

/// A page read again after the server was renamed and its model pulled keeps where it was
/// read; the page read before keeps where it was read then.
#[tokio::test]
async fn each_page_keeps_where_it_was_read_across_a_retry() {
    let b = bench(Some("aa"), 2_000);
    *b.pulled.failing.lock().unwrap_or_else(|p| p.into_inner()) = Some(2);
    let job = b.read("letters").await;
    assert_eq!(b.calls(), 2);

    *b.pulled.failing.lock().unwrap_or_else(|p| p.into_inner()) = None;
    *b.pulled.name.lock().unwrap_or_else(|p| p.into_inner()) = "Lab".into();
    b.pull("bb");
    let engine = b.engine.clone();
    let status = b.ended(job.id, move || engine.retry_failed(job.id)).await;
    assert_eq!(status, JobStatus::Completed);
    assert_eq!(
        b.pulled.asked.load(Ordering::SeqCst),
        2,
        "asked again on retrying"
    );
    assert_eq!(
        b.answers(&job),
        ["page 1 by aa with 2000", "page 2 by bb with 2000"]
    );

    let provenance = b.provenance("letters");
    // As the server stands when the files are written…
    assert_eq!(provenance["server"]["name"], "Lab");
    // …and as it stood when each page was read.
    let read_on = provenance["read_on"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert_eq!(read_on.len(), 2, "{read_on:?}");
    assert_eq!(read_on[0]["pieces"], serde_json::json!([1]));
    assert_eq!(read_on[0]["server"]["name"], "Office Mac");
    assert_eq!(read_on[0]["model"]["digest"], "aa");
    assert_eq!(read_on[1]["pieces"], serde_json::json!([2]));
    assert_eq!(read_on[1]["server"]["name"], "Lab");
    assert_eq!(read_on[1]["model"]["digest"], "bb");
}
