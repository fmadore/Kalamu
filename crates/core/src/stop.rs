//! The signal that stops a job's work: at once (a cancel, *Stop now*, quitting), or once the
//! pieces in flight are finished (a pause).
//!
//! A pause starts nothing new: no piece is sent or started, no retry waited for, no source
//! opened or planned, and every wait the engine is in ends; but a piece a provider is already
//! working on is finished and kept, since stopping it would throw that work away (an offline
//! model's page, several minutes on a slow computer) or pay for it twice (a cloud call, billed
//! once sent). Whoever works on a piece in flight looks at [`StopSignal::in_flight`], which only
//! a stop at once raises; everything else looks at the signal itself, which both raise
//! (`docs/decisions/2026-12-12-pause-finishes-the-piece-in-flight.md`).

use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

/// Nothing asked.
const GOING: u8 = 0;
/// Paused: nothing new starts, the pieces in flight finish.
const FINISHING: u8 = 1;
/// Cancelled, stopped now or quitting: the pieces in flight stop too.
const NOW: u8 = 2;

/// Set by the engine when the user pauses or cancels a job. Cloud calls finish on their own;
/// long local work (an offline model's page, a transcription) looks at
/// [`StopSignal::in_flight`] while it works and stops early only for a stop at once.
#[derive(Debug, Clone, Default)]
pub struct StopSignal {
    state: Arc<AtomicU8>,
    /// This is the view of a piece in flight: raised only by a stop at once.
    in_flight: bool,
}

impl StopSignal {
    /// Stops at once: nothing new starts, and the pieces in flight stop too.
    pub fn stop(&self) {
        self.state.store(NOW, Ordering::Relaxed);
    }

    /// Stops once the pieces in flight are finished: nothing new starts. Never lowers a stop at
    /// once.
    pub fn finish_in_flight(&self) {
        self.state.fetch_max(FINISHING, Ordering::Relaxed);
    }

    /// Whether to stop: for the signal itself, on any stop; for the view of a piece in flight,
    /// only on a stop at once.
    pub fn is_stopped(&self) -> bool {
        let state = self.state.load(Ordering::Relaxed);
        if self.in_flight {
            state == NOW
        } else {
            state != GOING
        }
    }

    /// Whether a stop was asked that lets the pieces in flight finish, and no stop at once yet.
    pub fn is_finishing(&self) -> bool {
        self.state.load(Ordering::Relaxed) == FINISHING
    }

    /// The signal as a piece already being worked on sees it: raised by a stop at once, not by
    /// a pause, so that the piece is finished and kept. Taken once the work has started, after
    /// the last look at the signal itself (a piece still waiting for its turn is not started).
    pub fn in_flight(&self) -> StopSignal {
        StopSignal {
            state: self.state.clone(),
            in_flight: true,
        }
    }

    /// Whether `other` is this very signal (a clone of it, or its view of a piece in flight),
    /// not merely one in the same state.
    pub fn same(&self, other: &StopSignal) -> bool {
        Arc::ptr_eq(&self.state, &other.state)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pause_stops_what_starts_and_lets_the_piece_in_flight_finish() {
        let signal = StopSignal::default();
        let piece = signal.in_flight();
        assert!(!signal.is_stopped() && !piece.is_stopped());
        signal.finish_in_flight();
        assert!(signal.is_stopped(), "nothing new starts");
        assert!(signal.is_finishing());
        assert!(!piece.is_stopped(), "the piece in flight goes on");
        // Asked again, a pause does not undo a stop at once.
        signal.stop();
        signal.finish_in_flight();
        assert!(signal.is_stopped() && piece.is_stopped(), "stopped at once");
        assert!(!signal.is_finishing());
    }

    #[test]
    fn a_stop_at_once_reaches_every_view() {
        let signal = StopSignal::default();
        let piece = signal.in_flight();
        let clone = signal.clone();
        clone.stop();
        assert!(signal.is_stopped() && piece.is_stopped());
        assert!(signal.same(&piece) && piece.same(&clone));
        assert!(!signal.same(&StopSignal::default()));
        // The view of a view stays the view of the piece in flight.
        assert!(piece.in_flight().is_stopped());
    }
}
