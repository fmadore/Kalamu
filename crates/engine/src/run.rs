//! Running a job: each source is opened once and planned ([`crate::plan`]), and every piece ×
//! set-up is either taken from the cache or sent to its provider ([`crate::piece`]), a few at a
//! time across the whole job ([`opened`]). In economy mode, the pieces of set-ups whose provider has a batch service are gathered
//! into batches instead ([`crate::batch`]) and collected once every source has been read.

use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use futures::StreamExt;
use futures::stream::FuturesUnordered;
use kalamu_core::{
    JobHold, JobId, JobStatus, Pace, ProgressEvent, ProviderError, Setup, SetupId, Task,
};

use crate::control::lock;
use crate::output::OutputNames;
use crate::piece::Outcome;
use crate::plan::Existing;
use crate::{Control, Engine, EngineError};

mod opened;

use opened::{Opened, Prepared, Shared, Tally};

impl Engine {
    pub(crate) async fn run(
        self: &Arc<Self>,
        job_id: JobId,
        control: Arc<Mutex<Control>>,
    ) -> Result<JobStatus, EngineError> {
        let job = self.store.job(job_id)?;
        let stop = lock(&control).stop.clone();
        // Check keys and offline models before touching anything, so a missing key or an
        // undownloaded model is reported at once.
        for step in job.steps() {
            let provider = self.provider(step.provider)?;
            if provider.needs_key() && self.keys.key(step.provider).is_none() {
                return Err(EngineError::MissingKey(step.provider.to_string()));
            }
            match provider.check_ready(step.model, &job.settings.languages) {
                Ok(()) => {}
                // A model not downloaded: paused saying which, rather than stopped with no
                // word of why (#379); Start goes on once it is downloaded.
                Err(ProviderError::NotInstalled(model)) => {
                    let hold = JobHold::NotDownloaded {
                        provider: step.provider.clone(),
                        model: model.clone(),
                    };
                    if self.hold_job(job_id, hold, &stop) {
                        return Ok(JobStatus::Paused);
                    }
                    return Err(EngineError::NotReady(ProviderError::NotInstalled(model)));
                }
                Err(e) => return Err(EngineError::NotReady(e)),
            }
        }
        // A disk too full to work on: paused before anything is sent, saying how much is free.
        if let Some(hold) = self.short_of_room(&job)
            && self.hold_job(job_id, hold, &stop)
        {
            return Ok(JobStatus::Paused);
        }
        // The exact model behind each set-up, asked once for this run ([`crate::identity`]).
        self.ask_identities(&job).await;
        // The computer kept awake while the job sends at once; not while it waits for a batch.
        let awake = self.stay_awake();
        self.store.set_job_status(job_id, JobStatus::Running)?;
        self.reopen_unsent(job_id)?;
        // Set-ups sent as batches; the others, and every set-up of a fast job, go one by one.
        let batched: HashSet<SetupId> = if job.settings.pace == Pace::Economy {
            let mut batched = HashSet::new();
            for setup in &job.setups {
                if self
                    .provider(&setup.provider)?
                    .batches(job.task, &setup.model)
                {
                    batched.insert(setup.id);
                }
            }
            batched
        } else {
            HashSet::new()
        };
        let existing: Existing = self
            .store
            .pieces(job_id)?
            .into_iter()
            .map(|p| ((p.setup_id, p.source_id, p.index), p))
            .collect();
        let finished_before = existing.values().filter(|p| p.status.is_finished()).count();
        self.emit(ProgressEvent::JobStarted {
            job_id,
            pieces_total: existing.len() as u32,
            pieces_finished: finished_before as u32,
        });

        // The cost shown is the job's, over all its runs, not only this one's.
        let earlier = self.store.spent(job_id)?;
        if earlier > 0.0 {
            self.emit(ProgressEvent::CostUpdated {
                job_id,
                spent_usd: earlier,
            });
        }
        let spent = Arc::new(Mutex::new(earlier));
        // What the job may spend: checked before anything more is sent ([`crate::spending`]).
        let limits = self.limits_for_run(&job)?;
        // The names of the job's files, worked out once for every source the run writes.
        let names = OutputNames::of(&job);
        let run = Shared {
            job: &job,
            control: &control,
            stop: &stop,
            existing: &existing,
            batched: &batched,
            spent: &spent,
            names: &names,
            limits: &limits,
        };
        let mut tally = Tally::default();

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
                if stop_requested(&control).is_some() {
                    stopped = true;
                    break;
                }
                // At its ceiling, or past its estimate: nothing more is sent nor opened. Short
                // of it, a unit waits while it and the calls in flight are estimated to pass it
                // (#383).
                if let Some(from) = open.iter_mut().find(|o| o.has_next()) {
                    let Some(reserved) = self
                        .wait_to_send(job_id, &limits, &spent, &stop, from.next_cost())
                        .await
                    else {
                        stopped = true;
                        break;
                    };
                    let index = from.index;
                    if let Some(call) = self.send_unit(&run, from, reserved) {
                        let handle = tokio::spawn(call);
                        in_flight.push(async move { (index, handle.await) });
                    }
                    continue;
                }
                if open.len() >= limit {
                    break;
                }
                if sources.len() > 0 && self.hold_if_over(job_id, &limits, &spent, &stop) {
                    stopped = true;
                    break;
                }
                let Some((index, source)) = sources.next() else {
                    all_opened = true;
                    break;
                };
                match self.prepare(&run, &mut tally, index, source).await {
                    Ok(Prepared::Ready(opened)) => open.push(opened),
                    Ok(Prepared::Unread) => {}
                    Ok(Prepared::Stopped) => stopped = true,
                    Err(e) => halt(&stop, &mut stopped, &mut engine_error, e),
                }
            }

            // Each source none of whose units is running, with nothing left to send or nothing
            // more to be sent, is finished: its files are written once its pieces are stored.
            while engine_error.is_none() {
                stopped |= stop_requested(&control).is_some();
                let Some(i) = open.iter().position(|o| o.settled(stopped)) else {
                    break;
                };
                let done = open.remove(i);
                if let Err(e) = self.finish_source(&run, &mut tally, &done, stopped).await {
                    halt(&stop, &mut stopped, &mut engine_error, e);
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
                    stop_for(&control, job_id, &message);
                    stopped = true;
                    tally.failed = true;
                }
                Ok(Err(e)) => halt(&stop, &mut stopped, &mut engine_error, e),
            }
        }
        if let Some(e) = engine_error {
            return Err(e);
        }
        let Tally {
            mut failed,
            mut interrupted,
            unread,
            mut gathered,
            batch: mut batch_outcome,
        } = tally;

        // Economy mode: send what is gathered, then wait for every batch of the job, including
        // those sent before the app was last closed.
        if !batched.is_empty() {
            // A batch is sent whole while the job is under its ceiling, and paid when it comes
            // back, even past it.
            let to_send = gathered.values().any(|g| !g.pieces.is_empty());
            if stop_requested(&control).is_none()
                && !(to_send && self.hold_if_over(job_id, &limits, &spent, &stop))
            {
                let outcome = self.send_gathered(&job, &mut gathered, &stop).await?;
                batch_outcome.merge(outcome);
            }
            if batch_outcome.fatal.is_none() {
                // The provider does the work now: the computer may sleep, and the wait picks
                // up again when it wakes.
                drop(awake);
                let outcome = self.wait_for_batches(&job, &control, &spent).await?;
                batch_outcome.merge(outcome);
            }
            let _awake = self.stay_awake();
            // Pieces refused in a batch for a model with server-side fallback are sent once more
            // on their own at the usual price, before exporting.
            if batch_outcome.fatal.is_none() && stop_requested(&control).is_none() {
                let (alone_failed, alone_interrupted) = self
                    .run_alone_pieces(&job, &control, &limits, &spent, &stop)
                    .await?;
                failed |= alone_failed;
                interrupted |= alone_interrupted;
            }
            let setups: Vec<&Setup> = job
                .setups
                .iter()
                .filter(|s| batched.contains(&s.id))
                .collect();
            for source in &job.sources {
                // The pages came back from the batch: combine them, at once.
                if job.task == Task::Contents
                    && stop_requested(&control).is_none()
                    && !unread.contains(&source.id)
                    && !self.hold_if_over(job_id, &limits, &spent, &stop)
                {
                    for setup in &setups {
                        match self.merge_pages(&job, source, setup, &spent, &stop).await? {
                            Outcome::Finished => {}
                            Outcome::Interrupted => interrupted = true,
                            Outcome::Failed | Outcome::Fatal(_) => failed = true,
                        }
                    }
                }
                failed |= self.export_finished(&job, &names, source.id, &setups)?;
            }
            failed |= batch_outcome.failed;
            interrupted |= batch_outcome.waiting;
        }

        Ok(match stop_requested(&control) {
            Some(StopKind::Cancel) => JobStatus::Cancelled,
            Some(StopKind::Pause) => JobStatus::Paused,
            None if interrupted => JobStatus::Paused,
            None if failed => JobStatus::CompletedWithErrors,
            None => JobStatus::Completed,
        })
    }

    /// Sends pieces refused in a batch (marked `alone`) one by one at the usual price, so a
    /// model with server-side fallback can answer them. Returns `(failed, interrupted)`.
    async fn run_alone_pieces(
        &self,
        job: &kalamu_core::Job,
        control: &Mutex<Control>,
        limits: &kalamu_core::JobLimits,
        spent: &Arc<Mutex<f64>>,
        stop: &kalamu_core::StopSignal,
    ) -> Result<(bool, bool), EngineError> {
        let pending: Vec<kalamu_core::PieceState> = self
            .store
            .pieces(job.id)?
            .into_iter()
            .filter(|p| p.status == kalamu_core::PieceStatus::Pending && p.alone)
            .collect();
        if pending.is_empty() {
            return Ok((false, false));
        }
        let mut failed = false;
        let mut interrupted = false;
        for source in &job.sources {
            let mine: Vec<_> = pending
                .iter()
                .filter(|p| p.source_id == source.id)
                .cloned()
                .collect();
            if mine.is_empty() {
                continue;
            }
            let opened = {
                let (source, stop, ffmpeg) =
                    (source.clone(), stop.clone(), self.config.ffmpeg.clone());
                tokio::task::spawn_blocking(move || {
                    kalamu_media::check_unchanged(&source)?;
                    kalamu_media::OpenSource::open_with_stop(&source, ffmpeg.as_ref(), &stop)
                })
                .await
                .map_err(|e| EngineError::Output(e.to_string()))?
            };
            let Ok(opened) = opened else {
                failed = true;
                continue;
            };
            let opened = Arc::new(opened);
            for state in mine {
                if stop_requested(control).is_some()
                    || self.hold_if_over(job.id, limits, spent, stop)
                {
                    interrupted = true;
                    break;
                }
                let Some(setup) = job.setups.iter().find(|s| s.id == state.setup_id) else {
                    continue;
                };
                let key = kalamu_core::CacheKey(state.cache_key.clone().unwrap_or_default());
                let input = crate::piece::Input::Open(opened.clone());
                match self
                    .process_piece(
                        job,
                        source,
                        setup.step(),
                        state,
                        key,
                        input,
                        spent.clone(),
                        stop,
                    )
                    .await?
                {
                    Outcome::Finished => {}
                    Outcome::Interrupted => interrupted = true,
                    Outcome::Failed => failed = true,
                    Outcome::Fatal(message) => {
                        stop_for(control, job.id, &message);
                        failed = true;
                        break;
                    }
                }
            }
        }
        Ok((failed, interrupted))
    }
}

/// Stops the job's calls on an engine error, kept to be reported once they are stored: the
/// calls already started finish and are stored first, as returning at once would leave them
/// running unwatched, and an immediate resume would send them again.
fn halt(
    stop: &kalamu_core::StopSignal,
    stopped: &mut bool,
    error: &mut Option<EngineError>,
    e: EngineError,
) {
    stop.stop();
    *stopped = true;
    error.get_or_insert(e);
}

pub(crate) enum StopKind {
    Pause,
    Cancel,
}

pub(crate) fn stop_requested(control: &Mutex<Control>) -> Option<StopKind> {
    let c = lock(control);
    if c.cancel {
        Some(StopKind::Cancel)
    } else if c.pause {
        Some(StopKind::Pause)
    } else {
        None
    }
}

/// Pauses the job: its key or account stopped working, and every further call would fail.
fn stop_for(control: &Mutex<Control>, job_id: JobId, message: &str) {
    tracing::warn!(job = %job_id, %message, "stopping job");
    lock(control).pause = true;
}
