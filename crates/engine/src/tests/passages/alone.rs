//! What a request from the review shares with every call made outside a job ([`crate::single`]):
//! asked once however often it is asked meanwhile, answered by the model as it is now, served
//! from the cache without a key, and waited for on quitting.

use kalamu_core::PassageProposal;

use super::*;

/// Waits, a moment at most, for `there`.
async fn until(what: &str, mut there: impl FnMut() -> bool) {
    for _ in 0..400 {
        if there() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    panic!("{what}: never");
}

impl Setting {
    fn asking(
        &self,
        ask: PassageAsk,
    ) -> tokio::task::JoinHandle<Result<PassageProposal, EngineError>> {
        let engine = self.engine.clone();
        tokio::spawn(async move { engine.ask_passage(ask).await })
    }

    fn hold(&self, held: bool) {
        self.corrector.held.store(held, Ordering::SeqCst);
    }

    fn pull(&self, digest: &str) {
        *self
            .corrector
            .digest
            .lock()
            .unwrap_or_else(|p| p.into_inner()) = Some(digest.into());
    }

    async fn asked(&self, ask: PassageAsk) -> PassageProposal {
        self.asking(ask)
            .await
            .unwrap_or_else(|e| panic!("{e}"))
            .unwrap_or_else(|e| panic!("{e}"))
    }

    /// Another passage than [`Setting::ask`]'s, so another answer.
    fn ask_other(&self, id: &str) -> PassageAsk {
        let mut ask = self.ask(id);
        ask.before = ask.before[3..].to_string();
        ask
    }
}

/// How many answers were awaited, as the engine said it since `events` listens.
fn said(events: &mut tokio::sync::broadcast::Receiver<ProgressEvent>) -> Vec<u32> {
    let mut said = Vec::new();
    while let Ok(event) = events.try_recv() {
        if let ProgressEvent::AnswersAwaited { answers } = event {
            said.push(answers);
        }
    }
    said
}

#[tokio::test]
async fn the_same_passage_asked_twice_at_once_is_called_once() {
    let s = setting().await;
    s.hold(true);
    let first = s.asking(s.ask("p1"));
    until("the first call", || s.calls() == 1).await;
    let second = s.asking(s.ask("p2"));
    until("both awaited", || s.engine.answers_awaited() == 2).await;
    s.hold(false);
    let ended = |asked: Result<Result<PassageProposal, _>, tokio::task::JoinError>| {
        asked
            .unwrap_or_else(|e| panic!("{e}"))
            .unwrap_or_else(|e: EngineError| panic!("{e}"))
    };
    let (first, second) = (ended(first.await), ended(second.await));
    assert_eq!(s.calls(), 1, "the second takes the first's answer");
    assert_eq!((first.cached, second.cached), (false, true));
    assert_eq!(first.answer, second.answer);
    assert_eq!(s.engine.answers_awaited(), 0);
}

#[tokio::test]
async fn a_model_pulled_again_under_its_name_is_asked_again_and_the_record_says_which() {
    let s = setting().await;
    s.pull("aa");
    let version = |p: &PassageProposal| p.written_by.as_ref().and_then(|w| w.version.clone());
    let first = s.asked(s.ask("p1")).await;
    assert_eq!((s.calls(), version(&first).as_deref()), (1, Some("aa")));

    s.pull("bb");
    let other = s.asked(s.ask("p2")).await;
    assert_eq!((s.calls(), other.cached), (2, false), "another model");
    assert_eq!(version(&other).as_deref(), Some("bb"));

    // Each model is served its own answer.
    for (id, digest) in [("p3", "bb"), ("p4", "aa")] {
        s.pull(digest);
        let kept = s.asked(s.ask(id)).await;
        assert_eq!((s.calls(), kept.cached), (2, true));
        assert_eq!(version(&kept).as_deref(), Some(digest));
    }

    // Provenance names the exact model of the passage accepted.
    s.engine
        .accept_passage("p2", "deux cents fidèles".into())
        .unwrap_or_else(|e| panic!("{e}"));
    let doc = s
        .engine
        .export_document(&s.job, s.job.setups[0].id, s.job.sources[0].id)
        .unwrap_or_else(|e| panic!("{e}"));
    let passages = doc.provenance.passages;
    assert_eq!(passages[0].model_version.as_deref(), Some("bb"));
}

#[tokio::test]
async fn an_answer_kept_needs_no_key_and_another_says_which_is_missing() {
    struct NoKeys;
    impl crate::KeySource for NoKeys {
        fn key(&self, _provider: &ProviderId) -> Option<ApiKey> {
            None
        }
    }
    let s = setting().await;
    s.asked(s.ask("p1")).await;
    // The key was removed since.
    let without = Engine::new(
        s.store.clone(),
        vec![Fake::new(), s.corrector.clone()],
        kalamu_catalog::Catalog::bundled(),
        kalamu_prompts::PromptLibrary::in_memory(),
        Arc::new(NoKeys),
        test_config(s._dir.path()),
    );
    crate::consent::testing::Told::everything(&without);
    let kept = without.ask_passage(s.ask("p2")).await;
    assert!(kept.is_ok_and(|p| p.cached && p.answer.is_some()));
    // Said as itself, and before anything is recorded.
    assert!(matches!(
        without.ask_passage(s.ask_other("p3")).await,
        Err(EngineError::MissingKey(_))
    ));
    assert!(s.store.passage("p3").is_err());
    assert_eq!(s.calls(), 1);
}

#[tokio::test]
async fn quitting_waits_for_an_answer_already_asked_for_and_asks_for_no_other() {
    let s = setting().await;
    s.hold(true);
    let mut events = s.engine.subscribe();
    let first = s.asking(s.ask("p1"));
    until("the call", || s.calls() == 1).await;
    // The same, waiting for that call; and nothing to wait for but these.
    let second = s.asking(s.ask("p2"));
    until("both awaited", || s.engine.answers_awaited() == 2).await;

    s.engine.stop_answers();
    for asked in [first, second] {
        let ended = asked.await.unwrap_or_else(|e| panic!("{e}"));
        assert!(ended.is_ok_and(|p| p.status == ProposalStatus::Cancelled));
    }
    assert!(s.engine.answers_awaited() > 0, "the call is still awaited");
    let late = s.asked(s.ask_other("p3")).await;
    assert_eq!(late.status, ProposalStatus::Cancelled);

    s.hold(false);
    until("none awaited", || s.engine.answers_awaited() == 0).await;
    assert_eq!(s.calls(), 1);
    // The answer came and was kept: nothing to pay for at the next launch.
    let estimate = s.engine.passage_estimate(&s.ask("p4"));
    assert!(estimate.is_ok_and(|e| e.cached));
    let said = said(&mut events);
    assert!(said.contains(&2) && said.last() == Some(&0), "{said:?}");
}

/// The project kept while a request from its review is under way: what was sent cannot be
/// called back, but it is no longer waited for, and nothing more is sent.
#[tokio::test]
async fn a_passage_asked_before_its_project_was_kept_is_no_longer_waited_for() {
    let s = setting().await;
    let projects = kalamu_projects::Projects::new(s.store.clone(), s.store.clone());
    s.engine.set_source_documents(Arc::new(projects.clone()));
    let project = projects
        .create("Entretiens", "")
        .unwrap_or_else(|e| panic!("{e}"));
    projects
        .link_job(project.id, s.job.id, None)
        .unwrap_or_else(|e| panic!("{e}"));
    s.hold(true);
    let asked = s.asking(s.ask("p1"));
    until("the call", || s.calls() == 1).await;
    // Another job's, or its own while the project is open, goes on.
    s.engine.pause_kept_jobs();
    assert!(s.engine.answers_awaited() == 1 && !asked.is_finished());

    projects
        .set_kept_here(project.id, true)
        .unwrap_or_else(|e| panic!("{e}"));
    s.engine.pause_kept_jobs();
    let ended = asked.await.unwrap_or_else(|e| panic!("{e}"));
    assert!(ended.is_ok_and(|p| p.status == ProposalStatus::Cancelled));
    s.hold(false);
    until("none awaited", || s.engine.answers_awaited() == 0).await;
    assert!(matches!(
        s.engine.ask_passage(s.ask("p2")).await,
        Err(EngineError::KeptHere { .. })
    ));
    assert_eq!(s.calls(), 1);
}
