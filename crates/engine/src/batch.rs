//! Economy mode: a set-up's pieces gathered into batches for the provider's batch service, then
//! waited for and collected.
//!
//! A batch is recorded before it is sent and its pieces marked as submitted, so that closing the
//! app at any point loses nothing: a batch the provider accepted is collected when the job
//! resumes, and one never confirmed as sent (still `Sending`) puts its pieces back in the queue.
//! The one gap is a crash between the provider accepting a batch and its id being written,
//! which would send those pieces again; the window is one HTTP response.
//!
//! Once a batch's answers are stored, or it is given up on, what it left in the provider's
//! storage is deleted ([`cleanup`]).

mod cleanup;
mod collect;
mod send;

use kalamu_core::{
    ApiKey, BATCH_WINDOW_MS, BatchRecord, Batching, PieceState, PreparedInput, ProgressEvent,
    Provider, ProviderError, ProviderId, Setup, Timestamp,
};

use crate::in_flight::Reservation;
use crate::{Engine, EngineError};

/// Pieces prepared for one set-up and not yet sent.
#[derive(Default)]
pub(crate) struct Gathered {
    pub(super) pieces: Vec<GatheredPiece>,
    pub(super) bytes: usize,
    /// What each piece is estimated to cost, counted against the ceilings from now until the
    /// batch is back.
    pub(super) reserved: Vec<Reservation>,
}

/// A piece prepared for a batch.
pub(crate) struct GatheredPiece {
    pub(super) state: PieceState,
    pub(super) input: PreparedInput,
    /// The set-up's request, with what this piece's own adds.
    pub(super) request: String,
    /// What this piece's request carries that its record keeps: its glossary's terms.
    pub(super) settings: Vec<kalamu_core::RequestSetting>,
}

/// What a piece for a batch turned out to need.
pub(crate) enum ToGather {
    /// To be sent, under the key its state now holds.
    Send(Box<PieceState>),
    /// Nothing: its answer was in the cache, or its model is no longer served.
    Settled(BatchOutcome),
}

/// How batches ended for a job, for its final status.
#[derive(Default)]
pub(crate) struct BatchOutcome {
    pub failed: bool,
    /// Batches still with the provider: the job was paused while waiting.
    pub waiting: bool,
    /// The key or the account stopped working.
    pub fatal: Option<String>,
}

impl BatchOutcome {
    pub(crate) fn merge(&mut self, other: BatchOutcome) {
        self.failed |= other.failed;
        self.waiting |= other.waiting;
        if self.fatal.is_none() {
            self.fatal = other.fatal;
        }
    }
}

impl Engine {
    pub(crate) fn api_key(&self, setup: &Setup) -> Result<ApiKey, EngineError> {
        self.key_for(&setup.provider)
    }

    /// The key a call to `provider` carries: the saved one, or an empty key for a provider that
    /// needs none (a server of the researcher's own, an engine on this computer), which a
    /// missing key never stops.
    pub(crate) fn key_for(&self, provider: &ProviderId) -> Result<ApiKey, EngineError> {
        if !self.provider(provider)?.needs_key() {
            return Ok(ApiKey::new(""));
        }
        self.keys
            .key(provider)
            .ok_or_else(|| EngineError::MissingKey(provider.to_string()))
    }
}

/// `rest_waits`: pieces of the job are sent only once its batches are back.
pub(super) fn waiting(batch: &BatchRecord, finished: u32, rest_waits: bool) -> ProgressEvent {
    ProgressEvent::BatchWaiting {
        job_id: batch.job_id,
        setup_id: batch.setup_id,
        pieces: batch.items.len() as u32,
        finished,
        submitted_at: batch.submitted_at,
        due_by: Timestamp(batch.submitted_at.0 + BATCH_WINDOW_MS),
        rest_waits,
    }
}

/// A provider's batch service, asked once for a call; a provider without one refuses the call,
/// in the words such a provider has always answered with.
fn service(provider: &dyn Provider) -> Result<&dyn Batching, ProviderError> {
    provider
        .batching()
        .ok_or_else(|| ProviderError::Unsupported("batches".into()))
}
