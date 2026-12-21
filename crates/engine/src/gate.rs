//! One pace per provider, shared by everything the engine sends to it: every job's pieces, a
//! passage asked about or a region read again from the review, the search by meaning's calls.
//! A provider is told apart by its id alone (a server of the researcher's own is one provider
//! per server), never by its name.
//!
//! The pace has three parts. A *hold*: a time before which nothing is sent, set by a limit a
//! provider stated (`Retry-After`) or by a refusal for the rate that stated none, so that every
//! call waits it out, not only the one refused. A *spacing* between two calls, learned: doubled
//! by each refusal for the rate or each overload, and eased by each call that passes, so the
//! pace recovers. And a *floor* under the spacing, from the requests per minute the researcher
//! set for the provider in Settings, if any. A gate also counts the calls that could not
//! connect in a row, which pause a job ([`crate::control`]), and wakes whoever waits for the
//! connection to come back when one passes.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use kalamu_core::{ProviderError, ProviderId, StopSignal};
use tokio::sync::Notify;
use tokio::time::Instant;

use crate::Engine;
use crate::control::lock;

/// The longest spacing learned between two calls: one a minute, the pace of the lowest tiers.
const SLOWEST: Duration = Duration::from_secs(60);

/// Below this, a spacing that eases off is gone.
const NO_SPACING: Duration = Duration::from_millis(50);

/// A provider's pace, shared by every call to it.
pub(crate) struct Gate {
    state: Mutex<State>,
    /// The first spacing after a refusal for the rate that stated no wait; doubled from there.
    first_spacing: Duration,
    /// Woken when a call passes after calls that could not connect.
    back: Notify,
}

#[derive(Default)]
struct State {
    /// The researcher's requests per minute, as a spacing; zero when none was set.
    floor: Duration,
    /// The spacing learned from refusals and overloads.
    spacing: Duration,
    /// When the next call may go, given the spacing.
    next: Option<Instant>,
    /// Nothing is sent before this.
    hold: Option<Instant>,
    /// Calls that could not connect, in a row.
    unreachable: u32,
}

/// What a call's end tells the pace.
pub(crate) enum Told<'a> {
    Passed,
    Failed(&'a ProviderError),
}

impl Gate {
    pub(crate) fn new(first_spacing: Duration, per_minute: Option<u32>) -> Self {
        Self {
            state: Mutex::new(State {
                floor: floor(per_minute),
                ..State::default()
            }),
            first_spacing: first_spacing.max(Duration::from_millis(1)),
            back: Notify::new(),
        }
    }

    /// Waits for this call's turn: past any hold, and its spacing after the call before. True
    /// when the job was paused or cancelled meanwhile, and nothing should be sent.
    pub(crate) async fn ready(&self, stop: &StopSignal) -> bool {
        loop {
            let at = {
                let mut state = lock(&self.state);
                let now = Instant::now();
                let mut at = now;
                if let Some(hold) = state.hold {
                    at = at.max(hold);
                }
                let spacing = state.spacing.max(state.floor);
                if !spacing.is_zero() {
                    if let Some(next) = state.next {
                        at = at.max(next);
                    }
                    state.next = Some(at + spacing);
                }
                at
            };
            if crate::retry::wait_until_unless_stopped(at, stop).await {
                return true;
            }
            // A refusal while this call waited may have set a later hold: wait for it too.
            let held = lock(&self.state)
                .hold
                .is_some_and(|hold| hold > Instant::now());
            if !held {
                return false;
            }
        }
    }

    /// What a call's end tells the pace: the calls that could not connect in a row, after it.
    pub(crate) fn tell(&self, told: Told<'_>) -> u32 {
        let mut state = lock(&self.state);
        match told {
            Told::Passed => {
                state.spacing = state.spacing * 4 / 5;
                if state.spacing < NO_SPACING {
                    state.spacing = Duration::ZERO;
                }
                if state.unreachable > 0 {
                    state.unreachable = 0;
                    self.back.notify_waiters();
                }
            }
            Told::Failed(ProviderError::Unreachable(_)) => {
                state.unreachable += 1;
            }
            Told::Failed(ProviderError::RateLimited { retry_after, .. }) => {
                state.unreachable = 0;
                state.spacing = (state.spacing * 2).max(self.first_spacing).min(SLOWEST);
                // A stated wait is honoured by every call, and a second more for the clocks;
                // none stated, the calls wait one spacing.
                let wait = retry_after.map_or(state.spacing, |d| d + Duration::from_secs(1));
                let until = Instant::now() + wait;
                state.hold = Some(state.hold.map_or(until, |hold| hold.max(until)));
            }
            // A service that is busy or failing answers more often when sent less.
            Told::Failed(ProviderError::Transient(_)) => {
                state.unreachable = 0;
                state.spacing = (state.spacing * 2).max(self.first_spacing).min(SLOWEST);
            }
            // Any other answer came from the provider: the connection is there.
            Told::Failed(_) => {
                if state.unreachable > 0 {
                    state.unreachable = 0;
                    self.back.notify_waiters();
                }
            }
        }
        state.unreachable
    }

    /// Waits until a call to this provider passes, or `wait` has gone by.
    pub(crate) async fn passed_or(&self, wait: Duration) {
        let _ = tokio::time::timeout(wait, self.back.notified()).await;
    }

    fn set_floor(&self, per_minute: Option<u32>) {
        lock(&self.state).floor = floor(per_minute);
    }
}

/// The spacing that keeps calls under `per_minute`; zero for none.
fn floor(per_minute: Option<u32>) -> Duration {
    per_minute
        .filter(|n| *n > 0)
        .map_or(Duration::ZERO, |n| Duration::from_secs(60) / n)
}

/// The engine's gates, one per provider met, and the researcher's limits for them.
#[derive(Default)]
pub(crate) struct Gates {
    gates: HashMap<ProviderId, Arc<Gate>>,
    per_minute: HashMap<ProviderId, u32>,
}

impl Engine {
    /// The pace of every call to `provider`.
    pub(crate) fn gate(&self, provider: &ProviderId) -> Arc<Gate> {
        let mut gates = lock(&self.gates);
        let per_minute = gates.per_minute.get(provider).copied();
        let first = self.config.base_delay / 5;
        gates
            .gates
            .entry(provider.clone())
            .or_insert_with(|| Arc::new(Gate::new(first, per_minute)))
            .clone()
    }

    /// The requests per minute the researcher allows each provider, from Settings: a provider
    /// left out, or given 0, is sent as fast as its answers allow. Applies at once, to the
    /// calls of jobs already running too.
    pub fn set_requests_per_minute(&self, limits: HashMap<ProviderId, u32>) {
        let mut gates = lock(&self.gates);
        for (id, gate) in &gates.gates {
            gate.set_floor(limits.get(id).copied());
        }
        gates.per_minute = limits;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn limited(wait: Option<Duration>) -> ProviderError {
        ProviderError::RateLimited {
            retry_after: wait,
            message: "slow down".into(),
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_stated_wait_holds_every_call_and_the_pace_recovers() {
        let gate = Gate::new(Duration::from_secs(1), None);
        let stop = StopSignal::default();
        let start = Instant::now();
        assert!(!gate.ready(&stop).await);
        assert_eq!(start.elapsed(), Duration::ZERO, "no limit, no wait");

        gate.tell(Told::Failed(&limited(Some(Duration::from_secs(20)))));
        assert!(!gate.ready(&stop).await);
        assert!(
            start.elapsed() >= Duration::from_secs(21),
            "the stated wait, and a second"
        );
        // The spacing learned: one second, then eased by each call that passes.
        let before = Instant::now();
        assert!(!gate.ready(&stop).await);
        assert!(before.elapsed() >= Duration::from_secs(1));
        for _ in 0..20 {
            gate.tell(Told::Passed);
        }
        let before = Instant::now();
        assert!(!gate.ready(&stop).await);
        assert!(!gate.ready(&stop).await);
        assert!(
            before.elapsed() <= Duration::from_secs(1),
            "the pace recovered"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn the_researchers_limit_spaces_calls_and_a_stop_ends_the_wait() {
        let gate = Gate::new(Duration::from_secs(1), Some(6));
        let stop = StopSignal::default();
        let start = Instant::now();
        for _ in 0..3 {
            assert!(!gate.ready(&stop).await);
        }
        assert!(
            start.elapsed() >= Duration::from_secs(20),
            "six a minute: ten seconds apart"
        );

        gate.tell(Told::Failed(&limited(Some(Duration::from_secs(300)))));
        let stopper = stop.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_secs(5)).await;
            stopper.stop();
        });
        assert!(gate.ready(&stop).await, "stopped while held");
    }

    #[test]
    fn calls_that_cannot_connect_are_counted_until_one_answers() {
        let gate = Gate::new(Duration::from_secs(1), None);
        let lost = ProviderError::Unreachable("no network".into());
        assert_eq!(gate.tell(Told::Failed(&lost)), 1);
        assert_eq!(gate.tell(Told::Failed(&lost)), 2);
        assert_eq!(gate.tell(Told::Failed(&limited(None))), 0, "it answered");
        assert_eq!(gate.tell(Told::Failed(&lost)), 1);
        assert_eq!(gate.tell(Told::Passed), 0);
    }
}
