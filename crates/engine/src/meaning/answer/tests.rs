//! An answer written from a project's passages, with a pretend model over a real job database
//! and vector index: the passages the search it names chose sent numbered with the question, the
//! answer's quotations checked and placed, a sentence without one kept apart, "not answered"
//! said, the answer kept in the cache and paid for once in the ledger, a stop that leaves the
//! answer to come, a broken answer billed as refused, the month's ceiling, and a model that
//! cannot answer refused.

#![allow(clippy::unwrap_used)]

use std::collections::VecDeque;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use async_trait::async_trait;
use kalamu_core::{
    ApiKey, Collection, CollectionId, ProcessOutput, ProcessRequest, ProjectStore, Provider,
    ProviderError, ProviderId, Reach, SpendingKind, Task, Timestamp, Usage,
};
use kalamu_search::{MeaningRequest, MeaningView};
use serde_json::json;

use super::*;
use crate::meaning::tests::{Fixture, ask, fixture_with, read_document};
use crate::spending::SpendingRules;

/// Answers each call with the next scripted answer (the last again once they run out), read as
/// any provider reads an analysis's; or fails with the errors queued first; waits `delay`
/// before answering.
pub(crate) struct Answerer {
    id: &'static str,
    reach: Reach,
    calls: AtomicUsize,
    pub(crate) sent: Mutex<Vec<(String, String)>>,
    answers: Mutex<VecDeque<String>>,
    last: Mutex<String>,
    errors: Mutex<VecDeque<ProviderError>>,
    delay: Mutex<Duration>,
}

impl Answerer {
    pub(crate) fn new(id: &'static str, reach: Reach) -> Arc<Self> {
        Arc::new(Self {
            id,
            reach,
            calls: AtomicUsize::new(0),
            sent: Mutex::new(Vec::new()),
            answers: Mutex::new(VecDeque::new()),
            last: Mutex::new(json!({"answered": "no", "sentences": []}).to_string()),
            errors: Mutex::new(VecDeque::new()),
            delay: Mutex::new(Duration::ZERO),
        })
    }

    pub(crate) fn script(&self, answers: &[serde_json::Value]) {
        let mut queue = self.answers.lock().unwrap();
        queue.clear();
        queue.extend(answers.iter().map(|a| a.to_string()));
    }

    /// The first calls answer with `errors`, each call after `delay`.
    pub(crate) fn fail_slowly(&self, delay: Duration, errors: Vec<ProviderError>) {
        *self.delay.lock().unwrap() = delay;
        self.errors.lock().unwrap().extend(errors);
    }

    pub(crate) fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

#[async_trait]
impl Provider for Answerer {
    fn id(&self) -> ProviderId {
        ProviderId::new(self.id)
    }

    fn needs_key(&self) -> bool {
        false
    }

    fn reach(&self) -> Reach {
        self.reach
    }

    fn accepted_inputs(&self, _task: Task) -> &'static [&'static str] {
        &["text/plain"]
    }

    async fn process(
        &self,
        _key: &ApiKey,
        request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.sent.lock().unwrap().push((
            String::from_utf8_lossy(&request.input.bytes).into_owned(),
            request.user_prompt.to_string(),
        ));
        let delay = *self.delay.lock().unwrap();
        tokio::time::sleep(delay).await;
        if let Some(e) = self.errors.lock().unwrap().pop_front() {
            return Err(e);
        }
        let answer = {
            let mut last = self.last.lock().unwrap();
            if let Some(next) = self.answers.lock().unwrap().pop_front() {
                *last = next;
            }
            last.clone()
        };
        kalamu_core::structured::finish(
            ProcessOutput {
                text: answer,
                usage: Usage {
                    input_tokens: 4_000,
                    output_tokens: 400,
                    ..Usage::default()
                },
                ..ProcessOutput::default()
            },
            request.analysis.unwrap(),
        )
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        Ok(Vec::new())
    }
}

/// The bundled catalogue with a model that analyses text listed for each of `providers`, as
/// `<provider>-1`, priced as the bundled model it copies.
pub(crate) fn catalog(providers: &[&str]) -> kalamu_catalog::Catalog {
    let mut catalog = kalamu_catalog::Catalog::bundled();
    let model = catalog
        .models_for(Task::Analysis)
        .into_iter()
        .find(|m| {
            m.inputs.iter().any(|i| i == "text/plain")
                && m.pricing.input_per_mtok.is_some()
                && m.pricing.output_per_mtok.is_some()
        })
        .cloned()
        .unwrap();
    for provider in providers {
        let mut model = model.clone();
        model.provider = ProviderId::new(*provider);
        model.id = format!("{provider}-1");
        model.name = format!("{provider} one");
        model.successor = None;
        model.retired = false;
        catalog.models.push(model);
    }
    catalog
}

/// A project of three pages prepared with the cloud embedding model, its answers written by
/// `answerer`.
pub(crate) async fn prepared(answerer: &Arc<Answerer>) -> Fixture {
    let providers: Vec<Arc<dyn Provider>> = vec![answerer.clone()];
    let f = fixture_with(3, providers, catalog(&[answerer.id]));
    f.choose("cloud");
    f.meaning.consent(f.project).unwrap();
    f.prepare().await.unwrap();
    f
}

/// An answer asked of what a search found.
pub(crate) fn asking(found: &MeaningView, provider: &str) -> AnswerAsk {
    AnswerAsk {
        id: "asked".into(),
        search: found.id,
        provider: ProviderId::new(provider),
        model: format!("{provider}-1"),
    }
}

/// An answer quoting words every page holds under passage 1, and a sentence quoting words none
/// does.
fn answered() -> serde_json::Value {
    json!({
        "answered": "yes",
        "sentences": [
            {"sentence": "The report speaks of the mosque, the school and the market.",
             "quotes": [{"turn": 1, "words": "the mosque, the school and the market"}]},
            {"sentence": "The mosque was built by traders.",
             "quotes": [{"turn": 2, "words": "built by the traders of the town"}]},
        ],
    })
}

fn lines(f: &Fixture, kind: SpendingKind) -> Vec<kalamu_core::SpendingEntry> {
    f.store
        .spending_entries(None, &[])
        .unwrap()
        .into_iter()
        .filter(|e| e.kind == kind)
        .collect()
}

#[tokio::test]
async fn an_answer_needs_the_search_it_names_and_a_model_that_can_write_it() {
    let answerer = Answerer::new("answers", Reach::Cloud);
    let f = prepared(&answerer).await;
    let found = f.meaning.search(f.project, ask("mosque")).await.unwrap();
    // A search that was not made in this project since Kalamu opened.
    let mut other = asking(&found, "answers");
    other.search = SearchId::new();
    let refused = f.meaning.answer(f.project, other.clone()).await;
    assert!(matches!(refused, Err(MeaningError::SearchFirst)));
    let refused = f.meaning.answer_estimate(f.project, &other);
    assert_eq!(refused.err().unwrap().code(), "meaning.search_first");
    let refused = f
        .meaning
        .answer_estimate(ProjectId::new(), &asking(&found, "answers"));
    assert_eq!(refused.err().unwrap().code(), "meaning.search_first");
    // A model the catalogue does not list as analysing text.
    let mut other = asking(&found, "answers");
    other.model = "unknown".into();
    assert_eq!(
        f.meaning
            .answer(f.project, other)
            .await
            .err()
            .unwrap()
            .code(),
        "meaning.cannot_answer"
    );
    assert_eq!(answerer.calls(), 0);
}

/// A project of a report and a letter, each in a collection of its own, prepared; and the same
/// question asked of either.
async fn two_collections(answerer: &Arc<Answerer>) -> (Fixture, MeaningRequest, MeaningRequest) {
    let providers: Vec<Arc<dyn Provider>> = vec![answerer.clone()];
    let f = fixture_with(3, providers, catalog(&[answerer.id]));
    let report = f.store.documents(f.project).unwrap()[0].id;
    let letter = read_document(&f.store, f.project, "letter", 2);
    let asked = [("Reports", report), ("Letters", letter)].map(|(name, document)| {
        let collection = Collection {
            id: CollectionId::new(),
            project_id: f.project,
            name: name.into(),
            created_at: Timestamp(1),
        };
        f.store.put_collection(&collection).unwrap();
        f.store.add_member(collection.id, document).unwrap();
        MeaningRequest {
            collection: Some(collection.id),
            ..ask("mosque")
        }
    });
    f.choose("cloud");
    f.meaning.consent(f.project).unwrap();
    f.prepare().await.unwrap();
    let [reports, letters] = asked;
    (f, reports, letters)
}

/// The titles of the documents an answer was sent passages of.
fn sent_from(answer: &ProjectAnswer) -> Vec<&str> {
    let mut titles: Vec<&str> = answer.passages.iter().map(|p| p.title.as_str()).collect();
    titles.dedup();
    titles
}

/// The same question asked of another collection between the price and the answer (#633): the
/// answer is written from the passages it was priced on, those of the search it names.
#[tokio::test]
async fn an_answer_is_written_from_the_search_it_names_whatever_is_searched_since() {
    let answerer = Answerer::new("answers", Reach::Cloud);
    let (f, reports, letters) = two_collections(&answerer).await;
    let first = f.meaning.search(f.project, reports).await.unwrap();
    let priced = f
        .meaning
        .answer_estimate(f.project, &asking(&first, "answers"))
        .unwrap();
    let second = f.meaning.search(f.project, letters).await.unwrap();
    assert_ne!(first.id, second.id);

    let answer = f
        .meaning
        .answer(f.project, asking(&first, "answers"))
        .await
        .unwrap();
    assert_eq!(sent_from(&answer), ["Report"]);
    assert_eq!(answer.passages.len(), priced.passages as usize);
    assert!(answerer.sent.lock().unwrap()[0].0.contains("of the report"));
    // The other collection's passages are others: answered apart, and paid for.
    let other = f
        .meaning
        .answer(f.project, asking(&second, "answers"))
        .await
        .unwrap();
    assert_eq!(sent_from(&other), ["Letter"]);
    assert!(!other.cached);
    assert!(!answerer.sent.lock().unwrap()[1].0.contains("of the report"));
}

/// Two searches of one question asked one after the other, the first ending last, as the
/// interface drops its results: the answer asked of the second is written from the second.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn searches_that_end_in_another_order_keep_their_own_passages() {
    let answerer = Answerer::new("answers", Reach::Cloud);
    let (f, reports, letters) = two_collections(&answerer).await;
    let (entered, at_work) = std::sync::mpsc::channel();
    let (end, ended) = std::sync::mpsc::channel::<()>();
    let ended = Mutex::new(Some(ended));
    f.cloud.after_call(move |_| {
        // The first question alone waits, until the second has its results.
        let first = ended.lock().unwrap().take();
        if let Some(ended) = first {
            entered.send(()).unwrap();
            let _ = ended.recv_timeout(Duration::from_secs(10));
        }
    });
    let meaning = f.meaning.clone();
    let project = f.project;
    let late = tokio::spawn(async move { meaning.search(project, reports).await.unwrap() });
    at_work.recv_timeout(Duration::from_secs(10)).unwrap();
    let shown = f.meaning.search(f.project, letters).await.unwrap();
    end.send(()).unwrap();
    let dropped = late.await.unwrap();

    let answer = f
        .meaning
        .answer(f.project, asking(&shown, "answers"))
        .await
        .unwrap();
    assert_eq!(sent_from(&answer), ["Letter"]);
    let answer = f
        .meaning
        .answer(f.project, asking(&dropped, "answers"))
        .await
        .unwrap();
    assert_eq!(sent_from(&answer), ["Report"]);
}

#[tokio::test]
async fn the_passages_of_a_project_s_last_searches_only_are_kept() {
    let answerer = Answerer::new("answers", Reach::Cloud);
    let f = prepared(&answerer).await;
    let first = f.meaning.search(f.project, ask("mosque")).await.unwrap();
    let mut found = Vec::new();
    for _ in 0..SEARCHES_KEPT {
        found.push(f.meaning.search(f.project, ask("mosque")).await.unwrap());
    }
    let estimate = |view: &MeaningView| {
        f.meaning
            .answer_estimate(f.project, &asking(view, "answers"))
    };
    assert_eq!(
        estimate(&first).err().unwrap().code(),
        "meaning.search_first"
    );
    assert!(found.iter().all(|view| estimate(view).is_ok()));
}

#[tokio::test]
async fn an_answer_is_written_from_the_passages_found_checked_kept_and_paid_for_once() {
    let answerer = Answerer::new("answers", Reach::Cloud);
    let f = prepared(&answerer).await;
    let found = f.meaning.search(f.project, ask(" mosque ")).await.unwrap();
    let listed: usize = found.documents.iter().map(|d| d.passages.len()).sum();

    let estimate = f
        .meaning
        .answer_estimate(f.project, &asking(&found, "answers"))
        .unwrap();
    assert_eq!(estimate.passages as usize, listed);
    assert_eq!(estimate.documents, 1);
    assert!(estimate.chars > 100);
    assert!(estimate.usd.is_some_and(|u| u > 0.0));
    assert!(!estimate.offline && !estimate.cached);

    answerer.script(&[answered()]);
    let answer = f
        .meaning
        .answer(f.project, asking(&found, "answers"))
        .await
        .unwrap();
    // Sent: the passages numbered, the question with them; nothing else of the documents.
    let (input, request) = answerer.sent.lock().unwrap()[0].clone();
    assert!(input.starts_with("[1] Page "), "{input}");
    assert!(input.contains("\n[2] Page "), "{input}");
    assert!(!input.contains("Report"), "no title is sent");
    assert!(request.ends_with("The researcher's question: mosque"));

    assert!(answer.answered);
    assert_eq!(answer.outcome, AnswerOutcome::Answered);
    assert_eq!(answer.passages.len(), listed);
    assert_eq!(answer.passages[0].number, 1);
    assert_eq!(answer.passages[0].title, "Report");
    assert_eq!(answer.sentences.len(), 1);
    let quote = &answer.sentences[0].quotes[0];
    assert_eq!(quote.passage, 1);
    assert_eq!(quote.quote, "the mosque, the school and the market");
    assert!(
        quote.hit.term.starts_with("the mosque"),
        "{}",
        quote.hit.term
    );
    assert_eq!(quote.hit.index, answer.passages[0].passage.hit.index);
    assert_eq!(answer.unchecked, ["The mosque was built by traders."]);
    assert_eq!(answer.left_out, 1);
    assert!(answer.cost_usd.is_some_and(|c| c > 0.0));
    assert!(!answer.cached);
    let paid = lines(&f, SpendingKind::Answer);
    assert_eq!(paid.len(), 1);
    assert_eq!(paid[0].project_name.as_deref(), Some("Presse"));
    assert_eq!(paid[0].job_id, None);

    // Asked again, after a restart as much as now: the answer kept, at no cost.
    let again = f
        .meaning
        .answer(f.project, asking(&found, "answers"))
        .await
        .unwrap();
    assert!(again.cached);
    assert_eq!(again.cost_usd, None);
    assert_eq!(again.sentences, answer.sentences);
    assert_eq!(again.unchecked, answer.unchecked);
    assert_eq!(answerer.calls(), 1);
    assert_eq!(lines(&f, SpendingKind::Answer).len(), 1);
    assert!(
        f.meaning
            .answer_estimate(f.project, &asking(&found, "answers"))
            .unwrap()
            .cached
    );
}

#[tokio::test]
async fn an_answer_on_this_computer_with_no_price_says_no_cost_rather_than_nothing() {
    let here = Answerer::new("nearby", Reach::ThisComputer);
    let providers: Vec<Arc<dyn Provider>> = vec![here.clone()];
    let mut priced = catalog(&["nearby"]);
    for model in priced.models.iter_mut().filter(|m| m.id == "nearby-1") {
        model.pricing.input_per_mtok = Some(0.0);
        model.pricing.output_per_mtok = Some(0.0);
    }
    let f = fixture_with(3, providers, priced);
    f.choose("cloud");
    f.meaning.consent(f.project).unwrap();
    f.prepare().await.unwrap();
    let found = f.meaning.search(f.project, ask("mosque")).await.unwrap();

    let estimate = f
        .meaning
        .answer_estimate(f.project, &asking(&found, "nearby"))
        .unwrap();
    assert!(estimate.offline);
    assert_eq!(estimate.usd, None);
    here.script(&[answered()]);
    let answer = f
        .meaning
        .answer(f.project, asking(&found, "nearby"))
        .await
        .unwrap();
    // Not *Cost: $0.000*, as the run by hand of 10 December 2026 showed it (#418).
    assert_eq!(answer.cost_usd, None);
    assert!(!answer.cached);
}

#[tokio::test]
async fn passages_that_do_not_answer_are_said_not_to() {
    let answerer = Answerer::new("answers", Reach::Cloud);
    let f = prepared(&answerer).await;
    let found = f.meaning.search(f.project, ask("mosque")).await.unwrap();
    answerer.script(&[json!({"answered": "no", "sentences": []})]);
    let answer = f
        .meaning
        .answer(f.project, asking(&found, "answers"))
        .await
        .unwrap();
    assert!(!answer.answered);
    assert_eq!(answer.outcome, AnswerOutcome::ModelSaidNo);
    assert!(answer.sentences.is_empty() && answer.unchecked.is_empty());
}

#[tokio::test]
async fn a_stop_mid_call_leaves_the_answer_to_come_and_asking_again_costs_nothing() {
    let answerer = Answerer::new("answers", Reach::Cloud);
    let f = prepared(&answerer).await;
    let found = f.meaning.search(f.project, ask("mosque")).await.unwrap();
    answerer.script(&[answered()]);
    *answerer.delay.lock().unwrap() = Duration::from_millis(300);
    let meaning = f.meaning.clone();
    let project = f.project;
    let asked = asking(&found, "answers");
    let waiting = tokio::spawn(async move { meaning.answer(project, asked).await });
    tokio::time::sleep(Duration::from_millis(100)).await;
    f.meaning.cancel_answer("asked");
    let stopped = waiting.await.unwrap();
    assert_eq!(stopped.err().unwrap().code(), "provider.interrupted");
    // The call went on and its answer was kept.
    tokio::time::sleep(Duration::from_millis(500)).await;
    let again = f
        .meaning
        .answer(f.project, asking(&found, "answers"))
        .await
        .unwrap();
    assert!(again.cached);
    assert_eq!(answerer.calls(), 1);
    assert_eq!(lines(&f, SpendingKind::Answer).len(), 1);
}

/// Asked again at once after a stop, while the first call still runs: the second ask waits for
/// that call and takes its answer, and nothing is paid twice.
#[tokio::test]
async fn asking_again_while_the_stopped_call_runs_waits_for_it_and_pays_once() {
    let answerer = Answerer::new("answers", Reach::Cloud);
    let f = prepared(&answerer).await;
    let found = f.meaning.search(f.project, ask("mosque")).await.unwrap();
    answerer.script(&[answered(), answered()]);
    *answerer.delay.lock().unwrap() = Duration::from_millis(300);
    let meaning = f.meaning.clone();
    let project = f.project;
    let asked = asking(&found, "answers");
    let waiting = tokio::spawn(async move { meaning.answer(project, asked).await });
    tokio::time::sleep(Duration::from_millis(100)).await;
    f.meaning.cancel_answer("asked");
    let stopped = waiting.await.unwrap();
    assert_eq!(stopped.err().unwrap().code(), "provider.interrupted");
    // At once, the first call still under way.
    let again = f
        .meaning
        .answer(f.project, asking(&found, "answers"))
        .await
        .unwrap();
    assert!(again.cached);
    assert_eq!(answerer.calls(), 1);
    assert_eq!(lines(&f, SpendingKind::Answer).len(), 1);
}

/// A broken answer billed past the month's ceiling: the next attempt is not sent.
#[tokio::test]
async fn a_refused_answer_that_reaches_the_ceiling_is_not_tried_again() {
    let answerer = Answerer::new("answers", Reach::Cloud);
    let f = prepared(&answerer).await;
    let found = f.meaning.search(f.project, ask("mosque")).await.unwrap();
    // The ceiling just above what the month has spent: the first refused answer passes it.
    let spent = kalamu_core::JobStore::spent_this_month(f.store.as_ref(), &[]).unwrap();
    f.meaning.engine.set_spending_rules(SpendingRules {
        month_ceiling_usd: Some(spent + 1e-9),
        ..SpendingRules::default()
    });
    let broken = || ProviderError::InvalidAnswer {
        reason: "not JSON".into(),
        usage: Usage {
            input_tokens: 4_000,
            output_tokens: 100,
            ..Usage::default()
        },
    };
    answerer
        .errors
        .lock()
        .unwrap()
        .extend([broken(), broken(), broken()]);
    let failed = f.meaning.answer(f.project, asking(&found, "answers")).await;
    assert_eq!(failed.err().unwrap().code(), "spending.month_ceiling");
    assert_eq!(answerer.calls(), 1);
    assert_eq!(lines(&f, SpendingKind::Refused).len(), 1);
}

#[tokio::test]
async fn a_broken_answer_is_asked_again_and_billed_as_refused_and_none_kept_when_all_fail() {
    let answerer = Answerer::new("answers", Reach::Cloud);
    let f = prepared(&answerer).await;
    let found = f.meaning.search(f.project, ask("mosque")).await.unwrap();
    let broken = || ProviderError::InvalidAnswer {
        reason: "not JSON".into(),
        usage: Usage {
            input_tokens: 4_000,
            output_tokens: 100,
            ..Usage::default()
        },
    };
    answerer
        .errors
        .lock()
        .unwrap()
        .extend([broken(), broken(), broken()]);
    let failed = f.meaning.answer(f.project, asking(&found, "answers")).await;
    assert_eq!(failed.err().unwrap().code(), "provider.invalid_answer");
    assert_eq!(answerer.calls(), 3);
    let refused = lines(&f, SpendingKind::Refused);
    assert_eq!(refused.len(), 3);
    assert_eq!(refused[0].project_name.as_deref(), Some("Presse"));
    assert!(lines(&f, SpendingKind::Answer).is_empty());
    // Nothing kept: asking again calls again.
    answerer.script(&[answered()]);
    let answer = f
        .meaning
        .answer(f.project, asking(&found, "answers"))
        .await
        .unwrap();
    assert!(!answer.cached);
    assert_eq!(answerer.calls(), 4);
}

#[tokio::test]
async fn nothing_is_sent_once_the_months_ceiling_is_reached() {
    let answerer = Answerer::new("answers", Reach::Cloud);
    let f = prepared(&answerer).await;
    let found = f.meaning.search(f.project, ask("mosque")).await.unwrap();
    // What preparing cost is this month's spending already.
    f.meaning.engine.set_spending_rules(SpendingRules {
        month_ceiling_usd: Some(1e-12),
        ..SpendingRules::default()
    });
    let refused = f.meaning.answer(f.project, asking(&found, "answers")).await;
    assert_eq!(refused.err().unwrap().code(), "spending.month_ceiling");
    assert_eq!(answerer.calls(), 0);
}
