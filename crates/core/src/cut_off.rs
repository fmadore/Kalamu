//! A cached answer cut off at the longest answer it was asked for, and whether the cache serves
//! it to a request that would ask for a longer one (#413).
//!
//! Neither *Reads up to* nor the longest answer is in a result's cache key: a text too long for
//! what a model reads is refused, never cut, so the first changes no answer that was given; and
//! a key that held the second would send every page of every job again after a model list
//! raised a limit. Only an answer cut off at its limit could come out otherwise: it is not served
//! when the request would now ask for a longer answer than the one it was cut at, and is read
//! again, the new answer kept under a key of its own ([`CacheKey::longer`]) so the first answer
//! stays as it was for the jobs that hold it.

use crate::{CacheKey, RequestSetting, StoredResult};

/// The names under which providers record, among the settings a request carried, the longest
/// answer it asked for: the Responses API's and Kalamu's own engines' `max_output_tokens`,
/// Claude's and Chat Completions' `max_tokens`, Gemini's `generationConfig.maxOutputTokens` and
/// Ollama's `options.num_predict`. A provider that records its limit under another name, or
/// none, has a cut-off answer read again whenever it would be asked with a limit, the limit it
/// was cut at being unknown.
pub const LONGEST_ANSWER_SETTINGS: [&str; 4] = [
    "max_output_tokens",
    "max_tokens",
    "generationConfig.maxOutputTokens",
    "options.num_predict",
];

/// What separates a key from the longest answer of [`CacheKey::longer`].
const LONGER: char = '+';

/// The longest answer `settings` asked for, in tokens; `None` when they name none.
pub fn longest_answer(settings: &[RequestSetting]) -> Option<u32> {
    settings
        .iter()
        .find(|s| LONGEST_ANSWER_SETTINGS.contains(&s.name.as_str()))
        .and_then(|s| s.value.trim().parse().ok())
}

impl StoredResult {
    /// The answer stopped at the longest answer it was asked for, not for another reason (a
    /// provider's filter), which a longer answer would not change.
    pub fn cut_at_limit(&self) -> bool {
        self.output.truncated && self.output.cut_reason.is_limit()
    }

    /// Whether the cache serves this answer to a request that would ask for `now` tokens at
    /// most (`None`: a request that names no limit): always, unless it was cut off at its limit
    /// and `now` is larger than that limit, or that limit is not known.
    pub fn serves(&self, now: Option<u32>) -> bool {
        if !self.cut_at_limit() {
            return true;
        }
        let Some(now) = now else {
            return true;
        };
        longest_answer(&self.request).is_some_and(|cut| now <= cut)
    }
}

impl CacheKey {
    /// The key of the answer read again, asking for `longest_answer` tokens at most, because the
    /// answer under this key was cut off at a smaller limit. Made from the key as the set-up
    /// gives it, never from another key made longer.
    pub fn longer(&self, longest_answer: u32) -> Self {
        Self(format!("{}{LONGER}{longest_answer}", self.base()))
    }

    /// The key as the set-up gives it, without the longest answer [`CacheKey::longer`] added, nor
    /// the project file its answer came in: an answer read again was read here.
    pub fn base(&self) -> &str {
        base_of(&self.0)
    }
}

/// [`CacheKey::base`] of a key kept as a string, as a piece keeps it.
pub fn base_of(key: &str) -> &str {
    let own = crate::brought::own_of(key);
    own.split_once(LONGER).map_or(own, |(base, _)| base)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CutReason, ProcessOutput, ProviderId, Timestamp};

    fn stored(truncated: bool, reason: CutReason, request: Vec<RequestSetting>) -> StoredResult {
        StoredResult {
            cache_key: "k".into(),
            provider: ProviderId::new("p"),
            model: "m".into(),
            output: ProcessOutput {
                text: "Bamako".into(),
                truncated,
                cut_reason: reason,
                ..ProcessOutput::default()
            },
            request,
            cost_usd: None,
            duration_ms: 0,
            created_at: Timestamp(0),
            read_on: None,
        }
    }

    #[test]
    fn each_providers_name_for_the_longest_answer_is_read() {
        for name in LONGEST_ANSWER_SETTINGS {
            let settings = [
                RequestSetting::new("store", false),
                RequestSetting::new(name, 8192),
            ];
            assert_eq!(longest_answer(&settings), Some(8192), "{name}");
        }
        assert_eq!(longest_answer(&[RequestSetting::new("pages", "1-3")]), None);
        assert_eq!(longest_answer(&[]), None);
    }

    #[test]
    fn a_whole_answer_is_served_whatever_the_limit() {
        let whole = stored(false, CutReason::Limit, Vec::new());
        assert!(whole.serves(Some(32_768)));
        assert!(whole.serves(None));
    }

    #[test]
    fn a_cut_off_answer_is_read_again_only_for_a_longer_answer() {
        let cut = stored(
            true,
            CutReason::Limit,
            vec![RequestSetting::new("options.num_predict", 200)],
        );
        assert!(cut.serves(Some(200)));
        assert!(cut.serves(Some(100)));
        assert!(!cut.serves(Some(8192)));
        // A request that names no limit could not be answered at more length.
        assert!(cut.serves(None));
    }

    #[test]
    fn a_cut_off_answer_whose_limit_is_unknown_is_read_again() {
        let cut = stored(true, CutReason::Limit, Vec::new());
        assert!(!cut.serves(Some(8192)));
    }

    #[test]
    fn an_answer_a_filter_stopped_is_served() {
        let filtered = stored(
            true,
            CutReason::Filter,
            vec![RequestSetting::new("max_tokens", 200)],
        );
        assert!(filtered.serves(Some(8192)));
    }

    #[test]
    fn a_longer_key_is_made_from_the_sets_up_key() {
        let key = CacheKey("abc".into());
        let longer = key.longer(8192);
        assert_eq!(longer.0, "abc+8192");
        assert_eq!(longer.base(), "abc");
        assert_eq!(longer.longer(16_384).0, "abc+16384");
        assert_eq!(base_of("abc"), "abc");
    }
}
