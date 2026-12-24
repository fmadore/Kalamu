//! Cleaning up: what an ended batch left in the provider's storage (the requests it uploaded,
//! the answers, the errors) deleted once nothing more can be read from it.
//!
//! The batch's record is marked as due for cleaning in the same write that marks it collected
//! or given up on, after its answers are stored: a crash before that write collects the batch
//! again, a crash after it finishes the deleting at the next collection or launch. The files
//! are named by the provider from the batch itself and recorded before any is deleted, so only
//! what Kalamu's own batches made is ever deleted, and never a file of a batch still waiting.
//! A file uploaded before its batch was made ([`BatchRecord::uploaded`]) was recorded then, so it
//! is deleted with the rest, or alone when the batch was never made.
//! A failed round is logged and tried again later, [`BatchCleanup::MAX_FAILURES`] times, after
//! which the record says the files were left; no failure here touches a job or its results.
//!
//! A job may be deleted while a batch of it is on its way to the provider, or just taken by it.
//! Nobody will read that batch: its record, kept apart from its job, has it stopped at the
//! provider first, so that it is not billed, then cleaned up like any other
//! ([`Engine::let_go`]).

use kalamu_core::{
    BATCH_WINDOW_MS, BatchCleanup, BatchPhase, BatchRecord, JobId, ProviderError, Timestamp,
};

use crate::control::lock;
use crate::{Engine, EngineError};

/// Where a batch's record is kept: with its job, or apart once the job was deleted.
#[derive(Clone, Copy)]
enum Kept {
    WithJob,
    Leftover,
}

impl Engine {
    /// Marks an ended batch as due for cleaning, unless it never reached the provider (no id,
    /// and no file uploaded for it) or was already marked.
    pub(super) fn due_for_cleanup(batch: &mut BatchRecord) {
        if (batch.remote_id.is_some() || !batch.uploaded.is_empty()) && batch.cleanup.is_none() {
            batch.cleanup = Some(BatchCleanup::default());
        }
    }

    /// Deletes what the batch left at the provider, as far as it can now, and records how far
    /// it got. Never fails for the provider's sake: only a store that cannot be written is an
    /// error.
    pub(super) async fn clean_up(&self, batch: &mut BatchRecord) -> Result<(), EngineError> {
        self.clean_up_kept(batch, Kept::WithJob).await
    }

    async fn clean_up_kept(&self, batch: &mut BatchRecord, kept: Kept) -> Result<(), EngineError> {
        if !batch.cleanup_pending() {
            return Ok(());
        }
        // What the logs call the batch: the provider's id, or Kalamu's for one never made.
        let remote = batch.remote_id.clone().unwrap_or_else(|| batch.id.clone());
        let (Ok(provider), Some(key)) = (
            self.provider(&batch.provider),
            self.keys.key(&batch.provider),
        ) else {
            // No key or no such provider in this version: nothing can be asked, and nothing
            // counts as a failure; the next launch tries again.
            tracing::info!(batch = %remote, "batch files not deleted: no key for its provider");
            return Ok(());
        };
        let Some(mut cleanup) = batch.cleanup.clone() else {
            return Ok(());
        };
        let mut failed = None;
        if cleanup.files.is_none() {
            // A batch never made names nothing: only the files uploaded for it are left.
            let named = match &batch.remote_id {
                Some(remote) => match provider.batching() {
                    Some(service) => service.batch_files(&key, remote).await,
                    // No batch service left nothing behind.
                    None => Ok(Some(Vec::new())),
                },
                None => Ok(Some(Vec::new())),
            };
            match named {
                Ok(Some(named)) => {
                    // The files uploaded for the batch, recorded when they were, then those the
                    // batch names; each once.
                    let mut files = batch.uploaded.clone();
                    for file in named {
                        if !files.contains(&file) {
                            files.push(file);
                        }
                    }
                    // Recorded before any is deleted, so a crash in between still knows them.
                    cleanup.files = Some(files);
                    batch.cleanup = Some(cleanup.clone());
                    self.keep(batch, kept)?;
                }
                // Still settling (being cancelled): asked again later, not a failure.
                Ok(None) => return Ok(()),
                Err(err) => failed = Some(err),
            }
        }
        if let Some(files) = cleanup.files.as_mut() {
            let mut left = Vec::with_capacity(files.len());
            for file in files.drain(..) {
                let deleted = match provider.batching() {
                    Some(service) => service.delete_batch_file(&key, &file).await,
                    None => Err(ProviderError::Unsupported("deleting batch files".into())),
                };
                match deleted {
                    Ok(()) => {}
                    Err(err) => {
                        tracing::warn!(batch = %remote, file = %file, error = %err,
                            "batch file not deleted");
                        failed.get_or_insert(err);
                        left.push(file);
                    }
                }
            }
            *files = left;
        }
        if let Some(err) = failed {
            cleanup.failures += 1;
            if cleanup.failures >= BatchCleanup::MAX_FAILURES {
                cleanup.given_up = true;
                tracing::warn!(batch = %remote, error = %err, files = ?cleanup.files,
                    "batch files left at the provider after repeated failures");
            } else {
                tracing::info!(batch = %remote, error = %err, "batch files to delete later");
            }
        }
        batch.cleanup = Some(cleanup);
        self.keep(batch, kept)
    }

    fn keep(&self, batch: &BatchRecord, kept: Kept) -> Result<(), EngineError> {
        match kept {
            Kept::WithJob => self.store.put_batch(batch)?,
            Kept::Leftover => self.store.put_batch_leftover(batch)?,
        }
        Ok(())
    }

    /// Cleans up the ended batches of one job whose files are still to delete.
    pub(super) async fn clean_up_job(&self, job_id: JobId) -> Result<(), EngineError> {
        for mut batch in self.store.batches(job_id)? {
            if batch.cleanup_pending() {
                self.clean_up(&mut batch).await?;
            }
        }
        Ok(())
    }

    /// Finishes deleting what ended batches left at their providers: those of every job not
    /// running now (a running job cleans up its own as it collects), and those of deleted jobs.
    /// Run at launch, so a crash between collecting a batch and deleting its files, or files
    /// that could not be deleted then, are dealt with.
    pub async fn clean_up_batches(&self) -> Result<(), EngineError> {
        for job in self.store.job_heads()? {
            if lock(&self.runs.running).contains_key(&job.id) {
                continue;
            }
            self.clean_up_job(job.id).await?;
        }
        for batch in self.store.batch_leftovers()? {
            self.end_leftover(batch).await?;
        }
        Ok(())
    }

    /// Records `batch` with its job as it now stands. When it cannot be, its job deleted
    /// meanwhile or the disk full, nothing else would know what the provider holds of it: it is
    /// let go at once, and the store's error returned.
    pub(super) async fn record_batch(&self, batch: &BatchRecord) -> Result<(), EngineError> {
        if let Err(e) = self.store.put_batch(batch) {
            self.let_go(batch.clone()).await;
            return Err(e.into());
        }
        Ok(())
    }

    /// A batch whose record could not be written with its job: stopped at the provider, and what
    /// it uploaded deleted. Kept apart meanwhile, where it can be, so that a provider that does
    /// not answer now is asked again at the next launch.
    pub(super) async fn let_go(&self, batch: BatchRecord) {
        let id = batch.id.clone();
        if let Err(e) = self.store.put_batch_leftover(&batch) {
            tracing::warn!(batch = %id, error = %e, "batch of a job no longer there not kept");
        }
        if let Err(e) = self.end_leftover(batch).await {
            tracing::warn!(batch = %id, error = %e, "batch of a job no longer there not ended");
        }
    }

    /// Ends the batches of jobs just deleted that their provider still had: made between the
    /// moment the job's batches were stopped and the moment it was deleted, or never made though
    /// their files were uploaded.
    pub(crate) async fn end_leftovers_of(&self, jobs: &[JobId]) -> Result<(), EngineError> {
        for batch in self.store.batch_leftovers()? {
            if !batch.has_ended() && jobs.contains(&batch.job_id) {
                self.end_leftover(batch).await?;
            }
        }
        Ok(())
    }

    /// Stops a batch kept apart from its deleted job, when the provider may still be answering
    /// it, then deletes what it left. One the provider cannot be asked about now keeps its record
    /// as it is and is asked about at the next launch, until its window is over: it has ended by
    /// then.
    async fn end_leftover(&self, mut batch: BatchRecord) -> Result<(), EngineError> {
        if !batch.has_ended() {
            let over = Timestamp::now().0 > batch.submitted_at.0 + BATCH_WINDOW_MS;
            let asked_later = match self.stop_at_provider(&batch).await {
                // A key or an account refused says nothing of the batch, no more than silence.
                Ok(refused) => {
                    refused.is_some_and(|err| err.is_retryable() || err.is_fatal_for_job())
                }
                Err(e) => {
                    tracing::warn!(batch = %batch.id, error = %e, "batch not cancelled");
                    true
                }
            };
            if asked_later && !over {
                return Ok(());
            }
            batch.phase = BatchPhase::Abandoned;
            batch.updated_at = Timestamp::now();
            Self::due_for_cleanup(&mut batch);
            self.store.put_batch_leftover(&batch)?;
        }
        self.clean_up_kept(&mut batch, Kept::Leftover).await
    }
}
