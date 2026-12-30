//! The exact model behind a name, and where a result was read (#372).
//!
//! On a server of the researcher's own, a name such as `gemma3:12b` can be pulled again and
//! become another model. A provider that can tell says, at a job's start and at each resume,
//! what it serves under the name ([`ModelIdentity`]: Ollama's digest, quantisation, size and
//! version); each result read then keeps it, with the server's name and address as they stood
//! ([`ReadOn`]), so provenance can name, page by page, the model that read it.
//!
//! A changed digest is another model for the cache too. The first answer for a piece stays
//! under the set-up's key, whatever model gave it; an answer from a model of another digest is
//! not served, and the piece is read again under a key of its own, the set-up's key followed by
//! `@` and the digest ([`CacheKey::identified`]), as an answer cut off is read again under the
//! key followed by `+` and its longest answer ([`crate::cut_off`]). An answer whose record
//! names no digest (read before this was kept, or by a provider that cannot tell) is served
//! whatever the digest now, and a request whose digest is not known is served any answer: an
//! unknown model is never taken for another one. The rule itself is the engine's
//! (`engine/src/served.rs`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{CacheKey, ProviderId, ServerRecord, StoredResult, Timestamp};

/// What a provider says of the exact model it serves under a name, asked once at a job's start
/// and at each resume. Each field is `None` where the provider does not say.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ModelIdentity {
    /// What tells this model from another served under the same name (Ollama's digest): a
    /// changed digest is another model, for the cache as for provenance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub digest: Option<String>,
    /// How its weights are stored, as the server writes it (`Q4_K_M`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub quantisation: Option<String>,
    /// Its size in parameters, as the server writes it (`3.9B`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub parameter_size: Option<String>,
    /// The version of the program serving it (Ollama's).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub server_version: Option<String>,
    /// The temperature the server applies when a request names none, where its settings for
    /// the model state one (Ollama's `parameters`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub temperature: Option<String>,
    /// What a server with no common form says of the model in its list of models (an
    /// OpenAI-style server's `owned_by`, `created`…), in its own words and no more.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[ts(optional, as = "Option<BTreeMap<String, String>>")]
    pub listed: BTreeMap<String, String>,
}

impl ModelIdentity {
    /// Whether it says nothing at all.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// Where a result was read and by what exact model, kept with it when it was read: the server
/// of the researcher's own as it stood then, and what its provider said of the model at the
/// start of that run. `None` in a result's record for a company's service, an engine inside
/// Kalamu, and every result read before this was kept.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReadOn {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub server: Option<ServerRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub model: Option<ModelIdentity>,
}

impl ReadOn {
    /// What to keep with a result: `None` when there is nothing to say.
    pub fn of(server: Option<ServerRecord>, model: Option<ModelIdentity>) -> Option<Self> {
        let model = model.filter(|m| !m.is_empty());
        (server.is_some() || model.is_some()).then_some(Self { server, model })
    }

    /// The digest of the model that read it, if its provider gave one.
    pub fn digest(&self) -> Option<&str> {
        self.model.as_ref().and_then(|m| m.digest.as_deref())
    }
}

/// Pieces of a document read alike, for provenance: where, and by what exact model, as kept
/// with each result when it was read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProvenanceReadOn {
    /// The pieces, numbered as the export numbers them.
    pub pieces: Vec<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub server: Option<ServerRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub model: Option<ModelIdentity>,
}

impl ProvenanceReadOn {
    /// `read`'s pieces grouped by where they were read, in the order of each group's first
    /// piece. Pieces whose results keep nothing are left out.
    pub fn grouped(read: impl IntoIterator<Item = (u32, Option<ReadOn>)>) -> Vec<Self> {
        let mut groups: Vec<Self> = Vec::new();
        for (piece, on) in read {
            let Some(on) = on else { continue };
            match groups
                .iter_mut()
                .find(|g| g.server == on.server && g.model == on.model)
            {
                Some(group) => group.pieces.push(piece),
                None => groups.push(Self {
                    pieces: vec![piece],
                    server: on.server,
                    model: on.model,
                }),
            }
        }
        groups
    }
}

/// What wrote an answer that no document's provenance tells of (a theme's synthesis, the next
/// interview's brief, an answer from the passages found), said with the answer; and, for a passage
/// corrected or a region read again, what its record keeps for the provenance it ends in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WrittenBy {
    pub provider: ProviderId,
    pub model: String,
    /// What tells the exact model where its name does not: the version its provider named in the
    /// answer, else the digest its server gave.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub version: Option<String>,
    /// For a server of the researcher's own, its name and address as they stood then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub server: Option<ServerRecord>,
    /// When the model wrote it: before it was asked for, for an answer already stored.
    pub written_at: Timestamp,
}

/// Whether models of digests `was` and `now` may be taken for the same: unless both are known
/// and differ.
pub fn same_model(was: Option<&str>, now: Option<&str>) -> bool {
    match (was, now) {
        (Some(was), Some(now)) => was == now,
        _ => true,
    }
}

impl WrittenBy {
    /// The model's version as a reader is shown it: a digest by its first twelve characters, as
    /// Ollama lists its models, and any other as the provider wrote it.
    pub fn short_version(&self) -> Option<&str> {
        let version = self.version.as_deref()?;
        let digest = version.strip_prefix("sha256:").unwrap_or(version);
        let is_digest = digest.len() >= 40 && digest.bytes().all(|b| b.is_ascii_hexdigit());
        Some(if is_digest { &digest[..12] } else { version })
    }
}

impl StoredResult {
    /// What wrote it, and when.
    pub fn written_by(&self) -> WrittenBy {
        let named = self.output.model_version.as_deref().map(str::trim);
        let version = named
            .filter(|v| !v.is_empty() && *v != self.model)
            .or_else(|| self.digest());
        WrittenBy {
            provider: self.provider.clone(),
            model: self.model.clone(),
            version: version.map(str::to_string),
            server: self.read_on.as_ref().and_then(|r| r.server.clone()),
            written_at: self.created_at,
        }
    }

    /// The digest of the model that read it, as recorded when it was read.
    pub fn digest(&self) -> Option<&str> {
        self.read_on.as_ref().and_then(ReadOn::digest)
    }

    /// Whether this answer may be served to a request to the model of digest `now`: it names
    /// no digest, `now` is not known, or both are the same.
    pub fn made_by(&self, now: Option<&str>) -> bool {
        same_model(self.digest(), now)
    }
}

/// What separates a key from the digest of [`CacheKey::identified`].
const IDENTIFIED: char = '@';

impl CacheKey {
    /// The key of an answer read by a model of digest `mark` because the answer under this key
    /// was another model's, under the same name; or read again because that one, kept by an
    /// earlier version of Kalamu, lacks what `mark` names. Made from the key as the set-up gives
    /// it ([`CacheKey::root`]); only letters and digits of the mark are kept, at most 64, so a
    /// key never holds a separator.
    pub fn identified(&self, mark: &str) -> Self {
        let mark: String = mark
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .take(64)
            .collect();
        Self(format!("{}{IDENTIFIED}{mark}", self.root()))
    }

    /// The key as the set-up gives it, without a digest ([`CacheKey::identified`]), a longest
    /// answer ([`CacheKey::longer`]) or the project file it came in ([`CacheKey::brought`]).
    pub fn root(&self) -> &str {
        root_of(&self.0)
    }
}

/// [`CacheKey::root`] of a key kept as a string, as a piece keeps it.
pub fn root_of(key: &str) -> &str {
    let own = crate::brought::own_of(key);
    own.split([IDENTIFIED, '+']).next().unwrap_or(own)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ProcessOutput, ProviderId, Timestamp};

    fn read_by(digest: Option<&str>) -> StoredResult {
        StoredResult {
            cache_key: "k".into(),
            provider: ProviderId::new("own-0000abcd"),
            model: "gemma3:4b".into(),
            output: ProcessOutput::default(),
            request: Vec::new(),
            cost_usd: None,
            duration_ms: 0,
            created_at: Timestamp(0),
            read_on: digest.map(|d| ReadOn {
                server: None,
                model: Some(ModelIdentity {
                    digest: Some(d.into()),
                    ..ModelIdentity::default()
                }),
            }),
        }
    }

    #[test]
    fn an_answer_is_served_unless_both_digests_are_known_and_differ() {
        assert!(read_by(Some("aa")).made_by(Some("aa")));
        assert!(!read_by(Some("aa")).made_by(Some("bb")));
        // Read before digests were kept, or now unknown: never taken for another model.
        assert!(read_by(None).made_by(Some("bb")));
        assert!(read_by(Some("aa")).made_by(None));
    }

    #[test]
    fn keys_with_a_digest_and_a_longer_answer_share_their_root() {
        let key = CacheKey("abc".into());
        let other = key.identified("sha256:68ce+ab@7e");
        assert_eq!(other.0, "abc@sha25668ceab7e");
        assert_eq!(other.root(), "abc");
        assert_eq!(other.base(), "abc@sha25668ceab7e");
        let longer = other.longer(8192);
        assert_eq!(longer.0, "abc@sha25668ceab7e+8192");
        assert_eq!(longer.root(), "abc");
        assert_eq!(longer.identified("ff").0, "abc@ff");
        assert_eq!(root_of("abc+200"), "abc");
        assert_eq!(root_of("abc"), "abc");
    }

    #[test]
    fn pieces_read_alike_are_grouped() {
        let on = |digest: &str| read_by(Some(digest)).read_on;
        let groups =
            ProvenanceReadOn::grouped([(1, on("aa")), (2, None), (3, on("bb")), (4, on("aa"))]);
        let pieces: Vec<_> = groups.iter().map(|g| g.pieces.clone()).collect();
        assert_eq!(pieces, [vec![1, 4], vec![3]]);
        assert_eq!(
            groups[1].model.as_ref().and_then(|m| m.digest.as_deref()),
            Some("bb")
        );
    }

    #[test]
    fn nothing_to_say_keeps_nothing() {
        assert_eq!(ReadOn::of(None, None), None);
        assert_eq!(ReadOn::of(None, Some(ModelIdentity::default())), None);
        let server = ServerRecord {
            name: "Office Mac".into(),
            address: "http://localhost:11434".into(),
        };
        let kept = ReadOn::of(Some(server.clone()), Some(ModelIdentity::default()));
        assert_eq!(
            kept.map(|r| (r.server, r.model)),
            Some((Some(server), None))
        );
    }

    /// What wrote an answer names the exact model behind its name, when something tells it: the
    /// version the provider gave with the answer, else the digest its server said it serves.
    #[test]
    fn what_wrote_an_answer_names_the_exact_model_when_it_is_known() {
        const DIGEST: &str = "68ce51a83d9d1e4d2f8a68ce51a83d9d1e4d2f8a68ce51a83d9d1e4d2f8a68ce";
        let by = |answered_as: Option<&str>, digest: Option<&str>| {
            let mut result = read_by(digest);
            result.output.model_version = answered_as.map(str::to_string);
            result.written_by()
        };
        // A name that says no more than the model's own is no version.
        for same in [None, Some(""), Some(" gemma3:4b ")] {
            assert_eq!(by(same, None).version, None);
        }
        let dated = by(Some("gemma3-20261101"), Some(DIGEST));
        assert_eq!(dated.short_version(), Some("gemma3-20261101"));
        let pulled = by(Some("gemma3:4b"), Some(DIGEST));
        assert_eq!(pulled.version.as_deref(), Some(DIGEST));
        assert_eq!(pulled.short_version(), Some("68ce51a83d9d"));
        let prefixed = by(None, Some(&format!("sha256:{DIGEST}")));
        assert_eq!(prefixed.short_version(), Some("68ce51a83d9d"));
        assert_eq!(pulled.model, "gemma3:4b");
        assert_eq!(pulled.written_at, Timestamp(0));
    }
}
