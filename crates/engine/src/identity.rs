//! The exact model behind each of a job's set-ups (#372, [`kalamu_core::identity`]): asked of
//! its provider once as the job starts and at each resume, kept while the run lasts, and
//! recorded with every result read in that run, with the server as it stood
//! ([`kalamu_core::ReadOn`]). Its digest is what the cache serves by ([`crate::served`]). A call
//! outside a job asks it as it is made ([`crate::single`]). A provider that says nothing (every
//! company's service, the engines inside Kalamu whose files have one version) leaves the results
//! as they were.

use std::collections::HashMap;

use kalamu_core::{Job, JobId, ModelIdentity, ProviderId, ReadOn};

use crate::Engine;
use crate::control::lock;

/// What each running job's providers said of their models, by job, then provider and model.
pub(crate) type Identities = HashMap<JobId, HashMap<(ProviderId, String), ModelIdentity>>;

impl Engine {
    /// Asks each provider of `job`'s steps once what it serves under the step's model, and
    /// keeps the answers for this run. A provider that cannot be asked (no key, gone) says
    /// nothing: the run's first piece reports that as it always did.
    pub(crate) async fn ask_identities(&self, job: &Job) {
        let mut said = HashMap::new();
        for step in job.steps() {
            let wanted = (step.provider.clone(), step.model.to_string());
            if said.contains_key(&wanted) {
                continue;
            }
            if let Some(identity) = self.identity_now(step.provider, step.model).await {
                said.insert(wanted, identity);
            }
        }
        lock(&self.runs.identities).insert(job.id, said);
    }

    /// What `provider` says now of the model it serves as `model`; nothing where it says nothing
    /// or cannot be asked.
    pub(crate) async fn identity_now(
        &self,
        provider: &ProviderId,
        model: &str,
    ) -> Option<ModelIdentity> {
        let (found, key) = (self.provider(provider).ok()?, self.key_for(provider).ok()?);
        found.identity(&key, model).await
    }

    /// What `provider` said of `model` at the start of `job`'s run, if anything.
    pub(crate) fn identity_of(
        &self,
        job: JobId,
        provider: &ProviderId,
        model: &str,
    ) -> Option<ModelIdentity> {
        lock(&self.runs.identities)
            .get(&job)?
            .get(&(provider.clone(), model.to_string()))
            .cloned()
    }

    /// The digest `provider` gave for `model` at the start of `job`'s run.
    pub(crate) fn digest_of(
        &self,
        job: JobId,
        provider: &ProviderId,
        model: &str,
    ) -> Option<String> {
        self.identity_of(job, provider, model)?.digest
    }

    /// Where a result of `job` read by `model` of `provider` now is read: the server as it
    /// stands, and the model as its provider said at the run's start.
    pub(crate) fn read_on(&self, job: JobId, provider: &ProviderId, model: &str) -> Option<ReadOn> {
        let server = self.provider(provider).ok().and_then(|p| p.server());
        ReadOn::of(server, self.identity_of(job, provider, model))
    }

    /// Forgets what `job`'s run was told, once it ends: the next run asks again.
    pub(crate) fn forget_identities(&self, job: JobId) {
        lock(&self.runs.identities).remove(&job);
    }
}
