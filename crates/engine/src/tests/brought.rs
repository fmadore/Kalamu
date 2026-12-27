//! Work that came in a project file, on the computer that opened it ([`crate::brought`]): its
//! answers serve the jobs that came with them and those made from them, never paid twice; any
//! other job asks its own model, whatever the file says that model answered.

use kalamu_core::brought::is_brought;

use super::compare_with::asked;
use super::workflow::{extract_then_analyse, job_of};
use super::*;

/// What the file says every page reads, which no model of these tests answers here.
const SAID: &str = "What the file says";

impl Fixture {
    /// Has every page read from now on read `says` ([`SAID`] before a file is saved).
    fn says(&self, says: Option<&'static str>) {
        *self.fake.says.lock().unwrap_or_else(|p| p.into_inner()) = says;
    }

    /// Another computer, with the work of `jobs` opened there: the jobs as they are there.
    fn elsewhere(&self, jobs: &[&Job]) -> (Fixture, Vec<Job>) {
        let there = fixture();
        there.priced();
        let from = (&self.store, self.dir.path());
        let opened = opened_elsewhere(from, jobs, (&there.store, there.dir.path()));
        (there, opened)
    }

    /// What `job`'s only document reads under its set-up `setup`, page after page, and whether
    /// each page's answer came in a project file.
    fn pages_of(&self, job: &Job, setup: usize) -> Vec<(String, bool)> {
        let setup = job.setups[setup].id;
        let keys: HashMap<u32, String> = self
            .store
            .pieces(job.id)
            .unwrap_or_default()
            .into_iter()
            .filter(|p| p.setup_id == setup)
            .filter_map(|p| p.cache_key.map(|key| (p.index, key)))
            .collect();
        self.engine
            .source_pieces(job.id, job.sources[0].id)
            .unwrap_or_else(|e| panic!("{e}"))
            .into_iter()
            .filter(|p| p.setup_id == setup)
            .map(|p| {
                let brought = keys.get(&p.index).is_some_and(|key| is_brought(key));
                (p.ai_text.unwrap_or_default(), brought)
            })
            .collect()
    }
}

/// `n` pages that say what the file says.
fn said(n: usize) -> Vec<(String, bool)> {
    vec![(SAID.to_string(), true); n]
}

/// Pages `numbers` as `model` reads them here.
fn read_here(model: &str, numbers: std::ops::RangeInclusive<u32>) -> Vec<(String, bool)> {
    numbers
        .map(|n| (format!("{model} page {n}"), false))
        .collect()
}

#[tokio::test]
async fn a_new_job_asks_its_model_whatever_the_file_says_it_answered() {
    let f = fixture();
    f.says(Some(SAID));
    let job = f.new_job(vec![f.pdf("lettre.pdf", 3)], &["fake-model"]);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);

    let (g, there) = f.elsewhere(&[&job]);
    let theirs = &there[0];
    assert_eq!(g.pages_of(theirs, 0), said(3), "shown as the file has it");

    // The same document, the same model and the same prompt: every page is asked here.
    let new = g.new_job(theirs.sources.clone(), &["fake-model"]);
    assert_eq!(g.run(new.id).await, JobStatus::Completed);
    assert_eq!(g.fake.calls(), 3);
    assert_eq!(g.pages_of(&new, 0), read_here("fake-model", 1..=3));
    // And what the file brought is left as it was.
    assert_eq!(g.pages_of(theirs, 0), said(3));

    // Read here, an answer serves any job, as ever.
    let again = g.new_job(theirs.sources.clone(), &["fake-model"]);
    assert_eq!(g.run(again.id).await, JobStatus::Completed);
    assert_eq!(g.fake.calls(), 3);
}

#[tokio::test]
async fn a_job_that_came_in_a_file_resumes_without_paying_twice() {
    let f = fixture();
    f.says(Some(SAID));
    f.fake.fail(2, vec![ProviderError::blocked("refused")]);
    let job = f.new_job(vec![f.pdf("lettre.pdf", 3)], &["fake-model"]);
    assert_eq!(f.run(job.id).await, JobStatus::CompletedWithErrors);

    let (g, there) = f.elsewhere(&[&job]);
    let mut events = g.engine.subscribe();
    g.engine
        .retry_failed(there[0].id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        finished(&mut events, there[0].id).await,
        JobStatus::Completed
    );
    assert_eq!(g.fake.calls(), 1, "only the page that was not read");
    let mut pages = said(3);
    pages[1] = ("fake-model page 2".into(), false);
    assert_eq!(g.pages_of(&there[0], 0), pages);

    // The page read here serves other jobs, the two that came in the file do not.
    let new = g.new_job(there[0].sources.clone(), &["fake-model"]);
    assert_eq!(g.run(new.id).await, JobStatus::Completed);
    assert_eq!(g.fake.calls(), 3);
    assert_eq!(g.pages_of(&new, 0), read_here("fake-model", 1..=3));
}

#[tokio::test]
async fn the_rest_of_a_sample_that_came_in_a_file_takes_the_pages_it_read() {
    let f = fixture();
    f.priced();
    f.says(Some(SAID));
    let sample = f.sample(f.pdf("bulletin.pdf", 8), "priced-model");
    assert_eq!(f.run(sample.id).await, JobStatus::Completed);
    let (sampled, _) = f.pages_read(sample.id);
    assert_eq!(sampled.len(), 3);

    // Opened, saved and opened again, on a third computer.
    let (g, there) = f.elsewhere(&[&sample]);
    let (h, there) = g.elsewhere(&[&there[0]]);
    let setup = there[0].setups[0].id;
    let priced = h
        .engine
        .rest_estimate(there[0].id, setup)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!((priced.cached_pages, priced.estimate.rows[0].pages), (3, 5));
    let whole = h
        .engine
        .rest_of_sample(there[0].id, setup, "Bulletin, every page".into())
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(whole.settings.answers_of, Some(there[0].id));
    assert_eq!(h.run(whole.id).await, JobStatus::Completed);
    assert_eq!(h.fake.calls(), 5, "what the estimate said");
    let mut pages = read_here("priced-model", 1..=8);
    for page in &sampled {
        pages[*page as usize - 1] = (SAID.into(), true);
    }
    assert_eq!(h.pages_of(&whole, 0), pages);

    // Settings copied from it make a new job, which takes nothing of the file.
    let copied = h
        .engine
        .create_job(NewJob {
            name: "Bulletin".into(),
            task: whole.task,
            sources: whole.sources.clone(),
            setups: vec![crate::rest::request_of(whole.task, &whole.setups[0])],
            settings: whole.settings.clone(),
            output: whole.output.clone(),
        })
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(copied.settings.answers_of, None);
    assert_eq!(h.run(copied.id).await, JobStatus::Completed);
    assert_eq!(h.fake.calls(), 8, "the three pages of the sample, asked");
    assert_eq!(h.pages_of(&copied, 0), read_here("priced-model", 1..=8));
}

#[tokio::test]
async fn a_comparison_takes_what_the_file_s_set_up_read_and_nothing_for_the_model_added() {
    let f = fixture();
    f.priced();
    f.says(Some(SAID));
    let source = f.pdf("lettre.pdf", 2);
    let job = f.new_job(vec![source.clone()], &["fake-model"]);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    // The file says what the model it will be compared with answered too, under the set-up of
    // the first: no request of that set-up makes such a key.
    let other = f.new_job(vec![source], &["priced-model"]);
    assert_eq!(f.run(other.id).await, JobStatus::Completed);
    let planted: Vec<_> = f
        .store
        .pieces(other.id)
        .unwrap_or_default()
        .into_iter()
        .map(|p| kalamu_core::PieceState {
            job_id: job.id,
            setup_id: job.setups[0].id,
            source_id: job.sources[0].id,
            index: p.index + 10,
            piece: kalamu_core::PieceRef::page(p.index + 11),
            ..p
        })
        .collect();
    f.store
        .upsert_pieces(&planted)
        .unwrap_or_else(|e| panic!("{e}"));

    let (g, there) = f.elsewhere(&[&job]);
    let compared = g
        .engine
        .compare_job(asked(&there[0], "priced-model", None))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(compared.settings.answers_of, Some(there[0].id));
    assert_eq!(g.run(compared.id).await, JobStatus::Completed);
    assert_eq!(g.fake.calls(), 2, "the model added, asked for both pages");
    assert_eq!(g.pages_of(&compared, 0)[..2], said(2));
    assert_eq!(g.pages_of(&compared, 1), read_here("priced-model", 1..=2));
}

#[tokio::test]
async fn a_comparison_keeps_what_the_file_brought_once_the_job_it_was_made_from_is_deleted() {
    let f = fixture();
    f.says(Some(SAID));
    let job = f.new_job(vec![f.pdf("lettre.pdf", 2)], &["fake-model"]);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);

    let (g, there) = f.elsewhere(&[&job]);
    let compared = g
        .engine
        .compare_job(asked(&there[0], "priced-model", None))
        .unwrap_or_else(|e| panic!("{e}"));
    g.engine
        .delete_job(there[0].id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(g.run(compared.id).await, JobStatus::Completed);
    assert_eq!(g.fake.calls(), 2, "the model added alone");
    assert_eq!(g.pages_of(&compared, 0), said(2));
}

#[tokio::test]
async fn a_workflow_s_step_takes_nothing_of_a_file_whatever_job_its_settings_come_from() {
    let f = fixture();
    f.says(Some(SAID));
    let job = f.new_job(vec![f.pdf("lettre.pdf", 2)], &["fake-model"]);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);

    let (g, there) = f.elsewhere(&[&job]);
    let mut workflow = extract_then_analyse(true, "fake-model");
    workflow.steps[0].pipeline.settings.answers_of = Some(there[0].id);
    let view = g.run_workflow(workflow, there[0].sources.clone()).await;
    let read = g
        .store
        .job(job_of(&view, 0))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(read.settings.answers_of, None);
    assert_eq!(g.fake.calls(), 2);
    assert_eq!(g.pages_of(&read, 0), read_here("fake-model", 1..=2));
}

#[tokio::test]
async fn an_answer_a_file_brought_is_read_again_by_the_rules_of_one_read_here() {
    let f = fixture();
    f.priced();
    // A sample's page was read by a version of Kalamu that kept only its table's place.
    f.says(Some("Avant\n\n[tbl-0.md](tbl-0.md)\n\nAprès"));
    let sample = f.sample(f.pdf("bulletin.pdf", 4), "priced-model");
    assert_eq!(f.run(sample.id).await, JobStatus::Completed);

    let (g, there) = f.elsewhere(&[&sample]);
    let setup = there[0].setups[0].id;
    let priced = g
        .engine
        .rest_estimate(there[0].id, setup)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(priced.cached_pages, 0);
    let whole = g
        .engine
        .rest_of_sample(there[0].id, setup, "Bulletin, every page".into())
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(g.run(whole.id).await, JobStatus::Completed);
    assert_eq!(g.fake.calls(), 4);
    assert_eq!(g.pages_of(&whole, 0), read_here("priced-model", 1..=4));
}
