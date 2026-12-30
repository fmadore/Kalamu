//! What the cache serves a piece: the answer stored for its set-up, unless that answer is
//! another model's, was cut off short or lacks what an earlier version of Kalamu left out of it.
//! One walk over the keys a piece's answers may be kept under, all made from the set-up's key
//! (its root):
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
//!   of a table, as Kalamu kept them up to version 2.2.0 ([`kalamu_core::tables_apart`]), or that
//!   its provider says it would give more of now ([`kalamu_core::Provider::gives_more_now`]: a
//!   recording too quiet for the voices in it to be found, up to version 2.3.0), is not served;
//!   the piece is read again, once, and kept under a key of its own ([`CacheKey::with_tables`],
//!   [`CacheKey::renewed`]).
//!
//! The first answer for a piece always stays under the root, so the jobs that hold it keep it as
//! it was; each answer read again is kept beside it. One that came in a project file is kept
//! under its root and the mark of its project ([`crate::brought`]), looked for only by a job
//! that may take it, by the same rules. The same for every provider: the digest is
//! what a provider says of its model ([`kalamu_core::Provider::identity`]) and the limit what its
//! requests record, never a provider's name.

use kalamu_core::cut_off::longest_answer;
use kalamu_core::{CacheKey, ProviderId, StoreError, StoredResult, Task};

use crate::Engine;

impl Engine {
    /// The key a piece of `task` read by `model` of `provider` at the `reasoning` level is kept
    /// under, and the answer the cache serves it under that key, if any. `key` is the key the
    /// set-up gives, or one a piece already holds (made longer, for another digest, or come in a
    /// project file); `digest` is what the provider said of the model at this run's start,
    /// `None` when not known.
    pub(crate) fn served(
        &self,
        task: Task,
        provider: &ProviderId,
        model: &str,
        reasoning: Option<&str>,
        key: &CacheKey,
        digest: Option<&str>,
    ) -> Result<(CacheKey, Option<StoredResult>), StoreError> {
        // A model no longer served is never asked again: what the cache holds is all there is.
        let retired = self.retired(provider, model).is_some();
        let now = || self.longest_answer_now(task, provider, model, reasoning);
        let serves = |r: &StoredResult| r.made_by(digest) && (retired || r.serves(now()));
        let root = CacheKey(key.root().to_string());
        // Where an answer that lacks a part is read again.
        let renewed = |r: &StoredResult| {
            if retired {
                None
            } else if r.lacks_a_table() {
                Some(root.with_tables())
            } else {
                let provider = self.provider(provider).ok()?;
                provider.gives_more_now(r).then(|| root.renewed())
            }
        };
        // A piece already read again keeps that answer while it would still be served, even
        // once the first answer is gone from the cache.
        if key.0 != root.0
            && let Some(again) = self.store.cached_result(key)?
            && serves(&again)
            && renewed(&again).is_none()
        {
            return Ok((key.clone(), Some(again)));
        }
        // The root first; past an answer of another model, or past a root purged from the cache,
        // still check the longer and digest-keyed slots before declaring a miss.
        let mut bases = vec![root.clone()];
        bases.extend(digest.map(|d| root.identified(d)));
        let mut first_empty = None;
        for base in &bases {
            let Some(first) = self.store.cached_result(base)? else {
                if !retired && let Some(limit) = now() {
                    let longer = base.longer(limit);
                    if let Some(again) = self.store.cached_result(&longer)?
                        && serves(&again)
                    {
                        return Ok((longer, Some(again)));
                    }
                }
                if first_empty.is_none() {
                    first_empty = Some(base.clone());
                }
                continue;
            };
            if !first.made_by(digest) {
                continue;
            }
            if let Some(again) = renewed(&first) {
                let whole = self.store.cached_result(&again)?;
                return Ok((again, whole));
            }
            if !first.cut_at_limit() || retired {
                return Ok((base.clone(), Some(first)));
            }
            return match now() {
                Some(now) if !first.serves(Some(now)) => {
                    let mut longer = base.longer(now);
                    let mut again = self.store.cached_result(&longer)?;
                    // Read again longer by another model (before the digest was known here):
                    // this model's own longer answer is kept apart.
                    if let (Some(other), Some(d)) = (&again, digest)
                        && !other.made_by(Some(d))
                    {
                        longer = root.identified(d).longer(now);
                        again = self.store.cached_result(&longer)?;
                    }
                    Ok((longer, again.filter(|a| a.made_by(digest))))
                }
                _ => Ok((base.clone(), Some(first))),
            };
        }
        // No slot held a usable answer: write into the first empty slot (root, or this digest's
        // slot when root held another model's answer).
        Ok((
            first_empty.unwrap_or_else(|| bases.last().cloned().unwrap_or(root)),
            None,
        ))
    }

    /// Whether the answer stored under `key` would be served to a piece of `task` read by
    /// `model` of `provider` now: what an estimate counts as taken from the cache. No provider
    /// is asked what it serves for an estimate, so any model's answer counts.
    pub(crate) fn would_serve(
        &self,
        task: Task,
        provider: &ProviderId,
        model: &str,
        reasoning: Option<&str>,
        key: &CacheKey,
    ) -> Result<bool, StoreError> {
        Ok(self
            .served(task, provider, model, reasoning, key, None)?
            .1
            .is_some())
    }

    /// The longest answer a request of `task` to `model` would ask for now, as its provider
    /// would record it; `None` when the provider is not known any more or names no limit.
    fn longest_answer_now(
        &self,
        task: Task,
        provider: &ProviderId,
        model: &str,
        reasoning: Option<&str>,
    ) -> Option<u32> {
        let found = self.provider(provider).ok()?;
        let tuning = self.tuning(task, provider, model, reasoning);
        longest_answer(&found.request_settings(task, model, &tuning))
    }
}
