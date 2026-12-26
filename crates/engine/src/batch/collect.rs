//! Collecting: waiting batches polled until they end, their answers stored as single calls'
//! would be, and batches given up on; then what each left at the provider is deleted
//! ([`super::cleanup`]).

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use kalamu_core::{
    BATCH_WINDOW_MS, BatchContext, BatchPhase, BatchProgress, BatchRecord, InputKind, Job, JobId,
    JobStatus, PieceState, PieceStatus, ProcessOutput, ProviderError, SetupId, SourceId, Timestamp,
};

use super::{BatchOutcome, waiting};
use crate::control::lock;
use crate::failure::Failure;
use crate::{Control, Engine, EngineError};

/// How long after its window a batch that cannot be read is still asked about. Gemini gives a
/// batch up to 48 hours, twice the 24-hour window the others promise; past that every provider
/// has ended it one way or another, so a batch still unreadable is not coming back.
const OVERDUE_MS: i64 = BATCH_WINDOW_MS;

/// Polls in a row that must fail before an overdue batch is given up on, so that one failure
/// on a computer just woken, its network not yet up, does not lose answers the provider holds.
const UNREADABLE_POLLS: u32 = 30;

/// Why a batch that cannot be read is given up on, or `None` to ask again next time: a failure
/// that will not change (the provider no longer knows the batch, or refuses the request), or
/// passing failures that have gone on, `failures` polls in a row, well past its window.
fn given_up(batch: &BatchRecord, err: &ProviderError, failures: u32) -> Option<Failure> {
    if !err.is_retryable() {
        return Some(Failure::batch_unreadable(err));
    }
    let overdue = Timestamp::now().0 > batch.submitted_at.0 + BATCH_WINDOW_MS + OVERDUE_MS;
    (overdue && failures >= UNREADABLE_POLLS).then(|| Failure::batch_overdue(err))
}

impl Engine {
    /// Polls every waiting batch of a job until all are collected, or the job is paused or
    /// cancelled. Asks at once, so a resumed job collects what finished while the app was closed.
    /// `rest_waits`: the job has more to send, which waits for these for room under a ceiling
    /// ([`crate::run`]), and its page says so.
    pub(crate) async fn wait_for_batches(
        &self,
        job: &Job,
        control: &Mutex<Control>,
        spent: &Mutex<f64>,
        rest_waits: bool,
    ) -> Result<BatchOutcome, EngineError> {
        let mut outcome = BatchOutcome::default();
        // Files a crash or a failure left at the provider after an earlier collection.
        self.clean_up_job(job.id).await?;
        // Failed polls in a row, by batch.
        let mut unreadable: HashMap<String, u32> = HashMap::new();
        loop {
            let open: Vec<BatchRecord> = self
                .store
                .batches(job.id)?
                .into_iter()
                .filter(|b| b.phase == BatchPhase::Waiting)
                .collect();
            if open.is_empty() {
                return Ok(outcome);
            }
            match crate::run::stop_requested(control) {
                Some(crate::run::StopKind::Cancel) => {
                    for batch in open {
                        self.abandon(job, batch, None).await?;
                    }
                    return Ok(outcome);
                }
                Some(crate::run::StopKind::Pause) => {
                    outcome.waiting = true;
                    return Ok(outcome);
                }
                None => {}
            }
            for mut batch in open {
                let setup = job
                    .setups
                    .iter()
                    .find(|s| s.id == batch.setup_id)
                    .ok_or(EngineError::Store(kalamu_core::StoreError::NotFound))?;
                let provider = self.provider(&setup.provider)?;
                let api_key = self.api_key(setup)?;
                let context = BatchContext {
                    task: job.task,
                    model: &setup.model,
                    analysis: setup.prompt.schema.as_ref(),
                    speakers: setup.options.diarize,
                };
                let ids: Vec<String> = batch.items.iter().map(|i| i.id.clone()).collect();
                let remote = batch.remote_id.clone().unwrap_or_default();
                let polled = match super::service(provider.as_ref()) {
                    Ok(service) => service.poll_batch(&api_key, &remote, context, &ids).await,
                    Err(err) => Err(err),
                };
                if polled.is_ok() {
                    unreadable.remove(&batch.id);
                }
                match polled {
                    Ok(BatchProgress::Working { finished, .. }) => {
                        self.emit(waiting(&batch, finished, rest_waits));
                    }
                    Ok(BatchProgress::Ended(answers)) => {
                        outcome.merge(self.collect(job, &mut batch, answers, spent)?);
                        // Only now, the answers stored, is what the batch left deleted.
                        self.clean_up(&mut batch).await?;
                    }
                    Ok(BatchProgress::Abandoned(reason)) => {
                        outcome.failed = true;
                        self.abandon(job, batch, Some(Failure::batch_ended(reason)))
                            .await?;
                    }
                    Err(err) if err.is_fatal_for_job() => {
                        lock(control).pause = true;
                        outcome.fatal = Some(err.to_string());
                        outcome.waiting = true;
                        return Ok(outcome);
                    }
                    // No connection: the batch is with the provider and loses nothing by
                    // waiting, however long the computer is offline, so this poll does not
                    // count towards giving it up, nor pauses the job.
                    Err(ProviderError::Unreachable(reason)) => {
                        tracing::info!(batch = %remote, %reason, "batch not asked: no connection");
                    }
                    Err(err) => {
                        let failures = unreadable.entry(batch.id.clone()).or_default();
                        *failures += 1;
                        if let Some(reason) = given_up(&batch, &err, *failures) {
                            tracing::warn!(batch = %remote, error = %err, "batch given up on");
                            outcome.failed = true;
                            // Its answers would be billed and never read.
                            self.stop_at_provider(&batch).await?;
                            self.abandon(job, batch, Some(reason)).await?;
                        } else {
                            // A network hiccup or a busy service: ask again next time.
                            tracing::info!(batch = %remote, error = %err, "batch not read");
                        }
                    }
                }
            }
            let next = Instant::now() + self.config.batch_poll;
            while Instant::now() < next && crate::run::stop_requested(control).is_none() {
                tokio::time::sleep(self.config.batch_poll.min(Duration::from_millis(500))).await;
            }
        }
    }

    /// The text a piece of a correction or a translation was sent, read again from its source;
    /// `None` when it cannot be read any more.
    fn text_sent(&self, job: &Job, state: &PieceState) -> Option<String> {
        let source = job.sources.iter().find(|s| s.id == state.source_id)?;
        let opened = kalamu_media::OpenSource::open(source, self.config.ffmpeg.as_ref()).ok()?;
        opened.text_of(&state.piece).ok()
    }

    /// Stores a finished batch's answers, each as a single call's would be.
    fn collect(
        &self,
        job: &Job,
        batch: &mut BatchRecord,
        answers: Vec<(String, Result<ProcessOutput, ProviderError>)>,
        spent: &Mutex<f64>,
    ) -> Result<BatchOutcome, EngineError> {
        let setup = job
            .setups
            .iter()
            .find(|s| s.id == batch.setup_id)
            .ok_or(EngineError::Store(kalamu_core::StoreError::NotFound))?;
        let mut answers: HashMap<String, Result<ProcessOutput, ProviderError>> =
            answers.into_iter().collect();
        let mut pieces: HashMap<(SourceId, u32), PieceState> = self
            .store
            .pieces(job.id)?
            .into_iter()
            .filter(|p| p.setup_id == batch.setup_id)
            .map(|p| ((p.source_id, p.index), p))
            .collect();
        let catalog = self.current_catalog();
        let model = catalog.model(&setup.provider, &setup.model);
        let waited = (Timestamp::now().0 - batch.submitted_at.0).max(0) as u64;
        let mut outcome = BatchOutcome::default();
        for item in &batch.items {
            let Some(mut state) = pieces.remove(&(item.source_id, item.index)) else {
                continue;
            };
            if state.status != PieceStatus::Submitted {
                continue;
            }
            // An analysis that left every field empty for a long text is refused as a single
            // call's is, its text measured by its source, as the input is long gone. So is a
            // correction or a translation that holds nothing, its text read again.
            let words = job
                .sources
                .iter()
                .find(|s| s.id == item.source_id && s.kind == InputKind::Text)
                .map(|s| self.facts.text_bytes(s) / kalamu_catalog::CHARS_PER_WORD);
            let answer = answers
                .remove(&item.id)
                .unwrap_or_else(|| {
                    Err(ProviderError::Other(
                        "the provider returned no answer for this piece".into(),
                    ))
                })
                .and_then(|output| {
                    if job.task.rewrites_text() {
                        let sent = || self.text_sent(job, &state);
                        return kalamu_core::correction::refuse_empty(output, sent);
                    }
                    crate::check::refuse_empty_of(
                        job.task,
                        setup.prompt.schema.as_ref(),
                        words,
                        output,
                    )
                });
            match answer {
                Ok(output) => {
                    let mut output = crate::piece::finish(job.task, output);
                    output.usage.batch = true;
                    let preview = crate::piece::preview(&output.text);
                    let stored = self.keep_answer(
                        state.cache_key.as_deref().unwrap_or_default(),
                        (&setup.provider, &setup.model),
                        output,
                        item.request.clone(),
                        waited,
                        self.read_on(job.id, &setup.provider, &setup.model),
                    )?;
                    let (usage, cost) = (&stored.output.usage, stored.cost_usd);
                    // Paid when collected, at the batch's price.
                    let paid = crate::spending::Paid {
                        job: job.id,
                        source: state.source_id,
                        kind: kalamu_core::SpendingKind::Batch,
                    };
                    self.record_spending(paid, &setup.provider, &setup.model, usage, cost)?;
                    state.status = PieceStatus::Done;
                    state.clear_error();
                    self.save(&mut state, Some(preview))?;
                    self.add_cost(job.id, spent, cost);
                }
                // Cancelled before the provider reached it: still to do.
                Err(ProviderError::Interrupted) => {
                    state.status = PieceStatus::Pending;
                    self.save(&mut state, None)?;
                }
                Err(mut err) => {
                    // A refused answer was billed at the batch's price.
                    if let Some(usage) = err.billed_mut() {
                        usage.batch = true;
                    }
                    self.charge(&state, &setup.provider, &setup.model, &err, spent)?;
                    // A batch refuses server-side fallbacks (Claude); send this piece again on its
                    // own so the provider's fallback model can answer it.
                    if matches!(err, ProviderError::Blocked { .. })
                        && model.is_some_and(|m| m.refusal_fallback)
                        && !state.alone
                    {
                        state.alone = true;
                        state.status = PieceStatus::Pending;
                        state.clear_error();
                        self.save(&mut state, None)?;
                    } else {
                        outcome.failed = true;
                        state.fail(&err);
                        self.save(&mut state, None)?;
                    }
                }
            }
        }
        batch.phase = BatchPhase::Collected;
        batch.updated_at = Timestamp::now();
        Self::due_for_cleanup(batch);
        self.store.put_batch(batch)?;
        // Its answers are paid: no longer counted as out.
        self.batch_back(job.id, &batch.id);
        Ok(outcome)
    }

    /// Gives up on a batch: cancelled by the user (`reason` is `None`; the provider is asked to
    /// stop and the pieces are left to do) or ended by the provider without answers. What it
    /// left at the provider is then deleted, once the provider says it has settled.
    pub(super) async fn abandon(
        &self,
        job: &Job,
        mut batch: BatchRecord,
        reason: Option<Failure>,
    ) -> Result<(), EngineError> {
        if reason.is_none() {
            self.stop_at_provider(&batch).await?;
        }
        let held: HashSet<(SourceId, u32)> =
            batch.items.iter().map(|i| (i.source_id, i.index)).collect();
        for mut state in self.store.pieces(job.id)? {
            if state.setup_id == batch.setup_id
                && state.status == PieceStatus::Submitted
                && held.contains(&(state.source_id, state.index))
            {
                match &reason {
                    Some(failure) => failure.mark(&mut state),
                    None => {
                        state.status = PieceStatus::Pending;
                        state.clear_error();
                    }
                }
                self.save(&mut state, None)?;
            }
        }
        batch.phase = BatchPhase::Abandoned;
        batch.updated_at = Timestamp::now();
        Self::due_for_cleanup(&mut batch);
        self.store.put_batch(&batch)?;
        self.batch_back(job.id, &batch.id);
        self.clean_up(&mut batch).await
    }

    /// Asks the provider to stop a batch nobody will read, so that what it has not answered yet
    /// is not billed. The provider's own refusal is only logged and returned, the batch having
    /// most often ended; a provider or a key no longer there is an error, nothing being asked.
    pub(super) async fn stop_at_provider(
        &self,
        batch: &BatchRecord,
    ) -> Result<Option<ProviderError>, EngineError> {
        let Some(remote) = batch.remote_id.as_deref() else {
            return Ok(None);
        };
        let provider = self.provider(&batch.provider)?;
        let key = self.key_for(&batch.provider)?;
        let stopped = match super::service(provider.as_ref()) {
            Ok(service) => service.cancel_batch(&key, remote).await,
            Err(err) => Err(err),
        };
        Ok(stopped.err().inspect(|err| {
            tracing::warn!(batch = remote, error = %err, "batch not cancelled");
        }))
    }

    /// Asks the provider to stop a job's waiting batches, before the job is deleted. What they
    /// left at the provider is deleted once they settle, the job deleted or not.
    pub async fn cancel_batches(&self, job_id: JobId) -> Result<(), EngineError> {
        let job = self.store.job(job_id)?;
        for batch in self.store.batches(job_id)? {
            if batch.phase == BatchPhase::Waiting {
                self.abandon(&job, batch, None).await?;
            }
        }
        Ok(())
    }

    /// Waits for a job's batches and collects their answers, then writes the documents they
    /// complete. Nothing is sent: a batch recorded but never confirmed goes back to the queue
    /// for the next run, and a table of contents is not combined. The job keeps the status it
    /// had unless the answers finish it.
    pub(crate) async fn collect_batches(
        self: &Arc<Self>,
        job_id: JobId,
        control: Arc<Mutex<Control>>,
    ) -> Result<JobStatus, EngineError> {
        let job = Arc::new(self.store.job(job_id)?);
        self.store.set_job_status(job_id, JobStatus::Running)?;
        self.reopen_unsent(job_id)?;
        // Counted against the month's ceiling, as they are on their way back.
        let estimate = self.store.job_limits(job_id)?.and_then(|l| l.estimate_usd);
        self.count_batches_out(job_id, estimate)?;
        let spent = Mutex::new(self.store.spent(job_id)?);
        let outcome = self.wait_for_batches(&job, &control, &spent, false).await?;
        let setups: Vec<SetupId> = job.setups.iter().map(|s| s.id).collect();
        let mut failed = outcome.failed;
        let names = Arc::new(crate::output::OutputNames::of(&job));
        // Written off the runtime's threads, as a run writes them, and waited for here.
        for source in &job.sources {
            failed |= self
                .export_finished_apart(&job, &names, source.id, setups.clone())
                .await
                .map_err(|e| EngineError::Output(e.to_string()))??;
        }
        let pieces = self.store.pieces(job_id)?;
        let left = pieces
            .iter()
            .any(|p| !p.status.is_finished() && p.status != PieceStatus::Failed);
        Ok(match crate::run::stop_requested(&control) {
            Some(crate::run::StopKind::Cancel) => JobStatus::Cancelled,
            Some(crate::run::StopKind::Pause) => JobStatus::Paused,
            // Work remains: the job waits for the researcher, paused as they left it or
            // interrupted by the last close.
            None if left || outcome.waiting => match job.status {
                JobStatus::Paused => JobStatus::Paused,
                _ => JobStatus::Interrupted,
            },
            None if failed || pieces.iter().any(|p| p.status == PieceStatus::Failed) => {
                JobStatus::CompletedWithErrors
            }
            None => JobStatus::Completed,
        })
    }

    /// Jobs with batches still at the provider, which the app collects at startup.
    pub fn jobs_waiting_for_batches(&self) -> Result<Vec<JobId>, EngineError> {
        let mut waiting = Vec::new();
        // Which jobs there are and where each stands: no piece is counted for it.
        for job in self.store.job_heads()? {
            if job.status.is_unfinished()
                && self
                    .store
                    .batches(job.id)?
                    .iter()
                    .any(|b| b.phase == BatchPhase::Waiting)
            {
                waiting.push(job.id);
            }
        }
        Ok(waiting)
    }
}
