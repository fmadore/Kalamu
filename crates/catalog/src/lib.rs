//! The model catalogue: which providers and models exist, what each can do, the languages it
//! offers and what it costs.
//!
//! It is data, not code. A copy ships inside the app (`catalog.json`); the app can download a
//! newer one from the repository without a release, and [`Catalog::newest`] keeps whichever has
//! the higher revision. Every list is checked before it is used ([`Catalog::from_json`]). This
//! crate does no network or file I/O itself.

use std::collections::BTreeMap;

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
mod own;
mod release;
pub use checks::MAX_BYTES;
pub use choice::{
    AUDIOS, IMAGES, SetupChoice, TaskChoices, VIDEOS, merge_needs, needs_of, reads_input,
    vocabulary_of,
};
pub use cost::{CostEstimate, Workload, embedding_cost};
pub use decision::{DecisionEntry, DecisionModel, Resolution};
pub use length::{CHARS_PER_TOKEN, CHARS_PER_WORD, TooLong};
pub use lineage::ModelAlias;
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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ModelStatus {
    Stable,
    Preview,
    /// Still selectable but being retired; the app warns before it stops working.
    Deprecated,
}

/// Where a model stands among its provider's own, as the provider presents it: its most capable
/// (and dearest), the middle of its range, or its lightweight one. New job groups its model
/// lists by it. A class, not a ranking across providers: a dedicated OCR or speech model is
/// classed beside its provider's others, an offline one beside the other models of its family.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Tier {
    Top,
    /// What an entry that names no tier is read as; every bundled entry names one.
    #[default]
    Balanced,
    Light,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(untagged)]
#[ts(export)]
pub enum LanguageSupport {
    /// The literal string `"any"`.
    Any(String),
    List(Vec<LanguageCode>),
}

/// How many languages a model's API can be told: with more chosen than it takes, it detects the
/// language instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum LanguageHints {
    /// Every language chosen, for recordings that mix them.
    #[default]
    Several,
    /// A single language (Whisper, OpenAI's diarizing model).
    One,
    /// A single language, and none when speakers or timestamps are asked for (Voxtral 2; no
    /// model of the bundled catalogue since Voxtral 3, which takes both).
    OneWithoutTimestamps,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Pricing {
    pub input_per_mtok: Option<f64>,
    pub output_per_mtok: Option<f64>,
    pub per_minute: Option<f64>,
    pub per_page: Option<f64>,
    pub note: Option<String>,
    /// Input read from the provider's prompt cache; the normal input price when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub cached_input_per_mtok: Option<f64>,
    /// Input written to the prompt cache, where the provider charges for it (Claude).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub cache_write_per_mtok: Option<f64>,
    /// The share taken off every price through the provider's batch service (`0.5` for half
    /// price). Absent when the model has no batch service.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub batch_discount: Option<f64>,
    /// Input written to the prompt cache to be kept an hour rather than five minutes, as
    /// Claude's batches write it; `cache_write_per_mtok` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub cache_write_hour_per_mtok: Option<f64>,
    /// Higher prices for a request whose prompt is longer than a threshold, where the provider
    /// charges more for one (Claude Haiku 5.5 above 100,000 tokens): the whole request, its
    /// answer included, is then priced at these.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub long_prompt: Option<LongPrompt>,
}

/// A model's prices for a request whose prompt is longer than `above_input_tokens`
/// ([`Pricing::long_prompt`]). A cache price absent is the normal input price's equivalent: the
/// long input price.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LongPrompt {
    /// The prompt's tokens (cached ones included) past which these prices apply.
    #[ts(type = "number")]
    pub above_input_tokens: u64,
    pub input_per_mtok: f64,
    pub output_per_mtok: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub cached_input_per_mtok: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub cache_write_per_mtok: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub cache_write_hour_per_mtok: Option<f64>,
}

/// The prices one request is billed at, the long prompt's where it applies.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Rates {
    pub input: f64,
    pub output: f64,
    pub cached: f64,
    pub cache_write: f64,
    pub cache_write_hour: f64,
}

impl Pricing {
    /// No price of any kind: neither by the token, nor by the minute, nor by the page. A model
    /// of a server of the researcher's own given none in Settings.
    pub fn is_unset(&self) -> bool {
        self.input_per_mtok.is_none()
            && self.output_per_mtok.is_none()
            && self.per_minute.is_none()
            && self.per_page.is_none()
            && self.long_prompt.is_none()
    }

    /// Nothing to pay, by the token: what the engine prices a model at when it has no price and
    /// its work stays on this computer, as the engines inside Kalamu are priced in the list.
    pub fn nothing() -> Self {
        Self {
            input_per_mtok: Some(0.0),
            output_per_mtok: Some(0.0),
            ..Self::default()
        }
    }

    /// The prices of a request whose prompt is `input_tokens` long, cached tokens included:
    /// the long prompt's past its threshold. `None` for a model not priced by the token.
    pub(crate) fn rates(&self, input_tokens: f64) -> Option<Rates> {
        if let Some(long) = &self.long_prompt
            && input_tokens > long.above_input_tokens as f64
        {
            let write = long.cache_write_per_mtok.unwrap_or(long.input_per_mtok);
            return Some(Rates {
                input: long.input_per_mtok,
                output: long.output_per_mtok,
                cached: long.cached_input_per_mtok.unwrap_or(long.input_per_mtok),
                cache_write: write,
                cache_write_hour: long.cache_write_hour_per_mtok.unwrap_or(write),
            });
        }
        let (input, output) = (self.input_per_mtok?, self.output_per_mtok?);
        let write = self.cache_write_per_mtok.unwrap_or(input);
        Some(Rates {
            input,
            output,
            cached: self.cached_input_per_mtok.unwrap_or(input),
            cache_write: write,
            cache_write_hour: self.cache_write_hour_per_mtok.unwrap_or(write),
        })
    }

    /// The input and output prices of a request reading `input_tokens` tokens, as an estimate
    /// prices one.
    pub(crate) fn io(&self, input_tokens: f64) -> Option<(f64, f64)> {
        self.rates(input_tokens).map(|r| (r.input, r.output))
    }

    /// What is left to pay after the batch discount, in economy mode.
    fn batch_factor(&self, batch: bool) -> f64 {
        match self.batch_discount {
            Some(discount) if batch => (1.0 - discount).clamp(0.0, 1.0),
            _ => 1.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Limits {
    pub max_request_mb: Option<u32>,
    pub max_pages: Option<u32>,
    pub max_audio_minutes: Option<u32>,
    /// The most audio one request may hold when no speakers are asked, where the provider
    /// documents a longer reach without them than `max_audio_minutes` (Gemini Transcribe 1: 15
    /// minutes with speakers, hours without). A recording transcribed without speakers is then
    /// cut in pieces of four fifths of it, past the usual twenty minutes, as long as the
    /// pieces are written in Opus and stay well within `max_request_mb`. `None` for most: the
    /// one limit holds either way.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub max_audio_minutes_without_speakers: Option<u32>,
    /// The most the model writes in one answer, as its provider documents it; requests ask
    /// for all of it. `None` when the provider documents no limit: none is sent, and the
    /// model writes until it is done or its context is full.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub max_output_tokens: Option<u32>,
    /// The most the model reads in one request, as its provider documents it; where the
    /// provider documents one window for the request and the answer together, that window.
    /// A text surely longer is refused before the job starts ([`ModelInfo::too_long`]). `None`
    /// when the catalogue gives none: nothing is refused, and the provider says so itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub max_input_tokens: Option<u32>,
    /// For a decision model, the most questions one request takes; written in the catalogue
    /// file as its entry's `max_questions` ([`DecisionEntry`]). `None` for every other model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub max_questions: Option<u32>,
}

/// How much a model may think before it answers, in its provider's own words (`low`, `high`…).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Reasoning {
    /// The levels the model accepts, from least to most thinking.
    pub levels: Vec<String>,
    /// The provider's default, where it documents one; Kalamu always sends a level.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub default: Option<String>,
    /// The lowest level is suggested for every task, analyses included: a model of a server
    /// of the researcher's own, for which no run has yet shown a better level to start at.
    /// Absent, as in every catalogue the app ships or downloads, the rule of
    /// [`Reasoning::suggested`].
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub lowest_first: bool,
}

/// Every level providers use, from least to most thinking: a level asked of a model that lacks
/// it becomes the nearest one it has.
const REASONING_SCALE: &[&str] = &["none", "minimal", "low", "medium", "high", "xhigh", "max"];

fn rank(level: &str) -> usize {
    REASONING_SCALE
        .iter()
        .position(|l| *l == level)
        .unwrap_or(REASONING_SCALE.len() / 2)
}

impl Reasoning {
    /// The level suggested for a task. Reading a page, a recording or a text to correct or
    /// translate needs little thought, so the lowest; an analysis or a table of contents starts at `low`, or the
    /// lowest where the model has no `low`. The researcher can raise either.
    pub fn suggested(&self, task: Task) -> Option<&str> {
        let lowest = self.levels.first().map(String::as_str);
        if self.lowest_first {
            return lowest;
        }
        match task {
            Task::TextExtraction
            | Task::AudioTranscription
            | Task::TextCorrection
            | Task::Translation
            | Task::QuickDecision => lowest,
            Task::Analysis | Task::Contents => self
                .levels
                .iter()
                .find(|l| *l == "low")
                .map(String::as_str)
                .or(lowest),
        }
    }

    /// The level to send: the one chosen when the model has it, else the nearest it has (the
    /// lower of two equally near), else the suggestion for the task.
    pub fn level(&self, task: Task, chosen: Option<&str>) -> Option<String> {
        let Some(chosen) = chosen else {
            return self.suggested(task).map(str::to_string);
        };
        if self.levels.iter().any(|l| l == chosen) {
            return Some(chosen.to_string());
        }
        let want = rank(chosen);
        self.levels
            .iter()
            .min_by_key(|l| (rank(l).abs_diff(want), rank(l)))
            .cloned()
    }

    /// The least level the model has above `level`, if one is no higher than `at_most`: what an
    /// answer asked again with more thinking is sent.
    pub fn above(&self, level: &str, at_most: &str) -> Option<&str> {
        let (from, to) = (rank(level), rank(at_most));
        self.levels
            .iter()
            .map(String::as_str)
            .find(|l| rank(l) > from && rank(l) <= to)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ModelInfo {
    pub provider: ProviderId,
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    /// What it is for in a few words, shown whole in the model list; the description, shown
    /// under the chosen model, says the rest. Older builds ignore the field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub summary: Option<String>,
    pub tasks: Vec<Task>,
    /// MIME types the model reads.
    pub inputs: Vec<String>,
    pub languages: LanguageSupport,
    pub status: ModelStatus,
    /// Where it stands among its provider's models. Older builds ignore the field.
    #[serde(default)]
    pub tier: Tier,
    /// Tasks for which this is the app's default choice.
    #[serde(default)]
    pub recommended_for: Vec<Task>,
    /// Tasks for which this is chosen when the user switches to its provider: the model that
    /// suits most material, not the provider's first or most expensive.
    #[serde(default)]
    pub provider_default_for: Vec<Task>,
    /// Dedicated OCR and speech-to-text models take no instructions.
    #[serde(default = "yes")]
    pub accepts_prompt: bool,
    /// Can label who speaks in a transcription. Whisper cannot.
    #[serde(default = "yes")]
    pub speakers: bool,
    /// Can say when each passage of a transcription is spoken. GPT Transcribe answers in plain
    /// text and cannot, so New job does not offer timestamps for it. Older builds ignore the
    /// field.
    #[serde(default = "yes")]
    pub timestamps: bool,
    /// Uses the languages chosen for a job. Mistral OCR reads any language and takes none.
    #[serde(default = "yes")]
    pub takes_language: bool,
    /// Detects the language when none is chosen. Tesseract does not: New job asks for the
    /// document's languages instead of offering to detect them.
    #[serde(default = "yes")]
    pub detects_language: bool,
    /// How many of the chosen languages its API takes; the provider modules send them so.
    #[serde(default)]
    pub language_hints: LanguageHints,
    /// Its API is told only languages with a two-letter ISO 639-1 code (OpenAI's speech-to-text
    /// models); it detects the others.
    #[serde(default)]
    pub two_letter_codes: bool,
    /// For a model with `two_letter_codes`, the longer codes its API is documented to take as
    /// well (GPT Transcribe's `yue`, `zh-tw`). Older builds ignore the field.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub language_codes: Vec<String>,
    /// Reports where text sits on the page, which a searchable PDF and ALTO need.
    #[serde(default)]
    pub layout: bool,
    /// Takes a list of names and words to spell as written (Whisper's initial prompt, Voxtral's
    /// `context_bias`).
    #[serde(default)]
    pub vocabulary: bool,
    /// Can write the speech in English instead of the language spoken (Whisper, except Turbo,
    /// which was trained without translation).
    #[serde(default)]
    pub translates: bool,
    /// A top-tier model priced far above what transcription and extraction usually need; the
    /// interface says so when it is chosen.
    #[serde(default)]
    pub costly: bool,
    /// When its safety classifier refuses a request, the provider can answer it again with
    /// another of its models, on its own side (Claude's server-side fallback, which Fable,
    /// Opus and Sonnet have and Haiku has not). Absent, as in catalogues written before it, means no:
    /// this build never reads a catalogue older than the one it ships with ([`Catalog::newest`]).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub refusal_fallback: bool,
    /// Automatic prompt caching bills cache writes above the base input rate (Gemini 4 from
    /// 12 January 2027, at 1.25×) and accepts a request-level opt-out (`cacheControl.mode = "OFF"`).
    /// Kalamu's calls are single-turn with unique pages, documents or recordings, so the provider
    /// turns cache writes off for models that set this. Older builds ignore the field.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub disable_cache_writes: bool,
    /// The model its provider names as this one's replacement, from the same provider. A model
    /// with one is no longer offered for new work, but whatever names it (a pipeline, a job, a
    /// comparison) still finds its name, prices and settings, and runs it while the provider
    /// serves it. Older builds ignore the field and keep offering the model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub successor: Option<String>,
    /// Its provider no longer serves it: kept so that old jobs and pipelines still read, never
    /// sent.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub retired: bool,
    #[serde(default)]
    pub pricing: Pricing,
    #[serde(default)]
    pub limits: Limits,
    /// The thinking levels it accepts; `None` for a model that does not reason (an OCR or a
    /// speech-to-text model).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub reasoning: Option<Reasoning>,
    /// Recommended computer memory in gigabytes for an offline model (for example 8, 16, 32,
    /// 64): used to group curated offline models by memory tier in Settings and `kalamu-cli`.
    /// Older builds ignore the field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub recommended_memory_gb: Option<u32>,
    /// What the model thinks before it writes an ordinary page, in tokens at `low`, where
    /// measured against what its provider billed: an estimate counts it in place of the
    /// allowance every model gets (600), Gemini 4 thinking far more and GPT-6.2 far less. Older
    /// builds ignore the field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub page_thinking: Option<u32>,
    /// How finely a page sent as a picture is read, in its provider's words, where it is not
    /// the provider's usual setting: OpenAI's `original`, documented for OCR, which keeps the
    /// picture's own size. Older builds ignore the field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub image_detail: Option<String>,
    /// What a page sent as a picture (a photograph, a scan given as an image) is billed as, in
    /// input tokens, at the detail the model is sent, where its provider documents how pictures
    /// are counted: an estimate counts it in place of the allowance (1,100). Older builds
    /// ignore the field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub image_page_tokens: Option<u32>,
    /// The resolutions a researcher may choose for a decision model's pictures and PDF pages,
    /// the coarsest first, each with what a page is billed at it; `image_detail` is the default
    /// and `image_page_tokens` its count. Written in the catalogue file on a decision model's
    /// entry ([`DecisionEntry`]); empty for every other model, and for a model that offers no
    /// choice. Older builds ignore the field.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<Resolution>>")]
    pub resolutions: Vec<Resolution>,
    /// The value of `think` sent with each request, written for a model of a server of the
    /// researcher's own from what its server said (`false` for a model that thinks and takes
    /// `false`); `None`, nothing sent. Read only by such a server's provider; older builds
    /// ignore the field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub think: Option<bool>,
    /// Its server takes the reasoning level's own name as `think` (`low`, `medium`, `high`);
    /// otherwise `none` is sent as `think: false` and any other level as `think: true`. Written
    /// for a model of a server of the researcher's own from what its server said; older builds
    /// ignore the field.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub think_levels: bool,
    /// The longest side, in pixels, of a picture the model is sent: the engine makes a page
    /// smaller to fit before sending it. Written for a model of a server of the researcher's
    /// own; `None`, the picture as prepared. Older builds ignore the field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub image_max_side: Option<u32>,
    /// Its name and description in other interface languages, by language (`fr`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[ts(optional, as = "Option<BTreeMap<String, Translation>>")]
    pub translations: BTreeMap<String, Translation>,
}

fn yes() -> bool {
    true
}

impl ModelInfo {
    /// Whether the model can do a task: it is listed for the task providers see, and reads the
    /// task's input.
    pub fn does(&self, task: Task) -> bool {
        self.tasks.contains(&task.request_task()) && task.reads(&self.inputs)
    }

    /// What a request for a task sends: the reasoning level (the set-up's choice, or the
    /// suggestion), the model's whole output limit, and the abilities that shape its request,
    /// so that its provider never tells models apart by name.
    pub fn tuning(&self, task: Task, chosen: Option<&str>) -> kalamu_core::Tuning {
        kalamu_core::Tuning {
            reasoning: self.reasoning.as_ref().and_then(|r| r.level(task, chosen)),
            max_output_tokens: self.limits.max_output_tokens,
            refusal_fallback: self.refusal_fallback,
            speakers: self.speakers,
            no_prompt: !self.accepts_prompt,
            image_detail: self.image_detail.clone(),
            two_letter_codes: self.two_letter_codes,
            language_codes: self.language_codes.clone(),
            think: self.think,
            think_levels: self.think_levels,
            image_max_side: self.image_max_side,
            disable_cache_writes: self.disable_cache_writes,
        }
    }

    /// Whether it is offered for new work: neither replaced by a newer model nor retired.
    pub fn is_offered(&self) -> bool {
        self.successor.is_none() && !self.retired
    }

    /// Whether this is the app's default for a task; the analysis default serves the tasks made
    /// of analyses.
    pub fn is_recommended_for(&self, task: Task) -> bool {
        listed_for(&self.recommended_for, task)
    }

    /// Whether this is its provider's default for a task, read as `is_recommended_for` is.
    pub fn is_provider_default_for(&self, task: Task) -> bool {
        listed_for(&self.provider_default_for, task)
    }
}

/// Whether `task`, or the kind of call it makes, is among `tasks`.
fn listed_for(tasks: &[Task], task: Task) -> bool {
    tasks.contains(&task) || tasks.contains(&task.request_task())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LanguageInfo {
    pub code: LanguageCode,
    /// English name, used in prompts.
    pub name: String,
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
        let hosts = Self::read(BUNDLED)
            .map(|bundled| checks::hosts(&bundled))
            .unwrap_or_default();
        let problems = catalog.problems(&hosts);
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
            .filter(|m| m.tasks.contains(&Task::Analysis) && Task::merges(&m.inputs))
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
