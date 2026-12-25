//! The terminal a watch runs in: what it says there, what it asks there, Ctrl+C pressed in it,
//! and how long it waits for a data folder that another command, or Kalamu, uses.

use std::time::Duration;

use serde_json::json;
use tokio::sync::{oneshot, watch};

use super::Turn;
use crate::commands::confirmed;
use crate::exit::Code;
use crate::output::Out;
use crate::session;
use crate::shell::RUN_AGAIN;

/// How long a data folder in use is waited for before anything is said of it: most commands
/// take no longer.
const SOON: Duration = Duration::from_secs(2);

/// How long before it is tried again after that.
const AGAIN: Duration = Duration::from_secs(5);

/// How long a Ctrl+C that ended a program may take to be heard here.
const HEARD: Duration = Duration::from_millis(250);

pub(super) struct Terminal {
    pub out: Out,
    stop: watch::Receiver<u32>,
    soon: Duration,
    again: Duration,
    pub heard: Duration,
    /// How many times in a row the data folder could not be used.
    refused: u32,
}

impl Terminal {
    /// `stop` counts each Ctrl+C.
    pub fn new(out: Out, stop: watch::Receiver<u32>) -> Self {
        Self {
            out,
            stop,
            soon: SOON,
            again: AGAIN,
            heard: HEARD,
            refused: 0,
        }
    }

    /// One whose waits are over at once.
    #[cfg(test)]
    pub fn hasty(out: Out, stop: watch::Receiver<u32>) -> Self {
        let moment = Duration::from_millis(2);
        Self {
            soon: moment,
            again: moment,
            heard: moment,
            ..Self::new(out, stop)
        }
    }

    pub fn stopped(&self) -> bool {
        *self.stop.borrow() > 0
    }

    /// Whether Ctrl+C was pressed while `turn` ran, or ended it. A program that does not
    /// answer the key is stopped by it at once, maybe before the watch has heard it too.
    pub async fn stopped_during(&mut self, turn: &Turn) -> bool {
        turn.code == Some(Code::Interrupted)
            || self.stopped()
            || turn.code.is_none() && self.interrupted(self.heard).await
    }

    /// Waits `pause`, or until Ctrl+C: true then.
    pub async fn interrupted(&mut self, pause: Duration) -> bool {
        if self.stopped() {
            return true;
        }
        tokio::select! {
            () = tokio::time::sleep(pause) => false,
            // Nothing when no Ctrl+C can be heard here: the watch ends when the system stops it.
            Ok(()) = self.stop.changed() => true,
        }
    }

    /// Waits before the data folder is asked for again, and says once why `what` waits when
    /// that is not over in a moment. True at Ctrl+C.
    pub async fn waits(&mut self, what: &str, turn: &Turn) -> bool {
        self.refused += 1;
        if self.refused == 2 {
            let why = turn.why();
            let why = why.strip_suffix(RUN_AGAIN).unwrap_or(&why);
            self.out.say(
                format!("{what}, and is tried again by itself: {why}"),
                json!({ "event": "waiting_for_kalamu", "message": why }),
            );
        }
        let pause = if self.refused == 1 {
            self.soon
        } else {
            self.again
        };
        self.interrupted(pause).await
    }

    /// The data folder could be used.
    pub fn served(&mut self) {
        self.refused = 0;
    }

    /// Whether the researcher, asked `question` here, says yes; not at Ctrl+C, which reading a
    /// line does not hear.
    pub async fn agrees(&mut self, question: String) -> bool {
        let out = self.out;
        let (tell, mut told) = oneshot::channel();
        // A thread of its own, which the program does not wait for when it ends.
        std::thread::spawn(move || {
            let _ = tell.send(confirmed(out, &question));
        });
        tokio::select! {
            answer = &mut told => answer.unwrap_or(false),
            Ok(()) = self.stop.changed() => {
                session::write_stderr("\n");
                false
            }
        }
    }
}
