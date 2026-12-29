//! A table of contents read by one provider and combined by another, and corrections and
//! translations of text that already exists, against fake providers that answer the schemas
//! they are sent.

use kalamu_core::{Field, JobSettings, LanguageChoice, LanguageCode, MergeModel, PieceRef};

use super::*;

mod brought;
mod older_text;
mod units;

/// Answers whatever schema it is sent: a page's entries (two articles over three pages), the
/// combined entries (grouped by title), or a corrected or translated text.
struct Structured {
    id: &'static str,
    calls: AtomicUsize,
    /// What each call read, as text.
    inputs: Mutex<Vec<String>>,
    /// Pages that fail, until the list is cleared.
    failing: Mutex<Vec<u32>>,
    /// Where a combining call waits for the test, when it is to.
    combining: Mutex<Option<Arc<tokio::sync::Semaphore>>>,
    /// Stopped once, as by a pause, when it is sent these words.
    interrupt: Mutex<Option<&'static str>>,
}

impl Structured {
    fn new(id: &'static str) -> Arc<Self> {
        Arc::new(Self {
            id,
            calls: AtomicUsize::new(0),
            inputs: Mutex::new(Vec::new()),
            failing: Mutex::new(Vec::new()),
            combining: Mutex::new(None),
            interrupt: Mutex::new(None),
        })
    }

    fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }

    fn inputs(&self) -> Vec<String> {
        self.inputs
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .clone()
    }
}

/// An answer for each of the researcher's fields, by kind.
fn fill(fields: &[Field], text: &str) -> Vec<FieldAnswer> {
    fields
        .iter()
        .map(|f| FieldAnswer {
            key: f.key.clone(),
            value: match &f.kind {
                FieldKind::List { .. } => FieldValue::List(vec!["La Rédaction".into()]),
                FieldKind::Choice { values } => FieldValue::Text(values[0].clone()),
                FieldKind::Choices { .. } => FieldValue::List(Vec::new()),
                _ => FieldValue::Text(text.into()),
            },
            reason: None,
            inferred: None,
            context: None,
        })
        .collect()
}

fn text_answer(key: &str, value: &str) -> FieldAnswer {
    FieldAnswer {
        key: key.into(),
        value: FieldValue::Text(value.into()),
        reason: None,
        inferred: None,
        context: None,
    }
}

#[async_trait]
impl Provider for Structured {
    fn id(&self) -> ProviderId {
        ProviderId::new(self.id)
    }

    fn accepted_inputs(&self, _task: Task) -> &'static [&'static str] {
        &["application/pdf", "text/plain"]
    }

    /// A large model reads at a high effort, the small one combines at the lowest.
    fn request_settings(
        &self,
        _task: Task,
        model: &str,
        _tuning: &kalamu_core::Tuning,
    ) -> Vec<kalamu_core::RequestSetting> {
        let effort = if model == "tiny" { "minimal" } else { "high" };
        vec![kalamu_core::RequestSetting::new("reasoning_effort", effort)]
    }

    async fn process(
        &self,
        _key: &ApiKey,
        request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let input = request.input;
        let read = String::from_utf8_lossy(&input.bytes).into_owned();
        self.inputs
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .push(read.clone());
        {
            let mut interrupt = self.interrupt.lock().unwrap_or_else(|p| p.into_inner());
            if interrupt.is_some_and(|words| read.contains(words)) {
                *interrupt = None;
                return Err(ProviderError::Interrupted);
            }
        }
        let schema = request
            .analysis
            .unwrap_or_else(|| panic!("both tasks answer in fields"));
        let entry_fields = kalamu_core::contents::entry_fields(schema);
        let answers = match schema.fields[0].key.as_str() {
            // A correction, or a translation: the same one field, told apart by its label.
            "text" => {
                assert_eq!(input.mime, "text/plain", "a correction sends text");
                let done = if schema.fields[0].label.starts_with("Translated") {
                    "Translated"
                } else {
                    "Corrigé"
                };
                vec![text_answer("text", &format!("{done}: {}", read.trim()))]
            }
            // A page of a table of contents.
            "entries" if schema.fields.len() == 2 => {
                assert!(input.bytes.starts_with(b"%PDF"), "a page arrives as a PDF");
                let PieceRef::Page { number, .. } = input.piece else {
                    panic!("not a page");
                };
                if self
                    .failing
                    .lock()
                    .unwrap_or_else(|p| p.into_inner())
                    .contains(&number)
                {
                    return Err(ProviderError::InvalidRequest("unreadable page".into()));
                }
                let title = if number <= 2 { "Le Hajj" } else { "Fatwa" };
                let mut entry = vec![
                    text_answer("title", title),
                    text_answer("continues", if number == 1 { "suite page 2" } else { "" }),
                ];
                entry.extend(fill(&entry_fields, &format!("partie page {number}")));
                vec![
                    FieldAnswer {
                        key: "entries".into(),
                        value: FieldValue::Entries(vec![entry]),
                        reason: None,
                        inferred: None,
                        context: None,
                    },
                    text_answer("page_note", ""),
                ]
            }
            // The pages combined: one entry per title, with its pages.
            "entries" => {
                assert_eq!(input.piece, PieceRef::Whole);
                let held = self
                    .combining
                    .lock()
                    .unwrap_or_else(|p| p.into_inner())
                    .clone();
                if let Some(held) = held {
                    held.acquire()
                        .await
                        .unwrap_or_else(|e| panic!("{e}"))
                        .forget();
                }
                let pages: serde_json::Value =
                    serde_json::from_str(&read).unwrap_or_else(|e| panic!("{e}"));
                let mut titles: Vec<(String, Vec<String>)> = Vec::new();
                for page in pages["pages"].as_array().into_iter().flatten() {
                    let label = page["page"].as_str().unwrap_or_default().to_string();
                    for entry in page["entries"].as_array().into_iter().flatten() {
                        let title = entry["title"].as_str().unwrap_or_default().to_string();
                        match titles.iter_mut().find(|(t, _)| *t == title) {
                            Some((_, labels)) => labels.push(label.clone()),
                            None => titles.push((title, vec![label.clone()])),
                        }
                    }
                }
                let entries = titles
                    .into_iter()
                    .map(|(title, labels)| {
                        let pages = match labels.as_slice() {
                            [one] => one.clone(),
                            [first, .., last] => format!("{first}-{last}"),
                            [] => String::new(),
                        };
                        let mut entry =
                            vec![text_answer("title", &title), text_answer("pages", &pages)];
                        entry.extend(fill(&entry_fields, &format!("{} résumé", request.model)));
                        entry
                    })
                    .collect();
                kalamu_core::contents::answers(entries)
            }
            other => panic!("unexpected schema {other}"),
        };
        Ok(ProcessOutput {
            text: schema.render(&answers),
            fields: answers,
            usage: Usage {
                input_tokens: 500,
                output_tokens: 50,
                ..Usage::default()
            },
            model_version: Some(format!("{}-001", request.model)),
            ..ProcessOutput::default()
        })
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        Ok(Vec::new())
    }
}

struct Two {
    engine: Arc<Engine>,
    store: Arc<SqliteStore>,
    reader: Arc<Structured>,
    small: Arc<Structured>,
    dir: tempfile::TempDir,
}

fn two() -> Two {
    let store = Arc::new(SqliteStore::in_memory().unwrap_or_else(|_| panic!("store")));
    let (reader, small) = (Structured::new("reader"), Structured::new("small"));
    let dir = tempfile::tempdir().unwrap_or_else(|_| panic!("tempdir"));
    let engine = test_engine(
        store.clone(),
        vec![reader.clone(), small.clone()],
        kalamu_catalog::Catalog::bundled(),
        EngineConfig {
            max_attempts: 2,
            ..test_config(dir.path())
        },
    );
    Two {
        engine,
        store,
        reader,
        small,
        dir,
    }
}

impl Two {
    fn file(&self, name: &str, bytes: &[u8]) -> SourceFile {
        let path = self.dir.path().join(name);
        std::fs::write(&path, bytes).unwrap_or_else(|_| panic!("write"));
        kalamu_media::inspect(&path, None).unwrap_or_else(|e| panic!("inspect: {e}"))
    }

    fn job(&self, task: Task, sources: Vec<SourceFile>, preset: &str, merge: Option<&str>) -> Job {
        self.engine
            .create_job(NewJob {
                name: "Issue".into(),
                task,
                sources,
                setups: vec![SetupRequest {
                    question_set: None,
                    provider: ProviderId::new("reader"),
                    model: "big".into(),
                    preset_id: Some(preset.into()),
                    label: None,
                    options: Default::default(),
                    merge: merge.map(|model| MergeModel {
                        provider: ProviderId::new("small"),
                        model: model.into(),
                    }),
                }],
                settings: Default::default(),
                output: OutputSettings {
                    formats: vec![ExportFormat::Txt, ExportFormat::Markdown, ExportFormat::Csv],
                    ..Default::default()
                },
            })
            .unwrap_or_else(|e| panic!("create job: {e}"))
    }

    async fn run(&self, id: JobId) -> JobStatus {
        run_to_end(&self.engine, id).await
    }

    fn read(&self, name: &str) -> String {
        std::fs::read_to_string(self.dir.path().join(name)).unwrap_or_default()
    }
}

fn issue(two: &Two) -> SourceFile {
    two.file(
        "issue.pdf",
        &kalamu_media::sample_pdf(&[(595.0, 842.0); 3], false),
    )
}

#[tokio::test]
async fn a_large_model_reads_the_pages_and_another_providers_model_combines_them() {
    let t = two();
    let job = t.job(
        Task::Contents,
        vec![issue(&t)],
        "contents.periodical",
        Some("tiny"),
    );
    assert_eq!(
        job.setups[0].merge.as_ref().map(|m| m.model.as_str()),
        Some("tiny")
    );
    assert_eq!(t.run(job.id).await, JobStatus::Completed);
    assert_eq!(t.reader.calls(), 3, "one call per page");
    assert_eq!(t.small.calls(), 1, "one call to combine them");
    let combined = &t.small.inputs()[0];
    assert!(combined.contains("\"page\": \"1\"") && combined.contains("suite page 2"));

    let md = t.read("issue.contents.md");
    assert!(md.contains("## Le Hajj\n\n- **Pages:** 1-2"), "{md}");
    assert!(md.contains("## Fatwa\n\n- **Pages:** 3"), "{md}");
    assert!(md.contains("- **Summary:** tiny résumé"), "{md}");
    let txt = t.read("issue.contents.txt");
    assert!(
        txt.starts_with("1. Le Hajj\n   Pages: 1-2\n   Authors: La Rédaction"),
        "{txt}"
    );
    let csv = t.read("issue.contents.csv");
    assert_eq!(
        csv.lines().count(),
        3,
        "a header and one row per article: {csv}"
    );
    assert!(
        csv.lines()
            .next()
            .is_some_and(|h| h.contains("Title,Pages,Authors,Summary"))
    );

    let provenance: serde_json::Value =
        serde_json::from_str(&t.read("issue.contents.provenance.json")).unwrap_or_default();
    assert_eq!(provenance["model"], "big");
    assert_eq!(provenance["merge"]["provider"], "small");
    assert_eq!(provenance["merge"]["model"], "tiny");
    assert_eq!(provenance["merge"]["model_versions"][0], "tiny-001");
    // What each step consumed: four calls of 500 tokens in all, one of them combining.
    assert_eq!(provenance["usage"]["input_tokens"], 2000);
    assert_eq!(provenance["merge"]["usage"]["input_tokens"], 500);
    assert_eq!(provenance["merge"]["usage"]["output_tokens"], 50);
    assert_eq!(provenance["engine"], "cloud");
    // Each step's settings, as recorded with its results.
    assert_eq!(
        provenance["request"],
        serde_json::json!([{ "name": "reasoning_effort", "value": "high" }])
    );
    assert_eq!(
        provenance["merge"]["request"],
        serde_json::json!([{ "name": "reasoning_effort", "value": "minimal" }])
    );
    assert_eq!(provenance["pieces"], 4);

    // The same issue again: nothing is read twice. Another merge model combines the same pages.
    let again = t.job(
        Task::Contents,
        vec![issue(&t)],
        "contents.periodical",
        Some("tiny"),
    );
    assert_eq!(t.run(again.id).await, JobStatus::Completed);
    assert_eq!((t.reader.calls(), t.small.calls()), (3, 1));
    let other = t.job(
        Task::Contents,
        vec![issue(&t)],
        "contents.periodical",
        Some("tiny-2"),
    );
    assert_eq!(t.run(other.id).await, JobStatus::Completed);
    assert_eq!((t.reader.calls(), t.small.calls()), (3, 2));
}

#[tokio::test]
async fn without_a_merge_model_the_pages_model_combines_them() {
    let t = two();
    let job = t.job(
        Task::Contents,
        vec![issue(&t)],
        "contents.archival_file",
        None,
    );
    let merge = job.setups[0]
        .merge
        .clone()
        .unwrap_or_else(|| panic!("no merge"));
    assert_eq!(
        (merge.provider.as_str(), merge.model.as_str()),
        ("reader", "big")
    );
    assert_eq!(t.run(job.id).await, JobStatus::Completed);
    assert_eq!(t.reader.calls(), 4);
    assert_eq!(t.small.calls(), 0);
}

/// The combining call is paid like the pages: a job whose pages reach its ceiling pauses before
/// combining them, and combines them, reading no page again, once resumed without the ceiling.
#[tokio::test]
async fn a_job_at_its_ceiling_pauses_before_combining_its_pages() {
    let t = two();
    // The pages' model priced: a page reads 500 tokens at $1 and writes 50 at $10 a million.
    let mut catalog = kalamu_catalog::Catalog::clone(&t.engine.catalog());
    let mut model = catalog
        .models
        .iter()
        .find(|m| m.id == "gemini-3.8-flash")
        .cloned()
        .unwrap_or_else(|| panic!("a priced model"));
    model.provider = ProviderId::new("reader");
    model.id = "big".into();
    model.limits.max_pages = None;
    model.pricing.batch_discount = None;
    model.pricing.input_per_mtok = Some(1.0);
    model.pricing.output_per_mtok = Some(10.0);
    catalog.models.push(model);
    t.engine.set_catalog(catalog);
    let page = 0.001;

    let job = t.job(
        Task::Contents,
        vec![issue(&t)],
        "contents.periodical",
        Some("tiny"),
    );
    // Reached by the third page's answer, after which only the combining call is left.
    t.engine
        .set_job_ceiling(job.id, Some(2.5 * page))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(t.run(job.id).await, JobStatus::Paused);
    assert_eq!(t.reader.calls(), 3);
    assert_eq!(t.small.calls(), 0, "not combined past the ceiling");

    t.engine
        .set_job_ceiling(job.id, None)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(t.run(job.id).await, JobStatus::Completed);
    assert_eq!(t.reader.calls(), 3, "no page read twice");
    assert_eq!(t.small.calls(), 1);
    assert!(t.read("issue.contents.md").contains("## Le Hajj"));
}

#[tokio::test]
async fn a_page_that_fails_holds_the_combining_until_it_is_retried() {
    let t = two();
    t.reader
        .failing
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .push(2);
    let job = t.job(
        Task::Contents,
        vec![issue(&t)],
        "contents.periodical",
        Some("tiny"),
    );
    assert_eq!(t.run(job.id).await, JobStatus::CompletedWithErrors);
    assert_eq!(t.small.calls(), 0);
    let pieces = t.engine.store.pieces(job.id).unwrap_or_default();
    let merge = pieces
        .iter()
        .find(|p| p.piece == PieceRef::Whole)
        .unwrap_or_else(|| panic!("no merge piece"));
    assert_eq!(merge.status, PieceStatus::Failed);
    // Said in English where it is written, worded by the interface from its id.
    assert_eq!(
        (
            merge.error.as_deref(),
            merge.reason.as_ref().map(|r| r.id.as_str())
        ),
        (
            Some("Some pages could not be read. Retry them, and their pages will be combined."),
            Some("job.pages_unread")
        )
    );
    assert!(!t.dir.path().join("issue.contents.md").exists());

    t.reader
        .failing
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clear();
    let mut events = t.engine.subscribe();
    t.engine
        .retry_failed(job.id)
        .unwrap_or_else(|e| panic!("{e}"));
    loop {
        if let Ok(Ok(ProgressEvent::JobFinished { status, .. })) =
            tokio::time::timeout(Duration::from_secs(10), events.recv()).await
        {
            assert_eq!(status, JobStatus::Completed);
            break;
        }
    }
    assert_eq!(t.small.calls(), 1);
    assert!(t.read("issue.contents.md").contains("## Le Hajj"));
}

/// Combining an issue is one call among the job's: the pages of the others go on being read
/// meanwhile, and combined in their turn.
#[tokio::test]
async fn an_issue_being_combined_does_not_hold_up_the_others() {
    let t = two();
    let held = Arc::new(tokio::sync::Semaphore::new(0));
    *t.small.combining.lock().unwrap_or_else(|p| p.into_inner()) = Some(held.clone());
    let pdf = |name: &str, pages: usize| {
        let bytes = kalamu_media::sample_pdf(&vec![(595.0, 842.0); pages], false);
        t.file(name, &bytes)
    };
    // More pages than calls at once, so that some are still to send when the first is combined.
    let job = t.job(
        Task::Contents,
        vec![pdf("first.pdf", 1), pdf("second.pdf", 12)],
        "contents.periodical",
        Some("tiny"),
    );
    let mut events = t.engine.subscribe();
    t.engine.start(job.id).unwrap_or_else(|e| panic!("{e}"));
    let all_sent = async {
        while (t.reader.calls(), t.small.calls()) != (13, 2) {
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    };
    let sent = tokio::time::timeout(Duration::from_secs(5), all_sent).await;
    let calls = (t.reader.calls(), t.small.calls());
    held.add_permits(2);
    assert_eq!(finished(&mut events, job.id).await, JobStatus::Completed);
    assert!(sent.is_ok(), "sent while the first was combined: {calls:?}");
    assert!(t.read("first.contents.md").contains("## Le Hajj"));
    assert!(t.read("second.contents.md").contains("## Fatwa"));
}

/// An issue already combined is not opened when a page of another is retried.
#[tokio::test]
async fn an_issue_combined_is_left_alone_when_another_is_retried() {
    let t = two();
    let pdf = |name: &str, pages: usize| {
        let bytes = kalamu_media::sample_pdf(&vec![(595.0, 842.0); pages], false);
        t.file(name, &bytes)
    };
    t.reader
        .failing
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .push(3);
    let sources = vec![pdf("first.pdf", 2), pdf("second.pdf", 3)];
    let job = t.job(Task::Contents, sources, "contents.periodical", Some("tiny"));
    assert_eq!(t.run(job.id).await, JobStatus::CompletedWithErrors);
    assert_eq!((t.reader.calls(), t.small.calls()), (5, 1));

    t.reader
        .failing
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clear();
    std::fs::remove_file(t.dir.path().join("first.pdf")).unwrap_or_else(|e| panic!("{e}"));
    let mut events = t.engine.subscribe();
    t.engine
        .retry_failed(job.id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(finished(&mut events, job.id).await, JobStatus::Completed);
    assert_eq!((t.reader.calls(), t.small.calls()), (6, 2));
    assert!(t.read("second.contents.md").contains("## Fatwa"));
}

#[tokio::test]
async fn existing_text_is_corrected_page_by_page_and_compared_with_what_it_was() {
    let t = two();
    let pdf = t.file(
        "bulletin.pdf",
        &kalamu_media::sample_pdf(&[(595.0, 842.0); 2], true),
    );
    let txt = t.file(
        "gallica.txt",
        "--- Page 1 ---\n\nLe Hajj de 1957\n\n--- Page 2 ---\n\nSuite du rccit\n".as_bytes(),
    );
    let job = t.job(
        Task::TextCorrection,
        vec![pdf.clone(), txt.clone()],
        "text_correction.general",
        None,
    );
    assert!(job.setups[0].merge.is_none());
    assert_eq!(t.run(job.id).await, JobStatus::Completed);
    assert_eq!(t.reader.calls(), 4);

    let corrected = t.read("gallica.corrected.txt");
    assert!(
        corrected.contains("--- Page 2 ---\n\nCorrigé: Suite du rccit"),
        "{corrected}"
    );
    assert!(
        t.read("gallica.txt").contains("rccit"),
        "the source is untouched"
    );
    assert!(
        t.read("bulletin.corrected.txt")
            .contains("Corrigé: Page 1 of the Bulletin")
    );

    let views = t
        .engine
        .source_pieces(job.id, txt.id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(views[1].ai_text.as_deref(), Some("Corrigé: Suite du rccit"));
    assert_eq!(views[1].source_text.as_deref(), Some("Suite du rccit"));
    assert!(views[1].ai_fields.is_empty(), "stored as text, not fields");
}

impl Two {
    /// A translation into `languages` with the shipped prompt.
    fn translation(
        &self,
        sources: Vec<SourceFile>,
        languages: LanguageChoice,
    ) -> Result<Job, EngineError> {
        self.engine.create_job(NewJob {
            name: "Translation".into(),
            task: Task::Translation,
            sources,
            setups: vec![SetupRequest {
                question_set: None,
                provider: ProviderId::new("reader"),
                model: "big".into(),
                preset_id: Some("translation.research".into()),
                label: None,
                options: Default::default(),
                merge: None,
            }],
            settings: JobSettings {
                languages,
                ..Default::default()
            },
            output: OutputSettings {
                formats: vec![ExportFormat::Txt, ExportFormat::Csv],
                ..Default::default()
            },
        })
    }
}

fn english() -> LanguageChoice {
    LanguageChoice::Explicit(vec![LanguageCode::new("en")])
}

#[tokio::test]
async fn a_translation_needs_the_language_it_translates_into() {
    let t = two();
    let txt = t.file("lettre.txt", "Le Hajj de 1957\n".as_bytes());
    assert!(matches!(
        t.translation(vec![txt.clone()], LanguageChoice::Auto),
        Err(EngineError::NoLanguage)
    ));
    let job = t
        .translation(vec![txt], english())
        .unwrap_or_else(|e| panic!("{e}"));
    // The target is in the prompt; no choice of lines reaches it.
    let prompt = &job.setups[0].prompt;
    assert!(prompt.text.contains("into English"), "{}", prompt.text);
    assert!(!prompt.text.contains("## Line breaks"));
}

#[tokio::test]
async fn existing_text_is_translated_page_by_page_and_shown_beside_what_it_was() {
    let t = two();
    let pdf = t.file(
        "bulletin.pdf",
        &kalamu_media::sample_pdf(&[(595.0, 842.0); 2], true),
    );
    let txt = t.file(
        "gallica.txt",
        "--- Page 1 ---\n\nLe Hajj de 1957\n\n--- Page 2 ---\n\nSuite du récit\n".as_bytes(),
    );
    let job = t
        .translation(vec![pdf, txt.clone()], english())
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(t.run(job.id).await, JobStatus::Completed);
    assert_eq!(t.reader.calls(), 4);

    let translated = t.read("gallica.translated.en.txt");
    assert!(
        translated.contains("--- Page 2 ---\n\nTranslated: Suite du récit"),
        "{translated}"
    );
    assert!(t.read("gallica.txt").contains("Suite du récit"));
    assert!(
        t.read("bulletin.translated.en.txt")
            .contains("Translated: Page 1 of the Bulletin")
    );
    assert!(
        t.read("gallica.translated.en.csv")
            .contains("Translated: Le Hajj")
    );
    let views = t
        .engine
        .source_pieces(job.id, txt.id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        views[1].ai_text.as_deref(),
        Some("Translated: Suite du récit")
    );
    assert_eq!(views[1].source_text.as_deref(), Some("Suite du récit"));
    assert!(views[1].ai_fields.is_empty(), "stored as text, not fields");

    // Crashed during a second run with a page in flight: resuming sends nothing again.
    let mut piece = t.engine.store.pieces(job.id).unwrap_or_default()[3].clone();
    piece.status = PieceStatus::Running;
    t.engine
        .store
        .upsert_piece(&piece)
        .unwrap_or_else(|e| panic!("{e}"));
    t.engine
        .store
        .set_job_status(job.id, JobStatus::Running)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(t.engine.recover().unwrap_or_default(), vec![job.id]);
    assert_eq!(t.run(job.id).await, JobStatus::Completed);
    assert_eq!(
        t.reader.calls(),
        4,
        "the page in flight came from the cache"
    );

    // The same text translated again, by a new job, is not paid for twice.
    let again = t
        .translation(
            vec![t.file("copie.txt", "Le Hajj de 1957\n".as_bytes())],
            english(),
        )
        .unwrap_or_else(|e| panic!("{e}"));
    let calls = t.reader.calls();
    assert_eq!(t.run(again.id).await, JobStatus::Completed);
    assert!(t.reader.calls() <= calls + 1);
}

#[tokio::test]
async fn a_corrected_text_frozen_as_left_is_translated_and_its_translation_analysed() {
    let t = two();
    let txt = t.file("gallica.txt", "Le Hajj de 1957\n".as_bytes());
    let correction = t.job(
        Task::TextCorrection,
        vec![txt],
        "text_correction.general",
        None,
    );
    assert_eq!(t.run(correction.id).await, JobStatus::Completed);
    let frozen = t
        .engine
        .snapshot(correction.id, correction.setups[0].id)
        .unwrap_or_else(|e| panic!("{e}"));
    let translation = t
        .translation(frozen, english())
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(t.run(translation.id).await, JobStatus::Completed);
    assert_eq!(
        t.reader.inputs().last().map(|i| i.trim().to_string()),
        Some("Corrigé: Le Hajj de 1957".into()),
        "the translation read the corrected text, not the file"
    );
    let views = t
        .engine
        .source_pieces(translation.id, translation.sources[0].id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        views[0].ai_text.as_deref(),
        Some("Translated: Corrigé: Le Hajj de 1957")
    );
    // Its text goes on into a new round, as any text does.
    let next = t
        .engine
        .snapshot(translation.id, translation.setups[0].id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(next.len(), 1);
}
