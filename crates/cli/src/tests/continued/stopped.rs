//! A job made of a selection, stopped and taken up again: the same documents, the same texts,
//! its ties and its record as they were, and nothing sent twice; and the project kept on this
//! computer or the agreement withdrawn in between stops it.

use kalamu_core::JobSummary;

use super::*;

impl Desk {
    /// The selection approved with a ceiling its first answer passes: the job, paused.
    async fn paused(&mut self) -> (Job, Handoff) {
        let shown = self.shown(&[]).await;
        let (code, out) = (digest(&shown), self.path("results"));
        let (ended, _) = self
            .go_on(&[
                "--approve",
                &code,
                "--leave-behind",
                "--out",
                &out,
                "--ceiling",
                "0.001",
            ])
            .await;
        assert_eq!(ended.unwrap(), Code::Paused);
        let read = self.model.analysed().len();
        assert!(read < 3, "{read} texts read past the ceiling");
        self.last()
    }

    fn summary(&self, job: JobId) -> JobSummary {
        let jobs = self.shell.engine.jobs().unwrap();
        jobs.into_iter().find(|j| j.id == job).unwrap()
    }

    /// The project's ties of `job`: which source is which document.
    fn ties(&self, job: JobId) -> Vec<(DocumentId, kalamu_core::SourceId)> {
        let links = kalamu_core::ProjectStore::links(self.shell.store.as_ref(), self.project);
        let mut ties: Vec<_> = links
            .unwrap()
            .into_iter()
            .filter(|l| l.job_id == job)
            .map(|l| (l.document_id, l.source_id))
            .collect();
        ties.sort();
        ties
    }

    async fn resumed(&mut self, job: JobId) -> Result<Code, CliError> {
        let id = job.to_string();
        self.cli(&["resume", &id[..8], "--ceiling", "5"]).await
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn stopped_and_taken_up_again_it_is_the_same_selection() {
    let mut d = Desk::new().await;
    let (job, record) = d.paused().await;
    let ties = d.ties(job.id);
    assert_eq!(ties.len(), 3);
    let read = d.model.analysed();

    // Everything it was made from changes while it waits: a document kept is set aside, one
    // set aside is kept, a text is corrected, and the prompt is edited.
    d.done(&["projects", "decide", PROJECT, "set-aside", "kept.png"])
        .await;
    d.done(&["projects", "decide", PROJECT, "keep", "aside.png"])
        .await;
    d.correct("hand.png", "Corrected after the job was made.");
    std::fs::write(d.at("ask.md"), "Ask something else.").unwrap();
    let ask = d.path("ask.md");
    d.done(&["prompts", "edit", "Sum up", "--from", &ask]).await;
    assert_eq!(d.jobs().len(), 4, "a tag starts no job");
    assert_eq!(d.model.analysed(), read, "and sends nothing");

    assert_eq!(d.resumed(job.id).await.unwrap(), Code::Done);
    assert_eq!(
        d.model.analysed(),
        [NOTE, "hand.png, reading 1", "kept.png, reading 1"],
        "each text once, as it was approved"
    );
    let (now, kept) = d.last();
    assert_eq!(now.id, job.id);
    assert_eq!(now.sources, job.sources);
    assert_eq!(d.ties(job.id), ties, "still tied to its documents (#654)");
    assert_eq!(kept, record, "the record is what was approved");
    assert_eq!(d.summary(job.id).status, JobStatus::Completed);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_project_kept_here_since_or_an_agreement_withdrawn_sends_nothing_more() {
    let mut d = Desk::new().await;
    let (job, _) = d.paused().await;
    let read = d.model.analysed();

    d.done(&["projects", "keep", PROJECT]).await;
    let refused = d.resumed(job.id).await.unwrap_err();
    assert_eq!(refused.code(), Code::KeptHere, "{refused}");
    // And a new selection of it is not made, whatever was agreed to.
    let shown = d.shown(&["--again"]).await;
    assert_eq!(shown["blockers"][0]["kind"], "kept_here", "{shown}");
    let jobs = d.jobs();
    let code = digest(&shown);
    let (ended, _) = d
        .go_on(&[
            "--approve",
            &code,
            "--again",
            "--leave-behind",
            "--allow-send",
        ])
        .await;
    assert_eq!(ended.unwrap_err().code(), Code::KeptHere);
    assert_eq!(d.jobs(), jobs);

    d.done(&["projects", "lift-lock", PROJECT]).await;
    d.shell
        .change_settings(|now| {
            let mut next = now.clone();
            next.ai_consent.clear();
            Ok(next)
        })
        .unwrap();
    let refused = d.resumed(job.id).await.unwrap_err();
    assert_eq!(refused.code(), Code::Consent, "{refused}");
    let code = digest(&d.shown(&[]).await);
    let (ended, _) = d.go_on(&["--approve", &code, "--leave-behind"]).await;
    assert_eq!(ended.unwrap_err().code(), Code::Consent);
    assert_eq!(d.jobs(), jobs, "refused before anything is made");
    assert_eq!(d.model.analysed(), read, "nothing more was sent");
}
