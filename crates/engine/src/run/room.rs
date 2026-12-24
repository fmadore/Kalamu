//! A run waiting for room under a ceiling ([`crate::in_flight`]): for the next call it sends at
//! once, a step after a source's pieces, or the next piece of a batch. The calls in flight come
//! back by themselves. What the job's batches hold does not: a piece gathered is counted before
//! its batch is sent, and a batch with the provider comes back when it is asked after. So once
//! nothing else of the job is in flight, the run sends what it gathered and waits for all its
//! batches, whose real cost then says what more may go.

use kalamu_core::JobId;

use super::opened::{Shared, Tally};
use super::{stop_for, stop_requested};
use crate::in_flight::{Check, LOOK_AGAIN, Reservation};
use crate::{Engine, EngineError};

impl Engine {
    /// Waits until a call estimated at `next_usd` may be sent, a piece of a batch when
    /// `batched`, and reserves its estimate. `None` when the job is paused for its spending, or
    /// stopped while it waited.
    pub(super) async fn wait_for_room(
        &self,
        run: &Shared<'_>,
        tally: &mut Tally,
        next_usd: Option<f64>,
        batched: bool,
    ) -> Result<Option<Reservation>, EngineError> {
        let id: JobId = run.job.id;
        loop {
            if run.stop.is_stopped() || stop_requested(run.control).is_some() {
                return Ok(None);
            }
            // Listened for before looking, so that a call coming back in between is not missed.
            let back = self.call_back();
            tokio::pin!(back);
            back.as_mut().enable();
            match self.check_to_send(id, run.limits, run.spent, run.stop, next_usd, batched) {
                Check::Send(reservation) => return Ok(Some(reservation)),
                Check::Held => return Ok(None),
                Check::Wait => {}
            }
            if self.only_batches_out(id) {
                self.make_room(run, tally).await?;
            } else {
                let _ = tokio::time::timeout(LOOK_AGAIN, back).await;
            }
        }
    }

    /// Sends what the job has gathered, then waits for all its batches: what they cost is then
    /// known, and what they were estimated to cost no longer counted. The computer may sleep
    /// meanwhile, as at the end of a run. Nothing is sent of a job that is stopping.
    pub(super) async fn make_room(
        &self,
        run: &Shared<'_>,
        tally: &mut Tally,
    ) -> Result<(), EngineError> {
        if run.stop.is_stopped() || stop_requested(run.control).is_some() {
            return Ok(());
        }
        // Calls cost more than estimated since the pieces were gathered: they are not sent.
        if self.hold_if_over(run.job.id, run.limits, run.spent, run.stop) {
            return Ok(());
        }
        let sent = self
            .send_gathered(run.job, &mut tally.gathered, run.stop)
            .await?;
        tally.batch.merge(sent);
        if tally.batch.fatal.is_none() {
            tally.awake = None;
            let back = self
                .wait_for_batches(run.job, run.control, run.spent, true)
                .await?;
            tally.awake = Some(self.stay_awake());
            tally.batch.merge(back);
        }
        if let Some(message) = &tally.batch.fatal {
            stop_for(run.control, run.job.id, message);
        }
        // A batch may take a day: what comes next is sent only if the job could start now.
        self.pause_if_refused(run.job.id)
    }
}
