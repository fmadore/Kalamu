//! A provider's batch service (economy mode): what only the providers that have one implement.

use async_trait::async_trait;

use super::{ApiKey, ProcessRequest, ProviderError};
use crate::{BatchContext, BatchLimits, BatchProgress, Task};

/// A provider's batch service: pieces sent together, answered later and at a lower price. A
/// provider that has one hands it over through [`super::Provider::batching`], so having the
/// service and implementing it are one thing; the engine asks once and never calls a batch
/// method on a provider without one.
#[async_trait]
pub trait Batching: Send + Sync {
    /// Whether `model` can take `task` through the provider's batch service (economy mode).
    fn batches(&self, task: Task, model: &str) -> bool;

    /// How much one batch may carry; the engine splits larger sets into several batches.
    fn batch_limits(&self) -> BatchLimits {
        BatchLimits::default()
    }

    /// Sends prepared pieces as one batch, each under its id, and returns the provider's batch
    /// id. Every request shares the task, model and prompt of one set-up.
    async fn submit_batch(
        &self,
        key: &ApiKey,
        requests: &[(String, ProcessRequest<'_>)],
    ) -> Result<String, ProviderError>;

    /// Uploads a batch's requests as a file first, where the provider takes them so (for a
    /// batch too large to send in one request, or one whose requests name files uploaded
    /// before them), and returns the requests file's id; `None`, the default, when the batch
    /// goes with [`Batching::submit_batch`]. Every file uploaded, the requests file and any it
    /// names, is told to `log` as soon as it exists and before the next is uploaded, so a
    /// batch refused or stopped, or a file whose deletion fails, still has it deleted later.
    /// The batch is then made with [`Batching::submit_uploaded_batch`].
    async fn upload_batch(
        &self,
        key: &ApiKey,
        requests: &[(String, ProcessRequest<'_>)],
        log: &dyn crate::UploadLog,
    ) -> Result<Option<String>, ProviderError> {
        let _ = (key, requests, log);
        Ok(None)
    }

    /// Makes a batch from the file [`Batching::upload_batch`] uploaded for these requests, and
    /// returns the provider's batch id. Never uploads again.
    async fn submit_uploaded_batch(
        &self,
        key: &ApiKey,
        file: &str,
        requests: &[(String, ProcessRequest<'_>)],
    ) -> Result<String, ProviderError> {
        let _ = (key, file, requests);
        Err(ProviderError::Unsupported(
            "batches made from a file".into(),
        ))
    }

    /// Where a batch stands; once it has ended, its answers, read as [`Provider::process`]
    /// reads one. `ids` are the items' ids in the order they were sent.
    async fn poll_batch(
        &self,
        key: &ApiKey,
        batch_id: &str,
        context: BatchContext<'_>,
        ids: &[String],
    ) -> Result<BatchProgress, ProviderError>;

    /// Asks the provider to stop a batch. Answers already written may still be billed.
    async fn cancel_batch(&self, key: &ApiKey, batch_id: &str) -> Result<(), ProviderError>;

    /// The files an ended batch left in the account's storage (the requests uploaded or kept,
    /// the answers, the errors), by the ids the provider gives for them, for
    /// [`Batching::delete_batch_file`]. Read from the batch itself, by its id: never a listing
    /// of the account's storage, so only what that batch made is named. Where the provider keeps
    /// the batch itself, with its requests and answers, until it is deleted (Claude's, and
    /// Gemini's beside its files), the batch is what is named, by its own id. `None` while the batch can still change (running,
    /// being cancelled), to ask again later; none for a batch the provider no longer knows.
    /// Providers whose batches leave nothing to delete keep the default, which names none.
    async fn batch_files(
        &self,
        key: &ApiKey,
        batch_id: &str,
    ) -> Result<Option<Vec<String>>, ProviderError> {
        let _ = (key, batch_id);
        Ok(Some(Vec::new()))
    }

    /// Deletes one file (or batch) named by [`Batching::batch_files`]. One already gone counts
    /// as deleted.
    async fn delete_batch_file(&self, key: &ApiKey, file_id: &str) -> Result<(), ProviderError> {
        let _ = (key, file_id);
        Err(ProviderError::Unsupported("deleting batch files".into()))
    }
}
