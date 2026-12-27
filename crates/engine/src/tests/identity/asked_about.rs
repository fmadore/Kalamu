//! A page a job seemed to have its answer for already, copied into a comparison, whose model has
//! since become another under the same name: it is read again, and its provider is asked about
//! before it is sent, as at a job's start. Without consent, or for a project kept on this
//! computer, nothing is sent and the job pauses; started again, it says why.

use kalamu_core::{JobHold, JobSettings, PagesPerCall, Reach};
use kalamu_projects::Projects;

use super::*;
use crate::tests::own::{Own, SERVER, servers};

impl Bench {
    /// `first` compared with `model` of `provider`, once its own model was pulled again: as the
    /// comparison is made, nothing seems left to send to the server `first` was read on.
    fn compared(&self, first: &Job, provider: &str, model: &str) -> Job {
        self.pull("bb");
        let job = self
            .engine
            .compare_job(crate::CompareRequest {
                job: first.id,
                provider: ProviderId::new(provider),
                model: model.into(),
                preset_id: None,
                options: None,
                sources: None,
                name: "Comparison".into(),
            })
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(
            self.engine.providers_ahead(job.id).ok(),
            Some(vec![ProviderId::new(provider)])
        );
        job
    }

    async fn run(&self, job: &Job) -> JobStatus {
        let engine = self.engine.clone();
        self.ended(job.id, move || engine.start(job.id)).await
    }

    fn hold(&self, job: &Job) -> Option<JobHold> {
        let jobs = self.engine.jobs().unwrap_or_default();
        jobs.into_iter().find(|j| j.id == job.id)?.hold
    }
}

#[tokio::test]
async fn a_page_read_again_is_not_sent_without_consent() {
    for pages in [1, 2] {
        let b = bench(Some("aa"), 2_000);
        let together = JobSettings {
            pages_per_call: Some(PagesPerCall::Several { pages }),
            ..JobSettings::default()
        };
        let first = b.read_with("first", together).await;
        let calls = b.calls();
        let job = b.compared(&first, "fake", "fake-model");

        // The server's consent withdrawn, as it is when its address changes.
        b.told.only(&["fake"]);
        assert_eq!(b.run(&job).await, JobStatus::Paused);
        assert_eq!(b.calls(), calls, "nothing sent, {pages} pages a call");
        let provider = ProviderId::new(PULLED);
        assert_eq!(b.hold(&job), Some(JobHold::NoConsent { provider }));

        // Resumed, it asks before it starts, whatever its pages seemed to have.
        assert!(matches!(
            b.engine.start(job.id),
            Err(EngineError::Consent { provider, .. }) if provider.as_str() == PULLED
        ));
        b.told.all();
        assert_eq!(b.run(&job).await, JobStatus::Completed);
        assert!(b.calls() > calls, "read again, {pages} pages a call");
        assert_eq!(b.hold(&job), None);
    }
}

#[tokio::test]
async fn a_page_read_again_is_sent_with_consent() {
    let b = bench(Some("aa"), 2_000);
    let first = b.read("first").await;
    let job = b.compared(&first, "fake", "fake-model");
    assert_eq!(b.run(&job).await, JobStatus::Completed);
    assert_eq!(b.calls(), 4);
}

/// Compared with an engine on this computer, as a project kept on it allows.
#[tokio::test]
async fn a_page_read_again_does_not_leave_a_project_kept_here() {
    let b = bench(Some("aa"), 2_000);
    let here = Own::new(Reach::ThisComputer, "http://localhost:11434", false);
    b.engine
        .set_catalog(catalog(2_000).with_servers(&servers("http://localhost:11434")));
    b.engine.set_providers(vec![b.pulled.clone(), here]);
    let projects = Projects::new(b.store.clone(), b.store.clone());
    b.engine.set_source_documents(Arc::new(projects.clone()));
    let first = b.read("first").await;
    let project = projects
        .create("Entretiens", "")
        .unwrap_or_else(|e| panic!("{e}"));
    projects
        .add_documents(project.id, first.sources.clone(), None)
        .unwrap_or_else(|e| panic!("{e}"));
    projects
        .set_kept_here(project.id, true)
        .unwrap_or_else(|e| panic!("{e}"));

    let job = b.compared(&first, SERVER, "pages-only");
    assert_eq!(b.run(&job).await, JobStatus::Paused);
    assert_eq!(b.calls(), 2, "nothing sent");
    assert!(matches!(
        b.engine.start(job.id),
        Err(EngineError::KeptHere { .. })
    ));
}
