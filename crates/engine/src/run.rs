//! Running a job: each source is opened once and planned ([`crate::plan`]), and every piece ×
//! set-up is either taken from the cache or sent to its provider ([`crate::piece`]), a few at a
//! time across the whole job ([`opened`]). In economy mode, the pieces of set-ups whose provider has a batch service are gathered
//! into batches instead ([`crate::batch`]) and collected once every source has been read.

use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use kalamu_core::{
    Job, JobHold, JobId, JobStatus, Pace, ProgressEvent, ProviderError, ProviderId, Setup, SetupId,
    Task,
};

use crate::control::lock;
use crate::output::{Found, OutputNames};
use crate::piece::Outcome;
use crate::plan::Existing;
use crate::{Control, Engine, EngineError};

mod opened;
mod passes;
mod room;
mod sources;

use opened::{Shared, Tally};

/// What keeps a call of a set-up from being sent now.
enum Unready {
    /// Its provider is not known any more (a server since removed).
    Unknown(EngineError),
    /// Its provider needs a key and has none.
    NoKey(ProviderId),
    /// Its provider says it cannot read with the model now: not downloaded, or another reason.
    Refused(ProviderId, ProviderError),
}

/// A call a set-up makes, as its provider stands now.
pub(crate) struct Readiness<'a> {
    pub provider: &'a ProviderId,
    /// The provider needs a key and has none.
    no_key: bool,
    /// What the provider says of reading with the model now.
    pub ready: Result<(), ProviderError>,
}

/// A call a set-up makes: its own with its options, or the step that brings a long text's
/// parts together, which has none.
#[derive(Clone, Copy)]
pub(crate) struct Call<'a> {
    pub provider: &'a ProviderId,
    pub model: &'a str,
    pub options: Option<&'a kalamu_core::SetupOptions>,
}

impl Call<'_> {
    /// What `provider` says of reading with the call's model now, in the job's languages.
    pub(crate) fn ready(
        &self,
        provider: &dyn kalamu_core::Provider,
        job: &Job,
    ) -> Result<(), ProviderError> {
        match self.options {
            Some(opts) => {
                provider.check_ready_with_options(self.model, &job.settings.languages, opts)
            }
            None => provider.check_ready(self.model, &job.settings.languages),
        }
    }
}

/// The calls `setup` makes, in the order a run says what keeps them from being sent.
pub(crate) fn calls(setup: &Setup) -> impl Iterator<Item = Call<'_>> {
    std::iter::once(Call {
        provider: &setup.provider,
        model: setup.model.as_str(),
        options: Some(&setup.options),
    })
    .chain(setup.merge_step().map(|m| Call {
        provider: m.provider,
        model: m.model,
        options: None,
    }))
}

impl Engine {
    /// Each call `setup` makes (its own, then the step that brings a long text's parts
    /// together) as its provider stands now, or the error of a provider not known any more (a
    /// server since removed). The one walk a run's start and a stopped job's hold
    /// ([`Engine::not_downloaded`]) both read.
    pub(crate) fn readiness<'a>(
        &'a self,
        job: &'a Job,
        setup: &'a Setup,
    ) -> impl Iterator<Item = Result<Readiness<'a>, EngineError>> + 'a {
        calls(setup).map(|call| {
            let provider = self.provider(call.provider)?;
            Ok(Readiness {
                provider: call.provider,
                no_key: provider.needs_key() && self.keys.key(call.provider).is_none(),
                ready: call.ready(provider.as_ref(), job),
            })
        })
    }

    /// The first thing that keeps `setup` from being sent to now, in the order a run says
    /// them: the provider not known, its key missing, the model not ready. None when it can.
    fn first_unready(&self, job: &Job, setup: &Setup) -> Option<Unready> {
        self.readiness(job, setup).find_map(|call| match call {
            Err(e) => Some(Unready::Unknown(e)),
            Ok(call) if call.no_key => Some(Unready::NoKey(call.provider.clone())),
            Ok(call) => call
                .ready
                .err()
                .map(|e| Unready::Refused(call.provider.clone(), e)),
        })
    }

    pub(crate) async fn run(
        self: &Arc<Self>,
        job_id: JobId,
        control: Arc<Mutex<Control>>,
    ) -> Result<JobStatus, EngineError> {
        let job = Arc::new(self.store.job(job_id)?);
        let stop = lock(&control).stop.clone();
        let existing_pieces = self.store.pieces(job_id)?;
        // Check keys and offline models before touching anything, so a missing key or an
        // undownloaded model is reported at once. A set-up whose pieces are already wholly cached
        // sends nothing and needs no provider (for example a comparison whose earlier server was
        // removed, #497).
        // The answers held are read only for a set-up that could not be sent to as it is: the
        // usual start, with every provider ready, reads none of them.
        for setup in &job.setups {
            let Some(unready) = self.first_unready(&job, setup) else {
                continue;
            };
            if self.setup_all_cached(&job, &existing_pieces, setup) {
                continue;
            }
            match unready {
                Unready::Unknown(e) => return Err(e),
                Unready::NoKey(provider) => {
                    return Err(EngineError::MissingKey(provider.to_string()));
                }
                // A model not downloaded: paused saying which, rather than stopped with no
                // word of why (#379); Start goes on once it is downloaded.
                Unready::Refused(provider, ProviderError::NotInstalled(model)) => {
                    let hold = JobHold::NotDownloaded {
                        provider,
                        model: model.clone(),
                    };
                    if self.hold_job(job_id, hold, &stop) {
                        return Ok(JobStatus::Paused);
                    }
                    return Err(EngineError::NotReady(ProviderError::NotInstalled(model)));
                }
                Unready::Refused(_, e) => return Err(EngineError::NotReady(e)),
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
        // The answers that came in a project file with the job it was made from
        // ([`crate::brought`]).
        self.learn_brought(&job)?;
        // How each model runs on its server, asked after its first answer ([`crate::loaded`]).
        self.watch_loads(job.id);
        // The computer kept awake while the job sends at once; not while it waits for a batch.
        let mut tally = Tally {
            awake: Some(self.stay_awake()),
            ..Tally::default()
        };
        self.store.set_job_status(job_id, JobStatus::Running)?;
        self.reopen_unsent(job_id)?;
        // Set-ups sent as batches; the others, and every set-up of a fast job, go one by one. A
        // quick decision never goes in a batch: no decision service has one, and its answers
        // are checked against its questions as each comes back.
        let batched: HashSet<SetupId> =
            if job.settings.pace == Pace::Economy && job.task != kalamu_core::Task::QuickDecision {
                let mut batched = HashSet::new();
                for setup in &job.setups {
                    if self
                        .provider(&setup.provider)
                        .is_ok_and(|p| p.batches(job.task, &setup.model))
                    {
                        batched.insert(setup.id);
                    }
                }
                batched
            } else {
                HashSet::new()
            };
        let found = Arc::new(Found::of(self.store.as_ref(), &job)?);
        let existing = &found.pieces;
        let opened: Vec<kalamu_core::SourceId> = existing
            .keys()
            .map(|(_, source_id, _)| *source_id)
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();
        let finished_before = existing.values().filter(|p| p.status.is_finished()).count();
        self.emit(ProgressEvent::JobStarted {
            job_id,
            pieces_total: job.pieces_total(existing.len() as u32, &opened),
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
        self.count_batches_out(job_id, limits.estimate_usd)?;
        // The names of the job's files, worked out once for every source the run writes.
        let names = Arc::new(OutputNames::of(&job));
        let setups = crate::plan::shared_setups(&job);
        // Model by model where changing model is costly ([`passes`]); otherwise one pass.
        for (n, pass) in self.passes(&job).iter().enumerate() {
            let fresh: Existing;
            let existing = if n == 0 {
                existing
            } else {
                if stop_requested(&control).is_some() || stop.is_stopped() {
                    break;
                }
                // The pieces the first pass recorded for this one's set-ups, waiting.
                fresh = self
                    .store
                    .pieces(job_id)?
                    .into_iter()
                    .map(|p| ((p.setup_id, p.source_id, p.index), p))
                    .collect();
                &fresh
            };
            let run = Shared {
                job: &job,
                setups: &setups,
                control: &control,
                stop: &stop,
                existing,
                batched: &batched,
                spent: &spent,
                names: &names,
                found: &found,
                limits: &limits,
                sending: &pass.sending,
                merge_later: &pass.merge_later,
            };
            if self.read_sources(&run, &mut tally).await? {
                break;
            }
            self.merge_after_pass(&run, &mut tally).await?;
        }
        let Tally {
            mut failed,
            mut interrupted,
            unread,
            mut gathered,
            batch: mut batch_outcome,
            awake,
        } = tally;

        // Economy mode: send what is gathered, then wait for every batch of the job, including
        // those sent before the app was last closed.
        if !batched.is_empty() {
            // What was gathered fitted under the ceilings then; if calls cost more than they
            // were estimated at since, and the job reached one, it is left for a later run.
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
                let outcome = self.wait_for_batches(&job, &control, &spent, false).await?;
                batch_outcome.merge(outcome);
            }
            // The key or the account is refused: the job is paused, not ended, since batches sent
            // before may still be with the provider, to be collected once it is started again.
            if let Some(message) = &batch_outcome.fatal {
                stop_for(&control, job_id, message);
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
                // Read before this run, its files looked at in the pass over the sources.
                if found.read.contains(&source.id) {
                    continue;
                }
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
                            Outcome::Failed => failed = true,
                            Outcome::Fatal(message) => {
                                stop_for(&control, job_id, &message);
                                failed = true;
                            }
                        }
                    }
                }
                let ids = setups.iter().map(|s| s.id).collect();
                failed |= self
                    .export_finished_apart(&job, &names, &found, source.id, ids)
                    .await
                    .map_err(|e| EngineError::Output(e.to_string()))??;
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
                let (task, source, stop, ffmpeg) = (
                    job.task,
                    source.clone(),
                    stop.clone(),
                    self.config.ffmpeg.clone(),
                );
                tokio::task::spawn_blocking(move || {
                    kalamu_media::check_unchanged(&source)?;
                    kalamu_media::OpenSource::open_for_task(task, &source, ffmpeg.as_ref(), &stop)
                })
                .await
                .map_err(|e| EngineError::Output(e.to_string()))?
            };
            let opened = match opened {
                Ok(o) => Arc::new(o),
                Err(e) => {
                    let failure = crate::failure::Failure::media(&e, source);
                    for mut state in mine {
                        failure.mark(&mut state);
                        self.save(&mut state, None)?;
                    }
                    self.emit(ProgressEvent::SourceFailed {
                        job_id: job.id,
                        source_id: source.id,
                        error: failure.sentence,
                    });
                    failed = true;
                    continue;
                }
            };
            // Each page's glossary, as its batch sent it: its answer is kept under a key that
            // says so.
            let pieces = |setup| {
                let own = mine.iter().filter(|p| p.setup_id == setup);
                own.map(|p| p.piece.clone()).collect()
            };
            let glossed = self.glossed(job, &opened, pieces, None).await?;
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
                let input = match glossed
                    .as_ref()
                    .and_then(|g| g.found(setup.id, &state.piece))
                {
                    Some(terms) => crate::glossary::with_terms(input, terms),
                    None => input,
                };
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

/// Pauses the job: its key or account stopped working, and every further call would fail. The
/// calls in flight finish, as on any pause; the pages waiting on a task of their own for their
/// turn or for room are not sent.
fn stop_for(control: &Mutex<Control>, job_id: JobId, message: &str) {
    tracing::warn!(job = %job_id, %message, "stopping job");
    let mut control = lock(control);
    control.pause = true;
    control.stop.finish_in_flight();
}
