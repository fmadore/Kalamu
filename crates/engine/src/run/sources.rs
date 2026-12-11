//! One pass over a job's sources ([`super::passes`]): every source opened in turn, its units
//! sent from one pool of calls for the whole job, each source finished once none of its units
//! is running; then, for a table of contents whose combining step waits for the pass's end,
//! every document combined.

use std::sync::Arc;

use futures::StreamExt;
use futures::stream::FuturesUnordered;

use super::opened::{Opened, Prepared, Shared, Tally};
use super::{halt, stop_for, stop_requested};
use crate::piece::Outcome;
use crate::{Engine, EngineError};

impl Engine {
    /// Sends what the pass's set-ups have left to send of every source the run can still read.
    /// Returns whether the run was stopped (paused, cancelled, or halted by an engine error,
    /// which is returned once the calls in flight are stored).
    pub(super) async fn read_sources(
        self: &Arc<Self>,
        run: &Shared<'_>,
        tally: &mut Tally,
    ) -> Result<bool, EngineError> {
        let (job, control, stop) = (run.job, run.control, run.stop);
        let job_id = job.id;
        // One pool of calls for the whole job, fed source after source: the limit on calls at
        // the same time holds across the job's files, so a folder of one-page photographs is
        // read as many at once as a long PDF. A source is opened only when those open have
        // nothing left to send, and never more of them than calls, so a few are open at once.
        let limit = self.config.concurrency.max(1);
        let mut sources = job.sources.iter().enumerate();
        let mut all_opened = false;
        let mut open: Vec<Opened> = Vec::new();
        let mut in_flight = FuturesUnordered::new();
        let mut stopped = false;
        let mut engine_error: Option<EngineError> = None;
        loop {
            while !stopped && in_flight.len() < limit {
                if stop_requested(control).is_some() {
                    stopped = true;
                    break;
                }
                // At its ceiling, or past its estimate: nothing more is sent nor opened. Short
                // of it, a unit waits while it and the calls in flight are estimated to pass it
                // (#383).
                if let Some(from) = open.iter_mut().find(|o| o.has_next()) {
                    let Some(reserved) = self
                        .wait_to_send(job_id, run.limits, run.spent, stop, from.next_cost())
                        .await
                    else {
                        stopped = true;
                        break;
                    };
                    let index = from.index;
                    if let Some(call) = self.send_unit(run, from, reserved) {
                        let handle = tokio::spawn(call);
                        in_flight.push(async move { (index, handle.await) });
                    }
                    continue;
                }
                if open.len() >= limit {
                    break;
                }
                if sources.len() > 0 && self.hold_if_over(job_id, run.limits, run.spent, stop) {
                    stopped = true;
                    break;
                }
                let Some((index, source)) = sources.next() else {
                    all_opened = true;
                    break;
                };
                // A source an earlier pass could not open or plan is not tried again.
                if tally.unread.contains(&source.id) {
                    continue;
                }
                match self.prepare(run, tally, index, source).await {
                    Ok(Prepared::Ready(opened)) => open.push(opened),
                    Ok(Prepared::Unread) => {}
                    Ok(Prepared::Stopped) => stopped = true,
                    Err(e) => halt(stop, &mut stopped, &mut engine_error, e),
                }
            }

            // Each source none of whose units is running, with nothing left to send or nothing
            // more to be sent, is finished: its files are written once its pieces are stored.
            while engine_error.is_none() {
                stopped |= stop_requested(control).is_some();
                let Some(i) = open.iter().position(|o| o.settled(stopped)) else {
                    break;
                };
                let done = open.remove(i);
                if let Err(e) = self.finish_source(run, tally, &done, stopped).await {
                    halt(stop, &mut stopped, &mut engine_error, e);
                }
            }

            let Some((index, done)) = in_flight.next().await else {
                if stopped || engine_error.is_some() || (all_opened && open.is_empty()) {
                    break;
                }
                continue;
            };
            if let Some(from) = open.iter_mut().find(|o| o.index == index) {
                from.running -= 1;
            }
            match done {
                Ok(Ok(Outcome::Finished)) => {}
                Ok(Ok(Outcome::Interrupted)) => tally.interrupted = true,
                Ok(Ok(Outcome::Failed)) | Err(_) => tally.failed = true,
                Ok(Ok(Outcome::Fatal(message))) => {
                    stop_for(control, job_id, &message);
                    stopped = true;
                    tally.failed = true;
                }
                Ok(Err(e)) => halt(stop, &mut stopped, &mut engine_error, e),
            }
        }
        if let Some(e) = engine_error {
            return Err(e);
        }
        Ok(stopped)
    }

    /// The tables of contents of the pass whose combining step waited for its end: each
    /// document's pages combined, at the job's limits as any call, then its files written.
    pub(super) async fn merge_after_pass(
        &self,
        run: &Shared<'_>,
        tally: &mut Tally,
    ) -> Result<(), EngineError> {
        let job = run.job;
        let setups: Vec<&kalamu_core::Setup> = job
            .setups
            .iter()
            .filter(|s| run.merge_later.contains(&s.id))
            .collect();
        if setups.is_empty() {
            return Ok(());
        }
        for source in &job.sources {
            if tally.unread.contains(&source.id) {
                continue;
            }
            let mut completed = Vec::new();
            for setup in &setups {
                if stop_requested(run.control).is_some()
                    || self.hold_if_over(job.id, run.limits, run.spent, run.stop)
                {
                    if !completed.is_empty() {
                        tally.failed |=
                            self.export_finished(job, run.names, source.id, &completed)?;
                    }
                    tally.interrupted = true;
                    return Ok(());
                }
                match self
                    .merge_pages(job, source, setup, run.spent, run.stop)
                    .await?
                {
                    Outcome::Finished => completed.push(*setup),
                    Outcome::Interrupted => tally.interrupted = true,
                    Outcome::Failed => tally.failed = true,
                    Outcome::Fatal(message) => {
                        if !completed.is_empty() {
                            tally.failed |=
                                self.export_finished(job, run.names, source.id, &completed)?;
                        }
                        stop_for(run.control, job.id, &message);
                        tally.failed = true;
                        return Ok(());
                    }
                }
            }
            tally.failed |= self.export_finished(job, run.names, source.id, &setups)?;
        }
        Ok(())
    }
}
