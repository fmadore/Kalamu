//! The researcher's consent to send their files to a provider, asked here, where work is
//! created and started, whatever path asked for it: as a project kept on this computer is
//! guarded ([`crate::kept`]), so a new command of either shell cannot leave the check out.
//!
//! Whether a provider needs consent is asked of it ([`Provider::reach`]): an engine inside
//! Kalamu and a server of the researcher's own at an address on this computer send nothing out
//! and are never asked about; a company's service and a server elsewhere on the network are.
//! What the researcher agreed to is the shell's to keep and is read as it stands when asked
//! ([`kalamu_core::Consents`]): consent withdrawn (a server's address changed) refuses the next
//! request. An engine not handed its shell's consents treats nothing as agreed.
//!
//! Beside what the shell recorded, consent can be given for a while and never recorded
//! ([`Engine::consent_for_now`]): the command line's `--allow-send`, which agrees for one run,
//! as [`crate::Meaning::consent_for_now`] does for the search by meaning.
//!
//! A job asks as it starts, about the providers it expects to send to. A set-up whose answers
//! all seem kept already is not among them; should one of its pieces have to be read again after
//! all, its provider is asked about before that piece is sent ([`Engine::agreed_to_send`]).

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock, Weak};

use kalamu_core::{Consents, JobHold, JobId, Provider, ProviderId, Reach, RunId, StopSignal};

use crate::control::lock;
use crate::{Engine, EngineError};

/// What the researcher agreed to send their files to.
#[derive(Default)]
pub(crate) struct Given {
    /// What the shell keeps and records; nothing is agreed until the shell gives it.
    recorded: OnceLock<Arc<dyn Consents>>,
    /// Given for now and never recorded, by provider, counted by who holds it
    /// ([`Engine::consent_for_now`]).
    for_now: Mutex<HashMap<ProviderId, u32>>,
}

/// Consent given for as long as this is held ([`Engine::consent_for_now`]); withdrawn when it
/// is dropped. Work already started goes on, as it does when recorded consent is withdrawn.
#[must_use = "the consent lasts only while this is held"]
pub struct AgreedForNow {
    engine: Weak<Engine>,
    providers: Vec<ProviderId>,
}

impl Drop for AgreedForNow {
    fn drop(&mut self) {
        let Some(engine) = self.engine.upgrade() else {
            return;
        };
        let mut agreed = lock(&engine.consent.for_now);
        for provider in &self.providers {
            if let Some(count) = agreed.get_mut(provider) {
                *count = count.saturating_sub(1);
                if *count == 0 {
                    agreed.remove(provider);
                }
            }
        }
    }
}

impl Engine {
    /// What the researcher agreed to send their files to, read from the shell's settings as
    /// they stand. Set once, at startup; a second call changes nothing. Until it is set, no
    /// provider off this computer is agreed to, and work for one is refused.
    pub fn set_consents(&self, consents: Arc<dyn Consents>) {
        let _ = self.consent.recorded.set(consents);
    }

    /// Consent to send files to `providers`, given for as long as the answer is held and never
    /// recorded: the command line's `--allow-send`, or the researcher's yes at a terminal,
    /// which agree for one run. The checks that read the recorded consent read this beside it;
    /// [`Engine::unconsented`], which a shell asks before it asks the researcher, does not.
    pub fn consent_for_now(&self, providers: &[ProviderId]) -> AgreedForNow {
        let mut once: Vec<ProviderId> = Vec::new();
        for provider in providers {
            if !once.contains(provider) {
                once.push(provider.clone());
            }
        }
        let mut agreed = lock(&self.consent.for_now);
        for provider in &once {
            *agreed.entry(provider.clone()).or_insert(0) += 1;
        }
        AgreedForNow {
            engine: self.me.clone(),
            providers: once,
        }
    }

    /// Whether the shell recorded the researcher's consent to send to `provider`.
    fn recorded(&self, provider: &ProviderId) -> bool {
        self.consent
            .recorded
            .get()
            .is_some_and(|c| c.agreed(provider))
    }

    /// The providers among `providers` that send files off this computer and that the
    /// researcher has not agreed, in the shell's settings, to send their files to, each once,
    /// in order: a company's service, or a server of the researcher's own on the network. An
    /// engine inside Kalamu, or a server at an address on this computer, sends nothing out. A
    /// provider the engine does not know (a server since removed) is not listed: it can be sent
    /// nothing, and the work that names it is refused ([`Engine::check_consent`]). What a
    /// shell asks before it asks the researcher; consent given for now does not count here.
    pub fn unconsented(&self, providers: impl IntoIterator<Item = ProviderId>) -> Vec<ProviderId> {
        let mut out: Vec<ProviderId> = Vec::new();
        for provider in providers {
            let leaves = self
                .provider(&provider)
                .is_ok_and(|p| p.reach() != Reach::ThisComputer);
            if leaves && !self.recorded(&provider) && !out.contains(&provider) {
                out.push(provider);
            }
        }
        out
    }

    /// The refusal for want of consent to `id`, recorded or given for now; none for a provider
    /// that sends nothing out, and none for one the engine does not know, which is sent nothing.
    fn unagreed(&self, id: &ProviderId) -> Option<EngineError> {
        let provider: Arc<dyn Provider> = self.provider(id).ok()?;
        if provider.reach() == Reach::ThisComputer
            || self.recorded(id)
            || lock(&self.consent.for_now).contains_key(id)
        {
            return None;
        }
        let name = self
            .current_catalog()
            .provider(id)
            .map_or_else(|| id.to_string(), |p| p.name.clone());
        Some(EngineError::Consent {
            provider: id.clone(),
            name,
        })
    }

    /// Refuses work that would send files to one of `providers` without the researcher's
    /// consent, recorded or given for now, or that names a provider the engine does not know
    /// (a server since removed). Asked by every path that makes or starts work; a shell may
    /// ask it earlier, to answer before an estimate or a question.
    pub fn check_consent(&self, providers: &[ProviderId]) -> Result<(), EngineError> {
        for id in providers {
            self.provider(id)?;
        }
        self.check_consent_of_known(providers)
    }

    /// [`Engine::check_consent`] for work whose own checks say which part names a provider
    /// the engine does not know (a workflow's step): one not known is passed over here.
    pub(crate) fn check_consent_of_known(
        &self,
        providers: &[ProviderId],
    ) -> Result<(), EngineError> {
        match providers.iter().find_map(|id| self.unagreed(id)) {
            Some(refusal) => Err(refusal),
            None => Ok(()),
        }
    }

    /// Refuses starting, resuming or retrying the job `id` without consent for every provider
    /// it, or a workflow step it may start, still sends to ([`Engine::providers_ahead`]): a
    /// server's consent is withdrawn when its address changes, and a job made by an older
    /// version or brought in a project file was never asked.
    pub fn check_consent_job(&self, id: JobId) -> Result<(), EngineError> {
        self.check_consent(&self.providers_ahead(id)?)
    }

    /// Whether the run of the job `id` whose signal is `stop` may send to `provider` now. One
    /// asked about when the run started is not asked about again: work already started goes on.
    /// Another is one the job seemed to need nothing more from, until a piece's answer turned
    /// out to be another model's (a server's, pulled again under its name) or gone: it is asked
    /// about as at the start, and refused, the job pauses. What is not that run's (a passage
    /// asked from the review) has asked by itself.
    pub(crate) fn agreed_to_send(
        &self,
        id: JobId,
        provider: &ProviderId,
        stop: &StopSignal,
    ) -> Result<bool, EngineError> {
        let Some(control) = self.running_control(id) else {
            return Ok(true);
        };
        {
            let run = lock(&control);
            if !run.stop.same(stop) || run.asked_about.contains(provider) {
                return Ok(true);
            }
        }
        let one = std::slice::from_ref(provider);
        match self
            .check_kept_sends(id, one)
            .and_then(|()| self.check_consent(one))
        {
            Ok(()) => {
                lock(&control).asked_about.push(provider.clone());
                Ok(true)
            }
            Err(EngineError::Consent { provider, .. }) => {
                self.hold_job(id, JobHold::NoConsent { provider }, stop);
                Ok(false)
            }
            Err(e @ EngineError::KeptHere { .. }) => {
                tracing::warn!(job = %id, error = %e, "job paused");
                // Paused again, it would stop its calls in flight.
                if !stop.is_stopped() {
                    self.pause(id);
                }
                Ok(false)
            }
            Err(e) => Err(e),
        }
    }

    /// Refuses going on with the workflow run `id` (a step approved) without consent for every
    /// provider the steps it may start send to.
    pub fn check_consent_run(&self, id: RunId) -> Result<(), EngineError> {
        self.check_consent(&self.run_providers_ahead(id)?)
    }
}

/// The consents a test hands its engine: everything agreed to, until a test says otherwise.
#[cfg(test)]
pub(crate) mod testing {
    use std::sync::{Arc, Mutex};

    use kalamu_core::{Consents, ProviderId};

    use crate::Engine;
    use crate::control::lock;

    /// `None`: every provider agreed to; otherwise those listed alone.
    #[derive(Default)]
    pub(crate) struct Told(Mutex<Option<Vec<ProviderId>>>);

    impl Told {
        /// Hands `engine` consents that agree to everything, and gives them back to change.
        pub(crate) fn everything(engine: &Engine) -> Arc<Self> {
            let told = Arc::new(Self::default());
            engine.set_consents(told.clone());
            told
        }

        /// From now on, the researcher has agreed to `providers` alone.
        pub(crate) fn only(&self, providers: &[&str]) {
            *lock(&self.0) = Some(providers.iter().map(|p| ProviderId::new(*p)).collect());
        }

        /// From now on, every provider is agreed to.
        pub(crate) fn all(&self) {
            *lock(&self.0) = None;
        }
    }

    impl Consents for Told {
        fn agreed(&self, provider: &ProviderId) -> bool {
            lock(&self.0)
                .as_ref()
                .is_none_or(|agreed| agreed.contains(provider))
        }
    }
}
