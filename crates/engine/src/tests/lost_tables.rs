//! An answer an earlier version kept without a part of it: one that holds only the place of a
//! table (`[tbl-0.html](tbl-0.html)`, as Kalamu kept Mistral OCR's up to version 2.2.0), or one its
//! provider says it would give more of now. Another job reads that page again, and only that one.

use std::sync::atomic::AtomicBool;

use kalamu_catalog::Catalog;
use kalamu_core::StoredResult;

use super::*;

const MODEL: &str = "mistral-ocr-4-1";
const PLACE: &str = "Les écoles :\n\n[tbl-0.html](tbl-0.html)";
const TABLE: &str = "Les écoles :\n\n<table><tr><td>Kayes</td><td>12</td></tr></table>";
const WORDS: &str = "Bamako, 12 juin 1958.";
const ALL_WORDS: &str = "Bamako, 12 juin 1958. Très urgent.";

/// Reads a page's words; page 2 holds a table, given back once `whole`. Page 1 has faint words,
/// read once `sharper`, when it says that it gives more than before.
struct Ocr {
    calls: AtomicUsize,
    whole: AtomicBool,
    sharper: AtomicBool,
}

#[async_trait]
impl Provider for Ocr {
    fn id(&self) -> ProviderId {
        ProviderId::new("mistral")
    }

    fn accepted_inputs(&self, _task: Task) -> &'static [&'static str] {
        &["application/pdf"]
    }

    fn gives_more_now(&self, earlier: &StoredResult) -> bool {
        self.sharper.load(Ordering::SeqCst) && earlier.output.text == WORDS
    }

    async fn process(
        &self,
        _key: &ApiKey,
        request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let text = match &request.input.piece {
            kalamu_core::PieceRef::Page { number: 2, .. } => {
                if self.whole.load(Ordering::SeqCst) {
                    TABLE
                } else {
                    PLACE
                }
            }
            _ if self.sharper.load(Ordering::SeqCst) => ALL_WORDS,
            _ => WORDS,
        };
        Ok(ProcessOutput {
            text: text.into(),
            usage: Usage {
                pages: 1,
                ..Usage::default()
            },
            ..ProcessOutput::default()
        })
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        Ok(vec![MODEL.into()])
    }
}

struct Bench {
    engine: Arc<Engine>,
    ocr: Arc<Ocr>,
    store: Arc<SqliteStore>,
    source: SourceFile,
    _dir: tempfile::TempDir,
}

fn bench() -> Bench {
    let store = Arc::new(SqliteStore::in_memory().unwrap_or_else(|_| panic!("store")));
    let ocr = Arc::new(Ocr {
        calls: AtomicUsize::new(0),
        whole: AtomicBool::new(false),
        sharper: AtomicBool::new(false),
    });
    let dir = tempfile::tempdir().unwrap_or_else(|_| panic!("tempdir"));
    let engine = test_engine(
        store.clone(),
        vec![ocr.clone()],
        Catalog::bundled(),
        test_config(dir.path()),
    );
    let path = dir.path().join("rapport.pdf");
    let pdf = kalamu_media::sample_pdf(&[(595.0, 842.0); 2], false);
    std::fs::write(&path, pdf).unwrap_or_else(|e| panic!("{e}"));
    let source = kalamu_media::inspect(&path, None).unwrap_or_else(|e| panic!("{e}"));
    Bench {
        engine,
        ocr,
        store,
        source,
        _dir: dir,
    }
}

impl Bench {
    fn calls(&self) -> usize {
        self.ocr.calls.load(Ordering::SeqCst)
    }

    fn asked(&self) -> NewJob {
        NewJob {
            name: "Rapport".into(),
            task: Task::TextExtraction,
            sources: vec![self.source.clone()],
            setups: vec![SetupRequest {
                question_set: None,
                provider: ProviderId::new("mistral"),
                model: MODEL.into(),
                preset_id: None,
                label: None,
                options: Default::default(),
                merge: None,
            }],
            settings: Default::default(),
            output: OutputSettings {
                formats: vec![ExportFormat::Txt],
                ..Default::default()
            },
        }
    }

    async fn read(&self) -> Job {
        let job = self.engine.create_job(self.asked());
        let job = job.unwrap_or_else(|e| panic!("create job: {e}"));
        let status = run_to_end(&self.engine, job.id).await;
        assert_eq!(status, JobStatus::Completed);
        job
    }

    /// What the job holds of its page `index`, counted from 0.
    fn page(&self, job: &Job, index: u32) -> String {
        let pieces = self.store.pieces(job.id).unwrap_or_default();
        let page = pieces.iter().find(|p| p.index == index);
        page.and_then(|p| self.store.finished_result(p).ok().flatten())
            .map(|r| r.output.text)
            .unwrap_or_default()
    }

    fn second(&self, job: &Job) -> String {
        self.page(job, 1)
    }

    /// The pages an estimate of the rest of `job` counts as read already.
    fn read_already(&self, job: &Job) -> u32 {
        let rest = self.engine.rest_estimate(job.id, job.setups[0].id);
        rest.unwrap_or_else(|e| panic!("{e}")).cached_pages
    }
}

#[tokio::test]
async fn a_page_whose_table_was_lost_is_read_again_for_another_job() {
    let b = bench();
    let first = b.read().await;
    assert_eq!((b.calls(), b.second(&first).as_str()), (2, PLACE));
    assert_eq!(b.read_already(&first), 1, "the page with a table is to pay");

    b.ocr.whole.store(true, Ordering::SeqCst);
    let second = b.read().await;
    assert_eq!(b.calls(), 3, "only the page with a table is sent");
    assert_eq!(b.second(&second), TABLE);
    // The first job keeps what it was given.
    assert_eq!(b.second(&first), PLACE);

    let third = b.read().await;
    assert_eq!(b.calls(), 3, "read again once");
    assert_eq!(b.second(&third), TABLE);
    assert_eq!(b.read_already(&first), 2);
}

/// Its provider says which of its answers it would give more of now; nothing is asked again of a
/// model no longer served, whose earlier answers are all there is.
#[tokio::test]
async fn an_answer_its_provider_gives_more_of_now_is_asked_again_once() {
    let b = bench();
    b.ocr.whole.store(true, Ordering::SeqCst);
    let first = b.read().await;
    assert_eq!((b.calls(), b.page(&first, 0).as_str()), (2, WORDS));
    assert_eq!(b.read_already(&first), 2);

    b.ocr.sharper.store(true, Ordering::SeqCst);
    assert_eq!(b.read_already(&first), 1);
    let mut catalog = Catalog::bundled();
    let model = catalog.models.iter_mut().find(|m| m.id == MODEL);
    model.unwrap_or_else(|| panic!("no {MODEL}")).retired = true;
    b.engine.set_catalog(catalog);
    assert_eq!(b.read_already(&first), 2, "no longer served");
    b.engine.set_catalog(Catalog::bundled());

    let second = b.read().await;
    assert_eq!((b.calls(), b.page(&second, 0).as_str()), (3, ALL_WORDS));
    assert_eq!(b.page(&first, 0), WORDS, "the first job keeps its own");
    let third = b.read().await;
    assert_eq!((b.calls(), b.page(&third, 0).as_str()), (3, ALL_WORDS));
    assert_eq!(b.read_already(&first), 2);
}

/// Were the place of a table left there once more, the page would not be paid for at each job.
#[tokio::test]
async fn a_page_read_again_without_its_table_is_not_read_a_third_time() {
    let b = bench();
    b.read().await;
    b.read().await;
    assert_eq!(b.calls(), 3);
    let third = b.read().await;
    assert_eq!((b.calls(), b.second(&third).as_str()), (3, PLACE));
}
