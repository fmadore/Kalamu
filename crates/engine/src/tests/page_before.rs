//! Records read with the page before (#54): a register's pages sent one after another, each
//! with the last entry read on the page before; a continued entry marked and a date completed
//! beside what is written; keys made from what was sent, so a page whose context did not change
//! comes from the cache; a stop resumed without a page sent twice; and a job without the choice
//! sending exactly what it sent before.

use kalamu_core::records::context::{Before, InferredFrom};
use kalamu_core::{PieceRef, RowEdit, SetupOptions, records};

use super::*;

/// What one page is answered with: its entries (a date and a name each), whether the first
/// continues the page before, and the values completed.
#[derive(Clone)]
struct PageAnswer {
    entries: Vec<(&'static str, &'static str)>,
    continues: bool,
    completed: Vec<serde_json::Value>,
}

/// A register's pages, answered as a model with structured output answers: JSON read back by
/// the fields the request asked for. Records every request; can stop a page once, or fail
/// pages until told otherwise.
pub(super) struct Register {
    calls: AtomicUsize,
    /// Each request: the page, the request sent with it, the fields asked.
    sent: Mutex<Vec<(u32, String, Vec<String>)>>,
    pages: HashMap<u32, PageAnswer>,
    stop_once: Mutex<Vec<u32>>,
    failing: Mutex<Vec<u32>>,
    /// A model whose key is refused, and how long it takes to say so.
    refused: Mutex<Option<(&'static str, Duration)>>,
    /// How long any other answer takes.
    slow: Mutex<Duration>,
}

impl Register {
    /// A register of three pages ([`register_pages`]).
    pub(super) fn new() -> Self {
        Self {
            calls: AtomicUsize::new(0),
            sent: Mutex::new(Vec::new()),
            pages: register_pages(),
            stop_once: Mutex::new(Vec::new()),
            failing: Mutex::new(Vec::new()),
            refused: Mutex::new(None),
            slow: Mutex::default(),
        }
    }

    pub(super) fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }

    /// Refuses the key for `model`, `after` so long.
    pub(super) fn refuse(&self, model: &'static str, after: Duration) {
        *self.refused.lock().unwrap_or_else(|p| p.into_inner()) = Some((model, after));
    }
}

#[async_trait]
impl Provider for Register {
    fn id(&self) -> ProviderId {
        ProviderId::new("register")
    }

    fn accepted_inputs(&self, _task: Task) -> &'static [&'static str] {
        &["application/pdf", "text/plain"]
    }

    async fn process(
        &self,
        _key: &ApiKey,
        request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let refused = *self.refused.lock().unwrap_or_else(|p| p.into_inner());
        if let Some((_, after)) = refused.filter(|(model, _)| *model == request.model) {
            tokio::time::sleep(after).await;
            return Err(ProviderError::QuotaExhausted("no credit left".into()));
        }
        let slow = *self.slow.lock().unwrap_or_else(|p| p.into_inner());
        if !slow.is_zero() {
            tokio::time::sleep(slow).await;
        }
        let schema = request
            .analysis
            .unwrap_or_else(|| panic!("an analysis answers in fields"));
        let number = match request.input.piece {
            PieceRef::Page { number, .. } => number,
            _ => 0,
        };
        self.sent.lock().unwrap_or_else(|p| p.into_inner()).push((
            number,
            request.user_prompt.to_string(),
            schema.fields.iter().map(|f| f.key.clone()).collect(),
        ));
        {
            let mut stop = self.stop_once.lock().unwrap_or_else(|p| p.into_inner());
            if let Some(at) = stop.iter().position(|n| *n == number) {
                stop.remove(at);
                return Err(ProviderError::Interrupted);
            }
        }
        if self
            .failing
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .contains(&number)
        {
            return Err(ProviderError::InvalidRequest("refused".into()));
        }
        let page = self.pages.get(&number).cloned().unwrap_or(PageAnswer {
            entries: vec![("", "?")],
            continues: false,
            completed: Vec::new(),
        });
        // The rows come first, whatever else is asked beside them.
        let group = &schema.fields[0];
        let FieldKind::Entries { fields: columns } = &group.kind else {
            panic!("a records analysis");
        };
        let entries: Vec<serde_json::Value> = page
            .entries
            .iter()
            .map(|(date, name)| {
                let mut cells = serde_json::Map::new();
                for column in columns {
                    let value = match (&column.kind, column.key.as_str()) {
                        (_, "date") => serde_json::json!(date),
                        (_, "name") => serde_json::json!(name),
                        (FieldKind::List { .. }, _) => serde_json::json!([]),
                        (FieldKind::Choice { values }, _) => serde_json::json!(values[0]),
                        _ => serde_json::json!(""),
                    };
                    cells.insert(column.key.clone(), value);
                }
                serde_json::Value::Object(cells)
            })
            .collect();
        let mut answer = serde_json::json!({ group.key.clone(): entries });
        // Only the fields asked: a job without the page before asks for the rows alone.
        for field in schema.fields.iter().skip(1) {
            answer[field.key.as_str()] = match field.kind {
                FieldKind::Choice { .. } => {
                    serde_json::json!(if page.continues { "yes" } else { "no" })
                }
                _ => serde_json::json!(page.completed),
            };
        }
        kalamu_core::structured::finish(
            ProcessOutput {
                text: answer.to_string(),
                usage: Usage {
                    input_tokens: 900,
                    output_tokens: 150,
                    ..Usage::default()
                },
                ..ProcessOutput::default()
            },
            schema,
        )
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        Ok(Vec::new())
    }
}

fn completed(entry: u32, value: &str, from: &str, words: &str) -> serde_json::Value {
    serde_json::json!({
        "entry": entry.to_string(), "column": "date", "value": value, "from": from, "words": words,
    })
}

/// Three pages of a parish register: the third entry's date written "the 3rd" under a month
/// given above it, an entry cut by the first page break, and "the 14th of the said month".
fn register_pages() -> HashMap<u32, PageAnswer> {
    HashMap::from([
        (
            1,
            PageAnswer {
                entries: vec![("2 March 1897", "Paul Roux"), ("the 3rd", "Jeanne Martin")],
                continues: false,
                completed: vec![completed(2, "3 March 1897", "this page", "March 1897")],
            },
        ),
        (
            2,
            PageAnswer {
                entries: vec![
                    ("", "and of Anne her mother"),
                    ("the 14th of the said month", "Marie Dubois"),
                    ("16 March 1897", "Jean Roux"),
                ],
                continues: true,
                completed: vec![
                    completed(2, "14 March 1897", "page before", "3 March 1897"),
                    // Words found nowhere: left out.
                    completed(1, "1 April 1897", "page before", "April"),
                ],
            },
        ),
        (
            3,
            PageAnswer {
                entries: vec![("the 17th", "Louis Petit")],
                continues: false,
                completed: Vec::new(),
            },
        ),
    ])
}

struct Fixture {
    engine: Arc<Engine>,
    register: Arc<Register>,
    store: Arc<SqliteStore>,
    dir: tempfile::TempDir,
}

fn register_fixture() -> Fixture {
    let store = Arc::new(SqliteStore::in_memory().unwrap_or_else(|_| panic!("store")));
    let register = Arc::new(Register::new());
    let dir = tempfile::tempdir().unwrap_or_else(|_| panic!("tempdir"));
    let engine = test_engine(
        store.clone(),
        vec![register.clone()],
        kalamu_catalog::Catalog::bundled(),
        EngineConfig {
            max_attempts: 2,
            ..test_config(dir.path())
        },
    );
    Fixture {
        engine,
        register,
        store,
        dir,
    }
}

impl Fixture {
    fn pdf(&self, name: &str, pages: usize) -> SourceFile {
        let path = self.dir.path().join(name);
        let bytes = kalamu_media::sample_pdf(&vec![(595.0, 842.0); pages], false);
        std::fs::write(&path, bytes).unwrap_or_else(|_| panic!("write pdf"));
        kalamu_media::inspect(&path, None).unwrap_or_else(|_| panic!("inspect"))
    }

    fn job(&self, sources: Vec<SourceFile>, preset: &str, page_before: bool) -> Job {
        self.job_of(&["register-1"], sources, preset, page_before)
    }

    /// A job comparing `models`, each with the same prompt.
    fn job_of(
        &self,
        models: &[&str],
        sources: Vec<SourceFile>,
        preset: &str,
        page_before: bool,
    ) -> Job {
        let setup = |model: &&str| SetupRequest {
            question_set: None,
            provider: ProviderId::new("register"),
            model: (*model).into(),
            preset_id: Some(preset.into()),
            label: None,
            options: SetupOptions {
                page_before,
                ..SetupOptions::default()
            },
            merge: None,
        };
        self.engine
            .create_job(NewJob {
                name: "Registre".into(),
                task: Task::Analysis,
                sources,
                setups: models.iter().map(setup).collect(),
                settings: Default::default(),
                output: OutputSettings {
                    formats: vec![ExportFormat::Csv, ExportFormat::Json],
                    ..Default::default()
                },
            })
            .unwrap_or_else(|e| panic!("create job: {e}"))
    }

    async fn run(&self, id: JobId) -> JobStatus {
        run_to_end(&self.engine, id).await
    }

    fn calls(&self) -> usize {
        self.register.calls()
    }

    fn sent(&self) -> Vec<(u32, String, Vec<String>)> {
        self.register
            .sent
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .clone()
    }

    fn read(&self, name: &str) -> String {
        std::fs::read_to_string(self.dir.path().join(name)).unwrap_or_default()
    }

    /// Each page's answers as the review shows them.
    fn pages(&self, job: &Job) -> Vec<Vec<FieldAnswer>> {
        self.engine
            .source_pieces(job.id, job.sources[0].id)
            .unwrap_or_default()
            .into_iter()
            .map(|v| v.corrected_fields.unwrap_or(v.ai_fields))
            .collect()
    }
}

#[tokio::test]
async fn a_register_is_read_page_after_page_each_with_the_last_entry_of_the_page_before() {
    let f = register_fixture();
    let job = f.job(vec![f.pdf("registre.pdf", 3)], "analysis.register", true);
    assert!(job.setups[0].options.page_before);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);

    // In order, one after another, each request carrying what its page before gave.
    let sent = f.sent();
    let order: Vec<u32> = sent.iter().map(|(n, _, _)| *n).collect();
    assert_eq!(order, [1, 2, 3]);
    let base = &job.setups[0].prompt.user_prompt;
    assert!(
        sent[0].1.starts_with(base.as_str()),
        "the prompt's own request first"
    );
    assert!(
        sent[0].1.contains("This is the first page"),
        "{}",
        sent[0].1
    );
    assert!(!sent[0].1.contains("<page_before>"));
    assert!(sent[1].1.contains("<page_before>"), "{}", sent[1].1);
    assert!(sent[1].1.contains("Name: Jeanne Martin"), "{}", sent[1].1);
    assert!(
        sent[1].1.contains(
            "Date: the 3rd [not written there; an earlier reading completed it as: 3 March 1897]"
        ),
        "the page before's completed value travels marked: {}",
        sent[1].1
    );
    assert!(!sent[1].1.contains("Paul Roux"), "its last entry only");
    assert!(sent[2].1.contains("Name: Jean Roux"), "{}", sent[2].1);
    assert_eq!(
        sent[1].2,
        ["entries", "continues_page_before", "inferred_values"]
    );

    // What is written stays in the cells; what is inferred sits beside, with its words.
    let schema = job.setups[0].prompt.schema.clone().unwrap_or_default();
    let pages = f.pages(&job);
    let second = records::rows(&schema, &pages[1]);
    let date = |row: &[FieldAnswer]| row.iter().find(|a| a.key == "date").cloned();
    let marie = date(&second[1]).unwrap_or_else(|| panic!("a date"));
    assert_eq!(
        marie.value,
        FieldValue::Text("the 14th of the said month".into())
    );
    let inferred = marie.inferred.unwrap_or_else(|| panic!("completed"));
    assert_eq!(
        (
            inferred.value.as_str(),
            inferred.from,
            inferred.words.as_str()
        ),
        ("14 March 1897", InferredFrom::PageBefore, "3 March 1897")
    );
    let context = pages[1][0]
        .context
        .clone()
        .unwrap_or_else(|| panic!("context"));
    assert_eq!(context.before, Before::Read);
    assert!(context.continues, "the entry cut by the page break");
    assert_eq!(
        context.left_out, 1,
        "a completion found nowhere is left out"
    );
    assert_eq!(
        pages[0][0].context.as_ref().map(|c| c.before),
        Some(Before::First)
    );

    // The table says it: the completed date beside the date, its words, the page continued.
    let csv = f.read("registre.analysis.csv");
    let mut lines = csv.trim_start_matches('\u{feff}').lines();
    let heading = lines.next().unwrap_or_default();
    assert!(heading.contains(",Date,"), "{heading}");
    assert!(heading.contains(",Date (inferred),"), "{heading}");
    assert!(
        heading.ends_with(",inferred_from,continues,corrected,reviewed,not_read"),
        "{heading}"
    );
    assert!(
        csv.contains("the 14th of the said month"),
        "what is written is exported: {csv}"
    );
    assert!(csv.contains(",14 March 1897,"), "{csv}");
    assert!(
        csv.contains("Date: page 1, “3 March 1897”"),
        "the page and the words: {csv}"
    );
    let continued = csv
        .lines()
        .find(|l| l.contains("and of Anne her mother"))
        .unwrap_or_default();
    assert!(
        continued.contains(",1,false,"),
        "continues page 1: {continued}"
    );
    let json: serde_json::Value =
        serde_json::from_str(&f.read("registre.analysis.json")).unwrap_or_default();
    assert_eq!(json["rows"][2]["continues"], "1");
    assert_eq!(
        json["rows"][3]["inferred"]["date"]["value"],
        "14 March 1897"
    );
    assert_eq!(json["rows"][3]["inferred"]["date"]["page"], "1");
    assert_eq!(
        json["rows"][3]["fields"]["date"],
        "the 14th of the said month"
    );
    let provenance = f.read("registre.analysis.provenance.json");
    assert!(provenance.contains("page_before"), "{provenance}");
}

#[tokio::test]
async fn a_stop_mid_register_resumes_without_sending_a_page_twice() {
    let f = register_fixture();
    f.register
        .stop_once
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .push(2);
    let source = f.pdf("registre.pdf", 3);
    let job = f.job(vec![source.clone()], "analysis.register", true);
    assert_eq!(f.run(job.id).await, JobStatus::Paused);
    assert_eq!(f.calls(), 2, "the chain stops at the page stopped");
    let pieces = f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(count(&pieces, PieceStatus::Done), 1);
    assert_eq!(count(&pieces, PieceStatus::Pending), 2);

    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    assert_eq!(f.calls(), 4, "the first page is not sent again");
    let order: Vec<u32> = f.sent().iter().map(|(n, _, _)| *n).collect();
    assert_eq!(order, [1, 2, 2, 3]);

    // The same register again under the same settings costs nothing: every key is the same.
    let again = f.job(vec![source], "analysis.register", true);
    assert_eq!(f.run(again.id).await, JobStatus::Completed);
    assert_eq!(f.calls(), 4);
}

/// A page read again just before a pause: every page of the register is read, but the one after
/// it without what it gives. The next run reads that one again.
#[tokio::test]
async fn a_page_read_just_before_a_pause_reaches_the_next_page_at_the_next_run() {
    let f = register_fixture();
    let failing = |pages: Vec<u32>| {
        *f.register.failing.lock().unwrap_or_else(|p| p.into_inner()) = pages;
    };
    failing(vec![2]);
    let job = f.job(vec![f.pdf("registre.pdf", 3)], "analysis.register", true);
    assert_eq!(f.run(job.id).await, JobStatus::CompletedWithErrors);
    assert_eq!(f.calls(), 3);

    // Paused while the page is with its provider: it is read and kept, and no other is sent.
    failing(Vec::new());
    *f.register.slow.lock().unwrap_or_else(|p| p.into_inner()) = Duration::from_millis(100);
    let mut events = f.engine.subscribe();
    f.engine
        .retry_failed(job.id)
        .unwrap_or_else(|e| panic!("{e}"));
    while f.calls() == 3 {
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
    f.engine.pause(job.id);
    assert_eq!(finished(&mut events, job.id).await, JobStatus::Paused);
    let pieces = f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(count(&pieces, PieceStatus::Done), 3);

    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    let sent = f.sent();
    let order: Vec<u32> = sent.iter().map(|(n, _, _)| *n).collect();
    assert_eq!(order, [1, 2, 3, 2, 3]);
    assert!(sent[4].1.contains("Jean Roux"), "{}", sent[4].1);
}

/// The answers that came in a project file ([`crate::brought`]) are the pages before of those
/// read here.
#[tokio::test]
async fn a_register_that_came_in_a_project_file_goes_on_from_the_page_it_reached() {
    let f = register_fixture();
    f.register
        .stop_once
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .push(2);
    let job = f.job(vec![f.pdf("registre.pdf", 3)], "analysis.register", true);
    assert_eq!(f.run(job.id).await, JobStatus::Paused);

    let g = register_fixture();
    let from = (&f.store, f.dir.path());
    let there = opened_elsewhere(from, &[&job], (&g.store, g.dir.path()));
    assert_eq!(g.run(there[0].id).await, JobStatus::Completed);
    let sent = g.sent();
    let order: Vec<u32> = sent.iter().map(|(n, _, _)| *n).collect();
    assert_eq!(order, [2, 3], "the first page is not sent again");
    assert!(sent[0].1.contains("Jeanne Martin"), "{}", sent[0].1);

    // A new job asks for the first page. It reads the same, so the next ones were asked here
    // word for word, and come from the cache.
    let new = g.job(there[0].sources.clone(), "analysis.register", true);
    assert_eq!(g.run(new.id).await, JobStatus::Completed);
    assert_eq!(g.calls(), 3);
    assert_eq!(g.pages(&new), g.pages(&there[0]));

    // Opened once more with every page read, and compared: the model added alone is asked.
    let h = register_fixture();
    let from = (&g.store, g.dir.path());
    let there = opened_elsewhere(from, &[&there[0]], (&h.store, h.dir.path()));
    let compared = h
        .engine
        .compare_job(crate::CompareRequest {
            job: there[0].id,
            provider: ProviderId::new("register"),
            model: "register-2".into(),
            preset_id: None,
            options: None,
            sources: None,
            name: "Deux modèles".into(),
        })
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(h.run(compared.id).await, JobStatus::Completed);
    assert_eq!(h.calls(), 3);
}

#[tokio::test]
async fn a_page_whose_page_before_did_not_change_comes_from_the_cache() {
    let f = register_fixture();
    f.register
        .failing
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .push(1);
    let job = f.job(vec![f.pdf("registre.pdf", 3)], "analysis.register", true);
    assert_eq!(f.run(job.id).await, JobStatus::CompletedWithErrors);
    assert_eq!(f.calls(), 3, "a page failed does not stop the chain");
    let sent = f.sent();
    assert!(sent[1].1.contains("could not be read"), "{}", sent[1].1);
    let pages = f.pages(&job);
    assert_eq!(
        pages[1][0]
            .context
            .as_ref()
            .map(|c| (c.before, c.continues)),
        Some((Before::NotRead, false)),
        "missing context stays explicit, and nothing continues what was not read"
    );

    // The first page read at last: the second, read alone before, is read again with it; the
    // third, whose page before ends on the same entry, keeps its answer.
    f.register
        .failing
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clear();
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    let order: Vec<u32> = f.sent().iter().map(|(n, _, _)| *n).collect();
    assert_eq!(order, [1, 2, 3, 1, 2]);
    let pages = f.pages(&job);
    assert_eq!(
        pages[1][0].context.as_ref().map(|c| c.before),
        Some(Before::Read)
    );
}

#[tokio::test]
async fn a_job_without_the_page_before_sends_what_it_always_sent() {
    let f = register_fixture();
    // The option off is not written: every set-up's key material is what it was.
    let options = serde_json::to_value(SetupOptions::default()).unwrap_or_default();
    assert!(options.get("page_before").is_none(), "{options}");
    let source = f.pdf("annuaire.pdf", 2);
    let job = f.job(vec![source.clone()], "analysis.register", false);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    let setup = &job.setups[0];
    for (_, request, fields) in f.sent() {
        assert_eq!(
            request, setup.prompt.user_prompt,
            "the prompt's request alone"
        );
        assert_eq!(fields, ["entries"], "the analysis's own fields alone");
    }
    // Keys as they were always made, and the pages read alone (in any order).
    for piece in f.store.pieces(job.id).unwrap_or_default() {
        let (content, at) = source.cache_identity(&piece.piece);
        let key = CacheKey::compute(
            job.task,
            content,
            &at,
            setup,
            &job.settings.languages,
            &crate::output::preprocessing(&source, false),
        );
        assert_eq!(piece.cache_key.as_deref(), Some(key.as_str()));
    }
    let pages = f.pages(&job);
    assert!(pages.iter().all(|p| p[0].context.is_none()));

    // Asked of an analysis that is not records, the choice is dropped and changes nothing.
    let summary = f.job(vec![source.clone()], "analysis.summary_research", true);
    assert!(!summary.setups[0].options.page_before);
    let plain = f.job(vec![source], "analysis.summary_research", false);
    assert_eq!(summary.setups[0].options, plain.setups[0].options);
}

#[tokio::test]
async fn the_review_removes_a_value_inferred_and_unmarks_a_continued_entry() {
    let f = register_fixture();
    let source = f.pdf("registre.pdf", 2);
    let job = f.job(vec![source.clone()], "analysis.register", true);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    let edit = |change: RowEdit| {
        f.engine
            .edit_rows(job.id, job.setups[0].id, source.id, 1, &change)
            .unwrap_or_else(|e| panic!("{e}"));
    };
    edit(RowEdit::DropInferred {
        row: 1,
        key: "date".into(),
    });
    edit(RowEdit::Continues { value: false });
    let views = f
        .engine
        .source_pieces(job.id, source.id)
        .unwrap_or_default();
    let schema = job.setups[0].prompt.schema.clone().unwrap_or_default();
    let corrected = views[1].corrected_fields.clone().unwrap_or_default();
    assert!(
        records::rows(&schema, &corrected)[1]
            .iter()
            .all(|a| a.inferred.is_none())
    );
    assert_eq!(
        corrected[0].context.as_ref().map(|c| c.continues),
        Some(false)
    );
    // The model's answer is kept as it was.
    assert!(
        views[1].ai_fields[0]
            .context
            .as_ref()
            .is_some_and(|c| c.continues)
    );
    assert!(
        records::rows(&schema, &views[1].ai_fields)[1]
            .iter()
            .any(|a| a.inferred.is_some())
    );
    assert_eq!(f.engine.write_outdated().ok(), Some(0));
    let csv = f.read("registre.analysis.csv");
    assert!(!csv.contains("14 March 1897"), "{csv}");
}

/// The estimate says what the page before adds, and economy mode sends such work at once.
#[test]
fn the_estimate_prices_the_page_before_and_economy_sends_it_at_once() {
    let f = register_fixture();
    let source = f.pdf("registre.pdf", 4);
    let estimate = |page_before: bool| {
        f.engine.estimate(&EstimateRequest {
            task: Task::Analysis,
            sources: vec![source.clone()],
            setups: vec![SetupRequest {
                question_set: None,
                provider: ProviderId::new("gemini"),
                model: "gemini-4-hydrogen".into(),
                preset_id: Some("analysis.register".into()),
                label: None,
                options: SetupOptions {
                    page_before,
                    ..SetupOptions::default()
                },
                merge: None,
            }],
            sample_pages: None,
            sample_spread: false,
        })
    };
    let (alone, with) = (estimate(false), estimate(true));
    assert!(alone.rows[0].page_before.is_none());
    let added = with.rows[0]
        .page_before
        .clone()
        .unwrap_or_else(|| panic!("what the page before adds"));
    assert_eq!(added.tokens_per_page, 2_100);
    let (Some(alone), Some(with), Some(more)) = (alone.total_usd, with.total_usd, added.usd) else {
        panic!("Hydrogen has a price");
    };
    assert!(more > 0.0);
    assert!(
        (with - alone - more).abs() < 1e-9,
        "{with} - {alone} = {more}"
    );

    use crate::batched::{AtOnce, Reads, at_once};
    let reads = Reads {
        cites: false,
        page_before: true,
        ..Reads::default()
    };
    assert_eq!(
        at_once(Task::Analysis, &source, reads),
        Some(AtOnce::PageBefore)
    );
    assert_eq!(at_once(Task::Analysis, &source, Reads::default()), None);
}

/// Pages spread through a register were read without the page before that the whole job gives
/// them: it asks for them again, and its estimate says so. The first pages are the whole job's.
#[tokio::test]
async fn pages_spread_through_a_register_are_not_counted_as_read_for_the_whole_of_it() {
    let f = register_fixture();
    let cases = [(5, 2, true, 0), (4, 4, true, 4), (6, 2, false, 2)];
    for (pages, sample_pages, sample_spread, kept) in cases {
        let source = f.pdf(&format!("registre-{pages}.pdf"), pages);
        let whole = f.job(vec![source], "analysis.register", true);
        let settings = kalamu_core::JobSettings {
            sample_pages: Some(sample_pages),
            sample_spread,
            ..whole.settings
        };
        let made = f.engine.insert_job(
            "Sample".into(),
            whole.task,
            whole.sources,
            whole.setups,
            settings,
            whole.output,
        );
        let sample = made.unwrap_or_else(|e| panic!("{e}"));
        let setup = sample.setups[0].id;
        assert_eq!(f.run(sample.id).await, JobStatus::Completed);
        let read = f.sent().len();
        let rest = f.engine.rest_estimate(sample.id, setup);
        let counted = rest.unwrap_or_else(|e| panic!("{e}")).cached_pages;
        assert_eq!(counted as usize, kept, "{sample_pages} of {pages} pages");
        let rest = f.engine.rest_of_sample(sample.id, setup, "Whole".into());
        let rest = rest.unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(f.run(rest.id).await, JobStatus::Completed);
        assert_eq!(f.sent().len() - read, pages - kept, "as estimated");
    }
}

/// The key of one of two models compared is refused: the pages of the other, each waiting for the
/// one before, are not all read first. The page being read is kept.
#[tokio::test]
async fn a_refused_key_stops_the_pages_another_model_reads_one_after_another() {
    let f = register_fixture();
    f.register.refuse("register-2", Duration::from_millis(10));
    *f.register.slow.lock().unwrap_or_else(|p| p.into_inner()) = Duration::from_millis(60);
    let sources = vec![f.pdf("registre.pdf", 8)];
    let job = f.job_of(
        &["register-1", "register-2"],
        sources,
        "analysis.register",
        true,
    );
    assert_eq!(f.run(job.id).await, JobStatus::Paused);
    assert_eq!(f.calls(), 2, "a page each");
    let pieces = f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(count(&pieces, PieceStatus::Done), 1);
}
