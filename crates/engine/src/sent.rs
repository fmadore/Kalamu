//! What a provider records as sent with a request ([`Provider::sent_settings`]), asked without
//! holding up the runtime.
//!
//! An engine inside Kalamu names the device it runs on, and the first time it is asked it may
//! wait for its graphics builds to list their devices: up to half a minute, once. The answer is
//! not a future, and the request it reads borrows a piece's input, so it cannot be handed to
//! another thread: the worker asking is lent to the wait instead (`block_in_place`), and the
//! runtime's other tasks go on on another. A company's service, or a server on the network,
//! answers from the request alone and is asked as before.

use kalamu_core::{ProcessRequest, Provider, Reach, RequestSetting};

/// The settings `provider` sends with `request`, one call, not batched.
pub(crate) fn sent_settings(
    provider: &dyn Provider,
    request: &ProcessRequest<'_>,
) -> Vec<RequestSetting> {
    off_workers(provider.reach() == Reach::ThisComputer, || {
        provider.sent_settings(request, false)
    })
}

/// `ask`, answered off the runtime's workers when it `may_wait` and the runtime has more than
/// one: a runtime of one thread (the tests') has no other to carry on with, and is asked in
/// place.
fn off_workers<T>(may_wait: bool, ask: impl FnOnce() -> T) -> T {
    let many = may_wait
        && tokio::runtime::Handle::try_current()
            .is_ok_and(|h| h.runtime_flavor() == tokio::runtime::RuntimeFlavor::MultiThread);
    if many {
        tokio::task::block_in_place(ask)
    } else {
        ask()
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;

    /// An answer that waits leaves the runtime's other tasks running: with one worker, a task
    /// due meanwhile runs before the answer is back.
    #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
    async fn an_answer_that_waits_does_not_hold_the_other_tasks() {
        let began = Instant::now();
        let other = tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(20)).await;
            began.elapsed()
        });
        let asked = tokio::spawn(async {
            off_workers(true, || std::thread::sleep(Duration::from_millis(600)));
        });
        let ran_after = other.await.unwrap_or(Duration::MAX);
        assert!(
            ran_after < Duration::from_millis(500),
            "the other task waited for the answer: {ran_after:?}"
        );
        assert!(asked.await.is_ok());
    }

    /// On a runtime of one thread, and outside any, the answer is asked in place.
    #[tokio::test]
    async fn one_thread_asks_in_place() {
        assert_eq!(off_workers(true, || 3), 3);
    }

    #[test]
    fn outside_a_runtime_asks_in_place() {
        assert_eq!(off_workers(true, || 3), 3);
        assert_eq!(off_workers(false, || 4), 4);
    }
}
