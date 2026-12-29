//! Files looked at several at once.

use std::sync::atomic::{AtomicUsize, Ordering};

use kalamu_core::StopSignal;

use crate::MediaError;

/// Threads for the work: half the processors, at most six, so Kalamu and the system stay
/// responsive, and at most six photographs are held decoded at once (a 12-megapixel JPEG
/// decoded to grey is 12 MB).
pub fn workers() -> usize {
    std::thread::available_parallelism()
        .map_or(1, |n| n.get() / 2)
        .clamp(1, 6)
}

/// `work` done for every item on `workers` threads, the results in the items' order.
/// [`MediaError::Stopped`] as soon as `stop` is raised: each thread stops before its next item.
pub fn parallel<T: Sync, R: Send>(
    items: &[T],
    workers: usize,
    stop: &StopSignal,
    work: impl Fn(&T) -> R + Sync,
) -> Result<Vec<R>, MediaError> {
    let next = AtomicUsize::new(0);
    let done: Vec<Vec<(usize, R)>> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..workers.clamp(1, items.len().max(1)))
            .map(|_| {
                scope.spawn(|| {
                    let mut out = Vec::new();
                    loop {
                        if stop.is_stopped() {
                            break;
                        }
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some(item) = items.get(i) else { break };
                        out.push((i, work(item)));
                    }
                    out
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().unwrap_or_default())
            .collect()
    });
    if stop.is_stopped() {
        return Err(MediaError::Stopped);
    }
    let mut all: Vec<(usize, R)> = done.into_iter().flatten().collect();
    if all.len() != items.len() {
        // A thread ended early without being stopped: it failed, and its items are lost.
        return Err(MediaError::Image("a file could not be looked at".into()));
    }
    all.sort_by_key(|&(i, _)| i);
    Ok(all.into_iter().map(|(_, r)| r).collect())
}
