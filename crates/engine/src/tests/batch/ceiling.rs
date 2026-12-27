//! Economy mode keeps to a ceiling, a job's or the month's: a batch is paid only when its
//! answers come back, so what it is estimated to cost counts from the moment its pages are
//! gathered, and it holds only the pages the ceiling leaves room for. The rest waits for what
//! the batches out really cost.

use kalamu_catalog::Pricing;
use kalamu_core::JobHold;

use super::*;
use crate::in_flight::Check;

/// What a page costs in a batch here, as estimated and as billed.
const PAGE: f64 = 0.001;

/// Puts the stand-in's model in the catalogue at `pricing`, half off in a batch.
fn price(engine: &Engine, pricing: Pricing) {
    let batched = Pricing {
        batch_discount: Some(0.5),
        ..pricing
    };
    price_of(engine, "batchy", "batchy-model", batched);
}

fn price_of(engine: &Engine, provider: &str, id: &str, pricing: Pricing) {
    let mut catalog = kalamu_catalog::Catalog::clone(&engine.catalog());
    let mut model = catalog
        .models
        .iter()
        .find(|m| m.id == "gemini-3.8-flash")
        .cloned()
        .unwrap_or_else(|| panic!("a priced model"));
    model.provider = ProviderId::new(provider);
    model.id = id.into();
    model.pricing = pricing;
    catalog.models.push(model);
    engine.set_catalog(catalog);
}

/// Priced by the page, so that a page costs just what it was estimated at.
fn by_the_page() -> Pricing {
    Pricing {
        per_page: Some(2.0 * PAGE),
        ..Pricing::default()
    }
}

/// Priced by the token, so that a page is estimated at several times what a stand-in bills:
/// [`CALL`] sent at once, half of it in a batch.
fn by_the_token() -> Pricing {
    Pricing {
        input_per_mtok: Some(1.0),
        output_per_mtok: Some(10.0),
        ..Pricing::default()
    }
}

/// What a page sent at once is billed at [`by_the_token`]: 1,000 tokens read and 100 written.
const CALL: f64 = 0.002;

/// An economy engine whose batches hold two pages at [`PAGE`] each.
fn priced() -> Economy {
    let e = economy();
    price(&e.f.engine, by_the_page());
    e
}

fn ceiling(e: &Economy, job: &Job, usd: Option<f64>) {
    e.f.engine
        .set_job_ceiling(job.id, usd)
        .unwrap_or_else(|e| panic!("{e}"));
}

fn month(e: &Economy, usd: f64) {
    e.f.engine.set_spending_rules(crate::SpendingRules {
        default_ceiling_usd: None,
        pause_past_estimate: false,
        month_ceiling_usd: Some(usd),
    });
}

fn hold(e: &Economy, job: &Job) -> Option<JobHold> {
    let jobs = e.f.engine.jobs().unwrap_or_default();
    jobs.into_iter()
        .find(|j| j.id == job.id)
        .and_then(|j| j.hold)
}

fn cost(e: &Economy, job: &Job) -> f64 {
    e.f.store.spent(job.id).unwrap_or_default()
}

/// Long enough for a run to send more, were it to.
async fn a_while() {
    tokio::time::sleep(Duration::from_millis(400)).await;
}

#[tokio::test]
async fn a_batch_holds_only_the_pages_its_jobs_ceiling_leaves_room_for() {
    let e = priced();
    let job = e.job(10, Pace::Economy);
    ceiling(&e, &job, Some(4.5 * PAGE));
    assert_eq!(e.f.run(job.id).await, JobStatus::Paused);
    // Four pages fit; the fifth goes alone, as one call always may below a ceiling.
    assert_eq!(e.batchy.pages_sent(), vec![1, 2, 3, 4, 5]);
    assert!((cost(&e, &job) - 5.0 * PAGE).abs() < 1e-9);
    assert!(matches!(hold(&e, &job), Some(JobHold::Ceiling { .. })));
    let pieces = e.f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(count(&pieces, PieceStatus::Done), 5);
    assert_eq!(count(&pieces, PieceStatus::Pending), 5);
    assert_eq!(e.f.engine.calls_in_flight(), 0, "every estimate given back");

    // Without a ceiling, the pages left go, each once.
    ceiling(&e, &job, None);
    assert_eq!(e.f.run(job.id).await, JobStatus::Completed);
    assert_eq!(e.batchy.pages_sent(), (1..=10).collect::<Vec<_>>());
    assert!((cost(&e, &job) - 10.0 * PAGE).abs() < 1e-9);
}

/// Whether each batch waited for, in the events heard so far, says that the rest of its job
/// waits for it.
fn rest_waits(events: &mut tokio::sync::broadcast::Receiver<ProgressEvent>) -> Vec<bool> {
    let mut said = Vec::new();
    loop {
        match events.try_recv() {
            Ok(ProgressEvent::BatchWaiting { rest_waits, .. }) => said.push(rest_waits),
            Ok(_) | Err(tokio::sync::broadcast::error::TryRecvError::Lagged(_)) => {}
            Err(_) => return said,
        }
    }
}

/// A job whose pages are all with the provider has nothing else to wait for them.
#[tokio::test]
async fn a_job_sent_whole_says_nothing_of_a_rest() {
    let e = priced();
    e.batchy.working_polls.store(3, Ordering::SeqCst);
    let mut events = e.f.engine.subscribe();
    let job = e.job(4, Pace::Economy);
    assert_eq!(e.f.run(job.id).await, JobStatus::Completed);
    let said = rest_waits(&mut events);
    assert!(!said.is_empty() && !said.contains(&true), "{said:?}");
}

/// The room a batch leaves by costing less than its estimate is used by the next one: a job
/// whose real cost stays under its ceiling is finished, not paused at what it was estimated to
/// cost.
#[tokio::test]
async fn pages_that_cost_less_than_estimated_leave_room_for_the_next_batch() {
    let e = economy();
    price(&e.f.engine, by_the_token());
    e.batchy.max_items.store(1_000, Ordering::SeqCst);
    let job = e.job(8, Pace::Economy);
    ceiling(&e, &job, Some(8.5 * PAGE));
    assert_eq!(e.f.run(job.id).await, JobStatus::Completed);
    assert_eq!(e.batchy.pages_sent(), (1..=8).collect::<Vec<_>>());
    assert!(e.batchy.submitted() > 1, "one batch after another");
    assert!((cost(&e, &job) - 8.0 * PAGE).abs() < 1e-9);
}

/// What the batches out are estimated to cost is counted while they are out, before and after
/// a restart, and a job waiting for them lets the computer sleep.
#[tokio::test]
async fn nothing_more_is_sent_while_the_batches_out_fill_the_ceiling() {
    let mut e = priced();
    e.batchy.working_polls.store(usize::MAX, Ordering::SeqCst);
    let job = e.job(10, Pace::Economy);
    ceiling(&e, &job, Some(4.5 * PAGE));
    let mut events = e.start_until_waiting(job.id, 2).await;
    a_while().await;
    assert_eq!(e.batchy.pages_sent(), vec![1, 2, 3, 4]);
    assert_eq!(*e.f.engine.awake().borrow(), 0, "the computer may sleep");
    assert_eq!(
        rest_waits(&mut events).last(),
        Some(&true),
        "the job's page says that its other pages wait"
    );
    e.f.engine.pause(job.id);
    assert_eq!(e.finish(job.id, events).await, JobStatus::Paused);
    assert_eq!(
        e.f.engine.calls_in_flight(),
        0,
        "a paused job holds nothing"
    );

    // Relaunched: the batches the provider still holds count from the start.
    e.f.engine = engine(e.f.store.clone(), e.batchy.clone());
    price(&e.f.engine, by_the_page());
    let events = e.f.engine.subscribe();
    e.f.engine.start(job.id).unwrap_or_else(|e| panic!("{e}"));
    a_while().await;
    assert_eq!(e.batchy.pages_sent(), vec![1, 2, 3, 4]);

    e.batchy.working_polls.store(0, Ordering::SeqCst);
    assert_eq!(e.finish(job.id, events).await, JobStatus::Paused);
    assert_eq!(e.batchy.pages_sent(), vec![1, 2, 3, 4, 5]);
    assert!(matches!(hold(&e, &job), Some(JobHold::Ceiling { .. })));
}

/// The month's ceiling counts what every job's batches hold as spent: another job does not wait
/// a day for them, it goes on while there is room, then pauses saying why.
#[tokio::test]
async fn a_months_ceiling_counts_the_batches_of_every_job() {
    let e = priced();
    let first = e.job(4, Pace::Economy);
    let economy = e.job_of("letters.pdf", 5, Pace::Economy);
    let at_once = e.job_of("reports.pdf", 5, Pace::Fast);
    month(&e, 4.0 * PAGE);
    e.batchy.working_polls.store(usize::MAX, Ordering::SeqCst);
    let events = e.start_until_waiting(first.id, 2).await;
    // The four pages out reach it: nothing of the two others is sent.
    for job in [&economy, &at_once] {
        assert_eq!(e.f.run(job.id).await, JobStatus::Paused);
        match hold(&e, job) {
            Some(JobHold::Month {
                limit_usd,
                spent_usd,
                batches_usd: Some(batches),
            }) => {
                assert!((limit_usd - 4.0 * PAGE).abs() < 1e-9 && spent_usd == 0.0);
                assert!((batches - 4.0 * PAGE).abs() < 1e-9, "{batches}");
            }
            other => panic!("{other:?}"),
        }
    }
    assert_eq!(e.batchy.submitted(), 2, "the first job's two batches alone");
    assert_eq!(e.batchy.calls.load(Ordering::SeqCst), 0);

    // Raised, there is room for the other pages while the batches are still out.
    month(&e, 20.0 * PAGE);
    assert_eq!(e.f.run(at_once.id).await, JobStatus::Completed);
    assert_eq!(e.batchy.calls.load(Ordering::SeqCst), 5);

    e.batchy.working_polls.store(0, Ordering::SeqCst);
    assert_eq!(e.finish(first.id, events).await, JobStatus::Completed);
    assert_eq!(e.f.run(economy.id).await, JobStatus::Completed);
    assert_eq!(e.f.engine.calls_in_flight(), 0);
}

/// Pages in another job's batch whose cost cannot be estimated say nothing of the month's
/// ceiling, however near or far: a job beside it sends its own.
#[tokio::test]
async fn a_batch_of_unknown_cost_holds_back_no_other_job() {
    let e = priced();
    let job = e.job(3, Pace::Fast);
    month(&e, 100.0 * PAGE);
    let elsewhere = JobId::new();
    let limits = kalamu_core::JobLimits::default();
    let out = e.f.engine.check_to_send(
        elsewhere,
        &limits,
        &Mutex::new(0.0),
        &Default::default(),
        None,
        true,
    );
    let Check::Send(out) = out else {
        panic!("a piece alone always goes");
    };
    assert_eq!(e.f.run(job.id).await, JobStatus::Completed);
    drop(out);
}

/// A batch sent before Kalamu recorded its estimate counts its share of the job's: it neither
/// goes uncounted nor holds back what there is room for.
#[tokio::test]
async fn a_batch_sent_before_its_estimate_was_recorded_counts_its_share_of_the_jobs() {
    let e = priced();
    e.batchy.working_polls.store(usize::MAX, Ordering::SeqCst);
    let job = e.job(10, Pace::Economy);
    ceiling(&e, &job, Some(4.5 * PAGE));
    let events = e.start_until_waiting(job.id, 2).await;
    e.f.engine.pause(job.id);
    assert_eq!(e.finish(job.id, events).await, JobStatus::Paused);
    for mut batch in e.f.store.batches(job.id).unwrap_or_default() {
        let estimate = batch.estimate_usd.take().unwrap_or_default();
        assert!((estimate - 2.0 * PAGE).abs() < 1e-9, "{estimate}");
        e.f.store
            .put_batch(&batch)
            .unwrap_or_else(|e| panic!("{e}"));
    }

    // Four pages of ten out, room for two more.
    ceiling(&e, &job, Some(6.5 * PAGE));
    let events = e.start_until_waiting(job.id, 3).await;
    a_while().await;
    assert_eq!(e.batchy.pages_sent(), (1..=6).collect::<Vec<_>>());
    e.f.engine.cancel(job.id);
    assert_eq!(e.finish(job.id, events).await, JobStatus::Cancelled);
    assert_eq!(e.f.engine.calls_in_flight(), 0);
}

/// The key stops working while the run waits for its batches to make room: the job pauses, its
/// batches kept to be collected, rather than wait for ever.
#[tokio::test]
async fn a_key_refused_while_waiting_for_room_pauses_the_job() {
    let e = priced();
    *e.batchy
        .poll_error
        .lock()
        .unwrap_or_else(|p| p.into_inner()) =
        Some(ProviderError::QuotaExhausted("no credit left".into()));
    let job = e.job(10, Pace::Economy);
    ceiling(&e, &job, Some(4.5 * PAGE));
    assert_eq!(e.f.run(job.id).await, JobStatus::Paused);
    assert_eq!(e.batchy.pages_sent(), vec![1, 2, 3, 4]);
    let pieces = e.f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(count(&pieces, PieceStatus::Submitted), 4);
    assert_eq!(e.f.engine.calls_in_flight(), 0);

    // Paid again: collected, and the job stops at its ceiling.
    *e.batchy
        .poll_error
        .lock()
        .unwrap_or_else(|p| p.into_inner()) = None;
    assert_eq!(e.f.run(job.id).await, JobStatus::Paused);
    assert_eq!(e.batchy.pages_sent(), vec![1, 2, 3, 4, 5]);
    assert!(matches!(hold(&e, &job), Some(JobHold::Ceiling { .. })));
}

/// A project is kept on this computer while one of its jobs waits for its batches: they are
/// collected, and nothing more is sent.
#[tokio::test]
async fn a_job_whose_project_is_kept_while_its_batches_are_out_sends_no_more() {
    let e = priced();
    let projects = kalamu_projects::Projects::new(e.f.store.clone(), e.f.store.clone());
    e.f.engine.set_source_documents(Arc::new(projects.clone()));
    let project = projects
        .create("Entretiens", "")
        .unwrap_or_else(|e| panic!("{e}"));
    e.batchy.working_polls.store(usize::MAX, Ordering::SeqCst);
    let job = e.job(10, Pace::Economy);
    projects
        .link_job(project.id, job.id, None)
        .unwrap_or_else(|e| panic!("{e}"));
    ceiling(&e, &job, Some(4.5 * PAGE));
    let events = e.start_until_waiting(job.id, 2).await;
    projects
        .set_kept_here(project.id, true)
        .unwrap_or_else(|e| panic!("{e}"));
    e.batchy.working_polls.store(0, Ordering::SeqCst);
    assert_eq!(e.finish(job.id, events).await, JobStatus::Paused);
    assert_eq!(e.batchy.pages_sent(), vec![1, 2, 3, 4]);
    let pieces = e.f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(
        count(&pieces, PieceStatus::Done),
        4,
        "what came back is kept"
    );
    assert!(matches!(
        e.f.engine.start(job.id),
        Err(EngineError::KeptHere { .. })
    ));
}

/// Consent withdrawn meanwhile stops the job the same way, saying which provider needs it.
#[tokio::test]
async fn a_job_whose_consent_is_withdrawn_while_its_batches_are_out_sends_no_more() {
    let mut e = economy();
    let (engine, consents) = asking_engine(
        e.f.store.clone(),
        vec![e.batchy.clone()],
        kalamu_catalog::Catalog::bundled(),
        EngineConfig {
            batch_poll: Duration::from_millis(10),
            ..test_config(e.f.dir.path())
        },
    );
    e.f.engine = engine;
    price(&e.f.engine, by_the_page());
    e.batchy.working_polls.store(usize::MAX, Ordering::SeqCst);
    let job = e.job(10, Pace::Economy);
    ceiling(&e, &job, Some(4.5 * PAGE));
    let events = e.start_until_waiting(job.id, 2).await;
    consents.only(&[]);
    e.batchy.working_polls.store(0, Ordering::SeqCst);
    assert_eq!(e.finish(job.id, events).await, JobStatus::Paused);
    assert_eq!(e.batchy.pages_sent(), vec![1, 2, 3, 4]);
    assert_eq!(
        hold(&e, &job),
        Some(JobHold::NoConsent {
            provider: ProviderId::new("batchy")
        })
    );
}

/// Nor does a batch go for pages a comparison seemed to have the answers for, whose model has
/// since become another under the same name: its provider is asked about first
/// (`tests/identity/asked_about.rs` holds the same for pages sent one by one).
#[tokio::test]
async fn a_batch_of_pages_read_again_is_not_sent_without_consent() {
    let mut e = economy();
    let (engine, consents) = asking_engine(
        e.f.store.clone(),
        vec![Fake::new(), e.batchy.clone()],
        kalamu_catalog::Catalog::bundled(),
        EngineConfig {
            batch_poll: Duration::from_millis(10),
            ..test_config(e.f.dir.path())
        },
    );
    e.f.engine = engine;
    let now = |digest| *e.batchy.digest.lock().unwrap_or_else(|p| p.into_inner()) = Some(digest);
    now("aa");
    let first = e.job(4, Pace::Economy);
    assert_eq!(e.f.run(first.id).await, JobStatus::Completed);
    assert_eq!(e.batchy.pages_sent(), [1, 2, 3, 4]);

    now("bb");
    let job =
        e.f.engine
            .compare_job(crate::CompareRequest {
                job: first.id,
                provider: ProviderId::new("fake"),
                model: "fake-model".into(),
                preset_id: None,
                options: None,
                sources: None,
                name: "Comparison".into(),
            })
            .unwrap_or_else(|e| panic!("{e}"));
    consents.only(&["fake"]);
    assert_eq!(e.f.run(job.id).await, JobStatus::Paused);
    assert_eq!(e.batchy.pages_sent(), [1, 2, 3, 4], "nothing sent");
    let provider = ProviderId::new("batchy");
    assert_eq!(hold(&e, &job), Some(JobHold::NoConsent { provider }));
    assert!(matches!(
        e.f.engine.start(job.id),
        Err(EngineError::Consent { provider, .. }) if provider.as_str() == "batchy"
    ));

    consents.all();
    assert_eq!(e.f.run(job.id).await, JobStatus::Completed);
    assert_eq!(e.batchy.pages_sent(), [1, 1, 2, 2, 3, 3, 4, 4]);
}

/// A text of six passages, each with `word` in it.
fn passages(word: &str) -> String {
    (0..6)
        .map(|n| {
            let body = "Il a parlé du marché. ".repeat(400);
            format!("Passage {n} {word}. {body}\n\n")
        })
        .collect()
}

/// A correction of [`passages`] kept at `path`, at `pace`.
fn correction(e: &Economy, path: &std::path::Path, pace: Pace) -> Job {
    std::fs::write(path, passages("un")).unwrap_or_else(|e| panic!("{e}"));
    let source = kalamu_media::inspect(path, None).unwrap_or_else(|e| panic!("{e}"));
    let mut new = e.new_job(vec![source], pace);
    new.task = Task::TextCorrection;
    e.f.engine
        .create_job(new)
        .unwrap_or_else(|e| panic!("create job: {e}"))
}

/// Checks that `sent` of the job's passages were read, and the others refused as changed.
fn refused_since(e: &Economy, job: &Job, sent: usize) {
    let pieces = e.f.store.pieces(job.id).unwrap_or_default();
    assert!(
        sent > 0 && sent < pieces.len(),
        "{sent} of {}",
        pieces.len()
    );
    assert_eq!(count(&pieces, PieceStatus::Done), sent);
    let refused: Vec<_> = pieces
        .iter()
        .filter(|p| p.status == PieceStatus::Failed)
        .filter_map(|p| p.reason.as_ref().map(|r| r.id.as_str()))
        .collect();
    assert_eq!(refused, vec!["media.changed"; pieces.len() - sent]);
}

/// A file edited while the job waits for its first batches: its other passages would be kept as
/// the answers of the text that was added, so they are refused rather than sent.
#[tokio::test]
async fn a_file_changed_between_two_batches_is_not_sent_as_the_one_added() {
    let e = economy();
    price(&e.f.engine, by_the_token());
    e.batchy.max_items.store(1_000, Ordering::SeqCst);
    e.batchy.working_polls.store(usize::MAX, Ordering::SeqCst);
    // A passage has no page number, which the stand-in would take for the page to refuse.
    e.batchy.refused.store(u32::MAX, Ordering::SeqCst);
    e.batchy.blocked.store(u32::MAX, Ordering::SeqCst);
    let path = e.f.dir.path().join("entretien.txt");
    let job = correction(&e, &path, Pace::Economy);
    let limits =
        e.f.engine
            .limits_for_run(&job)
            .unwrap_or_else(|e| panic!("{e}"));
    ceiling(&e, &job, limits.estimate_usd.map(|usd| usd * 0.55));
    let events = e.start_until_waiting(job.id, 1).await;
    let sent = e.batchy.pages_sent().len();
    std::fs::write(&path, passages("deux")).unwrap_or_else(|e| panic!("{e}"));
    e.batchy.working_polls.store(0, Ordering::SeqCst);
    e.finish(job.id, events).await;
    assert_eq!(e.batchy.pages_sent().len(), sent, "nothing of the new text");
    refused_since(&e, &job, sent);
}

/// The same of a job sent at once, whose file is edited while its first passage is read.
#[tokio::test]
async fn a_file_changed_after_its_first_passage_is_not_sent_as_the_one_added() {
    let mut e = economy();
    e.f.engine = test_engine(
        e.f.store.clone(),
        vec![e.batchy.clone()],
        kalamu_catalog::Catalog::bundled(),
        EngineConfig {
            concurrency: 1,
            ..test_config(e.f.dir.path())
        },
    );
    let path = e.f.dir.path().join("entretien.txt");
    let job = correction(&e, &path, Pace::Fast);
    let edited = move || {
        std::fs::write(&path, passages("deux")).unwrap_or_else(|e| panic!("{e}"));
    };
    *e.batchy
        .at_first_call
        .lock()
        .unwrap_or_else(|p| p.into_inner()) = Some(Box::new(edited));
    e.f.run(job.id).await;
    let sent = e.batchy.calls.load(Ordering::SeqCst);
    refused_since(&e, &job, sent);
}

/// An engine with a second provider beside the one that batches, at `pricing`, and a job
/// comparing the two over `pages` pages in economy mode.
fn compared(
    other: Arc<dyn Provider>,
    models: &[(&str, Pricing)],
    pricing: Pricing,
    pages: usize,
    task: Task,
    options: kalamu_core::SetupOptions,
) -> (Economy, Job) {
    let mut e = economy();
    let provider = other.id();
    e.f.engine = test_engine(
        e.f.store.clone(),
        vec![other, e.batchy.clone()],
        kalamu_catalog::Catalog::bundled(),
        EngineConfig {
            batch_poll: Duration::from_millis(10),
            ..test_config(e.f.dir.path())
        },
    );
    price(&e.f.engine, pricing);
    for (model, pricing) in models {
        price_of(&e.f.engine, provider.as_str(), model, pricing.clone());
    }
    let setup = |provider: ProviderId, model: &str, options| SetupRequest {
        question_set: None,
        provider,
        model: model.into(),
        preset_id: (task == Task::Analysis).then(|| "analysis.register".into()),
        label: None,
        options,
        merge: None,
    };
    let job =
        e.f.engine
            .create_job(NewJob {
                name: "Compared".into(),
                task,
                sources: vec![e.f.pdf("register.pdf", pages)],
                setups: models
                    .iter()
                    .map(|(model, _)| setup(provider.clone(), model, options.clone()))
                    .chain([setup(
                        ProviderId::new("batchy"),
                        "batchy-model",
                        Default::default(),
                    )])
                    .collect(),
                settings: JobSettings {
                    pace: Pace::Economy,
                    ..JobSettings::default()
                },
                output: OutputSettings {
                    formats: vec![ExportFormat::Json],
                    ..Default::default()
                },
            })
            .unwrap_or_else(|e| panic!("create job: {e}"));
    (e, job)
}

/// What a page of the comparison is estimated to cost: sent at once by its first set-up, and
/// in a batch by its second.
fn estimates(e: &Economy, job: &Job) -> (f64, f64) {
    let source = &job.sources[0];
    let pages = source.page_count.unwrap_or(1) as usize;
    let plan = crate::plan::SourcePlan::Shared(vec![kalamu_core::PieceRef::page(1); pages]);
    let unit = crate::group::Unit::Chain(Arc::new(job.setups[0].clone()), Vec::new());
    let costs = e.f.engine.source_costs(job, source, &plan);
    costs
        .unit(&unit)
        .zip(costs.batched(job.setups[job.setups.len() - 1].id))
        .unwrap_or_else(|| panic!("a page's estimates"))
}

/// Two models compared, one through batches and one that has none: they share the ceiling, and
/// a page sent at once waits for the batches when they hold the room.
#[tokio::test]
async fn pages_sent_at_once_beside_a_batch_share_the_ceiling_with_it() {
    let fake = Fake::new();
    let (e, job) = compared(
        fake.clone(),
        &[("priced-model", by_the_token())],
        by_the_page(),
        6,
        Task::TextExtraction,
        Default::default(),
    );
    // Six pages in batches, and one sent at once would pass it with them: it waits for them,
    // then goes, and so do those after it until the job has cost this much.
    let limit = 6.0 * PAGE + 2.5 * CALL;
    let (at_once, batched) = estimates(&e, &job);
    assert!(at_once > 2.5 * CALL && (batched - PAGE).abs() < 1e-9);
    ceiling(&e, &job, Some(limit));
    assert_eq!(e.f.run(job.id).await, JobStatus::Paused);
    assert_eq!(e.batchy.pages_sent(), (1..=6).collect::<Vec<_>>());
    assert_eq!(fake.calls(), 3, "one call past the ceiling at most");
    assert!((cost(&e, &job) - 6.0 * PAGE - 3.0 * CALL).abs() < 1e-9);
    assert!(matches!(hold(&e, &job), Some(JobHold::Ceiling { .. })));
    assert_eq!(e.f.engine.calls_in_flight(), 0);
}

/// Pages read one after another, each on the task of the page before: one that waits for room
/// the job's batches hold gets it, though the run itself has nothing left to send.
#[tokio::test]
async fn a_page_read_after_the_page_before_gets_the_room_a_batch_holds() {
    let register = Arc::new(super::super::page_before::Register::new());
    let options = kalamu_core::SetupOptions {
        page_before: true,
        ..Default::default()
    };
    let (e, job) = compared(
        register.clone(),
        &[("register-1", by_the_token())],
        by_the_token(),
        3,
        Task::Analysis,
        options,
    );
    // Room for the batch's three pages and one page of the register beside them: once that
    // page is paid, the next has room only when the batch is back.
    let (at_once, batched) = estimates(&e, &job);
    ceiling(&e, &job, Some(3.0 * batched + at_once + 0.5 * PAGE));
    e.f.run(job.id).await;
    assert_eq!(e.batchy.pages_sent(), vec![1, 2, 3]);
    assert_eq!(register.calls(), 3, "each page of the register is read");
    assert_eq!(e.f.engine.calls_in_flight(), 0);
}

/// The key of one model is refused while a page of another waits for the room a batch holds: the
/// job pauses, rather than look for room for ever. On two threads, so that a run that did would
/// fail here instead of never ending.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_key_refused_while_a_page_waits_for_room_pauses_the_job() {
    let register = Arc::new(super::super::page_before::Register::new());
    register.refuse("register-2", Duration::from_millis(100));
    let nearly_free = Pricing {
        input_per_mtok: Some(0.01),
        output_per_mtok: Some(0.01),
        ..Pricing::default()
    };
    let options = kalamu_core::SetupOptions {
        page_before: true,
        ..Default::default()
    };
    let (e, job) = compared(
        register.clone(),
        &[("register-1", by_the_token()), ("register-2", nearly_free)],
        by_the_token(),
        3,
        Task::Analysis,
        options,
    );
    e.batchy.max_items.store(1_000, Ordering::SeqCst);
    // As above, the register's second page waits for the batch, still to be sent when the other
    // model's key is refused.
    let (at_once, batched) = estimates(&e, &job);
    ceiling(&e, &job, Some(3.0 * batched + at_once + 0.5 * PAGE));
    assert_eq!(e.f.run(job.id).await, JobStatus::Paused);
    assert_eq!(register.calls(), 2, "one page each");
    assert_eq!(
        e.batchy.submitted(),
        0,
        "nothing is sent of a job that stops"
    );
    assert_eq!(e.f.engine.calls_in_flight(), 0);
}
