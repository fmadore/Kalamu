//! When a failed call is sent again, one policy for every path that calls a provider and waits
//! for its answer: a job's piece, a batch of the search by meaning, an answer from a search's
//! passages. What differs between them is said when the policy is made, not written again.
//!
//! - A refusal for the rate is waited out at the provider's [`crate::gate`], which holds every
//!   call to it for as long as the provider asks. A *patient* call (a piece, a preparation's
//!   batch) does not count it as an attempt, for up to [`LIMIT_PATIENCE`] in all; another call
//!   (a question the researcher waits on) counts it, and sends again as soon as the gate lets it.
//! - Any other passing failure ([`ProviderError::is_retryable`]) counts as an attempt and is
//!   sent again after `base × 2^attempt`, spread by piece so parallel retries do not land
//!   together, while attempts remain.
//! - An offline engine that ran short of memory ([`ProviderError::OutOfMemory`]) is sent again
//!   once, the same way: its program gave its memory back when it ended, and what else held
//!   memory may have let go of it, as on an 8 GB Mac whose page read at once when retried by
//!   hand (#380). A second time, it fails, saying what to do.
//! - A connection that could not be made is the caller's to judge (a piece's job may pause,
//!   [`crate::held`]); [`Retry::not_connected`] gives the piece its delays without counting them.
//! - Everything else fails at once. Every wait ends early on a pause or a cancel.
//!
//! The loop that asks the policy is written once too ([`send`]): each path says, through
//! [`Call`], what an attempt is and what it does of a failure.
//!
//! A batch's submission keeps its own rule (`batch/send.rs`): it is sent again only where no
//! batch can have been made (a refusal for the rate, a connection never made, an upload cut
//! short), because a request for the batch that timed out may have made it, and a second would
//! pay twice.

use std::time::Duration;

use kalamu_core::{ProviderError, StopSignal};
use tokio::time::Instant;

use crate::EngineConfig;
use crate::gate::{Gate, Told};

/// How long one call waits out refusals for the rate in all before they count: long enough for
/// any per-minute limit, which a provider states in seconds.
pub(crate) const LIMIT_PATIENCE: Duration = Duration::from_secs(15 * 60);

/// Calls of one piece that could not connect before it fails anyway, when the provider's other
/// calls keep answering.
const MOST_NOT_CONNECTED: u32 = 8;

/// One call's retries: made with the engine's settings, told each failure, and asked whether to
/// send again and after how long.
pub(crate) struct Retry {
    max_attempts: u32,
    base_delay: Duration,
    /// The piece's index, which spreads parallel retries; zero for a call that is no piece.
    spread: u32,
    patient: bool,
    /// Attempts counted towards `max_attempts`.
    attempt: u32,
    /// Since when this call has been refused for the rate, while patient.
    limited_since: Option<Instant>,
    /// Connections not made, counted apart.
    not_connected: u32,
    /// Whether a run short of memory was already sent again.
    memory_retried: bool,
}

impl Retry {
    /// A call that counts every failure, refusals for the rate included.
    pub(crate) fn new(config: &EngineConfig) -> Self {
        Self {
            max_attempts: config.max_attempts.max(1),
            base_delay: config.base_delay,
            spread: 0,
            patient: false,
            attempt: 0,
            limited_since: None,
            not_connected: 0,
            memory_retried: false,
        }
    }

    /// Refusals for the rate waited out without counting, for up to [`LIMIT_PATIENCE`].
    pub(crate) fn patient(mut self) -> Self {
        self.patient = true;
        self
    }

    /// Retries spread by the piece's index.
    pub(crate) fn spread(mut self, index: u32) -> Self {
        self.spread = index;
        self
    }

    /// Whether an attempt remains.
    pub(crate) fn may_send(&self) -> bool {
        self.attempt < self.max_attempts
    }

    /// After `err`, how long to wait before sending again, or `None` to give up. A refusal for
    /// the rate waits nothing here: the gate holds the next call.
    pub(crate) fn after(&mut self, err: &ProviderError) -> Option<Duration> {
        let limited = matches!(err, ProviderError::RateLimited { .. });
        if limited
            && self.patient
            && self
                .limited_since
                .get_or_insert_with(Instant::now)
                .elapsed()
                < LIMIT_PATIENCE
        {
            return Some(Duration::ZERO);
        }
        let short_of_memory = matches!(err, ProviderError::OutOfMemory(_));
        let passing = err.is_retryable() || (short_of_memory && !self.memory_retried);
        if !passing || self.attempt + 1 >= self.max_attempts {
            return None;
        }
        self.memory_retried |= short_of_memory;
        let delay = if limited {
            Duration::ZERO
        } else {
            backoff(self.base_delay, self.attempt, self.spread)
        };
        self.attempt += 1;
        Some(delay)
    }

    /// After a connection that could not be made, how long to wait before trying again without
    /// counting an attempt, or `None` once [`MOST_NOT_CONNECTED`] have failed.
    pub(crate) fn not_connected(&mut self) -> Option<Duration> {
        if self.not_connected >= MOST_NOT_CONNECTED {
            return None;
        }
        let delay = backoff(self.base_delay, self.not_connected, self.spread);
        self.not_connected += 1;
        Some(delay)
    }
}

/// One call as [`send`] makes it: what differs between the paths that call a provider and wait
/// for its answer (a job's piece, a project's single call, a batch of the search by meaning),
/// said once each; the loop itself is written once.
pub(crate) trait Call {
    /// What an attempt that passed gives.
    type Answer;
    /// What ends the call otherwise than by an answer, a stop or a failure: a ceiling reached,
    /// a job paused, an error of the engine's own.
    type Early;

    /// Asked before each attempt after the first, once the provider's gate lets it through:
    /// `Some` ends the call without sending again.
    fn before_retry(&mut self) -> Option<Self::Early> {
        None
    }

    /// One attempt: the request made, sent, and its answer checked.
    async fn attempt(&mut self) -> Result<Result<Self::Answer, ProviderError>, Self::Early>;

    /// After an attempt that failed otherwise than by a stop: whether to send again, and after
    /// how long. `in_a_row` is how many of the provider's calls have failed to connect in a
    /// row, as its gate counts them. [`usual`] is the policy's own answer.
    fn failed(&mut self, err: ProviderError, in_a_row: u32, retry: &mut Retry)
    -> Next<Self::Early>;
}

/// What follows an attempt that failed.
pub(crate) enum Next<E> {
    /// Sent again after this long, the failure kept as the last one.
    Wait(Duration, ProviderError),
    /// Not sent again: the call failed with this.
    GiveUp(ProviderError),
    /// The call ends otherwise.
    End(E),
}

/// The policy's own answer to a failure: sent again after [`Retry::after`]'s delay, or given up.
pub(crate) fn usual<E>(err: ProviderError, retry: &mut Retry) -> Next<E> {
    match retry.after(&err) {
        Some(delay) => Next::Wait(delay, err),
        None => Next::GiveUp(err),
    }
}

/// How a call ended, after its retries.
pub(crate) enum Tried<T, E> {
    Answer(T),
    /// Paused or cancelled: while it waited its turn, during the call, or between two attempts.
    Stopped,
    /// Failed for good, with the last failure; none when no attempt was made.
    Failed(Option<ProviderError>),
    Ended(E),
}

/// One call with its retries, at the provider's pace: each attempt waits its turn at `gate`,
/// which is told how it went; a failure is sent again as `call` and `retry` decide, after a
/// wait that a raised `stop` cuts short.
pub(crate) async fn send<C: Call>(
    call: &mut C,
    gate: &Gate,
    mut retry: Retry,
    stop: &StopSignal,
) -> Tried<C::Answer, C::Early> {
    let mut last: Option<ProviderError> = None;
    let mut first = true;
    while retry.may_send() {
        // Paused or cancelled while it waited its turn: nothing sent.
        if gate.ready(stop).await {
            return Tried::Stopped;
        }
        if !std::mem::take(&mut first)
            && let Some(early) = call.before_retry()
        {
            return Tried::Ended(early);
        }
        let answer = match call.attempt().await {
            Ok(answer) => answer,
            Err(early) => return Tried::Ended(early),
        };
        let in_a_row = gate.tell(match &answer {
            Ok(_) => Told::Passed,
            Err(err) => Told::Failed(err),
        });
        match answer {
            Ok(answer) => return Tried::Answer(answer),
            Err(ProviderError::Interrupted) => return Tried::Stopped,
            Err(err) => match call.failed(err, in_a_row, &mut retry) {
                Next::Wait(delay, err) => {
                    last = Some(err);
                    // Paused or cancelled meanwhile: no further attempt, which would be paid
                    // for.
                    if wait_unless_stopped(delay, stop).await {
                        return Tried::Stopped;
                    }
                }
                Next::GiveUp(err) => return Tried::Failed(Some(err)),
                Next::End(early) => return Tried::Ended(early),
            },
        }
    }
    Tried::Failed(last)
}

/// Waits until `at`, ending early if the job is paused or cancelled; true when it was.
pub(crate) async fn wait_until_unless_stopped(at: Instant, stop: &StopSignal) -> bool {
    let step = Duration::from_millis(100);
    while !stop.is_stopped() {
        let now = Instant::now();
        if now >= at {
            break;
        }
        tokio::time::sleep((at - now).min(step)).await;
    }
    stop.is_stopped()
}

/// Waits `delay`, ending early if the job is paused or cancelled; true when it was.
pub(crate) async fn wait_unless_stopped(delay: Duration, stop: &StopSignal) -> bool {
    let step = Duration::from_millis(100);
    let mut left = delay;
    while !left.is_zero() && !stop.is_stopped() {
        let nap = left.min(step);
        tokio::time::sleep(nap).await;
        left -= nap;
    }
    stop.is_stopped()
}

/// `base × 2^attempt`, plus up to two seconds spread by piece so parallel retries do not land
/// together.
fn backoff(base: Duration, attempt: u32, index: u32) -> Duration {
    let spread = Duration::from_millis(u64::from(index % 8) * 250);
    base * 2u32.saturating_pow(attempt).min(32) + spread
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> EngineConfig {
        EngineConfig {
            max_attempts: 3,
            base_delay: Duration::from_secs(1),
            ..EngineConfig::default()
        }
    }

    fn limited() -> ProviderError {
        ProviderError::RateLimited {
            retry_after: None,
            message: "slow down".into(),
        }
    }

    #[test]
    fn a_passing_failure_waits_longer_each_time_until_the_attempts_run_out() {
        let mut retry = Retry::new(&config()).spread(1);
        let busy = ProviderError::Transient("busy".into());
        assert_eq!(retry.after(&busy), Some(Duration::from_millis(1250)));
        assert_eq!(retry.after(&busy), Some(Duration::from_millis(2250)));
        assert_eq!(retry.after(&busy), None, "the third attempt was the last");
        assert_eq!(retry.attempt, 2);
    }

    #[test]
    fn a_failure_that_would_fail_again_is_not_sent_again() {
        let mut retry = Retry::new(&config());
        assert_eq!(
            retry.after(&ProviderError::InvalidRequest("bad".into())),
            None
        );
    }

    #[test]
    fn a_run_short_of_memory_is_sent_again_once() {
        let mut retry = Retry::new(&config());
        let short = ProviderError::OutOfMemory(
            "1:09.557.654 E error: Insufficient Memory \
             (00000008:kIOGPUCommandBufferCallbackErrorOutOfMemory)"
                .into(),
        );
        assert_eq!(retry.after(&short), Some(Duration::from_secs(1)));
        assert_eq!(retry.after(&short), None, "a second time, it fails");
        assert_eq!(retry.attempt, 1);
        // Once only, even with a passing failure between.
        let mut retry = Retry::new(&EngineConfig {
            max_attempts: 5,
            ..config()
        });
        assert!(retry.after(&short).is_some());
        assert!(
            retry
                .after(&ProviderError::Transient("busy".into()))
                .is_some()
        );
        assert_eq!(retry.after(&short), None);
        // Nor past the attempts left.
        let mut retry = Retry::new(&EngineConfig {
            max_attempts: 1,
            ..config()
        });
        assert_eq!(retry.after(&short), None);
    }

    #[test]
    fn a_patient_call_waits_out_limits_without_counting_them() {
        let mut retry = Retry::new(&config()).patient();
        for _ in 0..10 {
            assert_eq!(retry.after(&limited()), Some(Duration::ZERO));
        }
        assert_eq!(retry.attempt, 0);
        assert!(retry.may_send());
    }

    #[test]
    fn another_call_counts_limits_and_leaves_the_wait_to_the_gate() {
        let mut retry = Retry::new(&config());
        assert_eq!(retry.after(&limited()), Some(Duration::ZERO));
        assert_eq!(retry.after(&limited()), Some(Duration::ZERO));
        assert_eq!(retry.after(&limited()), None);
    }

    #[test]
    fn connections_not_made_are_counted_apart() {
        let mut retry = Retry::new(&config());
        for _ in 0..MOST_NOT_CONNECTED {
            assert!(retry.not_connected().is_some());
        }
        assert_eq!(retry.not_connected(), None);
        assert_eq!(retry.attempt, 0);
    }

    /// A call that fails as scripted, then answers; it counts its attempts and may refuse a
    /// retry.
    struct Scripted {
        failures: Vec<ProviderError>,
        attempts: u32,
        refuse_retry: bool,
        stop_when_failed: Option<StopSignal>,
    }

    impl Scripted {
        fn failing(failures: Vec<ProviderError>) -> Self {
            Self {
                failures,
                attempts: 0,
                refuse_retry: false,
                stop_when_failed: None,
            }
        }
    }

    impl Call for Scripted {
        type Answer = u32;
        type Early = &'static str;

        fn before_retry(&mut self) -> Option<Self::Early> {
            self.refuse_retry.then_some("ceiling")
        }

        async fn attempt(&mut self) -> Result<Result<u32, ProviderError>, Self::Early> {
            self.attempts += 1;
            if self.failures.is_empty() {
                Ok(Ok(self.attempts))
            } else {
                Ok(Err(self.failures.remove(0)))
            }
        }

        fn failed(
            &mut self,
            err: ProviderError,
            _in_a_row: u32,
            retry: &mut Retry,
        ) -> Next<Self::Early> {
            if let Some(stop) = &self.stop_when_failed {
                stop.stop();
            }
            usual(err, retry)
        }
    }

    fn busy() -> ProviderError {
        ProviderError::Transient("busy".into())
    }

    #[tokio::test(start_paused = true)]
    async fn the_loop_sends_again_after_passing_failures_until_an_answer() {
        let gate = Gate::new(Duration::from_secs(1), None);
        let stop = StopSignal::default();
        let mut call = Scripted::failing(vec![busy(), busy()]);
        let tried = send(&mut call, &gate, Retry::new(&config()), &stop).await;
        assert!(matches!(tried, Tried::Answer(3)));
    }

    #[tokio::test(start_paused = true)]
    async fn the_loop_fails_with_the_last_failure_once_the_attempts_run_out() {
        let gate = Gate::new(Duration::from_secs(1), None);
        let stop = StopSignal::default();
        let mut call = Scripted::failing(vec![busy(), busy(), busy(), busy()]);
        let tried = send(&mut call, &gate, Retry::new(&config()), &stop).await;
        assert!(matches!(
            tried,
            Tried::Failed(Some(ProviderError::Transient(_)))
        ));
        assert_eq!(call.attempts, 3);
        // A failure that would fail again is not sent again.
        let mut call = Scripted::failing(vec![ProviderError::InvalidRequest("bad".into())]);
        let tried = send(&mut call, &gate, Retry::new(&config()), &stop).await;
        assert!(matches!(
            tried,
            Tried::Failed(Some(ProviderError::InvalidRequest(_)))
        ));
        assert_eq!(call.attempts, 1);
    }

    #[tokio::test(start_paused = true)]
    async fn the_loop_ends_early_before_a_retry_and_on_a_stop_sends_nothing_more() {
        let gate = Gate::new(Duration::from_secs(1), None);
        let stop = StopSignal::default();
        let mut call = Scripted::failing(vec![busy()]);
        call.refuse_retry = true;
        let tried = send(&mut call, &gate, Retry::new(&config()), &stop).await;
        assert!(matches!(tried, Tried::Ended("ceiling")));
        assert_eq!(
            call.attempts, 1,
            "asked only before an attempt after the first"
        );

        // Stopped while it waits to send again: no further attempt.
        let mut call = Scripted::failing(vec![busy()]);
        call.stop_when_failed = Some(stop.clone());
        let tried = send(&mut call, &gate, Retry::new(&config()), &stop).await;
        assert!(matches!(tried, Tried::Stopped));
        assert_eq!(call.attempts, 1);
        // Already stopped: nothing is sent at all.
        let mut call = Scripted::failing(Vec::new());
        let tried = send(&mut call, &gate, Retry::new(&config()), &stop).await;
        assert!(matches!(tried, Tried::Stopped));
        assert_eq!(call.attempts, 0);
        // An attempt the provider says was interrupted is a stop, not a failure.
        let mut call = Scripted::failing(vec![ProviderError::Interrupted]);
        let tried = send(
            &mut call,
            &gate,
            Retry::new(&config()),
            &StopSignal::default(),
        )
        .await;
        assert!(matches!(tried, Tried::Stopped));
    }
}
