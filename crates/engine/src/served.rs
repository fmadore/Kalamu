//! What the cache serves a piece, or a request made outside a job: the answer stored for its
//! set-up, unless that answer is another model's, was cut off short or lacks what an earlier
//! version of Kalamu left out of it. Each of these reasons gives the answer asked for again a
//! slot of its own ([`Slot`]), under a key made from the set-up's (its root), and one answer may
//! have been asked for again for several:
//!
//! - **Another model under the same name** (#372, [`kalamu_core::identity`]): an answer whose
//!   record names a digest other than the one the model's provider gave at the job's start is
//!   not served; the piece is read again and kept under the root followed by `@` and the digest
//!   ([`CacheKey::identified`]). An answer that names no digest, or a model whose digest is not
//!   known, is served as before.
//! - **An answer cut off short** (#413, [`kalamu_core::cut_off`]): an answer cut off at a smaller
//!   longest answer than its model would be asked for now is not served; the piece is read again
//!   and kept under the key followed by `+` and that longest answer ([`CacheKey::longer`]).
//! - **An answer an earlier version kept without a part of it**: one that holds only the place
//!   of a table, as Kalamu kept them up to version 2.2.0 ([`kalamu_core::tables_apart`]), that
//!   its provider says it would give more of now ([`kalamu_core::Provider::gives_more_now`]: a
//!   recording too quiet for the voices in it to be found, up to version 2.3.0), or that says
//!   nothing and that the call now refuses ([`AskedOf::refusing`]), is not served; the piece is
//!   read again, once, and kept under the root followed by `@` and what was lacking.
//!
//! The first answer for a piece always stays under the root, so the jobs that hold it keep it as
//! it was; each answer read again is kept beside it, in a slot free until then, where the next
//! ask finds it: what was paid for is not paid for again. One that came in a project file is kept
//! under its root and the mark of its project ([`crate::brought`]), looked for only by a job
//! that may take it, by the same rules. The same for every provider: the digest is
//! what a provider says of its model ([`kalamu_core::Provider::identity`]) and the limit what its
//! requests record, never a provider's name.

use kalamu_core::cut_off::longest_answer;
use kalamu_core::{
    CacheKey, JobId, PieceState, ProviderId, Setup, SetupOptions, Step, StoreError, StoredResult,
    Task,
};

use crate::Engine;
use crate::project_call::Refuse;

/// What an answer is asked of, as the rules here look at it.
#[derive(Clone, Copy)]
pub(crate) struct AskedOf<'a> {
    task: Task,
    provider: &'a ProviderId,
    model: &'a str,
    reasoning: Option<&'a str>,
    refuse: Option<Refuse>,
}

impl<'a> AskedOf<'a> {
    /// `task` asked by one `step` of a set-up of these `options`.
    pub(crate) fn step(task: Task, step: Step<'a>, options: &'a SetupOptions) -> Self {
        Self {
            task,
            provider: step.provider,
            model: step.model,
            reasoning: options.reasoning.as_deref(),
            refuse: None,
        }
    }

    /// `task` asked by `setup` of its own model.
    pub(crate) fn setup(task: Task, setup: &'a Setup) -> Self {
        Self::step(task, setup.step(), &setup.options)
    }

    /// For a call that refuses an answer that says nothing: one kept before it did is asked for
    /// again.
    pub(crate) fn refusing(self, refuse: Option<Refuse>) -> Self {
        Self { refuse, ..self }
    }
}

/// What marks the slot of an answer asked for again for its tables, and for anything else the
/// first one lacked.
const TABLES: &str = "tables";
const RENEWED: &str = "renewed";

/// Where an answer is kept: under the key the set-up gives, marked with each reason the one
/// before it was not served.
#[derive(Clone, Copy, Default)]
struct Slot {
    /// It lacked a part of it: the mark that says so.
    whole: Option<&'static str>,
    /// It was another model's: this one's digest.
    own: bool,
    /// It was cut off short: the longest answer asked for now.
    longer: bool,
}

impl Slot {
    /// Every slot, the least marked first; with a digest or a longest answer only when known.
    fn all(digest: bool, longest: bool) -> impl Iterator<Item = Self> {
        let marks = [None, Some(TABLES), Some(RENEWED)];
        let slots =
            marks.into_iter().flat_map(|whole| {
                [(false, false), (false, true), (true, false), (true, true)]
                    .map(|(own, longer)| Self { whole, own, longer })
            });
        slots.filter(move |s| (digest || !s.own) && (longest || !s.longer))
    }

    fn key(self, root: &CacheKey, digest: Option<&str>, longest: Option<u32>) -> CacheKey {
        let mark = self.whole.unwrap_or_default().to_string()
            + digest.filter(|_| self.own).unwrap_or_default();
        let key = if mark.is_empty() {
            root.clone()
        } else {
            root.identified(&mark)
        };
        match longest.filter(|_| self.longer) {
            Some(longest) => key.longer(longest),
            None => key,
        }
    }
}

impl Engine {
    /// [`Engine::served`] to a piece of `job`, by the model its provider said it serves at the
    /// run's start.
    pub(crate) fn served_in(
        &self,
        job: JobId,
        of: AskedOf<'_>,
        key: &CacheKey,
    ) -> Result<(CacheKey, Option<StoredResult>), StoreError> {
        let digest = self.digest_of(job, of.provider, of.model);
        self.served(of, key, digest.as_deref())
    }

    /// The key an answer asked `of` a model is kept under, and the one the cache serves under
    /// that key, if any. `key` is the key the set-up gives, or one a piece already holds (asked
    /// for again, or come in a project file); `digest` is what the provider says of the model,
    /// `None` when not known.
    pub(crate) fn served(
        &self,
        of: AskedOf<'_>,
        key: &CacheKey,
        digest: Option<&str>,
    ) -> Result<(CacheKey, Option<StoredResult>), StoreError> {
        // A model no longer served is never asked again: what the cache holds is all there is.
        let retired = self.retired(of.provider, of.model).is_some();
        let longest = (!retired).then(|| self.longest_answer_now(of)).flatten();
        // Why an answer kept in a slot is not served, as the slot where it is asked for again:
        // each reason once, since the slot it gives is only written to by an answer it is not
        // true of.
        let again = |slot: Slot, held: &StoredResult| {
            if !slot.own && !held.made_by(digest) {
                return Some(Slot { own: true, ..slot });
            }
            if retired {
                return None;
            }
            if slot.whole.is_none()
                && let Some(lacked) = self.lacks(of, held)
            {
                let whole = Some(lacked);
                return Some(Slot { whole, ..slot });
            }
            let short = !slot.longer && !held.serves(longest);
            short.then_some(Slot {
                longer: true,
                ..slot
            })
        };
        let root = CacheKey(key.root().to_string());
        // A piece already read again keeps that answer while it would still be served, even
        // once the first answer is gone from the cache.
        if key.0 != root.0
            && let Some(held) = self.store.cached_result(key)?
            && again(Slot::default(), &held).is_none()
        {
            return Ok((key.clone(), Some(held)));
        }
        let mut slot = Slot::default();
        let free = loop {
            let key = slot.key(&root, digest, longest);
            let Some(held) = self.store.cached_result(&key)? else {
                break key;
            };
            match again(slot, &held) {
                Some(next) => slot = next,
                None => return Ok((key, Some(held))),
            }
        };
        // Clearing the results no job holds may have left an answer read again without the
        // first.
        for slot in Slot::all(digest.is_some(), longest.is_some()) {
            let key = slot.key(&root, digest, longest);
            if let Some(held) = self.store.cached_result(&key)?
                && again(slot, &held).is_none()
            {
                return Ok((key, Some(held)));
            }
        }
        Ok((free, None))
    }

    /// What an answer an earlier version kept lacks that it would be given now, as its slot
    /// says it.
    fn lacks(&self, of: AskedOf<'_>, held: &StoredResult) -> Option<&'static str> {
        if held.lacks_a_table() {
            return Some(TABLES);
        }
        let says_nothing = of
            .refuse
            .is_some_and(|refuse| refuse(&held.output).is_some());
        let more = || {
            self.provider(of.provider)
                .is_ok_and(|p| p.gives_more_now(held))
        };
        (says_nothing || more()).then_some(RENEWED)
    }

    /// Whether the answer stored under `key` would be served to what is asked `of` a model now:
    /// what an estimate counts as taken from the cache. No provider is asked what it serves for
    /// an estimate, so any model's answer counts.
    pub(crate) fn would_serve(&self, of: AskedOf<'_>, key: &CacheKey) -> Result<bool, StoreError> {
        Ok(self.served(of, key, None)?.1.is_some())
    }

    /// Whether the cache would serve `setup` the answer a piece of `task` was read into.
    pub(crate) fn holds(
        &self,
        task: Task,
        setup: &Setup,
        piece: &PieceState,
    ) -> Result<bool, StoreError> {
        match &piece.cache_key {
            Some(key) => self.would_serve(AskedOf::setup(task, setup), &CacheKey(key.clone())),
            None => Ok(false),
        }
    }

    /// Whether `piece` is read and its answer kept, whatever the cache would serve another job.
    pub(crate) fn answered(&self, piece: &PieceState) -> Result<bool, StoreError> {
        match &piece.cache_key {
            Some(key) if piece.status.is_finished() => {
                let answer = self.store.cached_result(&CacheKey(key.clone()))?;
                Ok(answer.is_some())
            }
            _ => Ok(false),
        }
    }

    /// The longest answer such a request would ask for now, as its provider would record it;
    /// `None` when the provider is not known any more or names no limit.
    fn longest_answer_now(&self, of: AskedOf<'_>) -> Option<u32> {
        let found = self.provider(of.provider).ok()?;
        let tuning = self.tuning(of.task, of.provider, of.model, of.reasoning);
        longest_answer(&found.request_settings(of.task, of.model, &tuning))
    }
}
