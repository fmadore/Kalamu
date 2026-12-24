//! A batch on its way to its provider: the network lost, an upload cut short, or its job
//! cancelled or deleted before the provider's answer is back. No page fails for a network that
//! dropped, none is paid for twice, and no batch stays with the provider that nobody will read.

use kalamu_core::JobHold;

use super::cleanup::{one_batch, uploaded_batch, uploads};
use super::*;

/// The next request of `which` held once the provider has it.
fn held(which: &Mutex<Option<Arc<Slow>>>) -> Arc<Slow> {
    let slow = Arc::new(Slow::default());
    *which.lock().unwrap_or_else(|p| p.into_inner()) = Some(slow.clone());
    slow
}

async fn reached(slow: &Slow) {
    tokio::time::timeout(Duration::from_secs(10), slow.reached.notified())
        .await
        .unwrap_or_else(|_| panic!("the request never reached the provider"));
}

fn hold_of(e: &Economy, job: &Job) -> Option<JobHold> {
    e.f.engine
        .jobs()
        .unwrap_or_default()
        .into_iter()
        .find(|j| j.id == job.id)
        .and_then(|j| j.hold)
}

/// The network drops while batches are sent: the job pauses, none of its pages fails, and it goes
/// on by itself once the provider answers again, each page sent once.
#[tokio::test]
async fn a_connection_lost_pauses_the_job_until_it_is_back() {
    let e = economy();
    e.batchy.offline.store(true, Ordering::SeqCst);
    let job = e.job(8, Pace::Economy);
    let events = e.f.engine.subscribe();
    e.f.engine.start(job.id).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(e.finish(job.id, events).await, JobStatus::Paused);
    assert!(
        matches!(hold_of(&e, &job), Some(JobHold::Unreachable { .. })),
        "{:?}",
        hold_of(&e, &job)
    );
    let pieces = e.f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(count(&pieces, PieceStatus::Pending), 8, "{pieces:?}");
    assert_eq!(e.batchy.submitted(), 0);

    let events = e.f.engine.subscribe();
    e.batchy.offline.store(false, Ordering::SeqCst);
    assert_eq!(e.finish(job.id, events).await, JobStatus::Completed);
    assert_eq!(e.batchy.pages_sent(), (1..=8).collect::<Vec<_>>());
    let pieces = e.f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(count(&pieces, PieceStatus::Done), 8);
}

/// A connection that fails once or twice is only tried again.
#[tokio::test]
async fn a_hiccup_of_the_network_is_tried_again() {
    let e = one_batch();
    let lost = || ProviderError::Unreachable("no network".into());
    *e.batchy
        .submit_errors
        .lock()
        .unwrap_or_else(|p| p.into_inner()) = vec![lost(), lost()];
    let job = e.job(2, Pace::Economy);
    assert_eq!(e.f.run(job.id).await, JobStatus::Completed);
    assert_eq!(e.batchy.pages_sent(), vec![1, 2]);
}

/// An upload cut short is made again, no batch having been made from it; a request for the batch
/// itself that got no answer may have made one, and is not sent again.
#[tokio::test]
async fn an_upload_cut_short_is_made_again_and_a_batch_asked_for_is_not() {
    let cut = || ProviderError::Transient("the connection was reset".into());
    let e = uploaded_batch();
    *e.batchy
        .upload_errors
        .lock()
        .unwrap_or_else(|p| p.into_inner()) = vec![cut(), cut()];
    let job = e.job(2, Pace::Economy);
    assert_eq!(e.f.run(job.id).await, JobStatus::Completed);
    assert_eq!(uploads(&e), ["upload-0"]);
    assert_eq!(e.batchy.pages_sent(), vec![1, 2]);

    let e = uploaded_batch();
    *e.batchy
        .submit_errors
        .lock()
        .unwrap_or_else(|p| p.into_inner()) = vec![cut()];
    let job = e.job(2, Pace::Economy);
    assert_eq!(e.f.run(job.id).await, JobStatus::CompletedWithErrors);
    assert_eq!(e.batchy.tries.load(Ordering::SeqCst), 1);
    let pieces = e.f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(count(&pieces, PieceStatus::Failed), 2);
}

/// A job deleted while its file is on its way: no batch is made from the file, which is deleted.
#[tokio::test]
async fn a_job_deleted_while_its_file_uploads_makes_no_batch() {
    let e = uploaded_batch();
    let upload = held(&e.batchy.slow_upload);
    let job = e.job(2, Pace::Economy);
    let events = e.f.engine.subscribe();
    e.f.engine.start(job.id).unwrap_or_else(|e| panic!("{e}"));
    reached(&upload).await;
    e.f.engine
        .delete_jobs_and_batches(&[job.id])
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    upload.go.notify_one();
    e.finish(job.id, events).await;
    assert_eq!(e.batchy.submitted(), 0, "nothing to bill");
    assert_eq!(e.batchy.deleted(), ["upload-0"]);
    assert!(e.f.store.batch_leftovers().unwrap_or_default().is_empty());
}

/// A job cancelled while its file is on its way: the same, and its pages are left to do.
#[tokio::test]
async fn a_job_cancelled_while_its_file_uploads_makes_no_batch() {
    let e = uploaded_batch();
    let upload = held(&e.batchy.slow_upload);
    let job = e.job(2, Pace::Economy);
    let events = e.f.engine.subscribe();
    e.f.engine.start(job.id).unwrap_or_else(|e| panic!("{e}"));
    reached(&upload).await;
    e.f.engine.cancel(job.id);
    upload.go.notify_one();
    assert_eq!(e.finish(job.id, events).await, JobStatus::Cancelled);
    assert_eq!(e.batchy.submitted(), 0);
    assert_eq!(e.batchy.deleted(), ["upload-0"]);
    let pieces = e.f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(count(&pieces, PieceStatus::Pending), 2);
}

/// A job deleted once the provider has made its batch, before Kalamu is told: the batch is stopped
/// at the provider as soon as Kalamu knows of it, and what it left deleted. Left alone, it was
/// billed, and nothing in Kalamu said it existed.
#[tokio::test]
async fn a_job_deleted_while_its_batch_is_made_has_it_stopped_at_the_provider() {
    let e = one_batch();
    e.batchy.working_polls.store(usize::MAX, Ordering::SeqCst);
    let made = held(&e.batchy.slow_submission);
    let job = e.job(2, Pace::Economy);
    let events = e.f.engine.subscribe();
    e.f.engine.start(job.id).unwrap_or_else(|e| panic!("{e}"));
    reached(&made).await;
    e.f.engine
        .delete_jobs_and_batches(&[job.id])
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(e.batchy.cancelled().is_empty(), "not known of yet");
    made.go.notify_one();
    e.finish(job.id, events).await;
    assert_eq!(e.batchy.cancelled(), ["remote-0"]);
    assert_eq!(e.batchy.deleted(), ["remote-0-in", "remote-0-out"]);
    assert!(e.f.store.batch_leftovers().unwrap_or_default().is_empty());
    assert_eq!(e.batchy.polls.load(Ordering::SeqCst), 0);
}

/// A job deleted with a batch out that nobody stopped (the provider could not be reached, or the
/// batch was made just before): its record outlives it, and the batch is stopped at the next
/// launch the provider answers.
#[tokio::test]
async fn a_batch_that_outlives_its_job_is_stopped_at_the_next_launch() {
    let e = one_batch();
    e.batchy.working_polls.store(usize::MAX, Ordering::SeqCst);
    let job = e.job(2, Pace::Economy);
    let events = e.start_until_waiting(job.id, 1).await;
    e.f.engine.stop_now(job.id);
    assert_eq!(e.finish(job.id, events).await, JobStatus::Paused);
    *e.batchy
        .cancel_error
        .lock()
        .unwrap_or_else(|p| p.into_inner()) = Some(ProviderError::Unreachable("no network".into()));
    e.f.engine
        .delete_job(job.id)
        .unwrap_or_else(|e| panic!("{e}"));
    let launch = || async {
        e.f.engine
            .clean_up_batches()
            .await
            .unwrap_or_else(|e| panic!("{e}"));
    };
    launch().await;
    let left = e.f.store.batch_leftovers().unwrap_or_default();
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].phase, BatchPhase::Waiting, "asked again later");

    *e.batchy
        .cancel_error
        .lock()
        .unwrap_or_else(|p| p.into_inner()) = None;
    launch().await;
    assert_eq!(e.batchy.cancelled(), ["remote-0"]);
    assert_eq!(e.batchy.deleted(), ["remote-0-in", "remote-0-out"]);
    assert!(e.f.store.batch_leftovers().unwrap_or_default().is_empty());
}

/// Its batch refused to stop because it had ended: what it left is deleted all the same.
#[tokio::test]
async fn a_batch_that_ended_before_it_could_be_stopped_is_cleaned_up() {
    let e = one_batch();
    e.batchy.working_polls.store(usize::MAX, Ordering::SeqCst);
    let job = e.job(2, Pace::Economy);
    let events = e.start_until_waiting(job.id, 1).await;
    e.f.engine.stop_now(job.id);
    assert_eq!(e.finish(job.id, events).await, JobStatus::Paused);
    *e.batchy
        .cancel_error
        .lock()
        .unwrap_or_else(|p| p.into_inner()) =
        Some(ProviderError::InvalidRequest("already completed".into()));
    e.f.engine
        .delete_jobs_and_batches(&[job.id])
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    e.f.engine
        .clean_up_batches()
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(e.batchy.deleted(), ["remote-0-in", "remote-0-out"]);
    assert!(e.f.store.batch_leftovers().unwrap_or_default().is_empty());
}
