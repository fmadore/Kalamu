//! A table of contents that came in a project file ([`crate::brought`]): the step that combined
//! its pages came with them, for its job and one that compares it; a step made here from pages a
//! file brought answers no other job.

use super::*;
use crate::CompareRequest;

impl Two {
    /// Another computer, with `job`'s work opened there: the job as it is there.
    fn elsewhere(&self, job: &Job) -> (Two, Job) {
        let there = two();
        let from = (&self.store, self.dir.path());
        let mut opened = opened_elsewhere(from, &[job], (&there.store, there.dir.path()));
        (there, opened.remove(0))
    }

    fn contents(&self, source: SourceFile) -> Job {
        self.job(
            Task::Contents,
            vec![source],
            "contents.periodical",
            Some("tiny"),
        )
    }

    /// The calls made to read pages, and to combine them.
    fn asked(&self) -> (usize, usize) {
        (self.reader.calls(), self.small.calls())
    }
}

#[tokio::test]
async fn a_step_that_came_with_its_pages_is_not_asked_again() {
    let t = two();
    let job = t.contents(issue(&t));
    assert_eq!(t.run(job.id).await, JobStatus::Completed);

    // Opened, saved and opened again on a third computer, and started there.
    let (u, there) = t.elsewhere(&job);
    let (v, there) = u.elsewhere(&there);
    assert_eq!(v.run(there.id).await, JobStatus::Completed);
    assert_eq!(v.asked(), (0, 0));

    // Compared with another model, which alone is asked: three pages, then to combine them.
    let compared = v
        .engine
        .compare_job(CompareRequest {
            job: there.id,
            provider: ProviderId::new("reader"),
            model: "bigger".into(),
            preset_id: None,
            options: None,
            sources: None,
            name: "Two models".into(),
        })
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(v.run(compared.id).await, JobStatus::Completed);
    assert_eq!(v.asked(), (4, 0));
    let taken: Vec<PieceStatus> = v
        .store
        .pieces(compared.id)
        .unwrap_or_default()
        .into_iter()
        .filter(|p| p.setup_id == compared.setups[0].id)
        .map(|p| p.status)
        .collect();
    assert_eq!(taken, [PieceStatus::Cached; 4]);

    // A new job asks for every page, and to combine them.
    let new = v.contents(there.sources[0].clone());
    assert_eq!(v.run(new.id).await, JobStatus::Completed);
    assert_eq!(v.asked(), (7, 1));
}

#[tokio::test]
async fn a_step_made_here_from_pages_a_file_brought_answers_no_other_job() {
    let t = two();
    let failing = |two: &Two, pages: Vec<u32>| {
        *two.reader.failing.lock().unwrap_or_else(|p| p.into_inner()) = pages;
    };
    failing(&t, vec![3]);
    let job = t.contents(issue(&t));
    assert_eq!(t.run(job.id).await, JobStatus::CompletedWithErrors);
    assert_eq!(t.asked(), (3, 0), "not combined while a page is missing");

    let (u, there) = t.elsewhere(&job);
    let mut events = u.engine.subscribe();
    u.engine
        .retry_failed(there.id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(finished(&mut events, there.id).await, JobStatus::Completed);
    assert_eq!(u.asked(), (1, 1), "the page missing, then the step");
    // Started again, nothing more is asked.
    assert_eq!(u.run(there.id).await, JobStatus::Completed);
    assert_eq!(u.asked(), (1, 1));

    // A new job asks for the two pages the file brought, and to combine the three.
    let new = u.contents(there.sources[0].clone());
    assert_eq!(u.run(new.id).await, JobStatus::Completed);
    assert_eq!(u.asked(), (3, 2));
}
