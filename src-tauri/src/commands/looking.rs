//! A search through the researcher's folders, off the window's thread: one of a kind at a time,
//! a newer one stopping the one before, with a Stop, and its progress told to the window.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use kalamu_core::{LookProgress, StopSignal};
use tauri::{AppHandle, Emitter};

use crate::errors::CmdResult;

/// The search of a kind under way, by its number.
pub(crate) struct UnderWay {
    now: Mutex<Option<(u64, StopSignal)>>,
    count: AtomicU64,
}

impl UnderWay {
    pub const fn none() -> Self {
        Self {
            now: Mutex::new(None),
            count: AtomicU64::new(0),
        }
    }

    /// Does `search`, the one before asked to stop.
    pub async fn run<T: Send + 'static>(
        &self,
        search: impl FnOnce(&StopSignal) -> CmdResult<T> + Send + 'static,
    ) -> CmdResult<T> {
        let stop = StopSignal::default();
        let number = self.count.fetch_add(1, Ordering::Relaxed);
        if let Some((_, before)) = crate::lock(&self.now).replace((number, stop.clone())) {
            before.stop();
        }
        let done = super::off_thread(move || search(&stop)).await;
        let mut now = crate::lock(&self.now);
        if now.as_ref().is_some_and(|(n, _)| *n == number) {
            *now = None;
        }
        done
    }

    /// Stops the search under way, if any: what it found so far is its answer.
    pub fn stop(&self) {
        if let Some((_, stop)) = crate::lock(&self.now).as_ref() {
            stop.stop();
        }
    }
}

/// Tells the window how far a search has got as `event`, a few times a second: a folder of small
/// files is looked through fast.
pub(crate) fn telling(app: AppHandle, event: &'static str) -> impl FnMut(LookProgress) {
    let mut last = Instant::now();
    move |progress| {
        if last.elapsed() >= Duration::from_millis(150) {
            last = Instant::now();
            let _ = app.emit(event, progress);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A newer search stops the one before, and Stop reaches the newest alone.
    #[test]
    fn one_search_goes_on_at_a_time() {
        static SEARCH: UnderWay = UnderWay::none();
        tauri::async_runtime::block_on(async {
            let (began, begun) = std::sync::mpsc::channel();
            let first = tauri::async_runtime::spawn(SEARCH.run(move |stop: &StopSignal| {
                let _ = began.send(());
                while !stop.is_stopped() {
                    std::thread::sleep(Duration::from_millis(2));
                }
                Ok("stopped")
            }));
            let _ = begun.recv();
            let second = SEARCH.run(|stop| Ok(stop.is_stopped())).await;
            assert!(matches!(second, Ok(false)));
            assert!(matches!(first.await, Ok(Ok("stopped"))));
            // None under way: nothing to stop, and the next is not stopped by it.
            SEARCH.stop();
            let third = SEARCH.run(|stop| Ok(stop.is_stopped())).await;
            assert!(matches!(third, Ok(false)));
        });
    }
}
