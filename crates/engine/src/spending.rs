//! What the researcher spends (#281), where the engine pays: each paid call or batch answer is
//! written to the ledger as it is stored ([`Engine::record_spending`]); and a job's run stops
//! sending once its cost reaches its ceiling, or passes its estimate by the margin
//! ([`kalamu_core::spending::past_estimate`]), pausing the job with a hold the job database
//! keeps, so a job resumed after a restart never runs past either.
//!
//! The check is made before each unit is sent, before a source is opened, before an economy
//! batch is sent and before a table of contents is combined: calls already sent finish, are
//! stored and are paid, as on any pause, and a batch already with the provider is paid when it
//! comes back. Before a unit of a job's pool is sent, the calls in flight are counted at their
//! estimates too ([`crate::in_flight`]), so calls sent together do not pass a ceiling together.
//! An answer taken from the cache costs nothing and writes no line.

use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};

use kalamu_catalog::{Catalog, Pricing};
use kalamu_core::spending::{hold_for, month_hold};
use kalamu_core::{
    Job, JobHold, JobId, JobLimits, Pace, Provider, ProviderId, Reach, SourceId, SpendingKind,
    SpendingLine, StopSignal, StoreError, Timestamp, Usage,
};

use crate::control::lock;
use crate::in_flight::{BatchesOut, Book};
use crate::{Engine, EngineError, EstimateRequest};

/// The researcher's choices in Settings › Spending.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpendingRules {
    /// The ceiling a job takes when it is first started without one of its own: a workflow's
    /// steps, the rest of a sample, a job made before the ledger. `None` for none.
    pub default_ceiling_usd: Option<f64>,
    /// Whether a job whose cost passes its estimate by the margin pauses.
    pub pause_past_estimate: bool,
    /// What all the work of a month may spend, in the computer's own time zone: once the
    /// ledger's lines of the month reach it, every job pauses before its next paid call.
    /// `None` for none.
    pub month_ceiling_usd: Option<f64>,
}

impl Default for SpendingRules {
    fn default() -> Self {
        Self {
            default_ceiling_usd: None,
            pause_past_estimate: true,
            month_ceiling_usd: None,
        }
    }
}

/// Who a call was paid for, as its ledger line names it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Paid {
    pub job: JobId,
    pub source: SourceId,
    pub kind: SpendingKind,
}

/// What may be spent, what this month has, and what is being spent now.
#[derive(Default)]
pub(crate) struct Spending {
    /// The rules in use, replaced whole from Settings.
    rules: RwLock<SpendingRules>,
    /// This month's spending, kept between two readings of the ledger.
    pub(crate) month: Month,
    /// Every job's calls in flight, counted against a ceiling before another is sent
    /// ([`crate::in_flight`]).
    pub(crate) in_flight: Arc<Book>,
    /// What the batches with the providers hold of it, until each is back.
    pub(crate) batches: BatchesOut,
}

/// How long this month's total is kept in memory before the ledger is added up again: what the
/// engine pays is added to it as it is written, so the ledger is read again only for what it
/// cannot see change, the month turning over above all.
const LEDGER_READ_AGAIN: Duration = Duration::from_secs(15);

/// What the ledger holds for this month, as the engine last read it and with what it has
/// written since ([`Engine::month_spent`]): the check before each call asks it, and asking the
/// ledger each time added the month's lines up twice a call.
#[derive(Default)]
pub(crate) struct Month(Mutex<Option<MonthRead>>);

/// The month's total, and when the ledger was last added up for it.
#[derive(Clone, Copy)]
struct MonthRead {
    usd: f64,
    at: Instant,
}

impl Month {
    /// Takes `usd` for the month's total as if the ledger had just said so, for the tests.
    #[cfg(test)]
    pub(crate) fn believe(&self, usd: f64) {
        *lock(&self.0) = Some(MonthRead {
            usd,
            at: Instant::now(),
        });
    }
}

impl MonthRead {
    /// The total, while it is recent enough at `now` to stand for the ledger.
    fn known(self, now: Instant) -> Option<f64> {
        (now.saturating_duration_since(self.at) < LEDGER_READ_AGAIN).then_some(self.usd)
    }
}

/// `listed` as the engine prices work with it (#412): a model with no price of any kind, of a
/// provider whose work stays on this computer ([`Provider::reach`]), costs nothing, as the
/// engines inside Kalamu do at the list's price of nothing. So a model of a server of the
/// researcher's own on this computer, given no price in Settings, is estimated, paid for and
/// held to a ceiling at nothing; a price typed is kept, on this computer too; and one on the
/// network, given none, stays not priced: someone else's machine may cost something.
pub(crate) fn priced_here(listed: &Catalog, providers: &[Arc<dyn Provider>]) -> Catalog {
    let here = |provider: &ProviderId| {
        providers
            .iter()
            .any(|p| &p.id() == provider && p.reach() == Reach::ThisComputer)
    };
    let mut priced = listed.clone();
    for model in priced
        .models
        .iter_mut()
        .chain(priced.decision_models.iter_mut().map(|d| &mut d.0))
    {
        if model.pricing.is_unset() && here(&model.provider) {
            model.pricing = Pricing::nothing();
        }
    }
    priced
}

impl Engine {
    /// Takes the researcher's spending choices, at launch and at each save of the settings: a
    /// job running takes them at its next start.
    pub fn set_spending_rules(&self, rules: SpendingRules) {
        match self.spending.rules.write() {
            Ok(mut r) => *r = rules,
            Err(p) => *p.into_inner() = rules,
        }
    }

    pub(crate) fn spending_rules(&self) -> SpendingRules {
        self.spending
            .rules
            .read()
            .map(|r| *r)
            .unwrap_or_else(|p| *p.into_inner())
    }

    /// Sets the ceiling of `job`, or with `None` takes it away: at Start, before the job is first
    /// started, and when the researcher resumes a job its ceiling paused. Takes effect at the
    /// job's next start.
    pub fn set_job_ceiling(&self, job: JobId, ceiling_usd: Option<f64>) -> Result<(), EngineError> {
        let ceiling_usd = ceiling_usd.filter(|c| c.is_finite() && *c > 0.0);
        let mut limits = self.store.job_limits(job)?.unwrap_or(JobLimits {
            job,
            ..JobLimits::default()
        });
        limits.ceiling_usd = ceiling_usd;
        self.store.put_job_limits(&limits)?;
        Ok(())
    }

    /// The ceiling `job` stops at, once it has one.
    pub fn job_ceiling(&self, job: JobId) -> Result<Option<f64>, EngineError> {
        Ok(self.store.job_limits(job)?.and_then(|l| l.ceiling_usd))
    }

    /// The researcher starts a job Kalamu paused past its estimate: their word to go on, so it
    /// is not paused for it again. A ceiling's hold is lifted only by a new ceiling or none.
    pub(crate) fn accept_hold(&self, job: JobId) -> Result<(), EngineError> {
        if let Some(mut limits) = self.store.job_limits(job)?
            && let Some(hold) = limits.hold.take()
        {
            if matches!(hold, JobHold::PastEstimate { .. }) {
                limits.past_estimate = true;
            }
            self.store.put_job_limits(&limits)?;
        }
        Ok(())
    }

    /// Clears the hold kept in the job database, when there is one.
    pub(crate) fn forget_kept_hold(&self, job: JobId) -> Result<(), StoreError> {
        if let Some(mut limits) = self.store.job_limits(job)?
            && limits.hold.take().is_some()
        {
            self.store.put_job_limits(&limits)?;
        }
        Ok(())
    }

    /// Keeps a hold about spending in the job database.
    pub(crate) fn keep_hold(&self, job: JobId, hold: &JobHold) -> Result<(), StoreError> {
        let mut limits = self.store.job_limits(job)?.unwrap_or(JobLimits {
            job,
            ..JobLimits::default()
        });
        limits.hold = Some(hold.clone());
        self.store.put_job_limits(&limits)
    }

    /// What `job` may spend in this run: its terms, made at its first start with the default
    /// ceiling when the researcher set none, and its estimate worked out once.
    pub(crate) fn limits_for_run(&self, job: &Job) -> Result<JobLimits, EngineError> {
        let mut limits = match self.store.job_limits(job.id)? {
            Some(limits) => limits,
            None => JobLimits {
                job: job.id,
                ceiling_usd: self.spending_rules().default_ceiling_usd,
                ..JobLimits::default()
            },
        };
        if !limits.estimated {
            limits.estimate_usd = self.job_estimate(job);
            limits.estimated = true;
        }
        self.store.put_job_limits(&limits)?;
        Ok(limits)
    }

    /// Records the pre-computed new-work estimate for a job whose earlier pieces come from the
    /// cache (a comparison made from finished work, or the rest of a sample), so
    /// `pause_past_estimate` measures only what this job will pay.
    pub(crate) fn preset_estimate(
        &self,
        job: JobId,
        pace: Pace,
        estimate: &crate::Estimate,
    ) -> Result<(), StoreError> {
        let estimate_usd = match pace {
            Pace::Economy => estimate.total_economy_usd.or(estimate.total_usd),
            _ => estimate.total_usd,
        };
        let mut limits = self.store.job_limits(job)?.unwrap_or(JobLimits {
            job,
            ceiling_usd: self.spending_rules().default_ceiling_usd,
            ..JobLimits::default()
        });
        limits.estimate_usd = estimate_usd;
        limits.estimated = true;
        self.store.put_job_limits(&limits)
    }

    /// What the whole job was estimated to cost at its pace, as New job showed it.
    fn job_estimate(&self, job: &Job) -> Option<f64> {
        let request = EstimateRequest {
            task: job.task,
            sources: job.sources.clone(),
            setups: job
                .setups
                .iter()
                .map(|s| crate::rest::request_of(job.task, s))
                .collect(),
            sample_pages: job.settings.sample_pages,
            sample_spread: job.settings.sample_spread,
        };
        let estimate = self.estimate(&request);
        match job.settings.pace {
            Pace::Economy => estimate.total_economy_usd.or(estimate.total_usd),
            _ => estimate.total_usd,
        }
    }

    /// Pauses the running job `id` when what it has spent reaches its ceiling or passes its
    /// estimate, or what every job spent this month reaches the monthly ceiling and it pays for a
    /// model; true when it is paused. `stop` is its run's own signal.
    pub(crate) fn hold_if_over(
        &self,
        id: JobId,
        limits: &JobLimits,
        spent: &Mutex<f64>,
        stop: &StopSignal,
    ) -> bool {
        let spent = *lock(spent);
        let rules = self.spending_rules();
        let hold = hold_for(limits, spent, rules.pause_past_estimate)
            .or_else(|| self.month_hold_of(id, rules.month_ceiling_usd));
        match hold {
            Some(hold) => self.hold_job(id, hold, stop),
            None => false,
        }
    }

    /// The monthly ceiling's hold, once the ledger's lines of this month reach it: every job
    /// running, and what the search by meaning paid, count; a ledger that cannot be read holds
    /// nothing back, and is said in the log.
    fn month_hold(&self, ceiling_usd: Option<f64>) -> Option<JobHold> {
        month_hold(ceiling_usd, self.month_spent_against(ceiling_usd)?, 0.0)
    }

    /// The monthly ceiling's hold on the job `id`: none for one whose models all cost nothing
    /// (offline ones, a server on this computer), which adds nothing to the month.
    fn month_hold_of(&self, id: JobId, ceiling_usd: Option<f64>) -> Option<JobHold> {
        self.month_hold(ceiling_usd).filter(|_| self.pays(id))
    }

    /// Whether any call of the job `id` is paid for; taken to be when the job cannot be read.
    pub(crate) fn pays(&self, id: JobId) -> bool {
        self.store.job(id).map_or(true, |job| {
            job.setups.iter().any(|s| {
                self.priced(&s.provider, &s.model)
                    || s.merge
                        .as_ref()
                        .is_some_and(|m| self.priced(&m.provider, &m.model))
            })
        })
    }

    /// What this month has spent, to be measured against `ceiling_usd`; `None` without a
    /// ceiling, or when the ledger cannot be read. The total kept in memory answers while it
    /// is under the ceiling; one that reached it is read from the ledger before it is
    /// believed, so a job is never paused, nor a call refused, on a figure of last month's.
    pub(crate) fn month_spent_against(&self, ceiling_usd: Option<f64>) -> Option<f64> {
        ceiling_usd?;
        let mut month = lock(&self.spending.month.0);
        if let Some(usd) = (*month).and_then(|read| read.known(Instant::now()))
            && month_hold(ceiling_usd, usd, 0.0).is_none()
        {
            return Some(usd);
        }
        self.read_month(&mut month)
    }

    /// Adds this month's ledger up and keeps the total; a ledger that cannot be read keeps
    /// none, and is said in the log.
    fn read_month(&self, month: &mut Option<MonthRead>) -> Option<f64> {
        let read = self
            .store
            .spent_this_month(&self.engines_inside())
            .inspect_err(|e| tracing::warn!(error = %e, "this month's spending could not be read"))
            .ok();
        *month = read.map(|usd| MonthRead {
            usd,
            at: Instant::now(),
        });
        read
    }

    /// Writes `line` to the ledger and adds its cost to the month's total kept in memory, as
    /// one step: a check never reads a total without a line the ledger already holds.
    fn write_line(&self, line: &SpendingLine) -> Result<(), StoreError> {
        let mut month = lock(&self.spending.month.0);
        self.store.add_spending(line)?;
        if let (Some(read), Some(cost)) = (month.as_mut(), line.cost_usd) {
            read.usd += cost;
        }
        Ok(())
    }

    /// The ledger was written to by other than [`Engine::record_spending`] (a run or a
    /// question of the search by meaning, whose log writes its own line): the month's total is
    /// read again at the next check.
    pub(crate) fn ledger_changed(&self) {
        *lock(&self.spending.month.0) = None;
    }

    /// Writes a paid call to the ledger: its provider, model, usage and the price applied now.
    /// A priced call that reported nothing writes no line. A call to an engine inside Kalamu
    /// (a provider the catalogue marks `local`) is written without a cost, counted apart and
    /// never added in as nothing, whatever its catalogue price of nothing says (rc1's H7); so
    /// is a call to another provider on this computer that cost nothing (a server of the
    /// researcher's own given no price, #412), which Settings › Spending reads as on this
    /// computer with nothing to pay ([`Engine::on_this_computer`]).
    pub(crate) fn record_spending(
        &self,
        paid: Paid,
        provider: &ProviderId,
        model: &str,
        usage: &Usage,
        cost_usd: Option<f64>,
    ) -> Result<(), StoreError> {
        let cost_usd = self.ledger_cost(provider, cost_usd);
        let line = SpendingLine {
            at: Timestamp::now(),
            kind: paid.kind,
            provider: provider.clone(),
            model: model.to_string(),
            job: Some(paid.job),
            source: Some(paid.source),
            project: None,
            usage: usage.clone(),
            cost_usd,
        };
        if !line.counts() {
            return Ok(());
        }
        self.write_line(&line)
    }

    /// Writes a paid call made for a project by name, with no job (an answer written from its
    /// passages), to the ledger, as [`Engine::record_spending`] writes a job's.
    pub(crate) fn record_project_spending(
        &self,
        kind: SpendingKind,
        project: kalamu_core::ProjectId,
        provider: &ProviderId,
        model: &str,
        usage: &Usage,
        cost_usd: Option<f64>,
    ) -> Result<(), StoreError> {
        let cost_usd = self.ledger_cost(provider, cost_usd);
        let line = SpendingLine {
            at: Timestamp::now(),
            kind,
            provider: provider.clone(),
            model: model.to_string(),
            job: None,
            source: None,
            project: Some(project),
            usage: usage.clone(),
            cost_usd,
        };
        if !line.counts() {
            return Ok(());
        }
        self.write_line(&line)
    }

    /// Whether this month's spending has reached the monthly ceiling, so that no paid call is
    /// sent outside a job either.
    pub(crate) fn month_ceiling_reached(&self) -> bool {
        self.month_hold(self.spending_rules().month_ceiling_usd)
            .is_some()
    }

    /// Whether the monthly ceiling blocks a call to `model` of `provider`: only models that
    /// carry a price are blocked; free local/offline models still run.
    pub(crate) fn month_ceiling_blocks(&self, provider: &ProviderId, model: &str) -> bool {
        self.priced(provider, model) && self.month_ceiling_reached()
    }

    /// The cost a ledger line of `provider` is written with: none for an engine inside Kalamu,
    /// and none for a call on this computer that cost nothing, counted apart.
    fn ledger_cost(&self, provider: &ProviderId, cost_usd: Option<f64>) -> Option<f64> {
        let free = cost_usd.is_none_or(|c| c == 0.0);
        if self.inside_kalamu(provider) || (free && self.stays_here(provider)) {
            None
        } else {
            cost_usd
        }
    }

    /// Whether what `provider` is sent stays on this computer, as it says.
    fn stays_here(&self, provider: &ProviderId) -> bool {
        self.provider(provider)
            .is_ok_and(|p| p.reach() == Reach::ThisComputer)
    }

    /// The providers whose calls cost nothing to send, on this computer: the engines inside
    /// Kalamu and the providers that say their work stays here (a server of the researcher's
    /// own at an address of this computer). Settings › Spending reads their calls written
    /// without a cost as on this computer, nothing to pay; another call without a cost is not
    /// priced. A server is read by where it is now: one since moved to the network, or
    /// removed, has its earlier calls read as not priced.
    pub fn on_this_computer(&self) -> Vec<ProviderId> {
        let mut here = self.engines_inside();
        for p in self.current_providers().iter() {
            let id = p.id();
            if p.reach() == Reach::ThisComputer && !here.contains(&id) {
                here.push(id);
            }
        }
        here
    }

    /// Whether `provider` is an engine inside Kalamu, as the catalogue says.
    pub(crate) fn inside_kalamu(&self, provider: &ProviderId) -> bool {
        self.current_catalog()
            .providers
            .iter()
            .any(|p| &p.id == provider && p.local)
    }

    /// The engines inside Kalamu, whose calls Settings › Spending counts as not priced.
    pub fn engines_inside(&self) -> Vec<ProviderId> {
        self.current_catalog()
            .providers
            .iter()
            .filter(|p| p.local)
            .map(|p| p.id.clone())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_months_total_stands_for_the_ledger_only_for_a_while() {
        let at = Instant::now();
        let read = MonthRead { usd: 1.5, at };
        assert_eq!(read.known(at), Some(1.5));
        assert_eq!(read.known(at + LEDGER_READ_AGAIN / 2), Some(1.5));
        assert_eq!(read.known(at + LEDGER_READ_AGAIN), None, "read again");
    }
}
