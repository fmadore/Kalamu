//! A job's set-ups sent model by model where changing model is costly (#375).
//!
//! The run sends a job's work source after source, and within a source set-up after set-up
//! ([`crate::plan`]): with two set-ups, `A` and `B`, its calls go A, B for the first source,
//! then A, B for the next, so a job of one-page photographs alternates between the two models
//! at every page, and a table of contents read by one model and combined by another alternates
//! at every document. A provider is free; a server of the researcher's own holds one model at a
//! time in memory and loads the next in its place, gigabytes each time.
//!
//! So where a set-up's provider says changing model is costly
//! ([`kalamu_core::Provider::changing_model_is_costly`], never its name), the run goes over the
//! sources once for each of its models ([`Pass`]): every set-up of the first model, with every
//! set-up of a provider that does not say so; then the next model's. Every set-up's pieces are
//! recorded in the first pass, as before, so the job's totals are known as early; only their
//! sending waits. A table of contents' combining step on such a provider by another model waits
//! for the end of its pass, every document's pages read first, and the documents' files are
//! written then. A job with one model there, or none, is one pass with every set-up, sent as
//! before. Resuming is as before: each pass sends only what is not finished, and a comparison's
//! results are the same, each piece read by its own set-up whatever the order.

use std::collections::HashSet;

use kalamu_core::{Job, SetupId, Task};

use crate::Engine;

/// The set-ups one pass over the job's sources sends.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Pass {
    /// The set-ups whose pieces this pass sends.
    pub(crate) sending: HashSet<SetupId>,
    /// Of these, the tables of contents whose combining step waits for the end of the pass.
    pub(crate) merge_later: HashSet<SetupId>,
}

impl Engine {
    /// The passes `job` is sent in, in order.
    pub(crate) fn passes(&self, job: &Job) -> Vec<Pass> {
        let costly = |provider| {
            self.provider(provider)
                .is_ok_and(|p| p.changing_model_is_costly())
        };
        let mut passes: Vec<(Option<(String, String)>, Pass)> = Vec::new();
        for setup in &job.setups {
            let model =
                costly(&setup.provider).then(|| (setup.provider.to_string(), setup.model.clone()));
            // A set-up of a provider that does not say goes with the first pass.
            let at = match &model {
                None => (!passes.is_empty()).then_some(0),
                Some(m) => passes
                    .iter()
                    .position(|(key, _)| key.as_ref() == Some(m))
                    .or_else(|| passes.first().filter(|(key, _)| key.is_none()).map(|_| 0)),
            };
            let index = match at {
                Some(i) => i,
                None => {
                    passes.push((model.clone(), Pass::default()));
                    passes.len() - 1
                }
            };
            let (key, pass) = &mut passes[index];
            if key.is_none() {
                key.clone_from(&model);
            }
            pass.sending.insert(setup.id);
            // A combining step by another model on a costly provider waits for the pass's end,
            // even when pages themselves were read by a cloud provider.
            let merged_elsewhere = setup.merge.as_ref().is_some_and(|m| {
                (m.provider != setup.provider || m.model != setup.model) && costly(&m.provider)
            });
            if job.task == Task::Contents && merged_elsewhere {
                pass.merge_later.insert(setup.id);
            }
        }
        passes.into_iter().map(|(_, pass)| pass).collect()
    }
}
