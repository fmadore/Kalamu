//! An offline model not downloaded (#379): the job is paused before anything is read, saying
//! which model it waits for, rather than stopped as *Interrupted* with the reason only in the
//! log; Start goes on once the model is there. A job stopped another way says the same while
//! its model is missing.

use kalamu_core::{JobHold, JobSummary};

use super::*;

fn listed(f: &Fixture, id: JobId) -> JobSummary {
    f.engine
        .jobs()
        .unwrap_or_default()
        .into_iter()
        .find(|j| j.id == id)
        .unwrap_or_else(|| panic!("listed"))
}

fn waiting_for(model: &str) -> Option<JobHold> {
    Some(JobHold::NotDownloaded {
        provider: ProviderId::new("fake"),
        model: model.into(),
    })
}

#[tokio::test]
async fn a_model_not_downloaded_pauses_the_job_saying_which() {
    let f = fixture();
    let job = f.new_job(vec![f.pdf("letters.pdf", 2)], &["fake-model"]);
    f.fake.not_downloaded.store(true, Ordering::SeqCst);

    assert_eq!(
        f.run(job.id).await,
        JobStatus::Paused,
        "paused, not interrupted"
    );
    assert_eq!(f.fake.calls(), 0, "nothing read");
    let summary = listed(&f, job.id);
    assert_eq!(summary.status, JobStatus::Paused);
    assert_eq!(
        summary.hold,
        waiting_for("fake-model"),
        "the job names the model"
    );
    let pieces = f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(count(&pieces, PieceStatus::Failed), 0, "nothing failed");

    // Downloaded: Start reads every page, and the job no longer waits.
    f.fake.not_downloaded.store(false, Ordering::SeqCst);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    assert_eq!(f.fake.calls(), 2);
    assert!(listed(&f, job.id).hold.is_none(), "no longer held");
}

#[tokio::test]
async fn a_stopped_job_whose_model_is_gone_says_so() {
    let f = fixture();
    let job = f.new_job(vec![f.pdf("letters.pdf", 1)], &["fake-model"]);
    // Stopped by a close, as a job of an earlier version whose model was missing was left.
    f.store
        .set_job_status(job.id, JobStatus::Interrupted)
        .unwrap_or_else(|e| panic!("status: {e}"));
    assert!(listed(&f, job.id).hold.is_none(), "its model is there");

    f.fake.not_downloaded.store(true, Ordering::SeqCst);
    assert_eq!(listed(&f, job.id).hold, waiting_for("fake-model"));

    // A job not stopped is not said to wait.
    f.store
        .set_job_status(job.id, JobStatus::Completed)
        .unwrap_or_else(|e| panic!("status: {e}"));
    assert!(listed(&f, job.id).hold.is_none());
}

#[tokio::test]
async fn a_job_wholly_read_needs_no_model_to_start_again() {
    let f = fixture();
    let job = f.new_job(vec![f.pdf("letters.pdf", 2)], &["fake-model"]);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    assert_eq!(f.fake.calls(), 2);

    // Its model since removed: every answer is held, so nothing is asked of it (#497).
    f.fake.not_downloaded.store(true, Ordering::SeqCst);
    assert_eq!(
        f.engine
            .providers_ahead(job.id)
            .unwrap_or_else(|e| panic!("{e}")),
        Vec::<ProviderId>::new(),
        "nothing would be sent"
    );
    assert_eq!(f.run(job.id).await, JobStatus::Completed, "not paused");
    assert_eq!(f.fake.calls(), 2, "nothing read again");

    // A page to read again does need it: the job waits for the model.
    let mut pieces = f.store.pieces(job.id).unwrap_or_else(|e| panic!("{e}"));
    pieces[1].status = PieceStatus::Failed;
    pieces[1].cache_key = None;
    f.store
        .upsert_pieces(&pieces)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.run(job.id).await, JobStatus::Paused);
    assert_eq!(listed(&f, job.id).hold, waiting_for("fake-model"));
}

/// Listing the jobs asks a provider once for a model, however many stopped jobs read with it,
/// and each of them still says what it waits for; a job in other languages is asked about on
/// its own, as the answer may differ (Tesseract's language data).
#[tokio::test]
async fn a_listing_asks_each_model_once_for_all_its_stopped_jobs() {
    let f = fixture();
    let mut stopped = Vec::new();
    for name in ["a.pdf", "b.pdf", "c.pdf"] {
        let job = f.new_job(vec![f.pdf(name, 1)], &["fake-model"]);
        f.store
            .set_job_status(job.id, JobStatus::Interrupted)
            .unwrap_or_else(|e| panic!("status: {e}"));
        stopped.push(job.id);
    }
    let other = f.new_job(vec![f.pdf("d.pdf", 1)], &["other-model"]);
    f.store
        .set_job_status(other.id, JobStatus::Paused)
        .unwrap_or_else(|e| panic!("status: {e}"));
    f.fake.not_downloaded.store(true, Ordering::SeqCst);

    let before = f.fake.asked_ready.load(Ordering::SeqCst);
    let jobs = f.engine.jobs().unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        f.fake.asked_ready.load(Ordering::SeqCst) - before,
        2,
        "once for each model"
    );
    for id in stopped {
        let hold = jobs
            .iter()
            .find(|j| j.id == id)
            .and_then(|j| j.hold.clone());
        assert_eq!(hold, waiting_for("fake-model"));
    }
    let hold = jobs
        .iter()
        .find(|j| j.id == other.id)
        .and_then(|j| j.hold.clone());
    assert_eq!(hold, waiting_for("other-model"));
}
