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
//!
//! A batch is paid only when its answers are collected, hours after it was sent. Each of its
//! pieces holds a reservation too, at the batch's price, from the moment it is gathered until
//! the batch is collected or given up on, so a batch holds only the pieces the ceilings leave
//! room for. A call comes back by itself; what batches hold comes back only once the job's run
//! sends them and asks after them, so that run makes room when nothing else will
//! ([`crate::run`]). No job waits for another's batches: against the month's ceiling, what they
//! hold counts as spent, and pauses the job when the ceiling is reached with it.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use kalamu_core::spending::{InFlight, estimate_limit, hold_for, may_send, month_hold};
use kalamu_core::{
    BatchPhase, Job, JobId, JobLimits, PieceRef, ProviderId, SetupId, SourceFile, StopSignal, Task,
};
use tokio::sync::Notify;

use crate::control::lock;
use crate::group::Unit;
use crate::plan::SourcePlan;
use crate::{Engine, EngineError, EstimateRequest};

/// How long a call waiting for others to come back sleeps at most before it looks again, so
/// that a pause or a change of ceiling is seen even when no call comes back.
pub(crate) const LOOK_AGAIN: Duration = Duration::from_millis(250);

/// What one job has in flight.
#[derive(Default, Clone, Copy)]
struct Flying {
    /// Its calls sent at once, which come back by themselves.
    at_once: InFlight,
    /// The pieces its batches hold, gathered or with the provider, which come back only once
    /// its run sends them and asks after them.
    batched: InFlight,
    /// Its calls that wait for room now.
    waiting: u32,
}

impl Flying {
    fn all(self) -> InFlight {
        self.at_once.and(self.batched)
    }

    fn of(&mut self, batched: bool) -> &mut InFlight {
        if batched {
            &mut self.batched
        } else {
            &mut self.at_once
        }
    }

    /// Only batches hold what the job has in flight: nothing comes back by itself.
    fn only_batches(self) -> bool {
        self.at_once.calls == 0 && self.batched.calls > 0
    }
}

/// Every job's calls in flight, by job, and a signal each time one comes back.
#[derive(Default)]
pub(crate) struct Book {
    jobs: Mutex<HashMap<JobId, Flying>>,
    back: Notify,
}

impl Book {
    fn change(&self, job: JobId, change: impl FnOnce(&mut Flying)) {
        let mut jobs = lock(&self.jobs);
        let flying = jobs.entry(job).or_default();
        change(flying);
        if flying.all().calls == 0 && flying.waiting == 0 {
            jobs.remove(&job);
        }
    }

    fn release(&self, job: JobId, usd: Option<f64>, batched: bool) {
        self.change(job, |flying| flying.of(batched).remove(usd));
        self.back.notify_waiters();
    }

    fn of(&self, job: JobId) -> Flying {
        lock(&self.jobs).get(&job).copied().unwrap_or_default()
    }

    /// What job `id` waits for against the month's ceiling: every job's calls sent at once, which
    /// come back by themselves, and what its own batches hold.
    fn for_month(jobs: &HashMap<JobId, Flying>, id: JobId) -> InFlight {
        jobs.iter().fold(InFlight::default(), |sum, (job, flying)| {
            sum.and(if *job == id {
                flying.all()
            } else {
                flying.at_once
            })
        })
    }

    /// What the batches of every job but `id` are estimated to cost.
    fn others_batches(jobs: &HashMap<JobId, Flying>, id: JobId) -> f64 {
        jobs.iter()
            .filter(|(job, _)| **job != id)
            .map(|(_, flying)| flying.batched.usd)
            .sum()
    }
}

/// A call's estimate, counted while the call is in flight and given back when it is dropped.
pub(crate) struct Reservation {
    book: Arc<Book>,
    job: JobId,
    usd: Option<f64>,
    /// The call is a piece of a batch.
    batched: bool,
}

impl Reservation {
    /// What the call was estimated to cost; `None` when it could not be.
    pub(crate) fn usd(&self) -> Option<f64> {
        self.usd
    }
}

impl Drop for Reservation {
    fn drop(&mut self) {
        self.book.release(self.job, self.usd, self.batched);
    }
}

/// A call waiting for room, counted while it waits so that its job's run sees it.
struct Waiting<'a>(&'a Book, JobId);

impl<'a> Waiting<'a> {
    fn new(book: &'a Book, job: JobId) -> Self {
        book.change(job, |flying| flying.waiting += 1);
        Self(book, job)
    }
}

impl Drop for Waiting<'_> {
    fn drop(&mut self) {
        self.0.change(self.1, |flying| {
            flying.waiting = flying.waiting.saturating_sub(1);
        });
    }
}

/// The reservations of the batches with the providers, by job and by batch.
pub(crate) type BatchesOut = Mutex<HashMap<JobId, HashMap<String, Vec<Reservation>>>>;

/// What a source's calls are estimated to cost, each set-up's piece apart, and the step after
/// its pieces (a table of contents combined, the parts of a long text brought together).
#[derive(Debug, Clone, Default)]
pub(crate) struct Costs {
    piece: HashMap<SetupId, Option<f64>>,
    /// A piece in a batch, at the batch's price.
    batched: HashMap<SetupId, Option<f64>>,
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

    /// What a piece of `setup` is estimated to cost in a batch.
    pub(crate) fn batched(&self, setup: SetupId) -> Option<f64> {
        self.batched.get(&setup).copied().flatten()
    }

    /// What the step after the pieces is estimated to cost, every set-up's together.
    pub(crate) fn second(&self) -> Option<f64> {
        self.second
    }
}

/// What a check before a call came to.
pub(crate) enum Check {
    Send(Reservation),
    Wait,
    Held,
}

impl Engine {
    /// Waits until a call of job `id` estimated at `next_usd` may be sent, and reserves its
    /// estimate. `None` when the job is paused for its spending (its ceiling, its estimate, the
    /// month's ceiling, reached by what was paid) or stopped while it waited. For a call made
    /// on a task of its own: the run itself waits in `run::room`, where it can make room.
    pub(crate) async fn wait_to_send(
        &self,
        id: JobId,
        limits: &JobLimits,
        spent: &Mutex<f64>,
        stop: &StopSignal,
        next_usd: Option<f64>,
    ) -> Option<Reservation> {
        let mut waiting = None;
        loop {
            if stop.is_stopped() {
                return None;
            }
            // Listened for before looking, so that a call coming back in between is not missed.
            let back = self.call_back();
            tokio::pin!(back);
            back.as_mut().enable();
            match self.check_to_send(id, limits, spent, stop, next_usd, false) {
                Check::Send(reservation) => return Some(reservation),
                Check::Held => return None,
                Check::Wait => {}
            }
            waiting.get_or_insert_with(|| Waiting::new(&self.spending.in_flight, id));
            let _ = tokio::time::timeout(LOOK_AGAIN, back).await;
        }
    }

    /// The next call to come back, any job's.
    pub(crate) fn call_back(&self) -> tokio::sync::futures::Notified<'_> {
        self.spending.in_flight.back.notified()
    }

    /// Whether what job `id` has in flight is held by its batches alone, so that nothing of it
    /// comes back by itself.
    pub(crate) fn only_batches_out(&self, id: JobId) -> bool {
        self.spending.in_flight.of(id).only_batches()
    }

    /// Returns once a call of job `id` waits for room that only the job's batches hold.
    pub(crate) async fn room_wanted(&self, id: JobId) {
        loop {
            let flying = self.spending.in_flight.of(id);
            if flying.waiting > 0 && flying.only_batches() {
                return;
            }
            tokio::time::sleep(LOOK_AGAIN).await;
        }
    }

    /// Looks once whether the call may be sent, and reserves its estimate if so: as a piece of
    /// a batch when `batched`, until that batch is back. What the job
    /// paid, the month's total and the calls in flight are read under one lock, which a call
    /// coming back takes only once its cost is added and written: each call is counted, once
    /// as paid or once as in flight, or both for a moment, never neither. The month's total is
    /// the one kept in memory ([`Engine::month_spent_against`]), which a call's cost joins as
    /// its ledger line is written, with what the other jobs' batches are estimated to cost.
    pub(crate) fn check_to_send(
        &self,
        id: JobId,
        limits: &JobLimits,
        spent: &Mutex<f64>,
        stop: &StopSignal,
        next_usd: Option<f64>,
        batched: bool,
    ) -> Check {
        // What was paid reached a ceiling: the job pauses, as before any call.
        if self.hold_if_over(id, limits, spent, stop) {
            return Check::Held;
        }
        let rules = self.spending_rules();
        let mut jobs = lock(&self.spending.in_flight.jobs);
        let paid = *lock(spent);
        let month = self.month_spent_against(rules.month_ceiling_usd);
        let batches = Book::others_batches(&jobs, id);
        // Re-check holds against the snapshot read under the in-flight lock so a call that
        // finished between `hold_if_over` above and locking `jobs` cannot let the next call go
        // alone past the ceiling.
        if let Some(hold) = hold_for(limits, paid, rules.pause_past_estimate).or_else(|| {
            month_hold(rules.month_ceiling_usd, month?, batches).filter(|_| self.pays(id))
        }) {
            drop(jobs);
            self.hold_job(id, hold, stop);
            return Check::Held;
        }
        let own = jobs.get(&id).copied().unwrap_or_default().all();
        let fits = may_send(limits.ceiling_usd, paid, own, next_usd)
            && may_send(
                estimate_limit(limits, rules.pause_past_estimate),
                paid,
                own,
                next_usd,
            )
            // A call that costs nothing never passes the month's ceiling, whatever else is out.
            && (next_usd == Some(0.0) || month.is_none_or(|m| {
                let flying = Book::for_month(&jobs, id);
                may_send(rules.month_ceiling_usd, m + batches, flying, next_usd)
            }));
        if !fits {
            return Check::Wait;
        }
        jobs.entry(id).or_default().of(batched).add(next_usd);
        Check::Send(self.reservation(id, next_usd, batched))
    }

    /// A reservation the book already counts.
    fn reservation(&self, job: JobId, usd: Option<f64>, batched: bool) -> Reservation {
        Reservation {
            book: self.spending.in_flight.clone(),
            job,
            usd,
            batched,
        }
    }

    /// Keeps what a batch's pieces reserved until [`Engine::batch_back`].
    pub(crate) fn batch_out(&self, job: JobId, batch: &str, reserved: Vec<Reservation>) {
        lock(&self.spending.batches)
            .entry(job)
            .or_default()
            .insert(batch.to_string(), reserved);
    }

    /// Gives back what a batch reserved, once it is collected, its cost counted, or given up on.
    pub(crate) fn batch_back(&self, job: JobId, batch: &str) {
        let back = lock(&self.spending.batches)
            .get_mut(&job)
            .and_then(|batches| batches.remove(batch));
        drop(back);
    }

    /// Gives back what the batches of a job no longer running reserved: nothing asks after them
    /// until it runs again, and no other job waits for them meanwhile.
    pub(crate) fn forget_batches_out(&self, job: JobId) {
        let back = lock(&self.spending.batches).remove(&job);
        drop(back);
    }

    /// Counts the batches the providers already hold for a job whose run starts, sent by an
    /// earlier one. A batch sent before its estimate was recorded counts its share of the job's,
    /// `estimate_usd`.
    pub(crate) fn count_batches_out(
        &self,
        job: JobId,
        estimate_usd: Option<f64>,
    ) -> Result<(), EngineError> {
        for batch in self.store.batches(job)? {
            if batch.phase != BatchPhase::Waiting {
                continue;
            }
            let usd = match (batch.estimate_usd, estimate_usd) {
                (None, Some(estimate)) => {
                    let pieces = self.store.pieces(job)?.len().max(1);
                    Some(estimate * batch.items.len() as f64 / pieces as f64)
                }
                (usd, _) => usd,
            };
            self.spending
                .in_flight
                .change(job, |flying| flying.batched.add(usd));
            self.batch_out(job, &batch.id, vec![self.reservation(job, usd, true)]);
        }
        Ok(())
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
            let usd = |merge: bool, batched: bool| -> Option<f64> {
                estimate
                    .rows
                    .iter()
                    .filter(|r| r.merge == merge)
                    .map(|r| {
                        r.estimate
                            .economy_usd
                            .filter(|_| batched)
                            .or(r.estimate.usd)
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
            let piece = |batched| usd(false, batched).map(|usd| usd / divisor);
            costs.piece.insert(setup.id, piece(false));
            costs.batched.insert(setup.id, piece(true));
            costs.second = costs.second.zip(usd(true, false)).map(|(a, b)| a + b);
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
        let jobs = lock(&self.spending.in_flight.jobs);
        jobs.values().map(|flying| flying.all().calls).sum()
    }
}
