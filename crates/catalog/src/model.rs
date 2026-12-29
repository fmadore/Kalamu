//! One model's line in the catalogue: what it can do, its limits, its prices, how it takes
//! languages and reasoning, and where it stands in its provider's list.

use std::collections::BTreeMap;

use kalamu_core::{LanguageCode, ProviderId, Task};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{Resolution, Translation};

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
    pub(crate) fn batch_factor(&self, batch: bool) -> f64 {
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
    /// The most audio one request may hold when no speakers are asked, where a model reads
    /// further without them than `max_audio_minutes`. A recording transcribed without speakers
    /// is then cut in pieces of four fifths of it, past the usual twenty minutes, as long as the
    /// pieces are written in Opus and stay well within `max_request_mb`. `None` for most: the
    /// one limit holds either way. No model has a longer reach today: Gemini Transcribe 1, of
    /// which Google says it reads eight hours without speakers, left passages out of a piece of
    /// 46 minutes without a word of it (#687), and is held to the 15 it reads with them.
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

pub(crate) fn rank(level: &str) -> usize {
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

/// The licence of a model Kalamu does not ship but downloads when asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ModelLicence {
    pub name: String,
    /// Its publisher's page, where the licence and the model's own account of itself are.
    pub page: String,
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
    /// The material or the work it suits best, in one sentence, shown first wherever the model
    /// is described: every offline model has one, since its name says nothing of it. Older
    /// builds ignore the field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub good_for: Option<String>,
    /// What a model downloaded to this computer is published under, and its publisher's page.
    /// Every offline model has one. Older builds ignore the field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub licence: Option<ModelLicence>,
    pub tasks: Vec<Task>,
    /// The only tasks it is offered for, when it should not be given all that `tasks` stands
    /// for: a correction, a translation and a table of contents are made of analyses
    /// ([`Task::request_task`]), and a model trained to translate does only one of the four well.
    /// Empty, every one of them. Written here and not in `tasks`, where a release that does not
    /// know one of the names would refuse the whole list. Older builds ignore the field.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<Task>>")]
    pub only_for: Vec<Task>,
    /// MIME types the model reads, for any of its tasks.
    pub inputs: Vec<String>,
    /// The MIME types it reads for a task, where not all of `inputs`: written for a model of a
    /// server of the researcher's own, which earns each task, and what it reads for it, in a
    /// trial. Read through [`ModelInfo::inputs_for`]. Older builds ignore the field.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[ts(optional, as = "Option<BTreeMap<Task, Vec<String>>>")]
    pub inputs_by_task: BTreeMap<Task, Vec<String>>,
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
    /// Asked for its pages in blocks, each with its place, with the prompt it was trained with
    /// ([`kalamu_core::page_blocks`]): written for a model of a server of the researcher's own
    /// whose trial showed it, which then reports `layout` and takes no prompt of theirs. Read
    /// by the engine as a set-up is frozen; older builds ignore the field.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub page_blocks: bool,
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
    /// Whether the model can do a task: it is listed for the task providers see, is not kept
    /// for others, and reads the task's input.
    pub fn does(&self, task: Task) -> bool {
        self.tasks.contains(&task.request_task())
            && (self.only_for.is_empty() || self.only_for.contains(&task))
            && task.reads(self.inputs_for(task))
    }

    /// The tasks it is listed for, as a researcher reads them: those it is kept for, when it is.
    pub fn listed_tasks(&self) -> &[Task] {
        if self.only_for.is_empty() {
            &self.tasks
        } else {
            &self.only_for
        }
    }

    /// The MIME types it reads for a task, or for the task it is made of
    /// ([`Task::request_task`]).
    pub fn inputs_for(&self, task: Task) -> &[String] {
        self.inputs_by_task
            .get(&task.request_task())
            .unwrap_or(&self.inputs)
    }

    /// Whether it reads pictures for a task.
    pub fn reads_images_for(&self, task: Task) -> bool {
        self.inputs_for(task)
            .iter()
            .any(|i| i.starts_with("image/"))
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
