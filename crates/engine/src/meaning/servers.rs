//! What changes under the search by meaning while the app runs: the models the catalogue lists
//! and the embedders of the researcher's servers, handed in again whenever the catalogue or the
//! servers change, as the engine's providers are (`Engine::set_providers`); the consent given
//! to a server withdrawn when its address changes; and a model of a server pulled again under
//! its name, told apart by the version its server gives, so that its vectors never mix with
//! the old ones (#373).

use std::sync::{Arc, RwLock, RwLockReadGuard};

use kalamu_core::{
    Embedder, EmbeddingModel, EmbeddingSpace, ProjectId, ProviderId, SpaceChoice, Timestamp,
};

use super::run::Ready;
use super::{Meaning, MeaningError};
use crate::control::lock;

pub(super) fn read<T>(lock: &RwLock<T>) -> RwLockReadGuard<'_, T> {
    lock.read().unwrap_or_else(|p| p.into_inner())
}

impl Meaning {
    /// Replaces the models offered: the catalogue's, the researcher's servers' merged in. The
    /// shell hands them in wherever it hands the engine a catalogue. A project whose model is
    /// no longer listed keeps its vectors, its map and its neighbours, and is asked to choose
    /// another before preparing or searching, as for a cloud model retired.
    pub fn set_models(&self, models: Vec<EmbeddingModel>) {
        *self.models.write().unwrap_or_else(|p| p.into_inner()) = models;
    }

    /// Replaces the embedders of the researcher's servers, one per server, beside those that
    /// never change. A preparation running keeps the embedder it started with until it ends,
    /// as a job's call in flight keeps its provider; the shell refuses a change of address or
    /// a model unticked under it ([`Meaning::models_in_use`]).
    pub fn set_server_embedders(&self, embedders: Vec<Arc<dyn Embedder>>) {
        *self
            .server_embedders
            .write()
            .unwrap_or_else(|p| p.into_inner()) = embedders;
    }

    /// Every embedder: the fixed ones, then the servers'.
    pub(super) fn all_embedders(&self) -> Vec<Arc<dyn Embedder>> {
        let mut all = self.embedders.clone();
        all.extend(read(&self.server_embedders).iter().cloned());
        all
    }

    /// The models of `provider` a preparation is embedding with now, by their id.
    pub fn models_in_use(&self, provider: &ProviderId) -> Vec<String> {
        let mut models: Vec<String> = lock(&self.running)
            .values()
            .filter(|r| &r.provider == provider)
            .map(|r| r.model.clone())
            .collect();
        models.sort();
        models.dedup();
        models
    }

    /// Withdraws every project's consent to send its text to `provider`: a server whose address
    /// changed, or that was removed. Asked again before anything more is sent.
    pub fn forget_consent(&self, provider: &ProviderId) -> Result<u32, MeaningError> {
        Ok(self.log.withdraw_consent(provider)?)
    }

    /// The space `found` is chosen in: the one the project's last preparation with it used,
    /// with the version it had then, so choosing a server's model again shows what was
    /// prepared; else the model's own.
    pub(super) fn space_to_choose(
        &self,
        project: ProjectId,
        found: &EmbeddingModel,
    ) -> Result<Option<EmbeddingSpace>, MeaningError> {
        let Some(plain) = EmbeddingSpace::of(found) else {
            return Ok(None);
        };
        let earlier = self
            .log
            .embedding_runs(project)?
            .into_iter()
            .map(|r| r.space)
            .find(|s| s.is_model(found) && s.dimensions == plain.dimensions);
        Ok(Some(earlier.unwrap_or(plain)))
    }

    /// The project's space as the model's provider gives the model now: asked of the embedder
    /// ([`Embedder::version`]) before a preparation and a question. Where it is another than
    /// the project's (a model pulled again on its server), the project moves to it: its old
    /// vectors stay apart, in their own space, and the text is prepared again in the new one.
    /// The consent given stands, being given to the server, which is the same.
    pub(super) async fn space_now(&self, ready: &Ready) -> Result<SpaceChoice, MeaningError> {
        let version = ready
            .embedder
            .version(ready.key.as_ref(), &ready.model.id)
            .await
            .map_err(MeaningError::Provider)?;
        let current = &ready.choice;
        let Some(mut space) = EmbeddingSpace::versioned(&ready.model, version.as_deref()) else {
            return Err(MeaningError::UnknownModel(ready.model.name.clone()));
        };
        space.dimensions = current.space.dimensions;
        if space == current.space {
            return Ok(current.clone());
        }
        let now = Timestamp::now();
        let moved = self.log.choose_space(ready.project, &space, now)?;
        if current.consented_at.is_some() && moved.consented_at.is_none() {
            self.log.consent(ready.project, &space, now)?;
            return self.current(ready.project);
        }
        // Consent given for now moves with it, unrecorded as it was given.
        if self.consented(current) && !self.consented(&moved) {
            self.agree_for_now(ready.project, space);
        }
        Ok(moved)
    }
}

#[cfg(test)]
#[path = "servers_tests.rs"]
mod tests;
