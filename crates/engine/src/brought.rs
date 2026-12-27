//! The answers that came in a project file, in the jobs they serve ([`kalamu_core::brought`]).
//!
//! The jobs that came with them hold their keys, so they resume, are checked and are exported
//! as they were. A job made from one of those, for the rest of its sample or to compare it, takes
//! them too: it names that job ([`kalamu_core::JobSettings::answers_of`]), whose keys are read
//! once as each of its runs starts, and each set-up it copied from there takes what that set-up
//! read, never the one added to be compared. No other request finds them, as the key it makes
//! has no mark: it is asked of its model, whatever a file says that model answered.

use std::collections::HashMap;

use kalamu_core::brought::{is_brought, marks_of, steps_of};
use kalamu_core::identity::root_of;
use kalamu_core::{CacheKey, Job, JobId, Setup, SetupId, StoreError};

use crate::Engine;
use crate::compare_with::same_setup;
use crate::control::lock;

/// Answers that came in a project file, by the key their request makes.
type Keys = HashMap<String, CacheKey>;

/// What each set-up of each running job takes from the job that one was made from.
pub(crate) type Taken = HashMap<(JobId, SetupId), Keys>;

impl Engine {
    /// What a job made from `earlier` names it as ([`kalamu_core::JobSettings::answers_of`]):
    /// itself when some of what it read came in a project file, nothing otherwise.
    pub(crate) fn answers_of(&self, earlier: JobId) -> Result<Option<JobId>, StoreError> {
        Ok((!self.brought_to(earlier)?.is_empty()).then_some(earlier))
    }

    /// The answers that came in a project file among those `job` read, by set-up.
    fn brought_to(&self, job: JobId) -> Result<HashMap<SetupId, Keys>, StoreError> {
        let mut read: HashMap<SetupId, Keys> = HashMap::new();
        for piece in self.store.pieces(job)? {
            if piece.status.is_finished()
                && let Some(key) = piece.cache_key.filter(|key| is_brought(key))
            {
                let own = read.entry(piece.setup_id).or_default();
                own.insert(root_of(&key).to_string(), CacheKey(key));
            }
        }
        Ok(read)
    }

    /// Reads what `job` takes from the job it was made from, as a run of it starts; nothing once
    /// that job is deleted.
    pub(crate) fn learn_brought(&self, job: &Job) -> Result<(), StoreError> {
        let Some(earlier) = job.settings.answers_of else {
            return Ok(());
        };
        let read = self.brought_to(earlier)?;
        if read.is_empty() {
            return Ok(());
        }
        let copied_from = self.store.job(earlier)?.setups;
        let mut taken = lock(&self.runs.brought);
        for setup in &job.setups {
            let copied = |from: &&Setup| from.model == setup.model && same_setup(from, setup);
            let theirs = copied_from.iter().filter(copied);
            let keys: Keys = theirs
                .filter_map(|from| read.get(&from.id))
                .flat_map(|keys| keys.clone())
                .collect();
            taken.insert((job.id, setup.id), keys);
        }
        Ok(())
    }

    /// Forgets it once the run ends: the next one reads it again.
    pub(crate) fn forget_brought(&self, job: JobId) {
        lock(&self.runs.brought).retain(|(of, _), _| *of != job);
    }

    /// The key to look for the answer of a piece of `job` under `setup` under, when its request
    /// makes `key`: that of the answer to this very request that came in a project file, when
    /// the piece holds it (`held`) or the set-up was copied from the one that read it; `key`
    /// otherwise.
    pub(crate) fn key_held(
        &self,
        job: JobId,
        setup: SetupId,
        held: Option<&str>,
        key: CacheKey,
    ) -> CacheKey {
        if let Some(held) = held.filter(|h| is_brought(h) && root_of(h) == key.as_str()) {
            return CacheKey(held.to_string());
        }
        let taken = lock(&self.runs.brought);
        let theirs = taken.get(&(job, setup));
        let theirs = theirs.and_then(|keys| keys.get(key.as_str())).cloned();
        theirs.unwrap_or(key)
    }

    /// The key of the second step that came in a project file with its parts, kept here under
    /// `parts`, when its row holds it (`held`) or `setup` was copied from the one that made it.
    /// `made` gives a step's key from its parts' ([`steps_of`]).
    pub(crate) fn step_held(
        &self,
        job: JobId,
        setup: SetupId,
        held: Option<&str>,
        parts: &[String],
        made: impl Fn(&[String]) -> CacheKey,
    ) -> Option<CacheKey> {
        let taken = lock(&self.runs.brought);
        let theirs = taken.get(&(job, setup));
        steps_of(parts, made).find_map(|(step, marks)| {
            let of_these = |key: &&str| root_of(key) == step.as_str() && marks_of(key) == marks;
            held.filter(of_these)
                .or_else(|| {
                    let theirs = theirs?.get(step.as_str())?;
                    Some(theirs.as_str()).filter(of_these)
                })
                .map(|key| CacheKey(key.to_string()))
        })
    }
}
