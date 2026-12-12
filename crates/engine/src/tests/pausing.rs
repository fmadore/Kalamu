//! A pause lets the piece in flight finish and keeps it; nothing new starts, and resuming
//! repeats nothing and loses nothing. Pause pressed again, or Cancel, stops the piece at once
//! (#388). The provider here works as an offline model does: one page at a time, looking at the
//! job's signal before it starts a page and at its view of a piece in flight while it reads.

use std::time::Instant;

use super::*;

/// How long a page takes to read: long enough to pause in the middle of one.
const PAGE: Duration = Duration::from_millis(1_500);

/// An offline model's stand-in.
#[derive(Default)]
struct Local {
    /// One page at a time, as an offline model's host gives its turn.
    turn: tokio::sync::Mutex<()>,
    /// The pages started, in order.
    started: Mutex<Vec<u32>>,
    /// The pages read to their end.
    finished: Mutex<Vec<u32>>,
    /// The pages stopped part way.
    stopped: Mutex<Vec<u32>>,
}

fn pages(list: &Mutex<Vec<u32>>) -> Vec<u32> {
    list.lock().unwrap_or_else(|p| p.into_inner()).clone()
}

#[async_trait]
impl Provider for Local {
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
        let kalamu_core::PieceRef::Page { number, .. } = request.input.piece else {
            return Err(ProviderError::Other("not a page".into()));
        };
        let _turn = self.turn.lock().await;
        // A pause that came while waiting for the turn: the page is not started.
        if request.stop.is_stopped() {
            return Err(ProviderError::Interrupted);
        }
        let in_flight = request.stop.in_flight();
        self.started
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .push(number);
        let until = Instant::now() + PAGE;
        while Instant::now() < until {
            if in_flight.is_stopped() {
                self.stopped
                    .lock()
                    .unwrap_or_else(|p| p.into_inner())
                    .push(number);
                return Err(ProviderError::Interrupted);
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        self.finished
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .push(number);
        Ok(ProcessOutput {
            text: format!("Page {number} lue en entier."),
            ..ProcessOutput::default()
        })
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        Ok(Vec::new())
    }
}

/// The engine with the stand-in as its only provider, and a job of three pages on it.
fn bench() -> (Fixture, Arc<Local>, Job) {
    let store = Arc::new(SqliteStore::in_memory().unwrap_or_else(|_| panic!("store")));
    let local = Arc::new(Local::default());
    let dir = tempfile::tempdir().unwrap_or_else(|_| panic!("tempdir"));
    let engine = Engine::new(
        store.clone(),
        vec![local.clone()],
        kalamu_catalog::Catalog::bundled(),
        PromptLibrary::in_memory(),
        Arc::new(Keys),
        EngineConfig {
            concurrency: 2,
            max_attempts: 3,
            base_delay: Duration::from_millis(5),
            app_version: "test".into(),
            listening_cache: dir.path().join("listening"),
            snapshots: dir.path().join("snapshots"),
            ..EngineConfig::default()
        },
    );
    let f = Fixture {
        engine,
        fake: Fake::new(),
        store,
        dir,
    };
    let job = f.new_job(vec![f.pdf("registre.pdf", 3)], &["fake-model"]);
    (f, local, job)
}

/// Starts the job and waits until its first page is being read.
async fn started(
    f: &Fixture,
    local: &Local,
    job: JobId,
) -> tokio::sync::broadcast::Receiver<ProgressEvent> {
    let events = f.engine.subscribe();
    f.engine.start(job).unwrap_or_else(|e| panic!("start: {e}"));
    for _ in 0..500 {
        if !pages(&local.started).is_empty() {
            return events;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("no page was started");
}

/// The status the job ends with, and how long after `from`.
async fn ended(
    events: &mut tokio::sync::broadcast::Receiver<ProgressEvent>,
    job: JobId,
    from: Instant,
) -> (JobStatus, Duration, bool) {
    let mut pausing = false;
    loop {
        match tokio::time::timeout(Duration::from_secs(10), events.recv()).await {
            Ok(Ok(ProgressEvent::JobPausing { job_id })) if job_id == job => pausing = true,
            Ok(Ok(ProgressEvent::JobFinished { job_id, status })) if job_id == job => {
                return (status, from.elapsed(), pausing);
            }
            Ok(Ok(_)) => {}
            other => panic!("no JobFinished event: {other:?}"),
        }
    }
}

#[tokio::test]
async fn a_pause_lets_the_page_in_flight_finish_and_keeps_it_nothing_repeated_on_resume() {
    let (f, local, job) = bench();
    let mut events = started(&f, &local, job.id).await;
    let paused = Instant::now();
    f.engine.pause(job.id);
    // Still running while the page finishes: the interface says it is pausing.
    assert!(f.engine.is_running(job.id));
    let (status, _, pausing) = ended(&mut events, job.id, paused).await;
    assert_eq!(status, JobStatus::Paused);
    assert!(pausing, "the job said it was pausing");
    // Whichever page took the first turn: the pages are handed out together.
    let first = pages(&local.started);
    assert_eq!(first.len(), 1, "nothing started after the pause: {first:?}");
    assert_eq!(
        pages(&local.finished),
        first,
        "the page in flight was read to its end"
    );
    assert!(pages(&local.stopped).is_empty());
    let pieces = f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(count(&pieces, PieceStatus::Done), 1, "and kept: {pieces:?}");
    assert_eq!(count(&pieces, PieceStatus::Pending), 2, "{pieces:?}");
    assert_eq!(count(&pieces, PieceStatus::Failed), 0, "{pieces:?}");

    // Resumed: the two other pages, once each; the first is not read again.
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    let mut read = pages(&local.started);
    assert_eq!(read.len(), 3, "nothing repeated: {read:?}");
    read.sort_unstable();
    assert_eq!(read, vec![1, 2, 3], "nothing lost");
    let text = std::fs::read_to_string(f.dir.path().join("registre.txt")).unwrap_or_default();
    for n in 1..=3 {
        assert!(text.contains(&format!("Page {n} lue en entier.")), "{text}");
    }
}

#[tokio::test]
async fn cancel_stops_the_page_in_flight_at_once() {
    let (f, local, job) = bench();
    let mut events = started(&f, &local, job.id).await;
    let cancelled = Instant::now();
    f.engine.cancel(job.id);
    let (status, took, pausing) = ended(&mut events, job.id, cancelled).await;
    assert_eq!(status, JobStatus::Cancelled);
    assert!(!pausing);
    assert!(
        took < PAGE / 2,
        "stopped at once, not after the page: {took:?}"
    );
    // The page in flight, whichever took the first turn.
    assert_eq!(pages(&local.stopped), pages(&local.started));
    assert!(pages(&local.finished).is_empty());
}

#[tokio::test]
async fn pause_pressed_again_stops_the_page_at_once_and_reads_it_again_on_resume() {
    let (f, local, job) = bench();
    let mut events = started(&f, &local, job.id).await;
    f.engine.pause(job.id);
    let again = Instant::now();
    f.engine.pause(job.id);
    let (status, took, pausing) = ended(&mut events, job.id, again).await;
    assert_eq!(status, JobStatus::Paused);
    assert!(pausing, "the first press said it was pausing");
    assert!(took < PAGE / 2, "stopped at once: {took:?}");
    // The page in flight, whichever took the first turn.
    assert_eq!(pages(&local.stopped), pages(&local.started));
    let pieces = f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(count(&pieces, PieceStatus::Pending), 3, "{pieces:?}");

    // Resumed: the page stopped is read again from its start, and every page once to its end.
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    let mut read = pages(&local.finished);
    read.sort_unstable();
    assert_eq!(read, vec![1, 2, 3]);
}

#[tokio::test]
async fn quitting_stops_the_page_at_once() {
    let (f, local, job) = bench();
    let mut events = started(&f, &local, job.id).await;
    let quit = Instant::now();
    f.engine.stop_now(job.id);
    let (status, took, pausing) = ended(&mut events, job.id, quit).await;
    assert_eq!(status, JobStatus::Paused);
    assert!(!pausing, "stopped, not pausing");
    assert!(took < PAGE / 2, "{took:?}");
    // The page in flight, whichever took the first turn.
    assert_eq!(pages(&local.stopped), pages(&local.started));
}
