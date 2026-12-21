//! A provider's limits and a lost connection, handled for the whole job (#284): a burst of
//! refusals for the rate is waited out by every call and ends with every page read; a
//! connection cut mid-job pauses it, loses nothing, and the job resumes on its own once a
//! request passes again. Time is paused, so the waits take none.

use std::sync::atomic::AtomicBool;

use super::*;
use kalamu_core::JobHold;
use tokio::time::Instant;

/// A provider whose calls are refused for the rate a number of times first, or that loses its
/// connection after a number of answers; it records when each call came.
struct Moody {
    /// Calls still to refuse for the rate, and the wait each states.
    refuse: Mutex<(usize, Option<Duration>)>,
    /// Answers given before the connection is cut (`usize::MAX`: never).
    cut_after: AtomicUsize,
    /// The connection is down.
    offline: AtomicBool,
    /// Answers given, each a call paid for.
    answers: AtomicUsize,
    /// When each call came, and whether it was refused for the rate.
    calls: Mutex<Vec<(Instant, bool)>>,
}

impl Moody {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            refuse: Mutex::new((0, None)),
            cut_after: AtomicUsize::new(usize::MAX),
            offline: AtomicBool::new(false),
            answers: AtomicUsize::new(0),
            calls: Mutex::new(Vec::new()),
        })
    }

    fn lost() -> ProviderError {
        ProviderError::Unreachable("could not connect to the provider".into())
    }
}

#[async_trait]
impl Provider for Moody {
    fn id(&self) -> ProviderId {
        ProviderId::new("fake")
    }

    fn accepted_inputs(&self, _task: Task) -> &'static [&'static str] {
        &["application/pdf"]
    }

    async fn process(
        &self,
        _key: &ApiKey,
        request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        if self.offline.load(Ordering::SeqCst) {
            return Err(Self::lost());
        }
        let refused = {
            let mut refuse = self.refuse.lock().unwrap_or_else(|p| p.into_inner());
            let wait = refuse.1;
            let refused = refuse.0 > 0;
            if refused {
                refuse.0 -= 1;
            }
            refused.then_some(wait)
        };
        self.calls
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .push((Instant::now(), refused.is_some()));
        if let Some(retry_after) = refused {
            return Err(ProviderError::RateLimited {
                retry_after,
                message: "Too many requests".into(),
            });
        }
        // A model takes a moment to answer.
        tokio::time::sleep(Duration::from_millis(200)).await;
        let given = self.answers.fetch_add(1, Ordering::SeqCst) + 1;
        if given >= self.cut_after.load(Ordering::SeqCst) {
            self.offline.store(true, Ordering::SeqCst);
        }
        Ok(ProcessOutput {
            text: format!("{:?}", request.input.piece),
            ..ProcessOutput::default()
        })
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        if self.offline.load(Ordering::SeqCst) {
            return Err(Self::lost());
        }
        Ok(vec!["fake-model".into()])
    }
}

fn moody() -> (Fixture, Arc<Moody>) {
    let store = Arc::new(SqliteStore::in_memory().unwrap_or_else(|_| panic!("store")));
    let dir = tempfile::tempdir().unwrap_or_else(|_| panic!("tempdir"));
    let moody = Moody::new();
    let engine = test_engine(
        store.clone(),
        vec![moody.clone()],
        kalamu_catalog::Catalog::bundled(),
        EngineConfig {
            concurrency: 3,
            max_attempts: 3,
            // As in the app, so the waits are the app's; time is paused.
            base_delay: Duration::from_secs(5),
            app_version: "test".into(),
            listening_cache: dir.path().join("listening"),
            snapshots: dir.path().join("snapshots"),
            ..EngineConfig::default()
        },
    );
    let fixture = Fixture {
        engine,
        fake: Fake::new(),
        store,
        dir,
    };
    (fixture, moody)
}

/// A PDF whose pages all differ, so none comes from the cache.
fn pages(f: &Fixture, name: &str, count: usize) -> SourceFile {
    let path = f.dir.path().join(name);
    let sizes: Vec<(f32, f32)> = (0..count).map(|p| (500.0 + p as f32, 842.0)).collect();
    std::fs::write(&path, kalamu_media::sample_pdf(&sizes, false))
        .unwrap_or_else(|_| panic!("write pdf"));
    kalamu_media::inspect(&path, None).unwrap_or_else(|_| panic!("inspect"))
}

/// Waits for the job's next `JobFinished`, however long in paused time.
async fn finished(events: &mut broadcast::Receiver<ProgressEvent>, id: JobId) -> JobStatus {
    loop {
        match tokio::time::timeout(Duration::from_secs(3600), events.recv()).await {
            Ok(Ok(ProgressEvent::JobFinished { job_id, status })) if job_id == id => {
                return status;
            }
            Ok(Ok(_)) => {}
            other => panic!("no JobFinished event: {other:?}"),
        }
    }
}

/// Starts the job and waits for it to end, however long in paused time.
async fn run(f: &Fixture, id: JobId) -> JobStatus {
    let mut events = f.engine.subscribe();
    f.engine.start(id).unwrap_or_else(|e| panic!("start: {e}"));
    finished(&mut events, id).await
}

#[tokio::test(start_paused = true)]
async fn a_burst_of_refusals_for_the_rate_ends_with_every_page_read() {
    let (f, moody) = moody();
    // Ten refusals in a row, more than any page's attempts, none stating a wait.
    *moody.refuse.lock().unwrap_or_else(|p| p.into_inner()) = (10, None);
    let job = f.new_job(vec![pages(&f, "letters.pdf", 6)], &["fake-model"]);
    assert_eq!(run(&f, job.id).await, JobStatus::Completed);
    let pieces = f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(count(&pieces, PieceStatus::Done), 6, "every page read");
    assert_eq!(
        moody.answers.load(Ordering::SeqCst),
        6,
        "each paid for once"
    );
}

#[tokio::test(start_paused = true)]
async fn a_stated_wait_is_honoured_by_every_call_to_the_provider() {
    let (f, moody) = moody();
    *moody.refuse.lock().unwrap_or_else(|p| p.into_inner()) = (2, Some(Duration::from_secs(20)));
    let job = f.new_job(vec![pages(&f, "letters.pdf", 5)], &["fake-model"]);
    assert_eq!(run(&f, job.id).await, JobStatus::Completed);
    let calls = moody
        .calls
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    let first_refusal = calls
        .iter()
        .find(|(_, refused)| *refused)
        .map(|(at, _)| *at)
        .unwrap_or_else(|| panic!("no refusal"));
    // The calls already sent at the same time aside, none went before the wait was over.
    for (at, _) in &calls {
        let after = at.saturating_duration_since(first_refusal);
        assert!(
            after < Duration::from_secs(1) || after >= Duration::from_secs(20),
            "a call {after:?} after the refusal, inside the stated wait"
        );
    }
    let pieces = f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(count(&pieces, PieceStatus::Done), 5);
}

#[tokio::test(start_paused = true)]
async fn a_connection_cut_mid_job_pauses_it_and_loses_nothing() {
    let (f, moody) = moody();
    moody.cut_after.store(3, Ordering::SeqCst);
    let job = f.new_job(vec![pages(&f, "register.pdf", 8)], &["fake-model"]);
    let mut events = f.engine.subscribe();
    f.engine
        .start(job.id)
        .unwrap_or_else(|e| panic!("start: {e}"));
    assert_eq!(finished(&mut events, job.id).await, JobStatus::Paused);

    // Paused by Kalamu, saying why; nothing failed, the rest waits.
    let summary = f
        .engine
        .jobs()
        .unwrap_or_default()
        .into_iter()
        .find(|j| j.id == job.id)
        .unwrap_or_else(|| panic!("listed"));
    assert_eq!(
        summary.hold,
        Some(JobHold::Unreachable {
            provider: ProviderId::new("fake")
        })
    );
    let pieces = f.store.pieces(job.id).unwrap_or_default();
    let done = count(&pieces, PieceStatus::Done);
    assert!(
        done >= 3,
        "the pages answered before the cut are kept: {done}"
    );
    assert_eq!(count(&pieces, PieceStatus::Failed), 0, "nothing failed");
    assert_eq!(count(&pieces, PieceStatus::Pending), 8 - done);
    assert!(
        pieces
            .iter()
            .all(|p| p.status != PieceStatus::Pending || p.attempts <= 3),
        "a connection not made spends no attempts"
    );

    // Still offline a while: the job keeps waiting.
    tokio::time::sleep(Duration::from_secs(60)).await;
    assert!(!f.engine.is_running(job.id));

    // The connection is back: the job resumes on its own and reads the rest, once each.
    moody.offline.store(false, Ordering::SeqCst);
    moody.cut_after.store(usize::MAX, Ordering::SeqCst);
    assert_eq!(finished(&mut events, job.id).await, JobStatus::Completed);
    let pieces = f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(count(&pieces, PieceStatus::Done), 8);
    assert_eq!(
        moody.answers.load(Ordering::SeqCst),
        8,
        "nothing paid twice"
    );
    let summary = f.engine.jobs().unwrap_or_default();
    assert!(summary.iter().all(|j| j.hold.is_none()), "no longer held");
}

#[tokio::test(start_paused = true)]
async fn a_job_paused_for_the_connection_stays_paused_when_the_researcher_pauses_it() {
    let (f, moody) = moody();
    moody.cut_after.store(1, Ordering::SeqCst);
    let job = f.new_job(vec![pages(&f, "register.pdf", 4)], &["fake-model"]);
    let mut events = f.engine.subscribe();
    f.engine
        .start(job.id)
        .unwrap_or_else(|e| panic!("start: {e}"));
    assert_eq!(finished(&mut events, job.id).await, JobStatus::Paused);
    // The researcher's word: keep it paused.
    f.engine.pause(job.id);
    moody.offline.store(false, Ordering::SeqCst);
    moody.cut_after.store(usize::MAX, Ordering::SeqCst);
    tokio::time::sleep(Duration::from_secs(600)).await;
    assert!(
        !f.engine.is_running(job.id),
        "not resumed behind their back"
    );
    assert!(f.engine.jobs().unwrap_or_default()[0].hold.is_none());
    // And Start resumes it, as any paused job.
    assert_eq!(run(&f, job.id).await, JobStatus::Completed);
}

#[tokio::test(start_paused = true)]
async fn a_job_paused_for_the_connection_stays_paused_with_a_hold_when_consent_was_withdrawn() {
    struct ToggleConsent(AtomicBool);
    impl kalamu_core::Consents for ToggleConsent {
        fn agreed(&self, _provider: &ProviderId) -> bool {
            self.0.load(Ordering::SeqCst)
        }
    }

    let store = Arc::new(SqliteStore::in_memory().unwrap_or_else(|_| panic!("store")));
    let dir = tempfile::tempdir().unwrap_or_else(|_| panic!("tempdir"));
    let moody = Moody::new();
    moody.cut_after.store(2, Ordering::SeqCst);
    let engine = Engine::new(
        store.clone(),
        vec![moody.clone()],
        kalamu_catalog::Catalog::bundled(),
        PromptLibrary::in_memory(),
        Arc::new(Keys),
        EngineConfig {
            concurrency: 3,
            max_attempts: 3,
            base_delay: Duration::from_secs(5),
            app_version: "test".into(),
            listening_cache: dir.path().join("listening"),
            snapshots: dir.path().join("snapshots"),
            ..EngineConfig::default()
        },
    );
    let consent = Arc::new(ToggleConsent(AtomicBool::new(true)));
    engine.set_consents(consent.clone());
    let f = Fixture {
        engine,
        fake: Fake::new(),
        store,
        dir,
    };

    let job = f.new_job(vec![pages(&f, "register.pdf", 6)], &["fake-model"]);
    let mut events = f.engine.subscribe();
    f.engine
        .start(job.id)
        .unwrap_or_else(|e| panic!("start: {e}"));
    assert_eq!(finished(&mut events, job.id).await, JobStatus::Paused);
    assert_eq!(
        f.engine
            .job_summary(job.id)
            .unwrap_or_else(|e| panic!("{e}"))
            .hold,
        Some(JobHold::Unreachable {
            provider: ProviderId::new("fake"),
        })
    );
    let before = moody.answers.load(Ordering::SeqCst);

    // Withdraw consent while offline, then restore the connection.
    consent.0.store(false, Ordering::SeqCst);
    moody.offline.store(false, Ordering::SeqCst);
    moody.cut_after.store(usize::MAX, Ordering::SeqCst);

    // The watch wakes up, sees the connection is back, is refused by consent, records
    // `NoConsent`, and emits `JobHoldChanged` so the interface refreshes the banner.
    loop {
        match tokio::time::timeout(Duration::from_secs(600), events.recv()).await {
            Ok(Ok(ProgressEvent::JobHoldChanged { job_id })) if job_id == job.id => break,
            Ok(Ok(_)) => continue,
            other => panic!("expected JobHoldChanged: {other:?}"),
        }
    }
    assert!(
        !f.engine.is_running(job.id),
        "must not resume without consent"
    );
    assert_eq!(moody.answers.load(Ordering::SeqCst), before, "nothing sent");
    let hold = f
        .engine
        .job_summary(job.id)
        .unwrap_or_else(|e| panic!("{e}"))
        .hold;
    assert_eq!(
        hold,
        Some(JobHold::NoConsent {
            provider: ProviderId::new("fake"),
        })
    );
    assert!(!hold.as_ref().is_some_and(JobHold::resumes_itself));

    // Re-consent and resume: the hold clears and the remaining pages finish without re-reading.
    consent.0.store(true, Ordering::SeqCst);
    f.engine
        .start(job.id)
        .unwrap_or_else(|e| panic!("resume: {e}"));
    assert_eq!(finished(&mut events, job.id).await, JobStatus::Completed);
    assert_eq!(
        moody.answers.load(Ordering::SeqCst),
        6,
        "nothing paid twice"
    );
    assert!(
        f.engine
            .job_summary(job.id)
            .unwrap_or_else(|e| panic!("{e}"))
            .hold
            .is_none()
    );
}
