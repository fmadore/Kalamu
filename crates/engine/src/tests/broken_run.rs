//! A run that panics: the job is not left *running* until the next launch. It ends as
//! interrupted, the interface is told, and Start resumes it.

use super::*;

#[tokio::test]
async fn a_run_that_panics_ends_the_job_and_start_resumes_it() {
    let f = fixture();
    let job = f.new_job(vec![f.pdf("letters.pdf", 2)], &["fake-model"]);
    f.fake.breaks_once.store(true, Ordering::SeqCst);

    // `run` waits for JobFinished: it was sent.
    assert_eq!(f.run(job.id).await, JobStatus::Interrupted);
    assert!(!f.engine.is_running(job.id), "no longer running");
    let stored = f.store.job(job.id).unwrap_or_else(|e| panic!("job: {e}"));
    assert_eq!(stored.status, JobStatus::Interrupted);
    assert_eq!(f.fake.calls(), 0, "nothing was read");

    // Start is not refused as already running, and the job is read.
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    assert_eq!(f.fake.calls(), 2);
    assert!(!f.engine.is_running(job.id));
}
