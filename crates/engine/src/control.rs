//! Starting, pausing and cancelling a job: its one run at a time, the requests checked
//! between pieces, and the status it ends with.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use kalamu_core::ahead;
use kalamu_core::{
    CacheKey, Job, JobHold, JobId, JobStatus, PieceState, PieceStatus, ProgressEvent, ProviderId,
    RunId, Setup, StopSignal, Timestamp,
};

use crate::{Engine, EngineError};

/// Pause and cancel requests for a running job, checked between pieces. `stop` reaches every
/// wait and everything that would start; a pause raises it so that the pieces in flight finish
/// and are kept, a cancel or a stop at once so that they stop too, where their provider can
/// stop them (an offline model, a server of the researcher's own); a cloud call finishes and
/// is kept either way ([`StopSignal`]).
#[derive(Default)]
pub(crate) struct Control {
    pub pause: bool,
    pub cancel: bool,
    pub stop: StopSignal,
    /// Why Kalamu paused the job itself, when it did ([`Engine::hold_job`]).
    pub hold: Option<JobHold>,
    /// The providers the run may send to: those asked about when it started, and any asked
    /// about since ([`Engine::agreed_to_send`]).
    pub asked_about: Vec<ProviderId>,
}

/// Locks `mutex`, carrying on if a thread panicked while holding it, as every lock in the
/// engine does: what each guards stays readable.
pub(crate) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Engine {
    pub fn is_running(&self, id: JobId) -> bool {
        self.runs
            .running
            .lock()
            .map(|r| r.contains_key(&id))
            .unwrap_or(false)
    }

    /// The jobs running now, as the engine holds them: known without the job database, which
    /// closing the app must not depend on.
    pub fn running_jobs(&self) -> Vec<JobId> {
        lock(&self.runs.running).keys().copied().collect()
    }

    /// Stops once the pieces in flight are finished and kept: nothing new starts, and the job
    /// can resume. Asked again while they finish, it stops them at once ([`Engine::stop_now`]).
    /// A job Kalamu paused itself and would resume on its own stays paused instead, until the
    /// researcher starts it.
    pub fn pause(&self, id: JobId) {
        self.release_hold(id);
        let Some(control) = self.running_control(id) else {
            return;
        };
        let mut control = lock(&control);
        control.pause = true;
        if control.stop.is_stopped() {
            control.stop.stop();
            return;
        }
        control.stop.finish_in_flight();
        drop(control);
        self.emit(ProgressEvent::JobPausing { job_id: id });
    }

    /// Pauses at once: the pieces in flight that can be stopped (an offline model's, a server
    /// of the researcher's own) stop and go back to pending, to be done again from their start
    /// on resuming; a cloud call already sent still finishes and is kept, being paid for.
    /// Quitting, and Pause pressed a second time, stop this way.
    pub fn stop_now(&self, id: JobId) {
        self.release_hold(id);
        if let Some(control) = self.running_control(id) {
            let mut control = lock(&control);
            control.pause = true;
            control.stop.stop();
        }
    }

    pub fn cancel(&self, id: JobId) {
        self.release_hold(id);
        if let Some(control) = self.running_control(id) {
            let mut control = lock(&control);
            control.cancel = true;
            control.stop.stop();
        }
    }

    pub(crate) fn running_control(&self, id: JobId) -> Option<Arc<Mutex<Control>>> {
        self.runs.running.lock().ok()?.get(&id).cloned()
    }

    /// Starts or resumes a job in the background. Progress arrives through [`Engine::subscribe`].
    /// Call it from within the Tokio runtime, which runs the job.
    /// Refused when it would send the files of a project kept on this computer elsewhere
    /// ([`Engine::check_kept_job`]), or would send to a provider without the researcher's
    /// consent ([`Engine::check_consent_job`]): a workflow step started when the one before
    /// ends is too, and a job Kalamu resumes itself once a connection is back. A provider it
    /// did not expect to send to is asked about when it does ([`Engine::agreed_to_send`]).
    pub fn start(self: &Arc<Self>, id: JobId) -> Result<(), EngineError> {
        let ahead = self.providers_ahead(id)?;
        self.check_kept_sends(id, &ahead)?;
        self.check_consent(&ahead)?;
        // Started by the researcher after Kalamu paused it past its estimate: their word.
        if !self.is_running(id) {
            self.accept_hold(id)?;
        }
        self.launch(id, true, |engine, control| async move {
            lock(&control).asked_about = ahead;
            engine.run(id, control).await
        })
    }

    /// Pauses the running job `id` when [`Engine::start`] would refuse it now: its files are of
    /// a project kept on this computer since it started, or consent was withdrawn. Its calls in
    /// flight finish and are kept, as on any pause; Start then says why it is refused.
    pub(crate) fn pause_if_refused(&self, id: JobId) -> Result<(), EngineError> {
        let Some(control) = self.running_control(id) else {
            return Ok(());
        };
        let stop = lock(&control).stop.clone();
        // Stopping already: paused again, it would stop its calls in flight.
        if stop.is_stopped() {
            return Ok(());
        }
        match self
            .check_kept_job(id)
            .and_then(|()| self.check_consent_job(id))
        {
            Err(EngineError::KeptHere { .. }) => {
                tracing::warn!(job = %id, "job paused: its files are now kept on this computer");
                self.pause(id);
                Ok(())
            }
            Err(EngineError::Consent { provider, .. }) => {
                self.hold_job(id, JobHold::NoConsent { provider }, &stop);
                Ok(())
            }
            other => other,
        }
    }

    /// Pauses every running job whose files are now of a project kept on this computer and
    /// would leave it: asked when the researcher keeps a project, or puts a file or a job in
    /// one that is kept, since a job started before was allowed to send them.
    pub fn pause_kept_jobs(&self) {
        for id in self.running_jobs() {
            if let Err(e) = self.pause_if_refused(id) {
                tracing::warn!(job = %id, error = %e, "whether the job may go on is not known");
            }
        }
    }

    /// Collects the answers of a job's batches that the provider still holds, and writes the
    /// documents they complete, without sending anything: at launch, a job paused or cut short
    /// by the last close waits for the researcher for the rest.
    pub fn collect_waiting(self: &Arc<Self>, id: JobId) -> Result<(), EngineError> {
        self.launch(id, false, |engine, control| async move {
            engine.collect_batches(id, control).await
        })
    }

    /// Runs `work` for a job in the background, as the job's one run at a time, and records
    /// the status it ends with. A workflow the job belongs to then goes on, starting its next
    /// steps when `then_start` (the researcher started this work), or only making their jobs.
    fn launch<F, Fut>(
        self: &Arc<Self>,
        id: JobId,
        then_start: bool,
        work: F,
    ) -> Result<(), EngineError>
    where
        F: FnOnce(Arc<Self>, Arc<Mutex<Control>>) -> Fut,
        Fut: std::future::Future<Output = Result<JobStatus, EngineError>> + Send + 'static,
    {
        let control = Arc::new(Mutex::new(Control::default()));
        {
            let mut running = lock(&self.runs.running);
            if running.contains_key(&id) {
                return Err(EngineError::AlreadyRunning);
            }
            running.insert(id, control.clone());
        }
        // Started by the researcher or by Kalamu once the connection came back: no longer
        // waiting for it. Collecting batches at launch keeps a hold about spending.
        if then_start {
            self.release_hold(id);
        } else {
            self.release_watch(id);
        }
        let engine = self.clone();
        // A task of its own, so that a panic in the run comes back here as an error: what
        // follows the run (the job no longer running, its status, the event, its workflow)
        // then happens whatever happened.
        let work = tokio::spawn(work(self.clone(), control.clone()));
        tokio::spawn(async move {
            let status = match work.await {
                Ok(Ok(status)) => status,
                // A disk with no room left: paused, saying so, rather than failed; what was
                // finished is kept and Start goes on once space is freed.
                Ok(Err(e)) if e.is_disk_full() => {
                    tracing::warn!(job = %id, error = %e, "job paused: the disk is full");
                    lock(&control).hold = Some(crate::disk::full_hold(&e));
                    JobStatus::Paused
                }
                Ok(Err(e)) => {
                    tracing::error!(job = %id, error = %e, "job stopped");
                    JobStatus::Interrupted
                }
                // The run panicked, or was dropped with the runtime: stopped like any other
                // run that could not go on, what was finished kept, and Start resumes it.
                Err(e) => {
                    tracing::error!(job = %id, error = %e, "job stopped: its run broke off");
                    JobStatus::Interrupted
                }
            };
            let _ = engine.store.set_job_status(id, status);
            engine.forget_run(id);
            // Paused by Kalamu: said why, and watched for the moment it can go on.
            let hold = lock(&control).hold.take();
            if let Some(hold) = hold
                && status == JobStatus::Paused
            {
                engine.keep_held(id, hold);
            }
            engine.emit(ProgressEvent::JobFinished { job_id: id, status });
            engine.watch_held(id);
            engine.job_ended(id, then_start);
        });
        Ok(())
    }

    /// Forgets what the engine held for the run of `id` that just ended: the job is no longer
    /// running, its batches no longer asked after, and the next run asks its providers again
    /// which models they hold and how they run. A hold outlives the run
    /// ([`Engine::keep_held`]).
    fn forget_run(&self, id: JobId) {
        self.forget_batches_out(id);
        self.forget_identities(id);
        self.forget_brought(id);
        self.forget_loads(id);
        // Last: a new run may start from here, and counts its own.
        lock(&self.runs.running).remove(&id);
    }

    /// Whether every source of `job` already has all of `setup`'s pieces finished and still held
    /// in the cache: starting or resuming `job` will send nothing to `setup`'s provider (#497).
    pub(crate) fn setup_all_cached(&self, job: &Job, pieces: &[PieceState], setup: &Setup) -> bool {
        if job.sources.is_empty() {
            return false;
        }
        // What the pieces' rows say alone, first: a source with no piece yet, a piece failed or
        // under way, or one with no key, and no stored answer is read.
        for source in &job.sources {
            let mut own = pieces
                .iter()
                .filter(|p| p.setup_id == setup.id && p.source_id == source.id)
                .peekable();
            if own.peek().is_none() {
                return false;
            }
            if own.any(|p| {
                p.cache_key.is_none()
                    || !(p.status.is_finished() || p.status == PieceStatus::Pending)
            }) {
                return false;
            }
        }
        // Then the answers, which reading costs: the pieces still to do before the finished
        // ones, as a job stopped part-way most often has theirs missing.
        let held = |piece: &PieceState| {
            piece.cache_key.as_ref().is_some_and(|key| {
                self.would_serve(
                    job.task,
                    &setup.provider,
                    &setup.model,
                    setup.options.reasoning.as_deref(),
                    &CacheKey(key.clone()),
                )
                .unwrap_or(false)
            })
        };
        let own = || {
            pieces.iter().filter(|p| {
                p.setup_id == setup.id && job.sources.iter().any(|s| s.id == p.source_id)
            })
        };
        own()
            .filter(|p| !p.status.is_finished())
            .chain(own().filter(|p| p.status.is_finished()))
            .all(held)
    }

    /// The providers starting `id` now would send to: its own set-ups that still have work left to
    /// send (skipping set-ups whose answers are already wholly cached, #497), and those of the
    /// steps of its workflow run that may start when it ends. Consent is asked for each before a
    /// job is started, resumed or retried, as before one is created.
    /// Refused for a transcript imported from a file, which has nothing to start.
    pub fn providers_ahead(&self, id: JobId) -> Result<Vec<ProviderId>, EngineError> {
        let job = self.store.job(id)?;
        crate::imported::read_by_a_model(&job)?;
        let pieces = self.store.pieces(id)?;
        let mut out: Vec<ProviderId> = Vec::new();
        for setup in &job.setups {
            if self.setup_all_cached(&job, &pieces, setup) {
                continue;
            }
            if !out.contains(&setup.provider) {
                out.push(setup.provider.clone());
            }
            if let Some(merge) = &setup.merge
                && !out.contains(&merge.provider)
            {
                out.push(merge.provider.clone());
            }
        }
        if let Some((run, _)) = self.store.run_of_job(id)? {
            for provider in ahead::providers(&self.store.run(run)?.sends_to_come()) {
                if !out.contains(&provider) {
                    out.push(provider);
                }
            }
        }
        Ok(out)
    }

    /// The providers going on with the run `id` may send to: its steps that have no job yet,
    /// started once a step is approved.
    pub fn run_providers_ahead(&self, id: RunId) -> Result<Vec<ProviderId>, EngineError> {
        Ok(ahead::providers(&ahead::run_sends(
            self.store.as_ref(),
            id,
        )?))
    }

    /// The models of `provider` that the jobs running now use, or may start a workflow step
    /// with: none when the provider (a server of the researcher's own) can be changed or
    /// removed without changing work under way. A paused or interrupted job does not count:
    /// its consent is asked again when it is resumed.
    pub fn models_in_use(&self, provider: &ProviderId) -> Result<Vec<String>, EngineError> {
        let running: Vec<JobId> = lock(&self.runs.running).keys().copied().collect();
        Ok(ahead::models_in_use(
            self.store.as_ref(),
            running,
            provider,
        )?)
    }

    /// Puts failed pieces back in the queue and starts the job.
    pub fn retry_failed(self: &Arc<Self>, id: JobId) -> Result<(), EngineError> {
        // Checked first: a running job's failed pieces are not put back behind its back.
        if self.is_running(id) {
            return Err(EngineError::AlreadyRunning);
        }
        // And before a piece is touched: a refused retry leaves the job as it was.
        self.check_kept_job(id)?;
        self.check_consent_job(id)?;
        let mut failed: Vec<PieceState> = self
            .store
            .pieces(id)?
            .into_iter()
            .filter(|p| p.status == PieceStatus::Failed)
            .collect();
        for piece in &mut failed {
            piece.status = PieceStatus::Pending;
            piece.clear_error();
            piece.attempts = 0;
            piece.updated_at = Timestamp::now();
        }
        // In one write, so that a retry never leaves some pieces put back and others not.
        if !failed.is_empty() {
            self.store.upsert_pieces(&failed)?;
        }
        self.start(id)
    }
}
