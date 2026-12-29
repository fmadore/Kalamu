//! What a source's results under one set-up are made from, read once from the store: only this
//! source's rows, so a job of thousands of sources writes each one's files without reading the
//! others', and never an answer.

use std::collections::BTreeMap;

use kalamu_core::fingerprint::sha256_hex;
use kalamu_core::{
    CorrectionIndex, JobId, JobStore, PieceState, PieceStatus, SetupId, SourceId, SpeakerIndex,
    StoreError,
};

/// Raised whenever [`Rows::made_from`] covers something else, so that no fingerprint made before
/// is taken for one made after.
const VERSION: u32 = 1;

pub(crate) struct Rows {
    pub(crate) setup: SetupId,
    pub(crate) source: SourceId,
    /// The source's pieces under the set-up, in their order.
    pub(crate) states: Vec<PieceState>,
    /// The researcher's corrections of them.
    pub(crate) corrections: CorrectionIndex,
    /// The names and roles the researcher gave this recording's speakers.
    pub(crate) speakers: SpeakerIndex,
}

impl Rows {
    pub(crate) fn of(
        store: &dyn JobStore,
        job: JobId,
        setup: SetupId,
        source: SourceId,
    ) -> Result<Self, StoreError> {
        Ok(Self {
            setup,
            source,
            states: store.source_pieces(job, setup, source)?,
            corrections: CorrectionIndex::new(store.source_corrections(job, setup, source)?),
            speakers: SpeakerIndex::new(store.source_speaker_names(job, setup, source)?),
        })
    }

    /// The names given to the speakers, applied to every part.
    pub(crate) fn names(&self) -> &BTreeMap<String, String> {
        self.speakers.of(self.setup, self.source)
    }

    /// A fingerprint of everything the document's text is made from: the same rows give the same
    /// text, whatever the job, since the answer kept under a key never changes. What changes the
    /// document but not its text is left out: a piece marked as reviewed, a reference checked, a
    /// speaker's role, a region drawn on a page.
    pub(crate) fn made_from(&self) -> Result<String, StoreError> {
        let pieces: Vec<_> = self
            .states
            .iter()
            .map(|state| {
                let correction = self.corrections.of(state).filter(|c| c.changes());
                (
                    &state.piece,
                    // A piece that failed keeps its place between two others; one still to be
                    // read has none.
                    state.status.is_finished(),
                    state.status == PieceStatus::Failed,
                    &state.cache_key,
                    correction.and_then(|c| c.text.as_ref()),
                    correction.and_then(|c| c.fields.as_ref()),
                )
            })
            .collect();
        let made_from = serde_json::to_vec(&(VERSION, pieces, self.names()))
            .map_err(|e| StoreError::Corrupt(e.to_string()))?;
        Ok(sha256_hex(&made_from))
    }
}
