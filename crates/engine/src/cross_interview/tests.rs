use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::time::Duration;

use async_trait::async_trait;
use kalamu_catalog::Catalog;
use kalamu_core::analysis::cited::{CitedValue, Claim};
use kalamu_core::{
    ApiKey, FieldAnswer, JobStore, ProcessOutput, ProcessRequest, Provider, ProviderError,
    ProviderId, Reach, Usage,
};
use kalamu_prompts::PromptLibrary;
use kalamu_store::SqliteStore;

use super::*;
use crate::{EngineConfig, KeySource};

struct NoKeys;
impl KeySource for NoKeys {
    fn key(&self, _provider: &ProviderId) -> Option<ApiKey> {
        None
    }
}

struct CrossMock {
    id: ProviderId,
    calls: AtomicUsize,
    /// How long each call takes to answer, in milliseconds.
    delay_ms: AtomicU64,
    /// Answers a brief with every part empty.
    empty: AtomicBool,
}

impl CrossMock {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            id: ProviderId::new("cross-mock"),
            calls: AtomicUsize::new(0),
            delay_ms: AtomicU64::new(0),
            empty: AtomicBool::new(false),
        })
    }
}

#[async_trait]
impl Provider for CrossMock {
    fn id(&self) -> ProviderId {
        self.id.clone()
    }

    fn reach(&self) -> Reach {
        Reach::Cloud
    }

    fn needs_key(&self) -> bool {
        false
    }

    fn accepted_inputs(&self, _task: Task) -> &'static [&'static str] {
        &["text/plain"]
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        Ok(vec!["m1".into()])
    }

    async fn process(
        &self,
        _api_key: &ApiKey,
        request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let delay = self.delay_ms.load(Ordering::SeqCst);
        tokio::time::sleep(Duration::from_millis(delay)).await;
        let input_text = std::str::from_utf8(&request.input.bytes).unwrap_or("");
        let fields = if self.empty.load(Ordering::SeqCst) {
            Vec::new()
        } else if input_text.contains("Covered themes") {
            vec![
                FieldAnswer {
                    key: "summary".into(),
                    value: FieldValue::Text("Land tenure covered in 2 interviews.".into()),
                    reason: None,
                    inferred: None,
                    context: None,
                },
                FieldAnswer {
                    key: "well_covered".into(),
                    value: FieldValue::List(vec!["Land tenure".into()]),
                    reason: None,
                    inferred: None,
                    context: None,
                },
                FieldAnswer {
                    key: "under_explored".into(),
                    value: FieldValue::List(vec!["Inheritance".into()]),
                    reason: None,
                    inferred: None,
                    context: None,
                },
                FieldAnswer {
                    key: "follow_up_probes".into(),
                    value: FieldValue::List(vec!["Ask who arbitrates boundary disputes.".into()]),
                    reason: None,
                    inferred: None,
                    context: None,
                },
                FieldAnswer {
                    key: "emergent_leads".into(),
                    value: FieldValue::List(vec!["Maternal uncles mentioned briefly.".into()]),
                    reason: None,
                    inferred: None,
                    context: None,
                },
            ]
        } else {
            vec![
                FieldAnswer {
                    key: asked::ANSWERED.into(),
                    value: FieldValue::Text(asked::YES.into()),
                    reason: None,
                    inferred: None,
                    context: None,
                },
                FieldAnswer {
                    key: asked::SENTENCES.into(),
                    value: FieldValue::Cited(CitedValue {
                        entries: vec![kalamu_core::analysis::cited::CitedEntry {
                            answers: vec![FieldAnswer {
                                key: asked::SENTENCE.into(),
                                value: FieldValue::Text(
                                    "Interlocutors stress lineage mediation.".into(),
                                ),
                                reason: None,
                                inferred: None,
                                context: None,
                            }],
                            claims: vec![Claim {
                                turn: Some(1),
                                end_turn: None,
                                words: "We divided the plots together.".into(),
                            }],
                            ..Default::default()
                        }],
                        ..Default::default()
                    }),
                    reason: None,
                    inferred: None,
                    context: None,
                },
            ]
        };
        Ok(ProcessOutput {
            text: String::new(),
            fields,
            usage: Usage {
                input_tokens: 100,
                output_tokens: 50,
                ..Usage::default()
            },
            ..ProcessOutput::default()
        })
    }
}

#[tokio::test]
async fn theme_synthesis_checks_quotes_caches_and_records_spending() {
    let store = Arc::new(SqliteStore::in_memory().unwrap_or_else(|e| panic!("{e}")));
    let mock = CrossMock::new();
    let mut catalog = Catalog::bundled();
    let mut provider_info = catalog.providers[0].clone();
    provider_info.id = mock.id();
    provider_info.name = "CrossMock".into();
    let mut model_info = catalog
        .models
        .iter()
        .find(|m| m.tasks.contains(&Task::Analysis))
        .unwrap_or_else(|| panic!("no analysis model"))
        .clone();
    model_info.provider = mock.id();
    model_info.id = "m1".into();
    model_info.name = "Mock 1".into();
    catalog.providers = vec![provider_info];
    catalog.models = vec![model_info];

    let engine = Engine::new(
        store.clone(),
        vec![mock.clone()],
        catalog,
        PromptLibrary::in_memory(),
        Arc::new(NoKeys),
        EngineConfig::default(),
    );
    crate::consent::testing::Told::everything(&engine);

    let project_id = ProjectId::new();
    let req = ThemeSynthesisRequest {
        project_id,
        read_from: crate::ReadFrom::Project,
        theme: "Land tenure".into(),
        passages: vec![CrossPassage {
            document_name: "Awa".into(),
            speaker: Some("Awa".into()),
            turn: Some(2),
            quote: "We divided the plots together.".into(),
            description: None,
        }],
        language: Some("en".into()),
        provider: mock.id(),
        model: "m1".into(),
        counter_reading: true,
    };
    let est = engine
        .estimate_theme_synthesis(&req)
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(!est.cached);
    let first = engine
        .synthesise_theme("ask", req.clone())
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(first.outcome, AnswerOutcome::Answered);
    assert_eq!(first.sentences.len(), 1);
    assert_eq!(
        first.sentences[0].quotes[0].quote,
        "We divided the plots together."
    );
    assert!(!first.cached);
    let second = engine
        .synthesise_theme("ask", req)
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(second.cached);
    // Its quotations kept with it: the cache holds them placed, not as claims.
    assert_eq!(second.sentences, first.sentences);
    assert_eq!(second.outcome, AnswerOutcome::Answered);
    assert_eq!(mock.calls.load(Ordering::SeqCst), 1);

    let spent = store
        .spent_this_month(&[])
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(spent > 0.0, "spent={spent}");

    let brief = engine
        .next_interview_brief(
            "ask",
            NextInterviewRequest {
                project_id,
                read_from: crate::ReadFrom::Project,
                research_question: Some("How is land inherited?".into()),
                guide: Some("Inheritance\nDisputes".into()),
                covered_themes: vec![("Land tenure".into(), 2)],
                absent_guide_themes: vec!["Inheritance".into()],
                unexplored_leads: vec!["Maternal uncles".into()],
                language: Some("en".into()),
                provider: mock.id(),
                model: "m1".into(),
            },
        )
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        brief.follow_up_probes,
        vec!["Ask who arbitrates boundary disputes."]
    );
    assert_eq!(mock.calls.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn theme_synthesis_respects_language_and_rejects_retired_or_non_analysis_models() {
    let store = Arc::new(SqliteStore::in_memory().unwrap_or_else(|e| panic!("{e}")));
    let mock = CrossMock::new();
    let mut catalog = Catalog::bundled();
    let mut provider_info = catalog.providers[0].clone();
    provider_info.id = mock.id();
    provider_info.name = "CrossMock".into();
    let base_model = catalog
        .models
        .iter()
        .find(|m| m.tasks.contains(&Task::Analysis))
        .unwrap_or_else(|| panic!("no analysis model"))
        .clone();
    let mut active = base_model.clone();
    active.provider = mock.id();
    active.id = "m-active".into();
    active.name = "Active".into();

    let mut retired = active.clone();
    retired.id = "m-retired".into();
    retired.retired = true;

    let mut non_analysis = active.clone();
    non_analysis.id = "m-ocr-only".into();
    non_analysis.tasks = vec![Task::TextExtraction];

    catalog.providers = vec![provider_info];
    catalog.models = vec![active, retired, non_analysis];

    let engine = Engine::new(
        store,
        vec![mock.clone()],
        catalog,
        PromptLibrary::in_memory(),
        Arc::new(NoKeys),
        EngineConfig::default(),
    );
    crate::consent::testing::Told::everything(&engine);

    let project_id = ProjectId::new();
    let base_req = ThemeSynthesisRequest {
        project_id,
        read_from: crate::ReadFrom::Project,
        theme: "Land tenure".into(),
        passages: vec![CrossPassage {
            document_name: "Awa".into(),
            speaker: Some("Awa".into()),
            turn: Some(1),
            quote: "We divided the plots together.".into(),
            description: None,
        }],
        language: Some("en".into()),
        provider: mock.id(),
        model: "m-active".into(),
        counter_reading: false,
    };

    let en = engine
        .synthesise_theme("ask", base_req.clone())
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(!en.cached);
    let mut fr_req = base_req.clone();
    fr_req.language = Some("fr".into());
    let fr = engine
        .synthesise_theme("ask", fr_req)
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(!fr.cached, "different language must not hit English cache");
    assert_eq!(mock.calls.load(Ordering::SeqCst), 2);

    let mut retired_req = base_req.clone();
    retired_req.model = "m-retired".into();
    assert!(matches!(
        engine.estimate_theme_synthesis(&retired_req),
        Err(EngineError::UnsupportedModel(_))
    ));

    let mut ocr_req = base_req;
    ocr_req.model = "m-ocr-only".into();
    assert!(matches!(
        engine.estimate_theme_synthesis(&ocr_req),
        Err(EngineError::UnsupportedModel(_))
    ));
}

/// An engine whose only provider is `mock`, serving the analysis model `m1`.
fn engine_with(mock: &Arc<CrossMock>) -> (Arc<Engine>, Arc<SqliteStore>) {
    let store = Arc::new(SqliteStore::in_memory().unwrap_or_else(|e| panic!("{e}")));
    let mut catalog = Catalog::bundled();
    let mut provider_info = catalog.providers[0].clone();
    provider_info.id = mock.id();
    provider_info.name = "CrossMock".into();
    let mut model_info = catalog
        .models
        .iter()
        .find(|m| m.tasks.contains(&Task::Analysis))
        .unwrap_or_else(|| panic!("no analysis model"))
        .clone();
    model_info.provider = mock.id();
    model_info.id = "m1".into();
    model_info.name = "Mock 1".into();
    catalog.providers = vec![provider_info];
    catalog.models = vec![model_info];
    let engine = Engine::new(
        store.clone(),
        vec![mock.clone()],
        catalog,
        PromptLibrary::in_memory(),
        Arc::new(NoKeys),
        EngineConfig::default(),
    );
    crate::consent::testing::Told::everything(&engine);
    (engine, store)
}

fn synthesis(project_id: ProjectId, mock: &CrossMock) -> ThemeSynthesisRequest {
    ThemeSynthesisRequest {
        project_id,
        read_from: crate::ReadFrom::Project,
        theme: "Land tenure".into(),
        passages: vec![CrossPassage {
            document_name: "Awa".into(),
            speaker: Some("Awa".into()),
            turn: Some(1),
            quote: "We divided the plots together.".into(),
            description: None,
        }],
        language: Some("en".into()),
        provider: mock.id(),
        model: "m1".into(),
        counter_reading: false,
    }
}

fn brief(project_id: ProjectId, mock: &CrossMock) -> NextInterviewRequest {
    NextInterviewRequest {
        project_id,
        read_from: crate::ReadFrom::Project,
        research_question: None,
        guide: None,
        covered_themes: vec![("Land tenure".into(), 2)],
        absent_guide_themes: Vec::new(),
        unexplored_leads: Vec::new(),
        language: None,
        provider: mock.id(),
        model: "m1".into(),
    }
}

fn answer_lines(store: &SqliteStore) -> usize {
    lines(store, SpendingKind::Answer)
}

fn lines(store: &SqliteStore, kind: SpendingKind) -> usize {
    store
        .spending_entries(None, &[])
        .unwrap_or_else(|e| panic!("{e}"))
        .into_iter()
        .filter(|e| e.kind == kind)
        .count()
}

/// Two clicks at once on the same synthesis: the second waits for the first call and takes its
/// answer from the cache, so the model is called and paid once.
#[tokio::test]
async fn the_same_synthesis_asked_twice_at_once_is_called_and_paid_once() {
    let mock = CrossMock::new();
    mock.delay_ms.store(200, Ordering::SeqCst);
    let (engine, store) = engine_with(&mock);
    let req = synthesis(ProjectId::new(), &mock);
    let (a, b) = tokio::join!(
        engine.synthesise_theme("ask", req.clone()),
        engine.synthesise_theme("ask", req)
    );
    let (a, b) = (
        a.unwrap_or_else(|e| panic!("{e}")),
        b.unwrap_or_else(|e| panic!("{e}")),
    );
    assert_eq!(mock.calls.load(Ordering::SeqCst), 1);
    assert_eq!(answer_lines(&store), 1);
    // One paid for, the other read from the cache; both the same answer.
    assert!(a.cached != b.cached, "a={} b={}", a.cached, b.cached);
    assert_eq!(a.sentences, b.sentences);

    // The same for the next interview's brief.
    let brief = brief(ProjectId::new(), &mock);
    let (c, d) = tokio::join!(
        engine.next_interview_brief("ask", brief.clone()),
        engine.next_interview_brief("ask", brief)
    );
    assert!(c.is_ok() && d.is_ok());
    assert_eq!(mock.calls.load(Ordering::SeqCst), 2);
    assert_eq!(answer_lines(&store), 2);
}

/// A stop ends the wait only, as for an answer from a search's passages: the call goes on, its
/// answer is kept and paid for once, and asking again takes it from the cache.
#[tokio::test]
async fn a_stopped_synthesis_leaves_the_call_to_finish_and_asking_again_costs_nothing() {
    let mock = CrossMock::new();
    mock.delay_ms.store(300, Ordering::SeqCst);
    let (engine, store) = engine_with(&mock);
    let req = synthesis(ProjectId::new(), &mock);
    let waiting = {
        let (engine, req) = (engine.clone(), req.clone());
        tokio::spawn(async move { engine.synthesise_theme("theme-1", req).await })
    };
    tokio::time::sleep(Duration::from_millis(100)).await;
    engine.cancel_cross_interview("theme-1");
    let stopped = waiting
        .await
        .unwrap_or_else(|e| panic!("{e}"))
        .err()
        .unwrap_or_else(|| panic!("a stopped synthesis answered"));
    assert_eq!(stopped.code(), "provider.interrupted");
    // Nothing paid yet: the call is still under way.
    assert_eq!(answer_lines(&store), 0);

    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(answer_lines(&store), 1);
    let again = engine
        .synthesise_theme("ask", req)
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(again.cached);
    assert_eq!(again.cost_usd, None);
    assert_eq!(mock.calls.load(Ordering::SeqCst), 1);
    assert_eq!(answer_lines(&store), 1);
}

/// Asked again at once after a stop, while the first call still runs: the second ask waits for
/// that call and takes its answer, and nothing is paid twice.
#[tokio::test]
async fn a_brief_asked_again_while_the_stopped_call_runs_waits_for_it_and_pays_once() {
    let mock = CrossMock::new();
    mock.delay_ms.store(300, Ordering::SeqCst);
    let (engine, store) = engine_with(&mock);
    let brief = brief(ProjectId::new(), &mock);
    let waiting = {
        let (engine, brief) = (engine.clone(), brief.clone());
        tokio::spawn(async move { engine.next_interview_brief("brief-1", brief).await })
    };
    tokio::time::sleep(Duration::from_millis(100)).await;
    engine.cancel_cross_interview("brief-1");
    let stopped = waiting.await.unwrap_or_else(|e| panic!("{e}"));
    assert!(matches!(
        stopped,
        Err(EngineError::NotReady(ProviderError::Interrupted))
    ));
    let again = engine
        .next_interview_brief("ask", brief)
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(again.cached);
    assert_eq!(
        again.follow_up_probes,
        vec!["Ask who arbitrates boundary disputes."]
    );
    assert_eq!(mock.calls.load(Ordering::SeqCst), 1);
    assert_eq!(answer_lines(&store), 1);
}

/// A brief whose every part came back empty prepares nothing: refused as a broken answer is,
/// billed, asked again as long as attempts remain, and never kept, nor announced as costing
/// nothing. One an earlier version kept is not served either.
#[tokio::test]
async fn an_empty_brief_is_refused_billed_and_never_served_from_the_cache() {
    let mock = CrossMock::new();
    mock.empty.store(true, Ordering::SeqCst);
    let (engine, store) = engine_with(&mock);
    let req = brief(ProjectId::new(), &mock);
    let refused = engine.next_interview_brief("ask", req.clone()).await;
    assert!(
        matches!(
            &refused,
            Err(EngineError::NotReady(ProviderError::InvalidAnswer { .. }))
        ),
        "{refused:?}"
    );
    let calls = mock.calls.load(Ordering::SeqCst);
    assert_eq!(lines(&store, SpendingKind::Refused), calls, "each billed");
    assert_eq!(answer_lines(&store), 0);

    // Kept before such an answer was refused.
    let plan = engine
        .plan_next_interview(&req)
        .unwrap_or_else(|e| panic!("{e}"));
    store
        .put_result(&kalamu_core::StoredResult {
            cache_key: plan.call.key.as_str().into(),
            provider: mock.id(),
            model: "m1".into(),
            output: ProcessOutput::default(),
            request: Vec::new(),
            cost_usd: Some(0.01),
            duration_ms: 1,
            created_at: kalamu_core::Timestamp::now(),
            read_on: None,
        })
        .unwrap_or_else(|e| panic!("{e}"));
    let free = || {
        engine
            .estimate_next_interview(&req)
            .is_ok_and(|estimate| estimate.cached)
    };
    assert!(!free());
    mock.empty.store(false, Ordering::SeqCst);
    let answered = engine
        .next_interview_brief("ask", req.clone())
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(!answered.cached && free());
    assert_eq!(mock.calls.load(Ordering::SeqCst), calls + 1);
}

/// Stopped while it waited for another call for the same answer: it sends nothing of its own,
/// even when that call failed.
#[tokio::test]
async fn a_call_no_longer_waited_for_before_it_was_sent_is_not_sent() {
    let mock = CrossMock::new();
    mock.delay_ms.store(200, Ordering::SeqCst);
    mock.empty.store(true, Ordering::SeqCst);
    let (engine, _store) = engine_with(&mock);
    let req = brief(ProjectId::new(), &mock);
    let ask = |id: &'static str| {
        let (engine, req) = (engine.clone(), req.clone());
        tokio::spawn(async move { engine.next_interview_brief(id, req).await })
    };
    let first = ask("first");
    tokio::time::sleep(Duration::from_millis(50)).await;
    let second = ask("second");
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(engine.answers_awaited(), 2);
    engine.cancel_cross_interview("second");
    let ended = second.await.unwrap_or_else(|e| panic!("{e}"));
    assert!(matches!(
        ended,
        Err(EngineError::NotReady(ProviderError::Interrupted))
    ));
    assert!(first.await.is_ok_and(|answer| answer.is_err()));
    let calls = mock.calls.load(Ordering::SeqCst);
    while engine.answers_awaited() > 0 {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert_eq!(
        mock.calls.load(Ordering::SeqCst),
        calls,
        "nothing of its own"
    );
}
