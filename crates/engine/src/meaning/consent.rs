//! The researcher's consent to send a project's text, and then its questions, to the provider
//! of its model: recorded in the job database with the project's choice ([`Meaning::consent`]),
//! or given for a while and never recorded ([`Meaning::consent_for_now`]), as
//! `Engine::consent_for_now` gives it for files. Both are withdrawn together when a server's
//! address changes or it is removed ([`Meaning::forget_consent`]).

use std::collections::HashMap;
use std::sync::{Arc, Weak};

use kalamu_core::{EmbeddingSpace, ProjectId, ProviderId, SpaceChoice, Timestamp};

use super::{Meaning, MeaningError};
use crate::control::lock;

/// What is agreed to for now, by who holds it: consent given twice is withdrawn only when
/// neither is held any more.
#[derive(Default)]
pub(super) struct ForNow {
    given: u64,
    held: HashMap<u64, Agreed>,
}

/// What one holder agreed to.
struct Agreed {
    project: ProjectId,
    /// The project's model as it was when agreed to, and each version of it the project moved
    /// to while this was held ([`Meaning::space_now`]).
    spaces: Vec<EmbeddingSpace>,
}

impl ForNow {
    fn give(&mut self, project: ProjectId, space: EmbeddingSpace) -> u64 {
        self.given += 1;
        let agreed = Agreed {
            project,
            spaces: vec![space],
        };
        self.held.insert(self.given, agreed);
        self.given
    }

    fn covers(&self, project: ProjectId, space: &EmbeddingSpace) -> bool {
        self.held
            .values()
            .any(|a| a.project == project && a.spaces.contains(space))
    }

    /// What was agreed to for `project` in `from` holds in `to` too, for whoever holds it.
    pub(super) fn moved(&mut self, project: ProjectId, from: &EmbeddingSpace, to: &EmbeddingSpace) {
        for agreed in self.held.values_mut() {
            if agreed.project == project && agreed.spaces.contains(from) {
                agreed.spaces.push(to.clone());
            }
        }
    }

    fn forget(&mut self, provider: &ProviderId) {
        for agreed in self.held.values_mut() {
            agreed.spaces.retain(|space| &space.provider != provider);
        }
    }
}

/// Consent to send a project's text and questions, given for as long as this is held
/// ([`Meaning::consent_for_now`]); withdrawn when it is dropped. A preparation already started
/// goes on, as it does when recorded consent is withdrawn.
#[must_use = "the consent lasts only while this is held"]
pub struct MeaningAgreedForNow {
    meaning: Weak<Meaning>,
    id: u64,
}

impl Drop for MeaningAgreedForNow {
    fn drop(&mut self) {
        if let Some(meaning) = self.meaning.upgrade() {
            lock(&meaning.agreed_for_now).held.remove(&self.id);
        }
    }
}

impl Meaning {
    /// Records the researcher's consent to send the project's text, and then its questions, to
    /// the provider of its model.
    pub fn consent(&self, project: ProjectId) -> Result<(), MeaningError> {
        let choice = self.current(project)?;
        Ok(self.log.consent(project, &choice.space, Timestamp::now())?)
    }

    /// Consent to send the project's text, and then its questions, to the provider of its
    /// model, given for as long as the answer is held and never recorded: the command line's
    /// `--allow-send`, which agrees for one run. The checks that read the recorded consent
    /// read this beside it; the project's choice keeps saying no consent was recorded.
    pub fn consent_for_now(
        self: &Arc<Self>,
        project: ProjectId,
    ) -> Result<MeaningAgreedForNow, MeaningError> {
        let choice = self.current(project)?;
        Ok(MeaningAgreedForNow {
            id: lock(&self.agreed_for_now).give(project, choice.space),
            meaning: Arc::downgrade(self),
        })
    }

    /// Whether the researcher agreed to send to `choice`'s model: recorded, or for now.
    pub(super) fn consented(&self, choice: &SpaceChoice) -> bool {
        choice.consented_at.is_some()
            || lock(&self.agreed_for_now).covers(choice.project_id, &choice.space)
    }

    /// Withdraws every project's consent to send its text to `provider`, recorded or given for
    /// now: a server whose address changed, or that was removed. Asked again before anything
    /// more is sent.
    pub fn forget_consent(&self, provider: &ProviderId) -> Result<u32, MeaningError> {
        lock(&self.agreed_for_now).forget(provider);
        Ok(self.log.withdraw_consent(provider)?)
    }
}
