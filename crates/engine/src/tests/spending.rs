//! What a job spends (#281): a ceiling pauses it, losing nothing and paying nothing twice when
//! it resumes, across a restart too; a cost far past its estimate pauses it until the
//! researcher says to go on; and every paid call is a line of the ledger, which outlives the job.

use kalamu_core::{JobHold, JobLimits, JobSummary, SpendingKind};

use super::*;

/// One call to the priced model reads 1,000 tokens and writes 100.
fn priced(f: &Fixture, input_per_mtok: f64, output_per_mtok: f64) {
    let mut catalog = kalamu_catalog::Catalog::clone(&f.engine.catalog());
    let mut model = catalog
        .models
        .iter()
        .find(|m| m.id == "gemini-3.8-flash")
        .cloned()
        .unwrap_or_else(|| panic!("a priced model"));
    model.provider = ProviderId::new("fake");
    model.id = "priced-model".into();
    model.pricing.batch_discount = None;
    model.pricing.input_per_mtok = Some(input_per_mtok);
    model.pricing.output_per_mtok = Some(output_per_mtok);
    catalog.models.push(model);
    f.engine.set_catalog(catalog);
}

/// What one call costs at [`priced`]'s `(1.0, 10.0)`: 1,000 tokens at $1 and 100 at $10 a
/// million.
const CALL: f64 = 0.002;

fn done(f: &Fixture, job: JobId) -> usize {
    count(&f.store.pieces(job).unwrap_or_default(), PieceStatus::Done)
}

fn listed(f: &Fixture, job: JobId) -> JobSummary {
    f.engine
        .jobs()
        .unwrap_or_default()
        .into_iter()
        .find(|j| j.id == job)
        .unwrap_or_else(|| panic!("listed"))
}

fn hold(f: &Fixture, job: JobId) -> Option<JobHold> {
    listed(f, job).hold
}

fn ledger_total(f: &Fixture) -> f64 {
    f.store
        .spending_entries(None, &[])
        .unwrap_or_default()
        .iter()
        .filter_map(|e| e.cost_usd)
        .sum()
}

#[tokio::test]
async fn a_job_paused_at_its_ceiling_loses_nothing_and_resumes_without_paying_twice() {
    let f = fixture();
    priced(&f, 1.0, 10.0);
    let job = f.new_job(vec![f.pdf("letters.pdf", 6)], &["priced-model"]);
    // Two calls and a half: the third call's answer reaches it.
    f.engine
        .set_job_ceiling(job.id, Some(2.5 * CALL))
        .unwrap_or_else(|e| panic!("{e}"));
    // Listed with its ceiling before it is reached, so the job's page can say where it stops.
    let before = listed(&f, job.id);
    assert_eq!(before.ceiling_usd, Some(2.5 * CALL));
    assert_eq!(before.hold, None);
    assert_eq!(f.run(job.id).await, JobStatus::Paused);

    // The calls already sent were stored and paid; nothing more was sent.
    let calls = f.fake.calls();
    assert!((3..6).contains(&calls), "{calls} calls");
    assert_eq!(done(&f, job.id), calls, "every call sent is kept");
    let spent = f.store.spent(job.id).unwrap_or_default();
    assert!((spent - calls as f64 * CALL).abs() < 1e-12);
    assert!(
        matches!(hold(&f, job.id), Some(JobHold::Ceiling { limit_usd, .. }) if (limit_usd - 2.5 * CALL).abs() < 1e-12)
    );
    assert!(
        (ledger_total(&f) - spent).abs() < 1e-12,
        "the ledger holds it"
    );

    // Started again with the same ceiling: paused at once, nothing sent.
    assert_eq!(f.run(job.id).await, JobStatus::Paused);
    assert_eq!(f.fake.calls(), calls);
    assert!(matches!(hold(&f, job.id), Some(JobHold::Ceiling { .. })));

    // A new ceiling, none here: every page read once, none paid twice.
    f.engine
        .set_job_ceiling(job.id, None)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    assert_eq!(f.fake.calls(), 6);
    assert_eq!(done(&f, job.id), 6);
    let spent = f.store.spent(job.id).unwrap_or_default();
    assert!((spent - 6.0 * CALL).abs() < 1e-12);
    assert!((ledger_total(&f) - spent).abs() < 1e-12);
    assert_eq!(
        f.store
            .spending_entries(None, &[])
            .unwrap_or_default()
            .len(),
        6
    );
    assert_eq!(hold(&f, job.id), None);
    assert_eq!(
        listed(&f, job.id).ceiling_usd,
        None,
        "none, once taken away"
    );
}

/// The ceiling and its hold are in the job database: an app started again shows why the job
/// waits, and resuming it there sends nothing past the ceiling. A job started with none of its
/// own takes the default ceiling from Settings.
#[tokio::test]
async fn a_ceiling_outlives_a_restart() {
    let f = fixture();
    priced(&f, 1.0, 10.0);
    f.engine.set_spending_rules(SpendingRules {
        default_ceiling_usd: Some(CALL / 2.0),
        pause_past_estimate: true,
        month_ceiling_usd: None,
    });
    let job = f.new_job(vec![f.pdf("letters.pdf", 4)], &["priced-model"]);
    assert_eq!(f.run(job.id).await, JobStatus::Paused);
    let calls = f.fake.calls();
    assert!(calls < 4);
    assert_eq!(
        f.engine.job_ceiling(job.id).unwrap_or_default(),
        Some(CALL / 2.0)
    );

    // The app started again, on the same database.
    let engine = test_engine(
        f.store.clone(),
        vec![f.fake.clone()],
        kalamu_catalog::Catalog::clone(&f.engine.catalog()),
        EngineConfig {
            base_delay: Duration::from_millis(5),
            snapshots: f.dir.path().join("snapshots"),
            ..EngineConfig::default()
        },
    );
    let listed = engine.jobs().unwrap_or_default();
    assert!(matches!(listed[0].hold, Some(JobHold::Ceiling { .. })));
    // One job read alone says what the list says of it, its hold included.
    assert_eq!(
        engine.job_summary(listed[0].id).ok().as_ref(),
        Some(&listed[0])
    );
    assert!(matches!(
        engine.job_summary(JobId::new()),
        Err(EngineError::Store(kalamu_core::StoreError::NotFound))
    ));
    assert_eq!(
        listed[0].ceiling_usd,
        Some(CALL / 2.0),
        "the default it took"
    );
    let mut events = engine.subscribe();
    engine.start(job.id).unwrap_or_else(|e| panic!("{e}"));
    let status = loop {
        match tokio::time::timeout(Duration::from_secs(10), events.recv()).await {
            Ok(Ok(ProgressEvent::JobFinished { status, .. })) => break status,
            Ok(Ok(_)) => {}
            other => panic!("no JobFinished: {other:?}"),
        }
    };
    assert_eq!(status, JobStatus::Paused);
    assert_eq!(f.fake.calls(), calls, "nothing sent past the ceiling");
}

#[tokio::test]
async fn a_cost_far_past_the_estimate_pauses_until_the_researcher_goes_on() {
    let f = fixture();
    // $0.20 a call.
    priced(&f, 200.0, 0.0);
    let job = f.new_job(vec![f.pdf("letters.pdf", 5)], &["priced-model"]);
    // Estimated at $0.10: paused once past $0.20 (half as much again, and ten cents more).
    f.store
        .put_job_limits(&JobLimits {
            job: job.id,
            estimate_usd: Some(0.10),
            estimated: true,
            ..JobLimits::default()
        })
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.run(job.id).await, JobStatus::Paused);
    let calls = f.fake.calls();
    assert!(calls < 5, "{calls}");
    assert!(matches!(
        hold(&f, job.id),
        Some(JobHold::PastEstimate { estimate_usd, .. }) if (estimate_usd - 0.10).abs() < 1e-12
    ));

    // Resumed: the researcher's word, and the job is not paused for it again.
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    assert_eq!(f.fake.calls(), 5);
    let terms = f.store.job_limits(job.id).unwrap_or_default();
    assert!(terms.is_some_and(|t| t.past_estimate && t.hold.is_none()));

    // Off in Settings: a job past its estimate runs on.
    f.engine.set_spending_rules(SpendingRules {
        default_ceiling_usd: None,
        pause_past_estimate: false,
        month_ceiling_usd: None,
    });
    let other = f.new_job(vec![f.pdf("more.pdf", 3)], &["priced-model"]);
    f.store
        .put_job_limits(&JobLimits {
            job: other.id,
            estimate_usd: Some(0.01),
            estimated: true,
            ..JobLimits::default()
        })
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.run(other.id).await, JobStatus::Completed);
}

#[tokio::test]
async fn a_deleted_jobs_cost_still_counts_in_its_month() {
    let f = fixture();
    priced(&f, 1.0, 10.0);
    let job = f.new_job(vec![f.pdf("letters.pdf", 3)], &["priced-model"]);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    let spent = f.store.spent(job.id).unwrap_or_default();
    assert!((spent - 3.0 * CALL).abs() < 1e-12);
    // A second job on the same pages takes them from the cache: no line, nothing paid.
    let again = f.new_job(vec![f.pdf("letters.pdf", 3)], &["priced-model"]);
    assert_eq!(f.run(again.id).await, JobStatus::Completed);
    assert_eq!(f.fake.calls(), 3);

    f.engine
        .delete_jobs(&[job.id, again.id])
        .unwrap_or_else(|e| panic!("{e}"));
    let entries = f.store.spending_entries(None, &[]).unwrap_or_default();
    assert_eq!(entries.len(), 3);
    assert!(entries.iter().all(|e| e.kind == SpendingKind::Piece
        && e.job_name.as_deref() == Some("Test")
        && e.model == "priced-model"));
    let report = f
        .store
        .spending_report(None, &[], &[])
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(report.rows.len(), 1);
    assert_eq!(report.rows[0].month, entries[0].month);
    assert!((report.rows[0].cost_usd - spent).abs() < 1e-12);
    assert_eq!(report.rows[0].priced, 3);
    assert_eq!(report.rows[0].input_tokens, 3000);
}

/// A model without a price is counted apart, never as nothing, and never stops a job at its
/// ceiling.
#[tokio::test]
async fn an_unpriced_model_is_counted_apart() {
    let f = fixture();
    let job = f.new_job(vec![f.pdf("letters.pdf", 2)], &["fake-model"]);
    f.engine
        .set_job_ceiling(job.id, Some(0.0001))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    let report = f
        .store
        .spending_report(None, &[], &[])
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(report.rows.len(), 1);
    assert_eq!(report.rows[0].unpriced, 2);
    assert_eq!(report.rows[0].priced, 0);
    assert_eq!(report.rows[0].cost_usd, 0.0);
}

/// Calls already sent when a job reaches its ceiling are paid as they come back, after the
/// pause: the hold says what the job cost by then, as the facts strip does, so the notice and
/// the check of a new ceiling never use the cost before them (rc1's H6). A hold an earlier
/// version kept with the cost at the pause reads the same after a restart.
#[tokio::test]
async fn a_ceilings_hold_says_what_the_job_cost_by_now() {
    let f = fixture();
    priced(&f, 1.0, 10.0);
    let job = f.new_job(vec![f.pdf("letters.pdf", 6)], &["priced-model"]);
    f.engine
        .set_job_ceiling(job.id, Some(2.5 * CALL))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.run(job.id).await, JobStatus::Paused);
    let spent = f.store.spent(job.id).unwrap_or_default();
    let held = |f: &Fixture| match hold(f, job.id) {
        Some(JobHold::Ceiling { spent_usd, .. }) => spent_usd,
        other => panic!("{other:?}"),
    };
    assert!((held(&f) - spent).abs() < 1e-12, "{} {spent}", held(&f));

    // As rc1 kept it: the cost when the check fired, one call before the last came back.
    let mut limits = f
        .store
        .job_limits(job.id)
        .unwrap_or_default()
        .unwrap_or_else(|| panic!("terms"));
    limits.hold = Some(JobHold::Ceiling {
        limit_usd: 2.5 * CALL,
        spent_usd: spent - CALL,
    });
    f.store
        .put_job_limits(&limits)
        .unwrap_or_else(|e| panic!("{e}"));
    let engine = test_engine(
        f.store.clone(),
        vec![f.fake.clone()],
        kalamu_catalog::Catalog::clone(&f.engine.catalog()),
        EngineConfig {
            base_delay: Duration::from_millis(5),
            snapshots: f.dir.path().join("snapshots"),
            ..EngineConfig::default()
        },
    );
    let again = engine
        .jobs()
        .unwrap_or_default()
        .into_iter()
        .find(|j| j.id == job.id)
        .and_then(|j| j.hold);
    assert!(
        matches!(again, Some(JobHold::Ceiling { spent_usd, .. }) if (spent_usd - spent).abs() < 1e-12),
        "{again:?}"
    );
}

/// A call to an engine inside Kalamu, priced at nothing in the catalogue, is written without a
/// cost: counted apart in Settings › Spending, never added in as nothing (rc1's H7).
#[tokio::test]
async fn an_engine_inside_kalamu_is_written_without_a_cost() {
    let f = fixture();
    priced(&f, 0.0, 0.0);
    let mut catalog = kalamu_catalog::Catalog::clone(&f.engine.catalog());
    for p in catalog
        .providers
        .iter_mut()
        .filter(|p| p.id.as_str() == "fake")
    {
        p.local = true;
    }
    if !catalog.providers.iter().any(|p| p.id.as_str() == "fake") {
        let mut fake = catalog.providers[0].clone();
        fake.id = ProviderId::new("fake");
        fake.local = true;
        catalog.providers.push(fake);
    }
    f.engine.set_catalog(catalog);
    assert!(f.engine.engines_inside().contains(&ProviderId::new("fake")));
    assert!(
        !f.engine
            .engines_inside()
            .contains(&ProviderId::new("gemini"))
    );

    let job = f.new_job(vec![f.pdf("letters.pdf", 2)], &["priced-model"]);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    let entries = f.store.spending_entries(None, &[]).unwrap_or_default();
    assert_eq!(entries.len(), 2);
    assert!(entries.iter().all(|e| e.cost_usd.is_none()));
    let report = f
        .store
        .spending_report(None, &[], &[])
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!((report.rows[0].priced, report.rows[0].unpriced), (0, 2));
}

/// A monthly ceiling counts what every job spent this month: a second job started once the
/// first has spent it sends nothing, and pauses with the month's figure; raised, it goes on and
/// pays nothing twice; and a job started after, nothing at all.
#[tokio::test]
async fn a_monthly_ceiling_pauses_every_job_once_the_month_reaches_it() {
    let f = fixture();
    priced(&f, 1.0, 10.0);
    let first = f.new_job(vec![f.pdf("letters.pdf", 3)], &["priced-model"]);
    assert_eq!(f.run(first.id).await, JobStatus::Completed);
    assert_eq!(f.fake.calls(), 3);

    // The month has spent three calls; the ceiling allows three and a half.
    f.engine.set_spending_rules(SpendingRules {
        default_ceiling_usd: None,
        pause_past_estimate: false,
        month_ceiling_usd: Some(3.5 * CALL),
    });
    let second = f.new_job(vec![f.pdf("register.pdf", 4)], &["priced-model"]);
    assert_eq!(f.run(second.id).await, JobStatus::Paused);
    let calls = f.fake.calls() - 3;
    assert!((1..4).contains(&calls), "{calls} calls");
    assert_eq!(done(&f, second.id), calls, "every call sent is kept");
    match hold(&f, second.id) {
        Some(JobHold::Month {
            limit_usd,
            spent_usd,
            batches_usd: None,
        }) => {
            assert!((limit_usd - 3.5 * CALL).abs() < 1e-12);
            assert!(
                (spent_usd - ledger_total(&f)).abs() < 1e-12,
                "the month's figure, every job's calls back: {spent_usd}"
            );
        }
        other => panic!("{other:?}"),
    }

    // Started again under the same ceiling: paused at once, nothing sent.
    assert_eq!(f.run(second.id).await, JobStatus::Paused);
    assert_eq!(f.fake.calls(), 3 + calls);
    assert!(matches!(hold(&f, second.id), Some(JobHold::Month { .. })));

    // Raised: the rest read once, nothing paid twice.
    f.engine.set_spending_rules(SpendingRules {
        default_ceiling_usd: None,
        pause_past_estimate: false,
        month_ceiling_usd: Some(100.0 * CALL),
    });
    assert_eq!(f.run(second.id).await, JobStatus::Completed);
    assert_eq!(f.fake.calls(), 7);
    assert!((ledger_total(&f) - 7.0 * CALL).abs() < 1e-12);
    assert_eq!(hold(&f, second.id), None);

    // A new job, once the month is spent, sends nothing at all.
    f.engine.set_spending_rules(SpendingRules {
        default_ceiling_usd: None,
        pause_past_estimate: false,
        month_ceiling_usd: Some(7.0 * CALL),
    });
    let third = f.new_job(vec![f.pdf("more.pdf", 2)], &["priced-model"]);
    assert_eq!(f.run(third.id).await, JobStatus::Paused);
    assert_eq!(f.fake.calls(), 7, "nothing sent past the month's ceiling");
    assert!(matches!(hold(&f, third.id), Some(JobHold::Month { .. })));
}

/// What the engine estimates one page of `job`'s first source at, as a call in flight is
/// counted.
fn page_estimate(f: &Fixture, job: &Job) -> f64 {
    let source = &job.sources[0];
    let pages = source.page_count.unwrap_or(1) as usize;
    let plan = crate::plan::SourcePlan::Shared(vec![kalamu_core::PieceRef::page(1); pages]);
    let costs = f.engine.source_costs(job, source, &plan);
    let unit = crate::group::Unit::Chain(Arc::new(job.setups[0].clone()), Vec::new());
    costs
        .unit(&unit)
        .unwrap_or_else(|| panic!("a page's estimate"))
}

/// #383: two pages sent together against a ceiling below one page's cost passed it together
/// ($0.053 against $0.020 on the Mac test day). The second now waits for the first to come
/// back, and the job pauses after one call; resumed without a ceiling, it reads the rest once.
#[tokio::test]
async fn pages_sent_together_do_not_pass_the_ceiling_together() {
    let f = fixture();
    priced(&f, 1.0, 10.0);
    f.fake.slow_ms.store(50, Ordering::SeqCst);
    let job = f.new_job(vec![f.pdf("letters.pdf", 4)], &["priced-model"]);
    let page = page_estimate(&f, &job);
    // Below one page, as on the test day: two pages in flight are estimated past it.
    let ceiling = 0.8 * CALL;
    assert!(2.0 * page > ceiling, "a page is estimated at {page}");
    f.engine
        .set_job_ceiling(job.id, Some(ceiling))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.run(job.id).await, JobStatus::Paused);
    assert_eq!(f.fake.calls(), 1, "one call, sent alone");
    let spent = f.store.spent(job.id).unwrap_or_default();
    assert!((spent - CALL).abs() < 1e-12, "{spent}");
    assert!(matches!(hold(&f, job.id), Some(JobHold::Ceiling { .. })));
    assert_eq!(f.engine.calls_in_flight(), 0, "every estimate given back");

    // Resumed without a ceiling: the three pages left, each once, two at a time again.
    f.engine
        .set_job_ceiling(job.id, None)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    assert_eq!(f.fake.calls(), 4);
    assert_eq!(done(&f, job.id), 4);
    assert!((ledger_total(&f) - 4.0 * CALL).abs() < 1e-12);
    assert_eq!(f.engine.calls_in_flight(), 0);
}

/// The month's ceiling counts the calls in flight too: below one call, a job sends one.
#[tokio::test]
async fn pages_sent_together_do_not_pass_the_months_ceiling_together() {
    let f = fixture();
    priced(&f, 1.0, 10.0);
    f.fake.slow_ms.store(50, Ordering::SeqCst);
    let job = f.new_job(vec![f.pdf("letters.pdf", 4)], &["priced-model"]);
    let page = page_estimate(&f, &job);
    let ceiling = 0.8 * CALL;
    assert!(2.0 * page > ceiling, "a page is estimated at {page}");
    f.engine.set_spending_rules(SpendingRules {
        default_ceiling_usd: None,
        pause_past_estimate: false,
        month_ceiling_usd: Some(ceiling),
    });
    assert_eq!(f.run(job.id).await, JobStatus::Paused);
    assert_eq!(f.fake.calls(), 1, "one call, sent alone");
    assert!(matches!(hold(&f, job.id), Some(JobHold::Month { .. })));
    assert_eq!(f.engine.calls_in_flight(), 0);
}

/// A call that fails gives its estimate back: the pages after it are sent, and the job stops
/// at its ceiling rather than waiting for a call that will never come back.
#[tokio::test]
async fn a_failed_call_gives_its_estimate_back() {
    let f = fixture();
    priced(&f, 1.0, 10.0);
    f.fake.slow_ms.store(50, Ordering::SeqCst);
    f.engine.set_spending_rules(SpendingRules {
        default_ceiling_usd: None,
        pause_past_estimate: false,
        month_ceiling_usd: None,
    });
    // The first page fails at every attempt, billed nothing.
    f.fake
        .fail(1, vec![ProviderError::Transient("busy".into()); 3]);
    let job = f.new_job(vec![f.pdf("letters.pdf", 5)], &["priced-model"]);
    let page = page_estimate(&f, &job);
    // Two calls and a half: with the failed page's estimate still counted, the job would wait
    // short of its ceiling for ever.
    let ceiling = 2.5 * CALL;
    assert!(2.0 * page > 0.5 * CALL, "a page is estimated at {page}");
    f.engine
        .set_job_ceiling(job.id, Some(ceiling))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.run(job.id).await, JobStatus::Paused);
    let pieces = f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(count(&pieces, PieceStatus::Failed), 1);
    assert_eq!(
        done(&f, job.id),
        3,
        "paid up to the ceiling, one call past it"
    );
    let spent = f.store.spent(job.id).unwrap_or_default();
    assert!((spent - 3.0 * CALL).abs() < 1e-12, "{spent}");
    assert!(matches!(hold(&f, job.id), Some(JobHold::Ceiling { .. })));
    assert_eq!(f.engine.calls_in_flight(), 0);
}

#[tokio::test]
async fn month_ceiling_blocks_priced_models_only_and_not_free_ones() {
    let f = fixture();
    priced(&f, 1.0, 10.0);
    // Add a free model with zero pricing (like an own server on this computer).
    let mut catalog = kalamu_catalog::Catalog::clone(&f.engine.catalog());
    let mut free = catalog
        .models
        .iter()
        .find(|m| m.id == "priced-model")
        .cloned()
        .unwrap_or_else(|| panic!("priced-model"));
    free.id = "zero-price-model".into();
    free.pricing = kalamu_catalog::Pricing::nothing();
    catalog.models.push(free);
    f.engine.set_catalog(catalog);

    // Spend one call so this month's total is > $0.001, then cap the month below it.
    let job = f.new_job(vec![f.pdf("a.pdf", 1)], &["priced-model"]);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    f.engine.set_spending_rules(SpendingRules {
        default_ceiling_usd: None,
        pause_past_estimate: false,
        month_ceiling_usd: Some(0.5 * CALL),
    });

    assert!(
        f.engine
            .month_ceiling_blocks(&ProviderId::new("fake"), "priced-model")
    );
    assert!(
        !f.engine
            .month_ceiling_blocks(&ProviderId::new("fake"), "zero-price-model"),
        "a zero-price model is never blocked by the monthly spending ceiling"
    );

    // Nor is a job that reads with it alone, however much the month has spent.
    let free = f.new_job(vec![f.pdf("b.pdf", 3)], &["zero-price-model"]);
    assert_eq!(f.run(free.id).await, JobStatus::Completed);
    assert_eq!(hold(&f, free.id), None);
    let paid = f.new_job(vec![f.pdf("c.pdf", 1)], &["priced-model"]);
    assert_eq!(f.run(paid.id).await, JobStatus::Paused);
}

/// The month's total is kept in memory between two readings of the ledger: what the engine pays
/// joins it as it is written, and what is written to the ledger by another hand is seen once
/// the engine is told.
#[tokio::test]
async fn the_months_total_follows_what_is_paid_without_adding_the_ledger_up_again() {
    let f = fixture();
    priced(&f, 1.0, 10.0);
    let ceiling = Some(100.0 * CALL);
    f.engine.set_spending_rules(SpendingRules {
        default_ceiling_usd: None,
        pause_past_estimate: false,
        month_ceiling_usd: ceiling,
    });
    assert_eq!(f.engine.month_spent_against(ceiling), Some(0.0));
    assert_eq!(f.engine.month_spent_against(None), None, "no ceiling");

    // Three calls paid by a job: the total in memory is the ledger's.
    let job = f.new_job(vec![f.pdf("letters.pdf", 3)], &["priced-model"]);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    let known = f.engine.month_spent_against(ceiling).unwrap_or(-1.0);
    assert!((known - 3.0 * CALL).abs() < 1e-12, "{known}");
    assert!((known - ledger_total(&f)).abs() < 1e-12);

    // A line written past the engine is not looked for at each check...
    let line = kalamu_core::SpendingLine {
        at: Timestamp::now(),
        kind: SpendingKind::Piece,
        provider: ProviderId::new("fake"),
        model: "priced-model".into(),
        job: Some(job.id),
        source: Some(job.sources[0].id),
        project: None,
        usage: Usage {
            input_tokens: 1000,
            output_tokens: 100,
            ..Usage::default()
        },
        cost_usd: Some(CALL),
    };
    f.store
        .add_spending(&line)
        .unwrap_or_else(|e| panic!("{e}"));
    let known = f.engine.month_spent_against(ceiling).unwrap_or(-1.0);
    assert!(
        (known - 3.0 * CALL).abs() < 1e-12,
        "kept in memory: {known}"
    );
    // ...and is counted once the engine is told the ledger changed.
    f.engine.ledger_changed();
    let known = f.engine.month_spent_against(ceiling).unwrap_or(-1.0);
    assert!((known - 4.0 * CALL).abs() < 1e-12, "{known}");
}

/// A total in memory that reached the ceiling is read from the ledger before it is believed
/// (the month may have turned over since): no job is paused on last month's figure.
#[tokio::test]
async fn a_month_said_spent_in_memory_is_checked_against_the_ledger() {
    let f = fixture();
    priced(&f, 1.0, 10.0);
    let ceiling = Some(1.5 * CALL);
    f.engine.set_spending_rules(SpendingRules {
        default_ceiling_usd: None,
        pause_past_estimate: false,
        month_ceiling_usd: ceiling,
    });
    // As after a month that reached its ceiling, the first of the next: the ledger of this
    // month is empty.
    f.engine.spending.month.believe(50.0 * CALL);
    assert_eq!(f.engine.month_spent_against(ceiling), Some(0.0));
    assert!(!f.engine.month_ceiling_reached());

    // And a job reads until this month's own spending reaches the ceiling.
    f.engine.spending.month.believe(50.0 * CALL);
    let job = f.new_job(vec![f.pdf("letters.pdf", 5)], &["priced-model"]);
    assert_eq!(f.run(job.id).await, JobStatus::Paused);
    let calls = f.fake.calls();
    assert!((2..5).contains(&calls), "{calls} calls");
    match hold(&f, job.id) {
        Some(JobHold::Month { spent_usd, .. }) => {
            assert!((spent_usd - ledger_total(&f)).abs() < 1e-12, "{spent_usd}");
        }
        other => panic!("{other:?}"),
    }
}
