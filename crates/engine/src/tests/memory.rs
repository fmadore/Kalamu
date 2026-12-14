//! An offline engine short of memory (#380): the page is sent once more, as a page Retry failed
//! pages read at once on an 8 GB Mac; a second time it fails, saying what to do, and the
//! failure is in the log, as every failed piece's is, so the diagnostics file shows it.

use std::io::Write;
use std::sync::{OnceLock, Weak};

use super::*;

/// Metal's line on the Mac of the test day.
const METAL: &str = "1:09.557.654 E error: Insufficient Memory (00000008:kIOGPUCommandBufferCallbackErrorOutOfMemory)";

fn short() -> ProviderError {
    ProviderError::OutOfMemory(METAL.into())
}

/// What the log is written: shared, so the test reads it after the run.
#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);

impl Log {
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.0.lock().unwrap_or_else(|p| p.into_inner())).into_owned()
    }
}

/// Process-wide sinks for the single global subscriber: a thread-local `set_default` races with
/// `tracing`'s global callsite interest cache when parallel tests emit the same `warn!` with no
/// subscriber installed. Holding `Weak` references lets each test's `Log` unregister itself on
/// drop.
type Sinks = Mutex<Vec<Weak<Mutex<Vec<u8>>>>>;

fn sinks() -> &'static Sinks {
    static SINKS: OnceLock<Sinks> = OnceLock::new();
    SINKS.get_or_init(|| {
        let subscriber = tracing_subscriber::fmt()
            .with_max_level(tracing::Level::WARN)
            .with_ansi(false)
            .with_writer(|| FanOut)
            .finish();
        let _ = tracing::subscriber::set_global_default(subscriber);
        Mutex::new(Vec::new())
    })
}

struct FanOut;

impl Write for FanOut {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let mut list = sinks().lock().unwrap_or_else(|p| p.into_inner());
        list.retain(|weak| {
            let Some(buf) = weak.upgrade() else {
                return false;
            };
            buf.lock()
                .unwrap_or_else(|p| p.into_inner())
                .extend_from_slice(bytes);
            true
        });
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Captures every warn-and-above line written while the returned `Log` lives, as the app keeps it.
fn logged() -> Log {
    let log = Log::default();
    sinks()
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .push(Arc::downgrade(&log.0));
    log
}

#[tokio::test]
async fn a_page_short_of_memory_is_read_again_once() {
    let f = fixture();
    f.fake.fail(2, vec![short()]);
    let job = f.new_job(vec![f.pdf("nebraskan.pdf", 3)], &["fake-model"]);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    assert_eq!(f.fake.calls(), 4, "page 2 twice");
}

#[tokio::test]
async fn a_page_short_of_memory_twice_fails_saying_what_to_do_and_is_logged() {
    let log = logged();
    let f = fixture();
    f.fake.fail(2, vec![short(), short(), short()]);
    let job = f.new_job(vec![f.pdf("nebraskan.pdf", 3)], &["fake-model"]);
    assert_eq!(f.run(job.id).await, JobStatus::CompletedWithErrors);
    assert_eq!(
        f.fake.calls(),
        4,
        "page 2 sent once more, not until attempts run out"
    );

    let pieces = f.store.pieces(job.id).unwrap_or_default();
    let failed: Vec<_> = pieces
        .iter()
        .filter(|p| p.status == PieceStatus::Failed)
        .collect();
    assert_eq!(failed.len(), 1);
    let said = failed[0].error.clone().unwrap_or_default();
    assert!(said.contains("Close other apps"), "{said}");
    assert!(said.contains("Retry failed pages"), "{said}");
    assert!(
        !said.contains("kIOGPU"),
        "the engine's line is for the log: {said}"
    );

    let job_id = job.id.to_string();
    let log = log.text();
    let job_lines: Vec<&str> = log
        .lines()
        .filter(|l| l.contains(&job_id) && l.contains("a piece failed"))
        .collect();
    assert_eq!(
        job_lines.len(),
        1,
        "only the failed piece for this job is logged: {log}"
    );
    let line = job_lines[0];
    assert!(line.contains(" WARN "), "{line}");
    assert!(
        line.contains(&format!("source={}", failed[0].source_id)),
        "{line}"
    );
    assert!(
        line.contains(&format!("piece={}", failed[0].index)),
        "{line}"
    );
    assert!(line.contains("Close other apps"), "{line}");
}
