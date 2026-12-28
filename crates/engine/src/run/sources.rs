//! One pass over a job's sources ([`super::passes`]): every source with something left to read
//! opened in turn, its units sent from one pool of calls for the whole job, each source finished
//! once none of its units is running; then, for a table of contents whose combining step waits
//! for the pass's end, every document combined.

use std::collections::VecDeque;
use std::sync::Arc;

use futures::StreamExt;
use futures::stream::FuturesUnordered;
use kalamu_core::{Pace, SetupId, SourceFile, SourceId};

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
        let economy = job.settings.pace == Pace::Economy;
        // One pool of calls for the whole job, fed source after source: the limit on calls at
        // the same time holds across the job's files, so a folder of one-page photographs is
        // read as many at once as a long PDF. A source is opened only when those open have
        // nothing left to send, and never more of them than calls, so a few are open at once.
        let limit = self.config.concurrency.max(1);
        let left = |(_, source): &(usize, &SourceFile)| !run.found.read.contains(&source.id);
        let left: Vec<_> = job.sources.iter().enumerate().filter(left).collect();
        let mut sources = left.into_iter();
        let mut all_opened = false;
        let mut open: Vec<Opened> = Vec::new();
        let mut in_flight = FuturesUnordered::new();
        // Sources finished whose files wait to be written, and the one being written: off the
        // runtime's threads, one source after another in the order they finished, while units
        // go on being sent. The pass ends only once every write has.
        let mut to_write: VecDeque<(SourceId, Vec<SetupId>)> = VecDeque::new();
        // Those read before this run, whose files are looked at when no other waits, and written
        // only when something is missing from them ([`crate::output::Found::leaves`]).
        let read = job.sources.iter().map(|source| source.id);
        let mut read: VecDeque<SourceId> = read.filter(|id| run.found.read.contains(id)).collect();
        let sending = job.setups.iter().map(|setup| setup.id);
        let sending: Vec<SetupId> = sending.filter(|id| run.sending.contains(id)).collect();
        let mut writing: Option<tokio::task::JoinHandle<Result<bool, EngineError>>> = None;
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
                    let reserved = match self
                        .wait_for_room(run, tally, from.next_cost(), false)
                        .await
                    {
                        Ok(Some(reserved)) => reserved,
                        Ok(None) => {
                            stopped = true;
                            break;
                        }
                        Err(e) => {
                            halt(stop, &mut stopped, &mut engine_error, e);
                            break;
                        }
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
                    Ok(Prepared::Ready(opened)) => open.push(*opened),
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
                match self.finish_source(run, tally, &done, stopped).await {
                    Ok(setups) => to_write.push_back((done.source.id, setups)),
                    Err(e) => halt(stop, &mut stopped, &mut engine_error, e),
                }
            }
            // After an engine error no further source is written, as none is finished; once the
            // run is stopped, those read before it are left to the next.
            if stopped {
                read.clear();
            }
            let before = || Some((read.pop_front()?, sending.clone()));
            if writing.is_none()
                && engine_error.is_none()
                && let Some((source, setups)) = to_write.pop_front().or_else(before)
            {
                writing =
                    Some(self.export_finished_apart(run.job, run.names, run.found, source, setups));
            }

            // What comes back first: a source's files written, or a unit's call. A write under
            // way is always waited for, a stop or an error notwithstanding.
            let (index, done) = tokio::select! {
                biased;
                written = async {
                    match writing.as_mut() {
                        Some(write) => write.await,
                        None => std::future::pending().await,
                    }
                }, if writing.is_some() => {
                    writing = None;
                    match written {
                        Ok(Ok(failed)) => tally.failed |= failed,
                        Ok(Err(e)) => halt(stop, &mut stopped, &mut engine_error, e),
                        Err(e) => halt(
                            stop,
                            &mut stopped,
                            &mut engine_error,
                            EngineError::Output(e.to_string()),
                        ),
                    }
                    continue;
                }
                // A page of a chain, waiting on its own task, needs room only the job's batches
                // hold: made from here, since nothing else asks after them ([`super::room`]).
                () = self.room_wanted(job_id), if economy && !stopped && !in_flight.is_empty() => {
                    if let Err(e) = self.make_room(run, tally).await {
                        halt(stop, &mut stopped, &mut engine_error, e);
                    }
                    continue;
                }
                Some(back) = in_flight.next() => back,
                else => {
                    let written =
                        (to_write.is_empty() && read.is_empty()) || engine_error.is_some();
                    if written
                        && (stopped || engine_error.is_some() || (all_opened && open.is_empty()))
                    {
                        break;
                    }
                    continue;
                }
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
        self: &Arc<Self>,
        run: &Shared<'_>,
        tally: &mut Tally,
    ) -> Result<(), EngineError> {
        let job: &kalamu_core::Job = run.job;
        let write = |source, setups: &[&kalamu_core::Setup]| {
            let ids = setups.iter().map(|s| s.id).collect();
            let task = self.export_finished_apart(run.job, run.names, run.found, source, ids);
            async move { task.await.map_err(|e| EngineError::Output(e.to_string()))? }
        };
        let setups: Vec<&kalamu_core::Setup> = job
            .setups
            .iter()
            .filter(|s| run.merge_later.contains(&s.id))
            .collect();
        if setups.is_empty() {
            return Ok(());
        }
        for source in &job.sources {
            if tally.unread.contains(&source.id) || run.found.read.contains(&source.id) {
                continue;
            }
            let mut completed = Vec::new();
            for setup in &setups {
                if stop_requested(run.control).is_some()
                    || self.hold_if_over(job.id, run.limits, run.spent, run.stop)
                {
                    if !completed.is_empty() {
                        tally.failed |= write(source.id, &completed).await?;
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
                            tally.failed |= write(source.id, &completed).await?;
                        }
                        stop_for(run.control, job.id, &message);
                        tally.failed = true;
                        return Ok(());
                    }
                }
            }
            tally.failed |= write(source.id, &setups).await?;
        }
        Ok(())
    }
}
