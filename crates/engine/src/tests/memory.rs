//! An offline engine short of memory (#380): the page is sent once more, as a page Retry failed
//! pages read at once on an 8 GB Mac; a second time it fails, saying what to do, and the
//! failure is in the log, as every failed piece's is, so the diagnostics file shows it.

use std::io::Write;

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

impl Write for Log {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// The log written while the test's thread runs, at warn and above, as the app keeps it.
fn logged() -> (Log, tracing::subscriber::DefaultGuard) {
    let log = Log::default();
    let writer = log.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::WARN)
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .finish();
    (log, tracing::subscriber::set_default(subscriber))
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
    let (log, _guard) = logged();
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

    let log = log.text();
    let line = log
        .lines()
        .find(|l| l.contains("a piece failed"))
        .unwrap_or_else(|| panic!("the failure is logged: {log}"));
    assert!(line.contains(" WARN "), "{line}");
    assert!(line.contains(&job.id.to_string()), "{line}");
    assert!(
        line.contains(&format!("source={}", failed[0].source_id)),
        "{line}"
    );
    assert!(
        line.contains(&format!("piece={}", failed[0].index)),
        "{line}"
    );
    assert!(line.contains("Close other apps"), "{line}");
    // Only failures: the pages read are not logged as failed.
    assert_eq!(log.matches("a piece failed").count(), 1, "{log}");
}
