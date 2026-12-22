//! The calls in flight counted against a ceiling (#383): before a call of a job's pool is sent,
//! what the job has paid, what its calls already sent and not yet back are estimated to cost,
//! and what this one is estimated to cost are counted together against the job's ceiling, the
//! margin past its estimate and the month's ceiling (every job's calls in flight for the
//! month). A call that would pass one waits for those in flight to come back; one with nothing
//! else in flight goes alone, as a single call always could. So calls sent together no longer
//! pass a ceiling together: a ceiling is passed by at most one call, and by what the calls cost
//! beyond their estimates.
//!
//! Each call sent holds a [`Reservation`] of its estimate, given back when it returns, paid,
//! failed or stopped, after its cost was added to the job's and written to the ledger.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use kalamu_core::spending::{InFlight, estimate_limit, hold_for, may_send, month_hold};
use kalamu_core::{
    Job, JobId, JobLimits, PieceRef, ProviderId, SetupId, SourceFile, StopSignal, Task,
};
use tokio::sync::Notify;

use crate::control::lock;
use crate::group::Unit;
use crate::plan::SourcePlan;
use crate::{Engine, EstimateRequest};

/// How long a call waiting for others to come back sleeps at most before it looks again, so
/// that a pause or a change of ceiling is seen even when no call comes back.
const LOOK_AGAIN: Duration = Duration::from_millis(250);

/// Every job's calls in flight, by job, and a signal each time one comes back.
#[derive(Default)]
pub(crate) struct Book {
    jobs: Mutex<HashMap<JobId, InFlight>>,
    back: Notify,
}

impl Book {
    fn release(&self, job: JobId, usd: Option<f64>) {
        {
            let mut jobs = lock(&self.jobs);
            if let Some(flying) = jobs.get_mut(&job) {
                flying.remove(usd);
                if flying.calls == 0 {
                    jobs.remove(&job);
                }
            }
        }
        self.back.notify_waiters();
    }

    /// Every job's calls in flight together.
    fn all(jobs: &HashMap<JobId, InFlight>) -> InFlight {
        jobs.values().fold(InFlight::default(), |a, b| a.and(*b))
    }
}

/// A call's estimate, counted while the call is in flight and given back when it is dropped.
pub(crate) struct Reservation {
    book: Arc<Book>,
    job: JobId,
    usd: Option<f64>,
}

impl Reservation {
    /// What the call was estimated to cost; `None` when it could not be.
    pub(crate) fn usd(&self) -> Option<f64> {
        self.usd
    }
}

impl Drop for Reservation {
    fn drop(&mut self) {
        self.book.release(self.job, self.usd);
    }
}

/// What a source's calls are estimated to cost, each set-up's piece apart, and the step after
/// its pieces (a table of contents combined, the parts of a long text brought together).
#[derive(Debug, Clone, Default)]
pub(crate) struct Costs {
    piece: HashMap<SetupId, Option<f64>>,
    second: Option<f64>,
}

impl Costs {
    /// What sending `unit` is estimated to cost: a chain's pages are sent one after another,
    /// each with its own reservation, so a chain counts one page.
    pub(crate) fn unit(&self, unit: &Unit) -> Option<f64> {
        let (setup, pieces) = match unit {
            Unit::One(work) => (work.0.id, 1),
            Unit::Group(setup, items) => (setup.id, items.len()),
            Unit::Chain(setup, _) => (setup.id, 1),
        };
        self.piece
            .get(&setup)
            .copied()
            .flatten()
            .map(|usd| usd * pieces as f64)
    }

    /// What the step after the pieces is estimated to cost, every set-up's together.
    pub(crate) fn second(&self) -> Option<f64> {
        self.second
    }
}

/// What a check before a call came to.
enum Check {
    Send(Reservation),
    Wait,
    Held,
}

impl Engine {
    /// Waits until a call of job `id` estimated at `next_usd` may be sent, and reserves its
    /// estimate. `None` when the job is paused for its spending (its ceiling, its estimate, the
    /// month's ceiling, reached by what was paid) or stopped while it waited.
    pub(crate) async fn wait_to_send(
        &self,
        id: JobId,
        limits: &JobLimits,
        spent: &Mutex<f64>,
        stop: &StopSignal,
        next_usd: Option<f64>,
    ) -> Option<Reservation> {
        loop {
            if stop.is_stopped() {
                return None;
            }
            // Listened for before looking, so that a call coming back in between is not missed.
            let back = self.spending.in_flight.back.notified();
            tokio::pin!(back);
            back.as_mut().enable();
            match self.check_to_send(id, limits, spent, stop, next_usd) {
                Check::Send(reservation) => return Some(reservation),
                Check::Held => return None,
                Check::Wait => {}
            }
            let _ = tokio::time::timeout(LOOK_AGAIN, back).await;
        }
    }

    /// Looks once whether the call may be sent, and reserves its estimate if so. What the job
    /// paid, the month's total and the calls in flight are read under one lock, which a call
    /// coming back takes only once its cost is added and written: each call is counted, once
    /// as paid or once as in flight, or both for a moment, never neither. The month's total is
    /// the one kept in memory ([`Engine::month_spent_against`]), which a call's cost joins as
    /// its ledger line is written.
    fn check_to_send(
        &self,
        id: JobId,
        limits: &JobLimits,
        spent: &Mutex<f64>,
        stop: &StopSignal,
        next_usd: Option<f64>,
    ) -> Check {
        // What was paid reached a ceiling: the job pauses, as before any call.
        if self.hold_if_over(id, limits, spent, stop) {
            return Check::Held;
        }
        let rules = self.spending_rules();
        let mut jobs = lock(&self.spending.in_flight.jobs);
        let paid = *lock(spent);
        let month = self.month_spent_against(rules.month_ceiling_usd);
        // Re-check holds against the snapshot read under the in-flight lock so a call that
        // finished between `hold_if_over` above and locking `jobs` cannot let the next call go
        // alone past the ceiling.
        if let Some(hold) = hold_for(limits, paid, rules.pause_past_estimate).or_else(|| {
            month
                .filter(|m| month_hold(rules.month_ceiling_usd, *m).is_some())
                .and_then(|_| self.month_hold_of(id, rules.month_ceiling_usd))
        }) {
            drop(jobs);
            self.hold_job(id, hold, stop);
            return Check::Held;
        }
        let own = jobs.get(&id).copied().unwrap_or_default();
        let fits = may_send(limits.ceiling_usd, paid, own, next_usd)
            && may_send(
                estimate_limit(limits, rules.pause_past_estimate),
                paid,
                own,
                next_usd,
            )
            // A call that costs nothing never passes the month's ceiling, whatever else is out.
            && (next_usd == Some(0.0) || month
                .is_none_or(|m| may_send(rules.month_ceiling_usd, m, Book::all(&jobs), next_usd)));
        if !fits {
            return Check::Wait;
        }
        jobs.entry(id).or_default().add(next_usd);
        Check::Send(Reservation {
            book: self.spending.in_flight.clone(),
            job: id,
            usd: next_usd,
        })
    }

    /// What `source`'s calls are estimated to cost, from the estimate of the source alone for
    /// each set-up, shared among its planned pieces. A model without a price costs nothing; a
    /// priced one whose estimate is unknown (a recording whose length could not be read) is
    /// `None`.
    pub(crate) fn source_costs(&self, job: &Job, source: &SourceFile, plan: &SourcePlan) -> Costs {
        let mut costs = Costs {
            second: Some(0.0),
            ..Costs::default()
        };
        for setup in &job.setups {
            let planned = plan.for_setup(setup.id);
            let pieces = if job.task == Task::Contents {
                planned.iter().filter(|p| **p != PieceRef::Whole).count()
            } else {
                planned.len()
            };
            let request = EstimateRequest {
                task: job.task,
                sources: vec![source.clone()],
                setups: vec![crate::rest::request_of(job.task, setup)],
                sample_pages: job.settings.sample_pages,
                sample_spread: job.settings.sample_spread,
            };
            let estimate = self.estimate(&request);
            let usd = |merge: bool| -> Option<f64> {
                estimate
                    .rows
                    .iter()
                    .filter(|r| r.merge == merge)
                    .map(|r| {
                        r.estimate
                            .usd
                            .or_else(|| (!self.priced(&r.provider, &r.model)).then_some(0.0))
                    })
                    .sum()
            };
            let windows = estimate
                .rows
                .iter()
                .filter(|r| !r.merge)
                .find_map(|r| r.parts)
                .map(|n| n as usize);
            let divisor = windows.unwrap_or(pieces).max(1) as f64;
            let piece = usd(false).map(|usd| usd / divisor);
            costs.piece.insert(setup.id, piece);
            costs.second = costs.second.zip(usd(true)).map(|(a, b)| a + b);
        }
        costs
    }

    /// Whether a call to `model` is paid for: a model with a non-zero price, outside Kalamu.
    pub(crate) fn priced(&self, provider: &ProviderId, model: &str) -> bool {
        if self.inside_kalamu(provider) {
            return false;
        }
        self.current_catalog()
            .model(provider, model)
            .is_some_and(|m| {
                let p = &m.pricing;
                p.input_per_mtok.is_some_and(|v| v > 0.0)
                    || p.output_per_mtok.is_some_and(|v| v > 0.0)
                    || p.per_minute.is_some_and(|v| v > 0.0)
                    || p.per_page.is_some_and(|v| v > 0.0)
            })
    }

    /// Every job's calls in flight, for the tests.
    #[cfg(test)]
    pub(crate) fn calls_in_flight(&self) -> u32 {
        Book::all(&lock(&self.spending.in_flight.jobs)).calls
    }
}
