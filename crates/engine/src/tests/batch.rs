//! Economy mode against a fake batch service: batches are sent, waited for and collected,
//! survive the app closing, and are cancelled with their job.

use std::sync::atomic::AtomicBool;

use kalamu_core::{BatchContext, BatchLimits, BatchPhase, BatchProgress, JobSettings, Pace};

use super::*;

mod ceiling;
mod cleanup;
mod empty;
mod on_its_way;

/// A batch as the fake service holds it: its id, and each item's id and page number.
type Sent = (String, Vec<(String, u32)>);

/// A provider with a batch service: answers each page with its number, after a number of polls.
#[derive(Default)]
struct Batchy {
    sent: Mutex<Vec<Sent>>,
    calls: AtomicUsize,
    /// Polls answered "still working" before a batch ends.
    working_polls: AtomicUsize,
    expire: AtomicBool,
    cancelled: Mutex<Vec<String>>,
    /// What cancelling a batch fails with, if anything.
    cancel_error: Mutex<Option<ProviderError>>,
    /// The effort its requests carry, which an update of the app may change mid-batch.
    effort: Mutex<&'static str>,
    /// What it says tells its model from another of the same name, if anything.
    digest: Mutex<Option<&'static str>>,
    /// A page whose answer breaks its fields, billed all the same (0: none).
    refused: std::sync::atomic::AtomicU32,
    /// A page the batch refuses as blocked, as Claude's batches refuse what its server-side
    /// fallback would answer one by one (0: none).
    blocked: std::sync::atomic::AtomicU32,
    /// Every page is refused as blocked, likewise.
    blocks_all: AtomicBool,
    /// Corrections and translations come back with nothing in their one field.
    says_nothing: AtomicBool,
    /// What every poll fails with, if anything.
    poll_error: Mutex<Option<ProviderError>>,
    polls: AtomicUsize,
    /// Rate limits answered to submissions before one is taken.
    rate_limits: AtomicUsize,
    /// The wait those limits ask for is a millisecond, not five minutes.
    short_limits: AtomicBool,
    /// Items a batch may hold, as the provider declares it (0: two).
    max_items: AtomicUsize,
    /// Ended batches are still settling (being cancelled): they name no file yet.
    settling: AtomicBool,
    /// The provider keeps the ended batch itself until it is deleted (as Claude does), so the
    /// batch, by its own id, is what is named, rather than files.
    keeps_batch: AtomicBool,
    /// Times a batch's files were asked for.
    listed: AtomicUsize,
    /// What deleting a file fails with, if anything.
    delete_error: Mutex<Option<ProviderError>>,
    /// Attempts to delete a file, failed or not.
    deletes: AtomicUsize,
    /// Files deleted, in order.
    deleted: Mutex<Vec<String>>,
    /// The job database, to see what was stored when each file was deleted.
    store: Mutex<Option<Arc<SqliteStore>>>,
    /// Pieces still with the provider (submitted) at each deletion.
    submitted_at_delete: Mutex<Vec<usize>>,
    /// Batches go as a file uploaded first (as Gemini's large ones do).
    uploads: AtomicBool,
    /// Batches taken before the account is said to be out of credit; 0 for never.
    out_of_credit_after: AtomicUsize,
    /// Files uploaded, in order.
    uploaded: Mutex<Vec<String>>,
    /// Each batch made from a file, with that file, which the ended batch names.
    made_from: Mutex<Vec<(String, String)>>,
    /// What making a batch from a file fails with, if anything.
    refuse_uploaded: Mutex<Option<ProviderError>>,
    /// What each item asked beside its page, in order.
    asked: Mutex<Vec<String>>,
    /// What each call outside a batch asked beside its page, in order.
    asked_alone: Mutex<Vec<String>>,
    /// Done once, at the first call outside a batch.
    at_first_call: Mutex<Option<Box<dyn FnOnce() + Send>>>,
    /// The network is down: no request reaches the provider.
    offline: AtomicBool,
    /// Submissions tried, whatever became of them.
    tries: AtomicUsize,
    /// What the next submissions fail with, in order, no batch made as far as they say.
    submit_errors: Mutex<Vec<ProviderError>>,
    /// What the next uploads fail with, in order.
    upload_errors: Mutex<Vec<ProviderError>>,
    /// The next upload, its file already with the provider, and the next batch, already made:
    /// each held there until the test lets its answer go.
    slow_upload: Mutex<Option<Arc<Slow>>>,
    slow_submission: Mutex<Option<Arc<Slow>>>,
}

/// A request the provider has taken and whose answer is held.
#[derive(Default)]
struct Slow {
    reached: tokio::sync::Notify,
    go: tokio::sync::Notify,
}

impl Slow {
    /// Held here, if this is the request to hold.
    async fn hold(which: &Mutex<Option<Arc<Slow>>>) {
        let held = which.lock().unwrap_or_else(|p| p.into_inner()).take();
        if let Some(held) = held {
            held.reached.notify_one();
            held.go.notified().await;
        }
    }
}

/// The next failure of `which`, if it has one left.
fn next_failure(which: &Mutex<Vec<ProviderError>>) -> Option<ProviderError> {
    let mut failures = which.lock().unwrap_or_else(|p| p.into_inner());
    (!failures.is_empty()).then(|| failures.remove(0))
}

impl Batchy {
    /// An answer to `task` saying `text`: a correction's or a translation's in its one field, as
    /// a provider's is.
    fn saying(&self, task: Task, text: String) -> ProcessOutput {
        let mut fields = Vec::new();
        if task.rewrites_text() {
            let nothing = self.says_nothing.load(Ordering::SeqCst);
            fields.push(FieldAnswer {
                key: kalamu_core::correction::TEXT.into(),
                value: FieldValue::Text(if nothing { String::new() } else { text.clone() }),
                reason: None,
                inferred: None,
                context: None,
            });
        }
        ProcessOutput {
            text,
            fields,
            ..ProcessOutput::default()
        }
    }

    /// What a request fails with while the network is down.
    fn connected(&self) -> Result<(), ProviderError> {
        if self.offline.load(Ordering::SeqCst) {
            return Err(ProviderError::Unreachable("no network".into()));
        }
        Ok(())
    }

    fn cancelled(&self) -> Vec<String> {
        self.cancelled
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .clone()
    }

    fn submitted(&self) -> usize {
        self.sent.lock().unwrap_or_else(|p| p.into_inner()).len()
    }

    fn pages_sent(&self) -> Vec<u32> {
        let sent = self.sent.lock().unwrap_or_else(|p| p.into_inner());
        let mut pages: Vec<u32> = sent
            .iter()
            .flat_map(|(_, items)| items.iter().map(|(_, n)| *n))
            .collect();
        pages.sort_unstable();
        pages
    }
}

#[async_trait]
impl Provider for Batchy {
    fn id(&self) -> ProviderId {
        ProviderId::new("batchy")
    }

    fn accepted_inputs(&self, _task: Task) -> &'static [&'static str] {
        &["application/pdf", "text/plain"]
    }

    fn request_settings(
        &self,
        _task: Task,
        _model: &str,
        _tuning: &kalamu_core::Tuning,
    ) -> Vec<kalamu_core::RequestSetting> {
        let effort = *self.effort.lock().unwrap_or_else(|p| p.into_inner());
        vec![kalamu_core::RequestSetting::new("reasoning_effort", effort)]
    }

    async fn identity(&self, _key: &ApiKey, _model: &str) -> Option<kalamu_core::ModelIdentity> {
        let digest = *self.digest.lock().unwrap_or_else(|p| p.into_inner());
        digest.map(|digest| kalamu_core::ModelIdentity {
            digest: Some(digest.into()),
            ..Default::default()
        })
    }

    async fn process(
        &self,
        _key: &ApiKey,
        request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.asked_alone
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .push(request.user_prompt.to_string());
        let first = self
            .at_first_call
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .take();
        if let Some(act) = first {
            act();
        }
        Ok(self.saying(request.task, "one by one".into()))
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        self.connected()?;
        Ok(Vec::new())
    }

    fn batching(&self) -> Option<&dyn kalamu_core::Batching> {
        Some(self)
    }
}

#[async_trait]
impl kalamu_core::Batching for Batchy {
    fn batches(&self, _task: Task, _model: &str) -> bool {
        true
    }

    fn batch_limits(&self) -> BatchLimits {
        BatchLimits {
            max_items: match self.max_items.load(Ordering::SeqCst) {
                0 => 2,
                n => n,
            },
            ..BatchLimits::default()
        }
    }

    async fn submit_batch(
        &self,
        _key: &ApiKey,
        requests: &[(String, ProcessRequest<'_>)],
    ) -> Result<String, ProviderError> {
        self.tries.fetch_add(1, Ordering::SeqCst);
        self.connected()?;
        if let Some(err) = next_failure(&self.submit_errors) {
            return Err(err);
        }
        if self.rate_limits.load(Ordering::SeqCst) > 0 {
            self.rate_limits.fetch_sub(1, Ordering::SeqCst);
            let wait = if self.short_limits.load(Ordering::SeqCst) {
                Duration::from_millis(1)
            } else {
                Duration::from_secs(300)
            };
            return Err(ProviderError::RateLimited {
                retry_after: Some(wait),
                message: "slow down".into(),
            });
        }
        let taken = self.submitted();
        let credit = self.out_of_credit_after.load(Ordering::SeqCst);
        if credit > 0 && taken >= credit {
            return Err(ProviderError::QuotaExhausted("no credit left".into()));
        }
        let items = requests
            .iter()
            .map(|(id, r)| match r.input.piece {
                kalamu_core::PieceRef::Page { number, .. } => (id.clone(), number),
                _ => (id.clone(), 0),
            })
            .collect();
        self.asked
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .extend(requests.iter().map(|(_, r)| r.user_prompt.to_string()));
        let remote = {
            let mut sent = self.sent.lock().unwrap_or_else(|p| p.into_inner());
            let remote = format!("remote-{}", sent.len());
            sent.push((remote.clone(), items));
            remote
        };
        Slow::hold(&self.slow_submission).await;
        Ok(remote)
    }

    async fn upload_batch(
        &self,
        _key: &ApiKey,
        _requests: &[(String, ProcessRequest<'_>)],
        log: &dyn kalamu_core::UploadLog,
    ) -> Result<Option<String>, ProviderError> {
        if !self.uploads.load(Ordering::SeqCst) {
            return Ok(None);
        }
        self.connected()?;
        if let Some(err) = next_failure(&self.upload_errors) {
            return Err(err);
        }
        let file = {
            let mut uploaded = self.uploaded.lock().unwrap_or_else(|p| p.into_inner());
            let file = format!("upload-{}", uploaded.len());
            uploaded.push(file.clone());
            file
        };
        Slow::hold(&self.slow_upload).await;
        log.uploaded(&file)?;
        Ok(Some(file))
    }

    async fn submit_uploaded_batch(
        &self,
        key: &ApiKey,
        file: &str,
        requests: &[(String, ProcessRequest<'_>)],
    ) -> Result<String, ProviderError> {
        if let Some(err) = self
            .refuse_uploaded
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .clone()
        {
            return Err(err);
        }
        let remote = self.submit_batch(key, requests).await?;
        self.made_from
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .push((remote.clone(), file.to_string()));
        Ok(remote)
    }

    async fn poll_batch(
        &self,
        _key: &ApiKey,
        batch_id: &str,
        context: BatchContext<'_>,
        ids: &[String],
    ) -> Result<BatchProgress, ProviderError> {
        self.polls.fetch_add(1, Ordering::SeqCst);
        if let Some(err) = self
            .poll_error
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .clone()
        {
            return Err(err);
        }
        if self.expire.load(Ordering::SeqCst) {
            return Ok(BatchProgress::Abandoned("the batch expired".into()));
        }
        if self.working_polls.load(Ordering::SeqCst) > 0 {
            self.working_polls.fetch_sub(1, Ordering::SeqCst);
            return Ok(BatchProgress::Working {
                finished: 0,
                total: ids.len() as u32,
            });
        }
        let sent = self.sent.lock().unwrap_or_else(|p| p.into_inner());
        let items = sent
            .iter()
            .find(|(remote, _)| remote == batch_id)
            .map(|(_, items)| items.clone())
            .unwrap_or_default();
        Ok(BatchProgress::Ended(
            items
                .into_iter()
                .map(|(id, number)| {
                    let usage = Usage {
                        input_tokens: 1000,
                        output_tokens: 100,
                        pages: 1,
                        ..Usage::default()
                    };
                    if self.refused.load(Ordering::SeqCst) == number {
                        let reason = "not valid JSON".into();
                        return (id, Err(ProviderError::InvalidAnswer { reason, usage }));
                    }
                    if self.blocks_all.load(Ordering::SeqCst)
                        || self.blocked.load(Ordering::SeqCst) == number
                    {
                        let reason = "refused by the safety filter".into();
                        let usage = Some(usage);
                        return (id, Err(ProviderError::Blocked { reason, usage }));
                    }
                    (
                        id,
                        Ok(ProcessOutput {
                            usage,
                            ..self.saying(context.task, format!("batched page {number}"))
                        }),
                    )
                })
                .collect(),
        ))
    }

    async fn cancel_batch(&self, _key: &ApiKey, batch_id: &str) -> Result<(), ProviderError> {
        let refused = self
            .cancel_error
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .clone();
        if let Some(err) = refused {
            return Err(err);
        }
        self.cancelled
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .push(batch_id.to_string());
        Ok(())
    }

    /// Each batch leaves its requests (the file it was made from, if any) and its answers,
    /// named after it.
    async fn batch_files(
        &self,
        _key: &ApiKey,
        batch_id: &str,
    ) -> Result<Option<Vec<String>>, ProviderError> {
        self.listed.fetch_add(1, Ordering::SeqCst);
        if self.settling.load(Ordering::SeqCst) {
            return Ok(None);
        }
        if self.keeps_batch.load(Ordering::SeqCst) {
            return Ok(Some(vec![batch_id.to_string()]));
        }
        let input = self
            .made_from
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .iter()
            .find(|(remote, _)| remote == batch_id)
            .map(|(_, file)| file.clone())
            .unwrap_or_else(|| format!("{batch_id}-in"));
        Ok(Some(vec![input, format!("{batch_id}-out")]))
    }

    async fn delete_batch_file(&self, _key: &ApiKey, file_id: &str) -> Result<(), ProviderError> {
        self.deletes.fetch_add(1, Ordering::SeqCst);
        if let Some(err) = self
            .delete_error
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .clone()
        {
            return Err(err);
        }
        let store = self.store.lock().unwrap_or_else(|p| p.into_inner()).clone();
        if let Some(store) = store {
            let mut submitted = 0;
            for job in store.list_jobs().unwrap_or_default() {
                submitted += store
                    .pieces(job.id)
                    .unwrap_or_default()
                    .iter()
                    .filter(|p| p.status == PieceStatus::Submitted)
                    .count();
            }
            self.submitted_at_delete
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .push(submitted);
        }
        self.deleted
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .push(file_id.to_string());
        Ok(())
    }
}

impl Batchy {
    fn deleted(&self) -> Vec<String> {
        let mut deleted = self
            .deleted
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .clone();
        deleted.sort();
        deleted
    }
}

fn engine(store: Arc<SqliteStore>, batchy: Arc<Batchy>) -> Arc<Engine> {
    engine_with(store, batchy, kalamu_core::BatchLimits::default().max_bytes)
}

/// An engine that sends at most `max_batch_bytes` of prepared input a batch.
fn engine_with(
    store: Arc<SqliteStore>,
    batchy: Arc<Batchy>,
    max_batch_bytes: usize,
) -> Arc<Engine> {
    test_engine(
        store,
        vec![batchy],
        kalamu_catalog::Catalog::bundled(),
        EngineConfig {
            base_delay: Duration::from_millis(5),
            app_version: "test".into(),
            batch_poll: Duration::from_millis(10),
            max_batch_bytes,
            ..EngineConfig::default()
        },
    )
}

struct Economy {
    f: Fixture,
    batchy: Arc<Batchy>,
}

fn economy() -> Economy {
    let mut f = fixture();
    let batchy = Arc::new(Batchy::default());
    f.engine = engine(f.store.clone(), batchy.clone());
    Economy { f, batchy }
}

impl Economy {
    fn job(&self, pages: usize, pace: Pace) -> Job {
        self.job_of("register.pdf", pages, pace)
    }

    fn job_of(&self, file: &str, pages: usize, pace: Pace) -> Job {
        let source = self.f.pdf(file, pages);
        self.f
            .engine
            .create_job(self.new_job(vec![source], pace))
            .unwrap_or_else(|e| panic!("create job: {e}"))
    }

    fn new_job(&self, sources: Vec<SourceFile>, pace: Pace) -> NewJob {
        NewJob {
            name: "Register".into(),
            task: Task::TextExtraction,
            sources,
            setups: vec![SetupRequest {
                question_set: None,
                provider: ProviderId::new("batchy"),
                model: "batchy-model".into(),
                preset_id: None,
                label: None,
                options: Default::default(),
                merge: None,
            }],
            settings: JobSettings {
                pace,
                ..JobSettings::default()
            },
            output: OutputSettings {
                formats: vec![ExportFormat::Txt],
                ..Default::default()
            },
        }
    }

    /// Starts a job and returns, still listening, once the provider holds `batches` batches.
    async fn start_until_waiting(
        &self,
        id: JobId,
        batches: usize,
    ) -> tokio::sync::broadcast::Receiver<ProgressEvent> {
        let mut events = self.f.engine.subscribe();
        self.f.engine.start(id).unwrap_or_else(|e| panic!("{e}"));
        loop {
            match tokio::time::timeout(Duration::from_secs(10), events.recv()).await {
                Ok(Ok(ProgressEvent::BatchWaiting { .. })) => {
                    let waiting = self
                        .f
                        .store
                        .batches(id)
                        .unwrap_or_default()
                        .into_iter()
                        .filter(|b| b.phase == BatchPhase::Waiting)
                        .count();
                    if waiting >= batches {
                        return events;
                    }
                }
                Ok(Ok(ProgressEvent::JobFinished { status, .. })) => {
                    panic!("finished before waiting: {status:?}")
                }
                Ok(Ok(_)) => {}
                other => panic!("no BatchWaiting event: {other:?}"),
            }
        }
    }

    async fn finish(
        &self,
        id: JobId,
        mut events: tokio::sync::broadcast::Receiver<ProgressEvent>,
    ) -> JobStatus {
        finished(&mut events, id).await
    }
}

#[tokio::test]
async fn an_economy_job_sends_its_pages_in_batches_and_collects_them() {
    let e = economy();
    e.batchy.working_polls.store(2, Ordering::SeqCst);
    let job = e.job(3, Pace::Economy);
    assert_eq!(e.f.run(job.id).await, JobStatus::Completed);
    assert_eq!(
        e.batchy.calls.load(Ordering::SeqCst),
        0,
        "nothing sent one by one"
    );
    assert_eq!(
        e.batchy.submitted(),
        2,
        "two pages a batch: three pages make two"
    );
    assert_eq!(e.batchy.pages_sent(), vec![1, 2, 3]);

    let txt = std::fs::read_to_string(e.f.dir.path().join("register.txt")).unwrap_or_default();
    assert!(txt.contains("batched page 3"), "{txt}");
    let pieces = e.f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(count(&pieces, PieceStatus::Done), 3);
    let key = CacheKey(pieces[0].cache_key.clone().unwrap_or_default());
    let result = e.f.store.cached_result(&key).ok().flatten();
    assert!(
        result.is_some_and(|r| r.output.usage.batch),
        "billed as a batch"
    );
    let batches = e.f.store.batches(job.id).unwrap_or_default();
    assert!(batches.iter().all(|b| b.phase == BatchPhase::Collected));
}

/// The account runs out of credit at the last batch, sent once every page is prepared: the job is
/// paused, not ended, so the batch paid for before it is collected once the job is started again.
#[tokio::test]
async fn a_batch_already_sent_is_collected_after_the_last_one_is_refused() {
    let e = economy();
    e.batchy.out_of_credit_after.store(1, Ordering::SeqCst);
    let job = e.job(3, Pace::Economy);
    assert_eq!(e.f.run(job.id).await, JobStatus::Paused);
    assert_eq!(e.batchy.submitted(), 1);
    assert_eq!(
        e.f.engine.jobs_waiting_for_batches().unwrap_or_default(),
        [job.id],
        "collected at the next launch, or once started again"
    );

    // Credit added: the paid batch is collected, and only the page refused is sent again.
    e.batchy.out_of_credit_after.store(0, Ordering::SeqCst);
    assert_eq!(e.f.run(job.id).await, JobStatus::Completed);
    assert_eq!(e.batchy.pages_sent(), vec![1, 2, 3], "nothing sent twice");
}

/// A batched answer refused for breaking its fields was billed, at the batch's price: it is
/// recorded as a charge of the job.
#[tokio::test]
async fn a_batched_answer_refused_is_charged_at_the_batch_price() {
    let e = economy();
    e.batchy.refused.store(2, Ordering::SeqCst);
    let job = e.job(3, Pace::Economy);
    assert_eq!(e.f.run(job.id).await, JobStatus::CompletedWithErrors);
    let charges = e.f.store.charges(job.id).unwrap_or_default();
    assert_eq!(charges.len(), 1, "{charges:?}");
    assert_eq!(charges[0].index, 1);
    assert_eq!(charges[0].usage.input_tokens, 1000);
    assert!(charges[0].usage.batch, "billed as a batch");
}

/// The model of these jobs, listed with a server-side fallback, as Claude's are.
fn with_fallback(e: &Economy) {
    let mut catalog = kalamu_catalog::Catalog::clone(&e.f.engine.catalog());
    let mut model = catalog
        .models
        .iter()
        .find(|m| m.refusal_fallback)
        .cloned()
        .unwrap_or_else(|| panic!("a model with a server-side fallback"));
    model.provider = ProviderId::new("batchy");
    model.id = "batchy-model".into();
    model.limits.max_pages = None;
    model.successor = None;
    model.retired = false;
    catalog.models.push(model);
    e.f.engine.set_catalog(catalog);
}

/// A page a batch refuses as blocked, for a model whose provider answers it one by one with a
/// fallback model (Claude): charged at the batch's price, sent once more alone at the usual
/// price, never put in a batch again, and kept marked so a resume sends it alone too.
#[tokio::test]
async fn a_page_a_batch_refuses_is_sent_alone_once_for_a_model_with_a_fallback() {
    let e = economy();
    with_fallback(&e);
    e.batchy.blocked.store(2, Ordering::SeqCst);

    let job = e.job(3, Pace::Economy);
    assert_eq!(e.f.run(job.id).await, JobStatus::Completed);
    assert_eq!(
        e.batchy.pages_sent(),
        vec![1, 2, 3],
        "each page batched once"
    );
    assert_eq!(
        e.batchy.calls.load(Ordering::SeqCst),
        1,
        "the refused page sent alone, once"
    );
    let charges = e.f.store.charges(job.id).unwrap_or_default();
    assert_eq!(charges.len(), 1, "{charges:?}");
    assert!(
        charges[0].usage.batch,
        "the refusal billed at the batch's price"
    );
    let pieces = e.f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(count(&pieces, PieceStatus::Done), 3);
    let alone: Vec<u32> = pieces.iter().filter(|p| p.alone).map(|p| p.index).collect();
    assert_eq!(alone, vec![1], "the page stays marked to go alone");
    let txt = std::fs::read_to_string(e.f.dir.path().join("register.txt")).unwrap_or_default();
    assert!(
        txt.contains("one by one") && txt.contains("batched page 3"),
        "{txt}"
    );

    // Run again: nothing is sent, in a batch or alone.
    assert_eq!(e.f.run(job.id).await, JobStatus::Completed);
    assert_eq!(e.batchy.submitted(), 2);
    assert_eq!(e.batchy.calls.load(Ordering::SeqCst), 1);
}

/// For a model with no fallback, the same refusal fails the page: sending it alone would be
/// refused the same way.
#[tokio::test]
async fn a_page_a_batch_refuses_fails_for_a_model_without_a_fallback() {
    let e = economy();
    e.batchy.blocked.store(2, Ordering::SeqCst);
    let job = e.job(3, Pace::Economy);
    assert_eq!(e.f.run(job.id).await, JobStatus::CompletedWithErrors);
    assert_eq!(e.batchy.calls.load(Ordering::SeqCst), 0);
    let pieces = e.f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(count(&pieces, PieceStatus::Failed), 1);
    assert!(pieces.iter().all(|p| !p.alone));
}

/// A submission refused for the rate is sent again once the provider's pace allows, the wait
/// held for every call to the provider; the batch is made once.
#[tokio::test]
async fn a_submission_refused_for_the_rate_is_sent_again_at_the_providers_pace() {
    let e = economy();
    e.batchy.short_limits.store(true, Ordering::SeqCst);
    e.batchy.rate_limits.store(2, Ordering::SeqCst);
    let job = e.job(3, Pace::Economy);
    assert_eq!(e.f.run(job.id).await, JobStatus::Completed);
    assert_eq!(e.batchy.rate_limits.load(Ordering::SeqCst), 0);
    assert_eq!(e.batchy.submitted(), 2);
    assert_eq!(e.batchy.pages_sent(), vec![1, 2, 3]);
}

#[tokio::test]
async fn a_fast_job_calls_one_by_one_even_where_batches_exist() {
    let e = economy();
    let job = e.job(2, Pace::Fast);
    assert_eq!(e.f.run(job.id).await, JobStatus::Completed);
    assert_eq!(e.batchy.calls.load(Ordering::SeqCst), 2);
    assert_eq!(e.batchy.submitted(), 0);
}

#[tokio::test]
async fn closing_the_app_mid_batch_collects_the_answers_on_the_next_launch() {
    let e = economy();
    e.batchy.working_polls.store(usize::MAX, Ordering::SeqCst);
    *e.batchy.effort.lock().unwrap_or_else(|p| p.into_inner()) = "low";
    let job = e.job(3, Pace::Economy);
    let events = e.start_until_waiting(job.id, 2).await;
    // The provider holds the batches while the app is closed: the job is stopped as a pause
    // would, and its database is left as a crash leaves it.
    e.f.engine.pause(job.id);
    assert_eq!(e.finish(job.id, events).await, JobStatus::Paused);
    let pieces = e.f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(count(&pieces, PieceStatus::Submitted), 3);
    e.f.store
        .set_job_status(job.id, JobStatus::Running)
        .unwrap_or_else(|e| panic!("{e}"));

    // A batch recorded but never confirmed as sent: its piece (page 3) must be sent again.
    let third =
        e.f.store
            .batches(job.id)
            .unwrap_or_default()
            .into_iter()
            .find(|b| b.items.iter().any(|i| i.index == 2))
            .unwrap_or_else(|| panic!("no batch holds page 3"));
    let mut orphan = third.clone();
    orphan.id = "never-sent".into();
    orphan.phase = BatchPhase::Sending;
    orphan.remote_id = None;
    let mut lost = third;
    lost.phase = BatchPhase::Abandoned;
    e.f.store.put_batch(&lost).unwrap_or_else(|e| panic!("{e}"));
    e.f.store
        .put_batch(&orphan)
        .unwrap_or_else(|e| panic!("{e}"));

    // The next launch, by an updated app that sends another effort: a new engine on the same
    // database and the same provider account.
    e.batchy.working_polls.store(0, Ordering::SeqCst);
    *e.batchy.effort.lock().unwrap_or_else(|p| p.into_inner()) = "high";
    let relaunched = engine(e.f.store.clone(), e.batchy.clone());
    relaunched.recover().unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        relaunched.jobs_waiting_for_batches().unwrap_or_default(),
        vec![job.id]
    );
    // At launch the waiting batch is only collected: the unsent page waits for the researcher.
    let events = relaunched.subscribe();
    relaunched
        .collect_waiting(job.id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(e.finish(job.id, events).await, JobStatus::Interrupted);
    assert_eq!(e.batchy.submitted(), 2, "nothing sent at launch");
    let pieces = e.f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(count(&pieces, PieceStatus::Done), 2);
    assert_eq!(count(&pieces, PieceStatus::Pending), 1);

    // Resumed, the job sends what is left.
    let events = relaunched.subscribe();
    relaunched.start(job.id).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(e.finish(job.id, events).await, JobStatus::Completed);
    assert_eq!(
        e.batchy.submitted(),
        3,
        "the waiting batch is collected, not sent again; only the unsent piece is"
    );
    assert_eq!(e.batchy.pages_sent(), vec![1, 2, 3, 3]);
    let pieces = e.f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(count(&pieces, PieceStatus::Done), 3);

    // Each result keeps the effort it was sent with: pages 1 and 2 before the update, page 3,
    // sent again, after it.
    let mut efforts: Vec<(u32, String)> = pieces
        .iter()
        .map(|p| {
            let key = CacheKey(p.cache_key.clone().unwrap_or_default());
            let result =
                e.f.store
                    .cached_result(&key)
                    .ok()
                    .flatten()
                    .unwrap_or_else(|| panic!("no result for piece {}", p.index));
            (p.index, result.request[0].value.clone())
        })
        .collect();
    efforts.sort();
    assert_eq!(
        efforts,
        vec![(0, "low".into()), (1, "low".into()), (2, "high".into())]
    );
}

#[tokio::test]
async fn a_job_larger_than_the_engine_s_cap_is_sent_as_several_batches_and_resumed() {
    // The provider would take a thousand pages a batch; the engine takes one page's bytes.
    let mut e = economy();
    e.batchy.max_items.store(1_000, Ordering::SeqCst);
    e.batchy.working_polls.store(usize::MAX, Ordering::SeqCst);
    e.f.engine = engine_with(e.f.store.clone(), e.batchy.clone(), 1);
    let job = e.job(4, Pace::Economy);
    let events = e.start_until_waiting(job.id, 4).await;
    assert_eq!(
        e.batchy.submitted(),
        4,
        "one page a batch, whatever the provider allows"
    );
    let batches = e.f.store.batches(job.id).unwrap_or_default();
    assert!(batches.iter().all(|b| b.items.len() == 1), "{batches:?}");

    // The app is closed while the provider holds them, and the last batch was never
    // confirmed as sent.
    e.f.engine.pause(job.id);
    assert_eq!(e.finish(job.id, events).await, JobStatus::Paused);
    e.f.store
        .set_job_status(job.id, JobStatus::Running)
        .unwrap_or_else(|e| panic!("{e}"));
    let mut last =
        e.f.store
            .batches(job.id)
            .unwrap_or_default()
            .into_iter()
            .find(|b| b.items.iter().any(|i| i.index == 3))
            .unwrap_or_else(|| panic!("no batch holds page 4"));
    last.phase = BatchPhase::Sending;
    last.remote_id = None;
    e.f.store.put_batch(&last).unwrap_or_else(|e| panic!("{e}"));

    // The next launch collects the three batches the provider holds and, resumed, sends the
    // fourth page again, alone: nothing is sent twice that was confirmed, nothing is lost.
    e.batchy.working_polls.store(0, Ordering::SeqCst);
    let relaunched = engine_with(e.f.store.clone(), e.batchy.clone(), 1);
    relaunched.recover().unwrap_or_else(|e| panic!("{e}"));
    let events = relaunched.subscribe();
    relaunched.start(job.id).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(e.finish(job.id, events).await, JobStatus::Completed);
    assert_eq!(e.batchy.submitted(), 5);
    assert_eq!(e.batchy.pages_sent(), vec![1, 2, 3, 4, 4]);
    let pieces = e.f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(count(&pieces, PieceStatus::Done), 4);
    let collected =
        e.f.store
            .batches(job.id)
            .unwrap_or_default()
            .into_iter()
            .filter(|b| b.phase == BatchPhase::Collected)
            .count();
    assert_eq!(
        collected, 4,
        "three collected at launch, the fourth sent again"
    );

    // Each page is billed once, at the batch price, and provenance counts every batch's usage.
    let mut billed = 0;
    for piece in &pieces {
        let key = CacheKey(piece.cache_key.clone().unwrap_or_default());
        let result =
            e.f.store
                .cached_result(&key)
                .ok()
                .flatten()
                .unwrap_or_else(|| panic!("no result for piece {}", piece.index));
        assert!(
            result.output.usage.batch,
            "page {} billed as a batch",
            piece.index
        );
        billed += result.output.usage.input_tokens;
    }
    assert_eq!(billed, 4_000);
    let provenance: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(e.f.dir.path().join("register.provenance.json"))
            .unwrap_or_default(),
    )
    .unwrap_or_default();
    assert_eq!(provenance["usage"]["input_tokens"], 4_000, "{provenance}");
    assert_eq!(provenance["pieces"], 4, "{provenance}");
    let txt = std::fs::read_to_string(e.f.dir.path().join("register.txt")).unwrap_or_default();
    for n in 1..=4 {
        assert!(
            txt.contains(&format!("batched page {n}")),
            "page {n}: {txt}"
        );
    }
}

#[tokio::test]
async fn cancelling_a_job_cancels_its_batches_at_the_provider() {
    let e = economy();
    e.batchy.working_polls.store(usize::MAX, Ordering::SeqCst);
    let job = e.job(2, Pace::Economy);
    let events = e.start_until_waiting(job.id, 1).await;
    e.f.engine.cancel(job.id);
    assert_eq!(e.finish(job.id, events).await, JobStatus::Cancelled);
    assert_eq!(e.batchy.cancelled(), ["remote-0"]);
    let batches = e.f.store.batches(job.id).unwrap_or_default();
    assert!(batches.iter().all(|b| b.phase == BatchPhase::Abandoned));
}

#[tokio::test]
async fn an_expired_batch_fails_its_pages_for_a_later_retry() {
    let e = economy();
    e.batchy.expire.store(true, Ordering::SeqCst);
    let job = e.job(2, Pace::Economy);
    assert_eq!(e.f.run(job.id).await, JobStatus::CompletedWithErrors);
    let pieces = e.f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(count(&pieces, PieceStatus::Failed), 2);
    assert!(pieces[0].error.as_deref() == Some("the batch expired"));
    // The provider's words follow the interface's sentence, untranslated.
    assert_eq!(
        pieces[0]
            .reason
            .as_ref()
            .map(|r| (r.id.as_str(), r.detail.as_deref())),
        Some(("job.batch_ended", Some("the batch expired")))
    );

    // Retried, the pages go in a new batch.
    e.batchy.expire.store(false, Ordering::SeqCst);
    let mut events = e.f.engine.subscribe();
    e.f.engine
        .retry_failed(job.id)
        .unwrap_or_else(|e| panic!("{e}"));
    while !matches!(events.recv().await, Ok(ProgressEvent::JobFinished { .. })) {}
    assert_eq!(e.batchy.submitted(), 2);
    let pieces = e.f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(count(&pieces, PieceStatus::Done), 2);
}

/// A batch the provider no longer knows (a 404 on its status) is given up on at once with the
/// reason, its pages failed for a later retry, instead of being asked about for ever.
#[tokio::test]
async fn a_batch_that_cannot_be_read_is_given_up_on_with_the_reason() {
    let e = economy();
    *e.batchy
        .poll_error
        .lock()
        .unwrap_or_else(|p| p.into_inner()) =
        Some(ProviderError::InvalidRequest("batch not found".into()));
    let job = e.job(2, Pace::Economy);
    assert_eq!(e.f.run(job.id).await, JobStatus::CompletedWithErrors);
    assert_eq!(e.batchy.polls.load(Ordering::SeqCst), 1, "asked once");
    assert_eq!(
        e.batchy.cancelled(),
        ["remote-0"],
        "stopped at the provider: nobody will read its answers"
    );
    let pieces = e.f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(count(&pieces, PieceStatus::Failed), 2);
    assert!(
        pieces.iter().all(|p| p
            .error
            .as_deref()
            .is_some_and(|e| e.contains("batch not found"))),
        "{pieces:?}"
    );
    assert!(
        pieces.iter().all(|p| p
            .reason
            .as_ref()
            .map(|r| (r.id.as_str(), r.detail.as_deref()))
            == Some(("job.batch_unreadable", Some("batch not found")))),
        "{pieces:?}"
    );
    let batches = e.f.store.batches(job.id).unwrap_or_default();
    assert!(batches.iter().all(|b| b.phase == BatchPhase::Abandoned));
}

/// A passing failure is asked about again while the batch may still come back; one that goes
/// on long after the batch was due gives it up.
#[tokio::test]
async fn a_batch_unreachable_long_after_it_was_due_is_given_up_on() {
    let e = economy();
    *e.batchy
        .poll_error
        .lock()
        .unwrap_or_else(|p| p.into_inner()) = Some(ProviderError::Transient("503".into()));
    let job = e.job(2, Pace::Economy);
    let events = e.start_until_waiting(job.id, 1).await;
    // Within its window: asked about again and again, never given up.
    while e.batchy.polls.load(Ordering::SeqCst) < 40 {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let batches = e.f.store.batches(job.id).unwrap_or_default();
    assert!(batches.iter().all(|b| b.phase == BatchPhase::Waiting));
    e.f.engine.pause(job.id);
    assert_eq!(e.finish(job.id, events).await, JobStatus::Paused);

    // Sent three days ago, and still unreachable: given up on, its pages failed.
    for mut batch in e.f.store.batches(job.id).unwrap_or_default() {
        batch.submitted_at = Timestamp(Timestamp::now().0 - 3 * kalamu_core::BATCH_WINDOW_MS);
        e.f.store
            .put_batch(&batch)
            .unwrap_or_else(|e| panic!("{e}"));
    }
    let events = e.f.engine.subscribe();
    e.f.engine
        .collect_waiting(job.id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        e.finish(job.id, events).await,
        JobStatus::CompletedWithErrors
    );
    let pieces = e.f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(count(&pieces, PieceStatus::Failed), 2);
    assert!(
        pieces
            .iter()
            .all(|p| p.error.as_deref().is_some_and(|e| e.contains("503"))),
        "{pieces:?}"
    );
    assert!(
        pieces.iter().all(|p| p
            .reason
            .as_ref()
            .map(|r| (r.id.as_str(), r.detail.as_deref()))
            == Some(("job.batch_overdue", Some("503")))),
        "{pieces:?}"
    );
    let batches = e.f.store.batches(job.id).unwrap_or_default();
    assert!(batches.iter().all(|b| b.phase == BatchPhase::Abandoned));
}

/// Pausing while a batch waits out a rate limit stops the wait at once, and the batch's pages,
/// never sent, go back in the queue.
#[tokio::test]
async fn pausing_ends_the_wait_for_a_rate_limit_before_a_batch_is_sent() {
    let e = economy();
    e.batchy.rate_limits.store(usize::MAX, Ordering::SeqCst);
    let job = e.job(2, Pace::Economy);
    let mut events = e.f.engine.subscribe();
    e.f.engine.start(job.id).unwrap_or_else(|e| panic!("{e}"));
    // Both pages marked as submitted: the batch is recorded and waiting out the limit.
    loop {
        let submitted = count(
            &e.f.store.pieces(job.id).unwrap_or_default(),
            PieceStatus::Submitted,
        );
        if submitted == 2 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    e.f.engine.pause(job.id);
    let status = loop {
        match tokio::time::timeout(Duration::from_secs(5), events.recv()).await {
            Ok(Ok(ProgressEvent::JobFinished { status, .. })) => break status,
            Ok(Ok(_)) => {}
            other => panic!("the five-minute wait was not ended by the pause: {other:?}"),
        }
    };
    assert_eq!(status, JobStatus::Paused);
    assert_eq!(e.batchy.submitted(), 0);
    let pieces = e.f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(count(&pieces, PieceStatus::Pending), 2);
    let batches = e.f.store.batches(job.id).unwrap_or_default();
    assert!(batches.iter().all(|b| b.phase == BatchPhase::Abandoned));
}

/// A page that cannot be prepared for a batch fails alone, worded by the interface from
/// media's id, the English sentence kept where it is written.
#[tokio::test]
async fn a_page_that_cannot_be_prepared_for_a_batch_keeps_its_id() {
    let e = economy();
    let job = e.job(1, Pace::Economy);
    let (source, setup) = (&job.sources[0], &job.setups[0]);
    let opened =
        Arc::new(kalamu_media::OpenSource::open(source, None).unwrap_or_else(|e| panic!("{e}")));
    let stop = kalamu_core::StopSignal::default();
    let (limits, spent) = (kalamu_core::JobLimits::default(), Mutex::new(0.0));
    let crate::in_flight::Check::Send(reserved) =
        e.f.engine
            .check_to_send(job.id, &limits, &spent, &stop, Some(0.0), true)
    else {
        panic!("no ceiling")
    };
    // A page the file does not have.
    let state = kalamu_core::PieceState {
        job_id: job.id,
        setup_id: setup.id,
        source_id: source.id,
        index: 4,
        piece: kalamu_core::PieceRef::page(5),
        status: PieceStatus::Pending,
        cache_key: None,
        error: None,
        reason: None,
        attempts: 0,
        updated_at: Timestamp::now(),
        alone: false,
    };
    let outcome =
        e.f.engine
            .gather(
                &job,
                source,
                setup,
                state,
                &opened,
                None,
                reserved,
                &mut HashMap::new(),
                &stop,
            )
            .await
            .unwrap_or_else(|e| panic!("{e}"));
    assert!(outcome.failed);
    let failed =
        e.f.store
            .pieces(job.id)
            .unwrap_or_default()
            .into_iter()
            .find(|p| p.index == 4)
            .unwrap_or_else(|| panic!("the page saved"));
    assert_eq!(failed.status, PieceStatus::Failed);
    let reason = failed.reason.unwrap_or_else(|| panic!("an id"));
    assert!(reason.id.starts_with("media."), "{reason:?}");
    assert!(failed.error.is_some_and(|e| !e.contains("media.")));
    assert_eq!(e.batchy.submitted(), 0, "nothing sent");
    assert_eq!(e.f.engine.calls_in_flight(), 0, "its estimate given back");
}

/// A translation of two pages in economy mode, with a glossary of which the first page holds
/// one term.
fn with_glossary(e: &Economy) -> Job {
    let path = e.f.dir.path().join("lettre.txt");
    std::fs::write(
        &path,
        "--- Page 1 ---\n\nLa médersa de Bobo\n\n--- Page 2 ---\n\nRien de cela\n",
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let source = kalamu_media::inspect(&path, None).unwrap_or_else(|e| panic!("{e}"));
    e.f.engine
        .create_job(NewJob {
            name: "Translation".into(),
            task: Task::Translation,
            sources: vec![source],
            setups: vec![SetupRequest {
                question_set: None,
                provider: ProviderId::new("batchy"),
                model: "batchy-model".into(),
                preset_id: None,
                label: None,
                options: kalamu_core::SetupOptions {
                    glossary: Some("medersa = madrasa\nzakat = zakāt".into()),
                    ..Default::default()
                },
                merge: None,
            }],
            settings: JobSettings {
                pace: Pace::Economy,
                languages: kalamu_core::LanguageChoice::Explicit(vec![
                    kalamu_core::LanguageCode::new("en"),
                ]),
                ..JobSettings::default()
            },
            output: OutputSettings {
                formats: vec![ExportFormat::Txt],
                ..Default::default()
            },
        })
        .unwrap_or_else(|e| panic!("{e}"))
}

/// Whether page `n`'s answer is kept with the term its glossary sent.
fn kept_with_terms(e: &Economy, job: &Job, n: usize) -> bool {
    let pieces = e.f.store.pieces(job.id).unwrap_or_default();
    let key = CacheKey(pieces[n].cache_key.clone().unwrap_or_default());
    let result = e.f.store.cached_result(&key).ok().flatten();
    result.is_some_and(|r| {
        r.request
            .iter()
            .any(|s| s.name == "glossary" && s.value == "médersa = madrasa")
    })
}

#[tokio::test]
async fn a_batched_translation_sends_each_page_the_glossary_terms_it_holds() {
    let e = economy();
    let job = with_glossary(&e);
    assert_eq!(e.f.run(job.id).await, JobStatus::Completed);
    assert_eq!(e.batchy.calls.load(Ordering::SeqCst), 0, "all in a batch");
    assert!(
        kept_with_terms(&e, &job, 0) && !kept_with_terms(&e, &job, 1),
        "the terms sent are kept with the page"
    );
    let asked = e.batchy.asked.lock().unwrap_or_else(|p| p.into_inner());
    assert_eq!(asked.len(), 2, "{asked:?}");
    assert!(asked[0].contains("médersa = madrasa"), "{}", asked[0]);
    assert!(!asked[0].contains("zakat"), "{}", asked[0]);
    assert!(!asked[1].contains("madrasa"), "{}", asked[1]);
}

/// A page its batch refused is sent on its own with its glossary's terms: its answer is kept
/// under a key that says it had them, so a later run gives the same one.
#[tokio::test]
async fn a_page_sent_alone_after_its_batch_keeps_its_glossary() {
    let e = economy();
    with_fallback(&e);
    e.batchy.blocks_all.store(true, Ordering::SeqCst);
    let job = with_glossary(&e);
    assert_eq!(e.f.run(job.id).await, JobStatus::Completed);
    let asked = e
        .batchy
        .asked_alone
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    assert_eq!(asked.len(), 2, "{asked:?}");
    assert!(asked[0].contains("médersa = madrasa"), "{}", asked[0]);
    assert!(!asked[1].contains("madrasa"), "{}", asked[1]);
    assert!(kept_with_terms(&e, &job, 0) && !kept_with_terms(&e, &job, 1));
}
