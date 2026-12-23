//! The model catalogue: which providers and models exist, what each can do, the languages it
//! offers and what it costs.
//!
//! It is data, not code. A copy ships inside the app (`catalog.json`); the app can download a
//! newer one from the repository without a release, and [`Catalog::newest`] keeps whichever has
//! the higher revision. Every list is checked before it is used ([`Catalog::from_json`]). This
//! crate does no network or file I/O itself.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use kalamu_core::{EmbeddingModel, LanguageCode, ProviderId, Task};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use ts_rs::TS;

mod checks;
mod choice;
mod cost;
mod decision;
mod length;
mod lineage;
mod model;
mod own;
mod release;
pub use checks::MAX_BYTES;
pub use choice::{
    AUDIOS, Blocker, CannotRun, IMAGES, LastOfflineChoice, Readiness, ResolvedSetups,
    ResolvedSetupsAsk, SetupBlocker, SetupChoice, TaskChoices, TaskChoicesAsk, VIDEOS, merge_needs,
    needs_of, reads_input, vocabulary_of,
};
pub use cost::{CostEstimate, Workload, embedding_cost};
pub use decision::{DecisionEntry, DecisionModel, Resolution};
pub use length::{CHARS_PER_TOKEN, CHARS_PER_WORD, TooLong};
pub use lineage::ModelAlias;
pub use model::{
    LanguageHints, LanguageSupport, Limits, LongPrompt, ModelInfo, ModelLicence, ModelStatus,
    Pricing, Reasoning, Tier,
};
pub use own::here::OllamaHere;
pub use own::suggested::{
    OLLAMA_SUGGESTED, OllamaSuggestions, SuggestedModel, SuggestedTask, Suggestion, fits_memory,
    ollama_suggested, ollama_suggested_without, ollama_suggestion, ollama_suggestions,
};
pub use own::{
    Apart, DECISION_QUESTIONS, DEFAULT_IMAGE_SIDE, Dialect, DraftError, FoundServer,
    FoundServerModel, ID_PREFIX, IMAGE_SIDES, KeyFrom, MOST_AT_ONCE, ModelDraft, ModelTrial,
    OwnInfo, OwnModel, OwnServer, OwnServers, OwnServersError, OwnTrial, SERVER_MEMORY_GB, Saved,
    ServerDraft, ServerProblem, TrialModel, TrialReason, TrialServer, Trials, is_own_id,
};
pub use release::{Release, Version};

/// The catalogue shipped with this build.
pub const BUNDLED: &str = include_str!("../catalog.json");

/// Where the app looks for a newer catalogue.
pub const UPDATE_URL: &str =
    "https://raw.githubusercontent.com/fmadore/Kalamu/main/crates/catalog/catalog.json";

/// Catalogue files this build understands.
const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Catalog {
    pub schema_version: u32,
    /// `YYYY-MM-DD`: the day the prices were last checked, shown in Settings. Builds older
    /// than `revision` keep the later of two days; this one compares revisions.
    pub updated: String,
    /// Raised by one with every change to the file, never lowered or reset: of two lists, the
    /// one with the higher revision wins, so a correction made the same day arrives. A list
    /// written before the number reads as revision 0, below every list that carries one.
    #[serde(default)]
    pub revision: u32,
    #[serde(default)]
    pub notes: String,
    /// The version of Kalamu last released (`1.5.0`), from which a copy installed from the
    /// releases page learns that a newer one is out ([`Catalog::newer_release`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub latest_version: Option<String>,
    /// Approximate units of each display currency per 1 US dollar (`EUR`, `GBP`, `CAD`, `CHF`,
    /// `AUD`…), checked on `updated`. Used only to show amounts in the currency the researcher
    /// chose; prices, ceilings and the spending ledger stay in US dollars. Absent from catalogues
    /// written before them, which fall back to US dollars; older builds ignore this field.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[ts(optional, as = "Option<BTreeMap<String, f64>>")]
    pub exchange_rates: BTreeMap<String, f64>,
    pub providers: Vec<ProviderInfo>,
    pub models: Vec<ModelInfo>,
    /// Ids the catalogue once gave a model it now lists under another (a corrected spelling),
    /// so that a pipeline saved with the old one still finds it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<ModelAlias>>")]
    pub aliases: Vec<ModelAlias>,
    /// The models that turn texts into vectors, for a project's search by meaning and its map
    /// of documents: a list of their own, never among the job models above, so New job never
    /// offers one. Absent from catalogues written before them, which read as listing none; a
    /// build older than the list ignores it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<EmbeddingModel>>")]
    pub embedding_models: Vec<EmbeddingModel>,
    /// The models that answer a quick decision's closed questions with probabilities: a list
    /// of their own, never among the job models above, which releases 1.0.0 to 1.10.1 would
    /// refuse for a task they do not know. In memory each is a model that does
    /// [`Task::QuickDecision`] and nothing else, found by the lookups that find job models
    /// ([`Catalog::all_models`]). Absent from catalogues written before them, which read as
    /// listing none; a build older than the list ignores it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<DecisionEntry>>")]
    pub decision_models: Vec<DecisionModel>,
    /// Languages offered for models that accept any language, with English names for prompts.
    /// The interface shows names in its own language.
    pub languages: Vec<LanguageInfo>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProviderInfo {
    pub id: ProviderId,
    pub name: String,
    /// Where users create an API key.
    pub key_url: String,
    /// A prefix every key starts with, to catch keys pasted for the wrong provider.
    pub key_prefix: Option<String>,
    /// Runs inside Kalamu on this PC: needs no key and sends nothing anywhere. False for a
    /// server of the researcher's own, even at a local address: `own` says where it is.
    #[serde(default)]
    pub local: bool,
    /// The name in other interface languages, by language (`fr`); English is `name`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[ts(optional, as = "Option<BTreeMap<String, Translation>>")]
    pub translations: BTreeMap<String, Translation>,
    /// A server of the researcher's own ([`Catalog::with_servers`]): its address and how it is
    /// reached. Never in a list the app ships or downloads, which is refused if it names one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub own: Option<OwnInfo>,
}

/// A provider's or model's words in another interface language; what is missing stays in
/// English. The catalogue is data refreshed from the repository, so its words cannot live in
/// the interface's translation files.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Translation {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub summary: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub good_for: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LanguageInfo {
    pub code: LanguageCode,
    /// English name, used in prompts.
    pub name: String,
    /// Offered only for a model whose own list names it: a kind of print one model has data for
    /// (Hebrew in older type), which means nothing to a model that reads any language. Older
    /// builds ignore the field.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub named_only: bool,
}

#[derive(Debug, Error)]
pub enum CatalogError {
    #[error("The model catalogue could not be read: {0}")]
    Invalid(String),
    #[error("This model catalogue needs a newer version of Kalamu")]
    TooNew,
    /// Read, but failing the checks of sense: the problems, in English, for the logs.
    #[error("The model catalogue failed its checks: {0}")]
    Refused(String),
}

/// The hosts of the key pages the list shipped with this build names, the only hosts a list's
/// links may be on: the bundled list never changes while the app runs, so it is read for them
/// once.
fn bundled_hosts() -> &'static BTreeSet<String> {
    static HOSTS: OnceLock<BTreeSet<String>> = OnceLock::new();
    HOSTS.get_or_init(|| {
        Catalog::read(BUNDLED)
            .map(|bundled| checks::hosts(&bundled))
            .unwrap_or_default()
    })
}

impl Catalog {
    pub fn bundled() -> Self {
        // The bundled file is checked by a test, so failing here means a broken build.
        Self::from_json(BUNDLED).unwrap_or_else(|_| Self::empty())
    }

    /// Reads a list and checks it, the bundled one and a downloaded one alike: no larger than
    /// [`MAX_BYTES`], a schema this build knows, and nothing that makes no sense (no model, a
    /// negative price, a successor or an alias that names no model, a key page on a host the
    /// bundled list does not name…). A model whose status, tier or way of taking languages this
    /// build does not know is hidden rather than refusing the list, and so is a task.
    pub fn from_json(json: &str) -> Result<Self, CatalogError> {
        let catalog = Self::read(json)?;
        let problems = catalog.problems(bundled_hosts());
        if problems.is_empty() {
            Ok(catalog)
        } else {
            Err(CatalogError::Refused(problems.join("; ")))
        }
    }

    /// Reads a list leniently, without its checks of sense.
    fn read(json: &str) -> Result<Self, CatalogError> {
        if json.len() > MAX_BYTES {
            return Err(CatalogError::Refused(format!(
                "larger than {MAX_BYTES} bytes"
            )));
        }
        let mut value: serde_json::Value =
            serde_json::from_str(json).map_err(|e| CatalogError::Invalid(e.to_string()))?;
        // A newer schema may be written in any way: refused before it is read further.
        let schema = value
            .get("schema_version")
            .and_then(serde_json::Value::as_u64);
        if schema.is_some_and(|v| v > u64::from(SCHEMA_VERSION)) {
            return Err(CatalogError::TooNew);
        }
        let hidden = checks::hide_unknown(&mut value);
        let mut catalog: Catalog =
            serde_json::from_value(value).map_err(|e| CatalogError::Invalid(e.to_string()))?;
        catalog.forget_hidden(&hidden);
        Ok(catalog)
    }

    /// Whether this list replaces `other`: a higher revision.
    pub fn is_newer_than(&self, other: &Self) -> bool {
        self.revision > other.revision
    }

    fn empty() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            updated: String::new(),
            revision: 0,
            notes: String::new(),
            latest_version: None,
            exchange_rates: BTreeMap::new(),
            providers: Vec::new(),
            models: Vec::new(),
            aliases: Vec::new(),
            embedding_models: Vec::new(),
            decision_models: Vec::new(),
            languages: Vec::new(),
        }
    }

    /// The more recent of the bundled catalogue and a downloaded one, by revision, ignoring a
    /// download this build cannot read or that fails its checks.
    pub fn newest(downloaded: Option<&str>) -> Self {
        let bundled = Self::bundled();
        match downloaded.and_then(|json| Self::from_json(json).ok()) {
            Some(other) if other.is_newer_than(&bundled) => other,
            _ => bundled,
        }
    }

    pub fn provider(&self, id: &ProviderId) -> Option<&ProviderInfo> {
        self.providers.iter().find(|p| &p.id == id)
    }

    /// Models that can do a task, in catalogue order (recommended first within a provider),
    /// those replaced or retired included: New job offers them only to a set-up that already
    /// names one. A table of contents, a correction and a translation are made of analyses, so
    /// they take the analysis models that read their input: pages, or text. A quick decision
    /// takes the decision models alone.
    pub fn models_for(&self, task: Task) -> Vec<&ModelInfo> {
        self.all_models().filter(|m| m.does(task)).collect()
    }

    /// Models that can combine a table of contents' pages: analysis models that read text.
    pub fn merge_models(&self) -> Vec<&ModelInfo> {
        self.models
            .iter()
            .filter(|m| {
                m.tasks.contains(&Task::Analysis) && Task::merges(m.inputs_for(Task::Analysis))
            })
            .collect()
    }

    /// The app's default model for a task, preferring providers the user has a key for.
    pub fn recommended(&self, task: Task, available: &[ProviderId]) -> Option<&ModelInfo> {
        let candidates: Vec<&ModelInfo> = self
            .models_for(task)
            .into_iter()
            .filter(|m| m.is_offered())
            .filter(|m| available.is_empty() || available.contains(&m.provider))
            .collect();
        candidates
            .iter()
            .find(|m| m.is_recommended_for(task))
            .or_else(|| candidates.first())
            .copied()
    }

    /// The embedding models, in catalogue order: those of the cloud providers, then those run on
    /// this computer.
    pub fn embedding_models(&self) -> &[EmbeddingModel] {
        &self.embedding_models
    }

    /// An embedding model by its provider and id.
    pub fn embedding_model(&self, provider: &ProviderId, id: &str) -> Option<&EmbeddingModel> {
        self.embedding_models
            .iter()
            .find(|m| &m.provider == provider && m.id == id)
    }

    /// Units of `currency` (ISO 4217 code, case-insensitive) per 1 US dollar, as listed in this
    /// catalogue: `Some(1.0)` for `USD`, `None` when the catalogue carries no rate for it.
    pub fn exchange_rate(&self, currency: &str) -> Option<f64> {
        let code = currency.trim().to_ascii_uppercase();
        if code == "USD" {
            return Some(1.0);
        }
        self.exchange_rates
            .get(&code)
            .copied()
            .filter(|r| r.is_finite() && *r > 0.0)
    }

    /// English name of a language, for prompts; the code itself when unknown.
    pub fn language_name(&self, code: &LanguageCode) -> String {
        self.languages
            .iter()
            .find(|l| &l.code == code)
            .map(|l| l.name.clone())
            .unwrap_or_else(|| code.as_str().to_string())
    }
}

#[cfg(test)]
mod tests;
