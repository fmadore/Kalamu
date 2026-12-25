//! The decision models: those that answer a quick decision's closed questions with
//! probabilities ([`kalamu_core::decision`]).
//!
//! They are a list of their own in the catalogue file, `decision_models`, never entries of
//! `models` with a new task: releases 1.0.0 to 1.10.1 refuse a list whose `models` name a task
//! they do not know, and every release ignores a top-level list it does not know, as it ignores
//! `embedding_models` ([decision](../../../docs/decisions/2026-12-16-quick-decision-types.md)).
//! In memory each entry is a [`ModelInfo`] that does [`Task::QuickDecision`] and nothing else,
//! so the catalogue's lookups and queries ([`Catalog::model`], [`Catalog::models_for`], prices)
//! find it as they find a job model, and no other model answers for a quick decision.

use std::collections::{BTreeMap, BTreeSet};

use kalamu_core::{ProviderId, Task};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{
    Catalog, LanguageHints, LanguageSupport, Limits, ModelInfo, ModelLicence, ModelStatus, Pricing,
    Tier, Translation,
};

/// A decision model as the catalogue file writes it: what `models` entries say where it
/// applies, and the most questions one request takes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DecisionEntry {
    pub provider: ProviderId,
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub summary: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub good_for: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub licence: Option<ModelLicence>,
    /// MIME types the model reads.
    pub inputs: Vec<String>,
    pub status: ModelStatus,
    #[serde(default)]
    pub tier: Tier,
    /// The app's default choice for a quick decision.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub recommended: bool,
    /// Chosen when the researcher switches to its provider for a quick decision.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub provider_default: bool,
    /// US dollars per million input tokens; a decision model writes nothing to pay for. `None`
    /// for a model not priced.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub input_price: Option<f64>,
    /// The most questions one request takes (Google's Decisions API 1,000, Ollama 64): a
    /// question set longer than this is refused before the job starts.
    pub max_questions: u32,
    #[serde(default)]
    pub limits: Limits,
    /// The resolutions a researcher may choose for its pictures and PDF pages, the coarsest
    /// first, each with what a page is billed at it; none for a model that offers no choice.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<Resolution>>")]
    pub resolutions: Vec<Resolution>,
    /// The resolution a set-up starts at, one of `resolutions`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub resolution: Option<String>,
    /// The model its provider names as this one's replacement, another decision model of the
    /// same provider, as `models` entries name one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub successor: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub retired: bool,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[ts(optional, as = "Option<BTreeMap<String, Translation>>")]
    pub translations: BTreeMap<String, Translation>,
}

/// A resolution a decision model's pictures and PDF pages may be read at, in its provider's
/// words, and what one page is billed at it, in input tokens, as its provider documents it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Resolution {
    pub name: String,
    pub page_tokens: u32,
}

/// A decision model in memory: the model as the catalogue's lookups know models, read from and
/// written as a [`DecisionEntry`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(from = "DecisionEntry", into = "DecisionEntry")]
#[ts(export, as = "DecisionEntry")]
pub struct DecisionModel(pub ModelInfo);

impl DecisionModel {
    /// The most questions one request to it takes.
    pub fn max_questions(&self) -> u32 {
        self.0.limits.max_questions.unwrap_or_default()
    }
}

fn only_decision(listed: bool) -> Vec<Task> {
    if listed {
        vec![Task::QuickDecision]
    } else {
        Vec::new()
    }
}

impl From<DecisionEntry> for DecisionModel {
    fn from(e: DecisionEntry) -> Self {
        Self(ModelInfo {
            provider: e.provider,
            id: e.id,
            name: e.name,
            description: e.description,
            summary: e.summary,
            good_for: e.good_for,
            licence: e.licence,
            tasks: vec![Task::QuickDecision],
            inputs: e.inputs,
            inputs_by_task: Default::default(),
            languages: LanguageSupport::Any("any".into()),
            status: e.status,
            tier: e.tier,
            recommended_for: only_decision(e.recommended),
            provider_default_for: only_decision(e.provider_default),
            // It reads the questions, never a prompt.
            accepts_prompt: false,
            speakers: false,
            timestamps: false,
            takes_language: false,
            detects_language: false,
            language_hints: LanguageHints::default(),
            two_letter_codes: false,
            language_codes: Vec::new(),
            layout: false,
            page_blocks: false,
            vocabulary: false,
            translates: false,
            costly: false,
            refusal_fallback: false,
            disable_cache_writes: false,
            successor: e.successor,
            retired: e.retired,
            // Input only: a decision writes no text to pay for.
            pricing: Pricing {
                input_per_mtok: e.input_price,
                output_per_mtok: e.input_price.map(|_| 0.0),
                ..Pricing::default()
            },
            limits: Limits {
                max_questions: Some(e.max_questions),
                ..e.limits
            },
            reasoning: None,
            recommended_memory_gb: None,
            page_thinking: None,
            // The default resolution, and what a page is billed at it.
            image_page_tokens: e
                .resolutions
                .iter()
                .find(|r| e.resolution.as_ref() == Some(&r.name))
                .map(|r| r.page_tokens),
            image_detail: e.resolution,
            resolutions: e.resolutions,
            think: None,
            think_levels: false,
            image_max_side: None,
            translations: e.translations,
        })
    }
}

impl From<DecisionModel> for DecisionEntry {
    fn from(DecisionModel(m): DecisionModel) -> Self {
        let max_questions = m.limits.max_questions.unwrap_or_default();
        Self {
            provider: m.provider,
            id: m.id,
            name: m.name,
            description: m.description,
            summary: m.summary,
            good_for: m.good_for,
            licence: m.licence,
            inputs: m.inputs,
            status: m.status,
            tier: m.tier,
            recommended: m.recommended_for.contains(&Task::QuickDecision),
            provider_default: m.provider_default_for.contains(&Task::QuickDecision),
            input_price: m.pricing.input_per_mtok,
            max_questions,
            limits: Limits {
                max_questions: None,
                ..m.limits
            },
            resolutions: m.resolutions,
            resolution: m.image_detail,
            successor: m.successor,
            retired: m.retired,
            translations: m.translations,
        }
    }
}

impl ModelInfo {
    /// The resolution a set-up of this model sends: `chosen` when the model offers it, else its
    /// default; `None` for a model that offers no choice.
    pub fn resolution(&self, chosen: Option<&str>) -> Option<String> {
        chosen
            .filter(|c| self.resolutions.iter().any(|r| r.name == *c))
            .map(str::to_string)
            .or_else(|| {
                self.image_detail
                    .clone()
                    .filter(|_| !self.resolutions.is_empty())
            })
    }

    /// What one picture or PDF page is billed at `resolution`, in input tokens, where the
    /// catalogue says; the default's for a resolution it does not offer.
    pub fn page_tokens_at(&self, resolution: Option<&str>) -> Option<u32> {
        self.resolutions
            .iter()
            .find(|r| Some(r.name.as_str()) == resolution)
            .map(|r| r.page_tokens)
            .or(self.image_page_tokens)
    }
}

impl Catalog {
    /// Every model the catalogue's lookups know: the job models, then the decision models.
    pub fn all_models(&self) -> impl Iterator<Item = &ModelInfo> {
        self.models
            .iter()
            .chain(self.decision_models.iter().map(|d| &d.0))
    }

    /// The catalogue as the interface is handed it: the decision models among the job models,
    /// each as the lookups know it (a model that does [`Task::QuickDecision`] alone), so New
    /// job's model choice, prices and names find them as they find every other model, and no
    /// list of its own left to read. Never written to a file: a list written so would be
    /// refused by releases 1.0.0 to 1.10.1.
    pub fn for_interface(mut self) -> Self {
        let decided = std::mem::take(&mut self.decision_models);
        self.models.extend(decided.into_iter().map(|d| d.0));
        self
    }

    /// The decision models, in catalogue order.
    pub fn decision_models(&self) -> &[DecisionModel] {
        &self.decision_models
    }

    /// A decision model by its provider and id.
    pub fn decision_model(&self, provider: &ProviderId, id: &str) -> Option<&DecisionModel> {
        self.decision_models
            .iter()
            .find(|m| &m.0.provider == provider && m.0.id == id)
    }
}

/// What the checks of sense found of the decision models ([`problems`]).
pub(crate) struct Checked<'a> {
    pub problems: Vec<String>,
    /// The job models' and the decision models' ids, by provider: what an alias may name.
    pub models: BTreeSet<(&'a str, &'a str)>,
}

/// The decision models' problems of sense, as [`Catalog::problems`] finds the job models':
/// each names a provider the list knows; is listed once, under an id no job model has; has an
/// id, a name and the files it reads; takes at least one question; has no negative price nor a
/// limit of 0; names a successor among the decision models of its provider, in a line that
/// ends; and is recommended only while offered. `models` are the job models' ids.
pub(crate) fn problems<'a>(
    catalog: &'a Catalog,
    providers: &BTreeSet<&str>,
    models: &BTreeSet<(&'a str, &'a str)>,
) -> Checked<'a> {
    let mut problems = Vec::new();
    let mut all = models.clone();
    let mut decided = BTreeSet::new();
    for DecisionModel(model) in &catalog.decision_models {
        let at = format!("decision model {}/{}", model.provider, model.id);
        let id = (model.provider.as_str(), model.id.as_str());
        if !providers.contains(id.0) {
            problems.push(format!("{at} names an unknown provider"));
        }
        if !all.insert(id) {
            problems.push(format!("{at} is listed twice, or is a job model's id"));
        }
        decided.insert(id);
        if model.id.trim().is_empty() || model.name.trim().is_empty() {
            problems.push(format!("{at} has no id or no name"));
        }
        if model.inputs.is_empty() || model.inputs.iter().any(|i| !i.contains('/')) {
            problems.push(format!(
                "{at} reads no type of file, or one written without a '/'"
            ));
        }
        if model.limits.max_questions.is_none_or(|n| n == 0) {
            problems.push(format!("{at}: max_questions is 0"));
        }
        if model
            .pricing
            .input_per_mtok
            .is_some_and(|v| !v.is_finite() || v < 0.0)
        {
            problems.push(format!("{at}: input_price is negative or not a number"));
        }
        let l = &model.limits;
        for (name, limit) in [
            ("max_request_mb", l.max_request_mb),
            ("max_pages", l.max_pages),
            ("max_audio_minutes", l.max_audio_minutes),
            ("max_input_tokens", l.max_input_tokens),
        ] {
            if limit == Some(0) {
                problems.push(format!("{at}: {name} is 0"));
            }
        }
        if !model.recommended_for.is_empty() && !model.is_offered() {
            problems.push(format!("{at}: recommended while no longer offered"));
        }
        problems.extend(resolution_problems(&at, model));
    }
    for DecisionModel(model) in &catalog.decision_models {
        let Some(successor) = &model.successor else {
            continue;
        };
        let at = format!("decision model {}/{}", model.provider, model.id);
        if successor == &model.id
            || !decided.contains(&(model.provider.as_str(), successor.as_str()))
        {
            problems.push(format!(
                "{at}: successor {successor} is not another decision model it lists"
            ));
        } else if !catalog.line_ends(model) {
            problems.push(format!("{at}: its line of successors loops"));
        }
    }
    Checked {
        problems,
        models: all,
    }
}

/// A decision model's resolutions that cannot be used: each named once and billed something,
/// and its default one of them; a default with nothing to choose from.
fn resolution_problems(at: &str, model: &ModelInfo) -> Vec<String> {
    let mut problems = Vec::new();
    let resolutions = &model.resolutions;
    for (i, r) in resolutions.iter().enumerate() {
        if r.name.trim().is_empty() || resolutions[..i].iter().any(|o| o.name == r.name) {
            problems.push(format!(
                "{at}: a resolution has no name, or one named twice"
            ));
        }
        if r.page_tokens == 0 {
            problems.push(format!("{at}: resolution {} bills no tokens", r.name));
        }
    }
    match &model.image_detail {
        Some(default) if !resolutions.iter().any(|r| &r.name == default) => {
            problems.push(format!(
                "{at}: resolution {default} is not among its resolutions"
            ));
        }
        None if !resolutions.is_empty() => {
            problems.push(format!("{at}: resolutions without a default resolution"));
        }
        _ => {}
    }
    problems
}

#[cfg(test)]
mod tests;
