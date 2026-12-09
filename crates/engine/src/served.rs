//! What the cache serves a piece (#413): the answer stored under its key, unless that answer was
//! cut off at a smaller longest answer than its model would be asked for now
//! ([`kalamu_core::cut_off`]). Then the piece is read again and its answer kept under a key of
//! its own, so the first stays as it was for the jobs that hold it. The same for every provider:
//! the limit is read from what the request carried and what it would carry now, as each
//! provider records it, never from a provider's name.

use kalamu_core::cut_off::longest_answer;
use kalamu_core::{CacheKey, ProviderId, StoreError, StoredResult, Task};

use crate::Engine;

impl Engine {
    /// The key a piece of `task` read by `model` of `provider` at the `reasoning` level is kept
    /// under, and the answer the cache serves it under that key, if any. `key` is the key the
    /// set-up gives, or one already made longer.
    pub(crate) fn served(
        &self,
        task: Task,
        provider: &ProviderId,
        model: &str,
        reasoning: Option<&str>,
        key: &CacheKey,
    ) -> Result<(CacheKey, Option<StoredResult>), StoreError> {
        // A model no longer served is never asked again: what the cache holds is all there is.
        let retired = self.retired(provider, model).is_some();
        let now = || self.longest_answer_now(task, provider, model, reasoning);
        let base = CacheKey(key.base().to_string());
        // A piece already read again keeps its longer answer while it would still be served,
        // even once the first answer is gone from the cache.
        if key.0 != base.0
            && let Some(again) = self.store.cached_result(key)?
            && (retired || again.serves(now()))
        {
            return Ok((key.clone(), Some(again)));
        }
        let Some(first) = self.store.cached_result(&base)? else {
            return Ok((base, None));
        };
        if !first.cut_at_limit() || retired {
            return Ok((base, Some(first)));
        }
        match now() {
            Some(now) if !first.serves(Some(now)) => {
                let longer = base.longer(now);
                let again = self.store.cached_result(&longer)?;
                Ok((longer, again))
            }
            _ => Ok((base, Some(first))),
        }
    }

    /// Whether the answer stored under `key` would be served to a piece of `task` read by
    /// `model` of `provider` now: what an estimate counts as taken from the cache.
    pub(crate) fn would_serve(
        &self,
        task: Task,
        provider: &ProviderId,
        model: &str,
        reasoning: Option<&str>,
        key: &CacheKey,
    ) -> Result<bool, StoreError> {
        Ok(self
            .served(task, provider, model, reasoning, key)?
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
