//! Sending: pieces gathered per set-up, recorded as a batch, then sent.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

use kalamu_core::{
    ApiKey, BatchItem, BatchPhase, BatchRecord, CacheKey, Job, JobHold, JobId, PieceState,
    PieceStatus, ProcessRequest, Provider, ProviderError, Setup, SetupId, SourceFile, SourceId,
    StopSignal, Timestamp,
};
use kalamu_media::OpenSource;

use super::{BatchOutcome, Gathered, GatheredPiece, ToGather, waiting};
use crate::gate::Told;
use crate::in_flight::Reservation;
use crate::piece::UNREACHABLE_IN_A_ROW;
use crate::retry::{Retry, wait_unless_stopped};
use crate::{Engine, EngineError, source_stem};

impl Engine {
    /// Before a job runs: a batch never confirmed as sent is abandoned, a file uploaded for it
    /// marked for deleting, and a piece marked as submitted that no waiting batch holds goes
    /// back in the queue.
    pub(crate) fn reopen_unsent(&self, job_id: JobId) -> Result<(), EngineError> {
        let mut held: HashSet<(SetupId, SourceId, u32)> = HashSet::new();
        for mut batch in self.store.batches(job_id)? {
            match batch.phase {
                BatchPhase::Sending => {
                    batch.phase = BatchPhase::Abandoned;
                    batch.updated_at = Timestamp::now();
                    Self::due_for_cleanup(&mut batch);
                    self.store.put_batch(&batch)?;
                }
                BatchPhase::Waiting => held.extend(
                    batch
                        .items
                        .iter()
                        .map(|i| (batch.setup_id, i.source_id, i.index)),
                ),
                _ => {}
            }
        }
        for mut piece in self.store.pieces(job_id)? {
            if piece.status == PieceStatus::Submitted
                && !held.contains(&(piece.setup_id, piece.source_id, piece.index))
            {
                piece.status = PieceStatus::Pending;
                piece.updated_at = Timestamp::now();
                self.store.upsert_piece(&piece)?;
            }
        }
        Ok(())
    }

    /// Whether a piece for a batch needs sending: its answer is taken from the cache when it
    /// is there.
    pub(crate) fn to_gather(
        &self,
        job: &Job,
        setup: &Setup,
        mut state: PieceState,
        key: &CacheKey,
    ) -> Result<ToGather, EngineError> {
        // Kept under a key of its own when a cut-off answer is read again ([`crate::served`]):
        // the batch's answer is stored under the piece's key.
        let (key, cached) = self.served(
            job.task,
            &setup.provider,
            &setup.model,
            setup.options.reasoning.as_deref(),
            key,
            self.digest_of(job.id, &setup.provider, &setup.model)
                .as_deref(),
        )?;
        state.cache_key = Some(key.0.clone());
        if let Some(cached) = cached {
            self.take_cached(state, &cached)?;
            return Ok(ToGather::Settled(BatchOutcome::default()));
        }
        // A model no longer served is never sent a batch: the piece fails saying why
        // ([`Engine::call`] does the same for a piece sent alone).
        if let Some(gone) = self.retired(&setup.provider, &setup.model) {
            state.fail(&gone);
            self.save(&mut state, None)?;
            return Ok(ToGather::Settled(BatchOutcome {
                failed: true,
                ..BatchOutcome::default()
            }));
        }
        Ok(ToGather::Send(state))
    }

    /// Prepares a piece to be sent and gathers it, sending the set-up's batch first once it is
    /// as large as the provider takes. `reserved` is what the piece is estimated to cost,
    /// counted until its batch is back.
    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn gather(
        &self,
        job: &Job,
        source: &SourceFile,
        setup: &Setup,
        mut state: PieceState,
        opened: &Arc<OpenSource>,
        terms: Option<&kalamu_core::glossary::Found>,
        reserved: Reservation,
        gathered: &mut HashMap<SetupId, Gathered>,
        stop: &StopSignal,
    ) -> Result<BatchOutcome, EngineError> {
        let accepted = self.accepted(job, setup.step())?;
        let most = self.most_request_bytes(&setup.provider, &setup.model);
        let side = self.image_max_side(&setup.provider, &setup.model);
        let prepared = {
            let (opened, source, piece, stem) = (
                opened.clone(),
                source.clone(),
                state.piece.clone(),
                source_stem(&source.file_name, "page"),
            );
            tokio::task::spawn_blocking(move || {
                opened.prepare_as_added(&source, &piece, &accepted, &stem, most, side)
            })
            .await
            .map_err(|e| EngineError::Output(e.to_string()))?
        };
        let input = match prepared {
            Ok(input) => input,
            // Paused or cancelled while FFmpeg cut the piece: it stays pending, for the resume.
            Err(kalamu_media::MediaError::Stopped) => return Ok(BatchOutcome::default()),
            Err(e) => {
                crate::failure::Failure::media(&e, source).mark(&mut state);
                self.save(&mut state, None)?;
                return Ok(BatchOutcome {
                    failed: true,
                    ..BatchOutcome::default()
                });
            }
        };
        // The provider says what one batch may hold; the engine holds less, so that no body
        // nears the hundreds of megabytes a provider accepts.
        let limits = self
            .provider(&setup.provider)?
            .batching()
            .map(|service| service.batch_limits())
            .unwrap_or_default();
        let max_bytes = limits.max_bytes.min(self.config.max_batch_bytes);
        let bucket = gathered.entry(setup.id).or_default();
        let mut outcome = BatchOutcome::default();
        // Send what is gathered first if this piece would take the batch over a limit. A piece
        // larger than the limit on its own still goes, alone.
        if !bucket.pieces.is_empty()
            && (bucket.pieces.len() >= limits.max_items
                || bucket.bytes + input.bytes.len() > max_bytes)
        {
            outcome = self.send(job, setup, std::mem::take(bucket), stop).await?;
        }
        bucket.bytes += input.bytes.len();
        bucket.reserved.push(reserved);
        let request = &setup.prompt.user_prompt;
        bucket.pieces.push(GatheredPiece {
            state,
            input,
            request: terms.map_or_else(
                || request.clone(),
                |t| format!("{request}\n\n{}", t.request()),
            ),
            settings: terms.iter().map(|t| t.setting()).collect(),
        });
        Ok(outcome)
    }

    /// Sends every set-up's gathered pieces.
    pub(crate) async fn send_gathered(
        &self,
        job: &Job,
        gathered: &mut HashMap<SetupId, Gathered>,
        stop: &StopSignal,
    ) -> Result<BatchOutcome, EngineError> {
        let mut outcome = BatchOutcome::default();
        for setup in &job.setups {
            if let Some(bucket) = gathered.remove(&setup.id)
                && !bucket.pieces.is_empty()
            {
                outcome.merge(self.send(job, setup, bucket, stop).await?);
            }
        }
        Ok(outcome)
    }

    /// Records a batch, marks its pieces as submitted, then sends it. Paused or cancelled before
    /// it goes, or cancelled while its files are uploaded, its pieces go back in the queue; so do
    /// they when the connection is lost, and the job pauses until it is back, as for any call
    /// ([`crate::held`]).
    pub(super) async fn send(
        &self,
        job: &Job,
        setup: &Setup,
        bucket: Gathered,
        stop: &StopSignal,
    ) -> Result<BatchOutcome, EngineError> {
        // Its pieces are still in the queue.
        if stop.is_stopped() {
            return Ok(BatchOutcome::default());
        }
        // Sent nothing the job's start did not ask about: paused instead.
        if !self.agreed_to_send(job.id, &setup.provider, stop)? {
            for mut piece in bucket.pieces {
                crate::piece::still_to_read(&mut piece.state);
                self.save(&mut piece.state, None)?;
            }
            return Ok(BatchOutcome::default());
        }
        let provider = self.provider(&setup.provider)?;
        let api_key = self.api_key(setup)?;
        let now = Timestamp::now();
        let tuning = self.tuning(
            job.task,
            &setup.provider,
            &setup.model,
            setup.options.reasoning.as_deref(),
        );
        let requests: Vec<(String, ProcessRequest<'_>)> = bucket
            .pieces
            .iter()
            .enumerate()
            .map(|(i, piece)| {
                (
                    format!("p{i}"),
                    ProcessRequest {
                        task: job.task,
                        model: &setup.model,
                        prompt: &setup.prompt.text,
                        user_prompt: &piece.request,
                        input: &piece.input,
                        languages: &job.settings.languages,
                        options: &setup.options,
                        tuning: &tuning,
                        analysis: setup.prompt.schema.as_ref(),
                        questions: crate::check::questions_of(job.task, &setup.options),
                        stop,
                    },
                )
            })
            .collect();
        let mut record = BatchRecord {
            id: BatchRecord::new_id(),
            job_id: job.id,
            setup_id: setup.id,
            provider: setup.provider.clone(),
            remote_id: None,
            phase: BatchPhase::Sending,
            items: bucket
                .pieces
                .iter()
                .zip(&requests)
                .map(|(piece, (id, request))| BatchItem {
                    id: id.clone(),
                    source_id: piece.state.source_id,
                    index: piece.state.index,
                    request: provider
                        .sent_settings(request, true)
                        .into_iter()
                        .chain(piece.settings.iter().cloned())
                        .collect(),
                })
                .collect(),
            submitted_at: now,
            updated_at: now,
            cleanup: None,
            uploaded: Vec::new(),
            requests_file: None,
            estimate_usd: bucket.reserved.iter().map(Reservation::usd).sum(),
        };
        self.store.put_batch(&record)?;
        let mut states: Vec<PieceState> = Vec::with_capacity(bucket.pieces.len());
        for piece in &bucket.pieces {
            let mut state = piece.state.clone();
            state.status = PieceStatus::Submitted;
            state.clear_error();
            state.attempts += 1;
            self.save(&mut state, None)?;
            states.push(state);
        }

        // Sent at the provider's pace, shared with every call to it ([`crate::gate`]): a limit
        // one of them meets holds the batch too, and the batch's own refusal holds them, for as
        // long as the provider asks.
        let gate = self.gate(&setup.provider);
        let mut retry = Retry::new(&self.config);
        // What the provider answered; `None` when the job stopped first.
        let answered = loop {
            if gate.ready(stop).await {
                break None;
            }
            let sent = self
                .submit(provider.as_ref(), &api_key, &requests, &mut record, stop)
                .await?;
            let in_a_row = gate.tell(match &sent {
                Ok(_) => Told::Passed,
                Err(not_made) => Told::Failed(&not_made.err),
            });
            let not_made = match sent {
                Ok(remote) => break Some(Ok(remote)),
                Err(not_made) => not_made,
            };
            let lost = JobHold::Unreachable {
                provider: setup.provider.clone(),
            };
            let paused = matches!(not_made.err, ProviderError::Unreachable(_))
                && in_a_row >= UNREACHABLE_IN_A_ROW
                && self.hold_job(job.id, lost, stop);
            if paused || matches!(not_made.err, ProviderError::Interrupted) {
                break None;
            }
            let Some(delay) = not_made.again_after(&mut retry) else {
                break Some(Err(not_made.err));
            };
            tracing::info!(job = %job.id, ?delay, error = %not_made.err, "batch sent again");
            if wait_unless_stopped(delay, stop).await {
                break None;
            }
        };
        drop(requests);

        match answered {
            Some(Ok(remote)) => {
                record.remote_id = Some(remote);
                record.phase = BatchPhase::Waiting;
                record.updated_at = Timestamp::now();
                self.record_batch(&record).await?;
                self.batch_out(job.id, &record.id, bucket.reserved);
                self.emit(waiting(&record, 0, false));
                Ok(BatchOutcome::default())
            }
            None => {
                self.not_made(record, states, None).await?;
                Ok(BatchOutcome::default())
            }
            Some(Err(err)) => {
                tracing::warn!(job = %job.id, error = %err, "batch refused");
                self.not_made(record, states, Some(&err)).await?;
                Ok(BatchOutcome {
                    failed: true,
                    fatal: err.is_fatal_for_job().then(|| err.to_string()),
                    ..BatchOutcome::default()
                })
            }
        }
    }

    /// Settles a batch that was never made: its pieces failed with the provider's refusal, or,
    /// with none, put back in the queue. A file uploaded for it is deleted now.
    async fn not_made(
        &self,
        mut record: BatchRecord,
        states: Vec<PieceState>,
        refused: Option<&ProviderError>,
    ) -> Result<(), EngineError> {
        record.phase = BatchPhase::Abandoned;
        record.updated_at = Timestamp::now();
        Self::due_for_cleanup(&mut record);
        self.record_batch(&record).await?;
        for mut state in states {
            match refused {
                Some(err) => state.fail(err),
                None => {
                    state.status = PieceStatus::Pending;
                    state.attempts = state.attempts.saturating_sub(1);
                }
            }
            self.save(&mut state, None)?;
        }
        self.clean_up(&mut record).await
    }

    /// Sends a recorded batch once: uploaded first as a file where the provider takes it so,
    /// the file's id recorded before the batch is made from it. A file already uploaded (the
    /// batch is tried again after a rate limit) is not uploaded again, and no batch is made from
    /// one whose job was cancelled, stopped or deleted while it was uploaded. Only the store
    /// failing is an error here; the provider's answer is returned as it came.
    async fn submit(
        &self,
        provider: &dyn Provider,
        key: &ApiKey,
        requests: &[(String, ProcessRequest<'_>)],
        record: &mut BatchRecord,
        stop: &StopSignal,
    ) -> Result<Result<String, NotMade>, EngineError> {
        let service = match super::service(provider) {
            Ok(service) => service,
            Err(err) => return Ok(Err(NotMade::asked(err))),
        };
        let file = match record.requests_file.clone() {
            Some(file) => file,
            None => {
                // Files uploaded by an attempt that failed before its requests' file are
                // recorded already; a new attempt uploads its own, recorded beside them.
                let log = RecordUploads::new(self.store.as_ref(), record, stop.in_flight());
                let uploaded = service.upload_batch(key, requests, &log).await;
                if let Err(e) = log.finished() {
                    self.let_go(record.clone()).await;
                    return Err(e);
                }
                match uploaded {
                    Ok(Some(file)) => {
                        record.requests_file = Some(file.clone());
                        record.updated_at = Timestamp::now();
                        self.record_batch(record).await?;
                        file
                    }
                    Ok(None) => {
                        let made = service.submit_batch(key, requests).await;
                        return Ok(made.map_err(NotMade::asked));
                    }
                    Err(err) => return Ok(Err(NotMade::uploading(err))),
                }
            }
        };
        let made = service.submit_uploaded_batch(key, &file, requests).await;
        Ok(made.map_err(NotMade::asked))
    }
}

/// Why sending a batch made none, as far as Kalamu knows.
struct NotMade {
    err: ProviderError,
    /// Met while its files were uploaded, before any batch was asked for.
    uploading: bool,
}

impl NotMade {
    fn uploading(err: ProviderError) -> Self {
        Self {
            err,
            uploading: true,
        }
    }

    fn asked(err: ProviderError) -> Self {
        Self {
            err,
            uploading: false,
        }
    }

    /// How long to wait before sending the batch again, `None` to give up. It is sent again only
    /// where none can exist: refused for the rate, a connection never made, or an upload cut
    /// short. A request for the batch itself that got no answer may have made it, and a second
    /// would pay twice.
    fn again_after(&self, retry: &mut Retry) -> Option<Duration> {
        match &self.err {
            ProviderError::Unreachable(_) => retry.not_connected(),
            err if self.uploading || matches!(err, ProviderError::RateLimited { .. }) => {
                retry.after(err)
            }
            _ => None,
        }
    }
}

/// The batch's record as the provider uploads its files: each one written into it at once
/// ([`BatchRecord::uploaded`]), so whatever happens next, it is deleted when the batch is
/// cleaned up. A record that cannot be written stops the uploading, and is the engine's error;
/// so does `stop`, the job cancelled, stopped at once or deleted meanwhile, once the file on its
/// way is recorded.
struct RecordUploads<'a> {
    store: &'a dyn kalamu_core::JobStore,
    record: std::sync::Mutex<&'a mut BatchRecord>,
    failed: std::sync::Mutex<Option<kalamu_core::StoreError>>,
    stop: StopSignal,
}

impl<'a> RecordUploads<'a> {
    fn new(
        store: &'a dyn kalamu_core::JobStore,
        record: &'a mut BatchRecord,
        stop: StopSignal,
    ) -> Self {
        Self {
            store,
            record: std::sync::Mutex::new(record),
            failed: std::sync::Mutex::new(None),
            stop,
        }
    }

    /// The store's error, when a file could not be recorded.
    fn finished(self) -> Result<(), EngineError> {
        match self
            .failed
            .into_inner()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
        {
            Some(e) => Err(e.into()),
            None => Ok(()),
        }
    }
}

impl kalamu_core::UploadLog for RecordUploads<'_> {
    fn uploaded(&self, file: &str) -> Result<(), ProviderError> {
        let mut record = self
            .record
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if !record.uploaded.iter().any(|f| f == file) {
            record.uploaded.push(file.to_string());
        }
        record.updated_at = Timestamp::now();
        self.store.put_batch(&record).map_err(|e| {
            let words = e.to_string();
            *self
                .failed
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(e);
            ProviderError::Other(format!("the batch's record could not be written: {words}"))
        })?;
        if self.stop.is_stopped() {
            return Err(ProviderError::Interrupted);
        }
        Ok(())
    }
}
