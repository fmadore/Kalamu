//! The steps a piece goes through before its warm server is asked, the same for every feature
//! that keeps one (the OCR models, the language models, the decision models, the multimodal
//! embeddings): off the runtime's workers, at its turn, on the device its record names. What is
//! sent and how the answer is read stay with each of them.

use std::sync::MutexGuard;

use kalamu_core::{ProviderError, StopSignal};

use crate::device::Placement;
use crate::host::LlamaHost;
use crate::models::ModelFile;

/// Runs `work` off the runtime's workers; `what` names the engine should it end by itself: `The
/// offline OCR model`.
pub(crate) async fn off_the_runtime<T: Send + 'static>(
    what: &'static str,
    work: impl FnOnce() -> Result<T, ProviderError> + Send + 'static,
) -> Result<T, ProviderError> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|e| ProviderError::Other(format!("{what} stopped unexpectedly: {e}")))?
}

/// Waits for the host's turn, and gives it with the stop the piece answers to from there: under
/// way, it is let finish by a pause and ended only by a stop at once. A pause that came during
/// the wait sends nothing.
pub(crate) fn take_turn<'a>(
    host: &'a LlamaHost,
    stop: &StopSignal,
) -> Result<(MutexGuard<'a, ()>, StopSignal), ProviderError> {
    let turn = host.turn();
    if stop.is_stopped() {
        return Err(ProviderError::Interrupted);
    }
    Ok((turn, stop.in_flight()))
}

/// Refuses, to be sent again, a piece whose device changed while it waited (one before it failed
/// on the graphics processor, or Settings changed): its record named the other. `moved` says so.
pub(crate) fn same_device(
    planned: &Placement,
    now: &Placement,
    moved: &str,
) -> Result<(), ProviderError> {
    if planned == now {
        Ok(())
    } else {
        Err(ProviderError::Transient(moved.into()))
    }
}

/// The version recorded with a result: the model's file and the engine that ran it.
pub(crate) fn version_of(model: &ModelFile, engine: &str) -> String {
    format!(
        "{} llama.cpp {engine}",
        model.file.trim_end_matches(".gguf")
    )
}
