//! Which model a new set-up starts with, and what a set-up as chosen sends: the rules New job
//! follows (`newDraft`, `providerDefault`, `toRequest` in the interface), written once here so
//! `kalamu-cli` and the app's starts (an interview's analysis, a screening) choose and send as New
//! job does. Which models suit a task is the catalogue's to say ([`ModelInfo::does`], its
//! recommended and provider defaults); this module only picks among them.

use std::collections::BTreeMap;

use kalamu_core::{
    ExportFormat, InputKind, MergeModel, ProviderId, QuestionSet, SCREENING_PRESET, SetupOptions,
    SetupRequest, SourceFile, Task, YOUTUBE_LINK,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{Catalog, ModelInfo, ProviderInfo};

mod ready;
#[cfg(test)]
mod tests;

pub use ready::{
    Blocker, CannotRun, LastOfflineChoice, Readiness, ResolvedSetups, ResolvedSetupsAsk,
    SetupBlocker, TaskChoicesAsk,
};

/// Any image format, as [`needs_of`] asks for one: the engine converts an image into one the
/// model reads.
pub const IMAGES: &str = "image/*";

/// Any audio format, as [`needs_of`] asks for one for a quick decision: the engine converts a
/// recording into one the model reads.
pub const AUDIOS: &str = "audio/*";

/// Any video file format (not a YouTube link), as [`needs_of`] asks for one for a quick decision:
/// video files go whole to a model that reads video, never split by Kalamu's audio-only FFmpeg.
pub const VIDEOS: &str = "video/*";

/// One model set-up as the researcher chose it (New job's `Draft`): before it is turned into
/// what is sent ([`Catalog::request`]), which keeps of it only what the model takes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SetupChoice {
    pub provider: ProviderId,
    pub model: String,
    pub preset_id: Option<String>,
    pub label: String,
    pub diarize: bool,
    pub timestamps: bool,
    /// Names and words to spell as written, one per line, for a model that takes them.
    pub vocabulary: String,
    /// Write the speech in English, for a model that can.
    pub translate: bool,
    /// How much the model thinks; `None` for the level suggested for the task.
    pub reasoning: Option<String>,
    /// For a table of contents, the model that combines the pages: any provider's.
    pub merge_provider: ProviderId,
    pub merge_model: String,
    /// For records, each page read with the last entry of the page before (#54).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub page_before: bool,
    /// For *Does it speak of my question?* (#51), the researcher's question; sent only with it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub question: Option<String>,
    /// For a text correction, each page's image sent with its text (#262).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub with_page: bool,
    /// For a translation, its glossary (#167), one term a line with its translation; sent only
    /// with it, each page with the terms it holds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub glossary: Option<String>,
    /// For a quick decision, the questions asked of each file; sent only with it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub questions: Option<QuestionSet>,
    /// For a quick decision, how finely pictures and PDF pages are read, among the resolutions
    /// its model offers; `None` for the model's default. Sent only with it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub resolution: Option<String>,
    /// For a quick decision, the name of the saved question set the questions came from, kept
    /// for provenance; sent only with it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub question_set: Option<String>,
}

/// What every chosen model must read, as the engine refuses a job otherwise (media's
/// `readable`): YouTube links; images when an image is among the sources, since a model that
/// reads text only fails on each of them; for an analysis, which reads a document whole, PDFs
/// when a PDF is among them. Nothing more for the other tasks, which read a PDF's text or pages.
pub fn needs_of(task: Task, sources: &[SourceFile]) -> Vec<String> {
    let has = |kind: InputKind| sources.iter().any(|s| s.kind == kind);
    if !sources.is_empty() && sources.iter().all(|s| s.kind == InputKind::YouTube) {
        return vec![YOUTUBE_LINK.to_string()];
    }
    let mut needs = Vec::new();
    if has(InputKind::YouTube) {
        needs.push(YOUTUBE_LINK.to_string());
    }
    if has(InputKind::Image) {
        needs.push(IMAGES.to_string());
    }
    if task == Task::QuickDecision && has(InputKind::Audio) {
        needs.push(AUDIOS.to_string());
    }
    if task == Task::QuickDecision && has(InputKind::Video) {
        needs.push(VIDEOS.to_string());
    }
    if task == Task::Analysis && has(InputKind::Pdf) {
        needs.push("application/pdf".to_string());
    }
    needs
}

/// Whether a model reads every input in `needs` for a task: a format it lists, or any
/// image/audio/video file for [`IMAGES`], [`AUDIOS`] and [`VIDEOS`] (excluding YouTube links
/// from [`VIDEOS`]).
pub fn reads_input(model: &ModelInfo, task: Task, needs: &[String]) -> bool {
    let inputs = model.inputs_for(task);
    needs.iter().all(|input| {
        if input == IMAGES {
            inputs.iter().any(|i| i.starts_with("image/"))
        } else if input == AUDIOS {
            inputs.iter().any(|i| i.starts_with("audio/"))
        } else if input == VIDEOS {
            inputs
                .iter()
                .any(|i| i.starts_with("video/") && i != YOUTUBE_LINK)
        } else {
            inputs.contains(input)
        }
    })
}

/// Everything a form needs to pick models for a task and its files (#498): returned once by
/// Rust when the task, files, kept-here restriction, keys or offline downloads change, never
/// recomputed in TypeScript.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TaskChoices {
    /// Input MIME types every chosen model must read (from `needs_of` merged with explicit needs).
    pub needs: Vec<String>,
    /// Providers offering at least one model for the task and inputs, in catalogue order.
    pub providers: Vec<ProviderId>,
    /// Offered model IDs per provider (`provider_id -> [model_id, ...]`), in catalogue order.
    pub offered: BTreeMap<String, Vec<String>>,
    /// Total number of offered models across all providers.
    pub offered_count: usize,
    /// Each provider's default model ID (`provider_id -> model_id`), preferring ready models.
    pub provider_defaults: BTreeMap<String, String>,
    /// The set-up a new job or comparison starts from (`Catalog::new_choice`, or the remembered
    /// offline model when applicable).
    pub first_choice: SetupChoice,
    /// Whether `first_choice` is usable right now and not in `used` (e.g. a second comparison
    /// model can be added).
    pub first_choice_fresh: bool,
    /// True when `first_choice` was moved onto the researcher's remembered offline model (#379).
    pub used_last_offline: bool,
    /// For `Task::Contents`: providers with offered merge models, in catalogue order.
    pub merge_providers: Vec<ProviderId>,
    /// For `Task::Contents`: offered merge model IDs per provider.
    pub merge_offered: BTreeMap<String, Vec<String>>,
    /// For `Task::Contents`: each provider's default (cheapest output) merge model ID.
    pub merge_defaults: BTreeMap<String, String>,
    /// The offered models, and the offered merge models, that cannot run now, each with why
    /// (`provider_id -> model_id -> reason`); a model offered and not listed here can run.
    pub cannot_run: BTreeMap<String, BTreeMap<String, CannotRun>>,
}

/// Combines source-derived requirements (`needs_of`) with explicit extra input requirements
/// (such as `video/x-youtube` in YouTube mode before links are added, or `text/plain` / `image/*`
/// in targeted dialogs).
pub fn merge_needs(task: Task, sources: &[SourceFile], extra: &[String]) -> Vec<String> {
    if extra.iter().any(|n| n == YOUTUBE_LINK) {
        return vec![YOUTUBE_LINK.to_string()];
    }
    let mut needs = needs_of(task, sources);
    for item in extra {
        if !needs.iter().any(|n| n == item) {
            needs.push(item.clone());
        }
    }
    needs
}

impl ProviderInfo {
    /// Whether this provider runs on this computer without sending anything elsewhere: a built-in
    /// offline engine or a server of the researcher's own at a local address (not behind a tunnel).
    pub fn stays_here(&self) -> bool {
        self.local || self.own.as_ref().is_some_and(|o| o.this_computer)
    }
}
/// The names and words typed, one a line, without blank lines or repeats; commas and semicolons
/// separate them too.
pub fn vocabulary_of(text: &str) -> String {
    let mut seen: Vec<String> = Vec::new();
    let mut out: Vec<&str> = Vec::new();
    for term in text.split(['\n', ',', ';']).map(str::trim) {
        let key = term.to_lowercase();
        if !term.is_empty() && !seen.contains(&key) {
            seen.push(key);
            out.push(term);
        }
    }
    out.join("\n")
}

impl Catalog {
    /// The catalogue restricted to providers that stay on this computer (for projects marked
    /// *Keep on this computer*, #282).
    pub fn on_this_computer(&self) -> Self {
        let kept = |provider: &ProviderId| {
            self.providers
                .iter()
                .any(|p| &p.id == provider && p.stays_here())
        };
        Self {
            providers: self
                .providers
                .iter()
                .filter(|p| p.stays_here())
                .cloned()
                .collect(),
            models: self
                .models
                .iter()
                .filter(|m| kept(&m.provider))
                .cloned()
                .collect(),
            decision_models: self
                .decision_models
                .iter()
                .filter(|m| kept(&m.0.provider))
                .cloned()
                .collect(),
            ..self.clone()
        }
    }

    /// Whether a model is offered for new work in a task: it does the task, and is neither
    /// replaced by a newer model nor retired. A set-up that already names another keeps it.
    pub fn offers(&self, task: Task, model: &ModelInfo) -> bool {
        model.does(task) && self.replacement(model).is_none() && !model.retired
    }

    /// The models offered for new work in a task that read `needs`, in catalogue order: the
    /// decision models for a quick decision, and for no other task.
    pub fn offered_for(&self, task: Task, needs: &[String]) -> Vec<&ModelInfo> {
        self.all_models()
            .filter(|m| self.offers(task, m) && reads_input(m, task, needs))
            .collect()
    }

    /// The model a new set-up starts with: among those `usable` (a key saved and, offline,
    /// downloaded), the recommended one first, then a provider's default, then any, avoiding
    /// those already `used` (`provider/model`) so a second set-up compares against something
    /// different; failing that, any usable model, then any offered one.
    pub fn first_choice(
        &self,
        task: Task,
        needs: &[String],
        usable: &dyn Fn(&ModelInfo) -> bool,
        used: &[String],
    ) -> Option<&ModelInfo> {
        let offered = self.offered_for(task, needs);
        let usable: Vec<&ModelInfo> = offered.iter().copied().filter(|m| usable(m)).collect();
        let fresh: Vec<&ModelInfo> = usable
            .iter()
            .copied()
            .filter(|m| !used.contains(&format!("{}/{}", m.provider.as_str(), m.id)))
            .collect();
        fresh
            .iter()
            .find(|m| m.is_recommended_for(task))
            .or_else(|| fresh.iter().find(|m| m.is_provider_default_for(task)))
            .or_else(|| fresh.first())
            .or_else(|| usable.iter().find(|m| m.is_recommended_for(task)))
            .or_else(|| usable.first())
            .or_else(|| offered.first())
            .copied()
    }

    /// The model chosen when the researcher switches to `provider`: its default for the task,
    /// else its first; one that can run first (an offline model already downloaded rather than
    /// its default not yet on this computer, #379).
    pub fn provider_choice(
        &self,
        task: Task,
        provider: &ProviderId,
        needs: &[String],
        usable: &dyn Fn(&ModelInfo) -> bool,
    ) -> Option<&ModelInfo> {
        let models: Vec<&ModelInfo> = self
            .offered_for(task, needs)
            .into_iter()
            .filter(|m| &m.provider == provider)
            .collect();
        let ready: Vec<&ModelInfo> = models.iter().copied().filter(|m| usable(m)).collect();
        let pick = |list: &[&'_ ModelInfo]| {
            list.iter()
                .find(|m| m.is_provider_default_for(task))
                .or_else(|| list.first())
                .map(|m| m.id.clone())
        };
        pick(&ready)
            .or_else(|| pick(&models))
            .and_then(|id| self.model(provider, &id))
    }

    /// The model that combines a table of contents' pages, offered when its pages' provider is
    /// chosen: that provider's cheapest per output token, so one key is enough. None for
    /// another task, which has no such step.
    pub fn merge_choice(&self, task: Task, provider: &ProviderId) -> Option<&ModelInfo> {
        self.merge_choice_usable(task, provider, &|_| true)
    }

    /// As [`Catalog::merge_choice`], preferring a model that is `usable` right now (for offline
    /// providers, one already downloaded rather than the first in catalogue order) before falling
    /// back to any offered merge model of `provider`.
    pub fn merge_choice_usable(
        &self,
        task: Task,
        provider: &ProviderId,
        usable: &dyn Fn(&ModelInfo) -> bool,
    ) -> Option<&ModelInfo> {
        if task != Task::Contents {
            return None;
        }
        let offered: Vec<&ModelInfo> = self
            .merge_models()
            .into_iter()
            .filter(|m| &m.provider == provider && self.replacement(m).is_none() && !m.retired)
            .collect();
        let ready: Vec<&ModelInfo> = offered.iter().copied().filter(|m| usable(m)).collect();
        let mut models = if ready.is_empty() { offered } else { ready };
        let price = |m: &ModelInfo| m.pricing.output_per_mtok.unwrap_or(f64::INFINITY);
        // Stable, as the interface sorted them: equal prices keep the catalogue's order.
        models.sort_by(|a, b| price(a).total_cmp(&price(b)));
        models.first().copied()
    }

    /// The model that combines a table of contents' pages when `provider`/`model` reads them.
    /// For cloud providers this is the provider's cheapest merge model (`merge_choice`); for
    /// built-in offline engines and the researcher's own servers, where models have no per-token
    /// price and are downloaded or loaded into memory individually, the chosen model combines
    /// its own pages whenever it can, avoiding an un-downloaded default or a mid-job model swap.
    pub fn merge_choice_for(
        &self,
        task: Task,
        provider: &ProviderId,
        model: &str,
    ) -> Option<&ModelInfo> {
        if task != Task::Contents {
            return None;
        }
        let local_or_own = self
            .provider(provider)
            .is_some_and(|p| p.local || p.own.is_some());
        if local_or_own
            && let Some(same) = self.merge_models().into_iter().find(|m| {
                &m.provider == provider
                    && m.id == model
                    && self.replacement(m).is_none()
                    && !m.retired
            })
        {
            return Some(same);
        }
        self.merge_choice(task, provider)
    }

    /// A new set-up, as New job opens one: [`Catalog::first_choice`]'s model, as
    /// [`Catalog::choice_of`] sets it up.
    pub fn new_choice(
        &self,
        task: Task,
        preset_id: Option<&str>,
        needs: &[String],
        usable: &dyn Fn(&ModelInfo) -> bool,
        used: &[String],
    ) -> SetupChoice {
        match self.first_choice(task, needs, usable, used) {
            Some(model) => self.choice_of(task, &model.provider, &model.id, preset_id),
            None => self.choice_of(task, &ProviderId::new(""), "", preset_id),
        }
    }

    /// A set-up of `model` as New job opens one: with `preset_id`, the speakers and their times
    /// asked for, and its combining model for a table of contents ([`Catalog::merge_choice_for`]).
    pub fn choice_of(
        &self,
        task: Task,
        provider: &ProviderId,
        model: &str,
        preset_id: Option<&str>,
    ) -> SetupChoice {
        let merge_model = self
            .merge_choice_for(task, provider, model)
            .map_or_else(String::new, |m| m.id.clone());
        SetupChoice {
            provider: provider.clone(),
            model: model.to_string(),
            preset_id: preset_id.map(str::to_string),
            label: String::new(),
            diarize: true,
            timestamps: true,
            vocabulary: String::new(),
            translate: false,
            reasoning: None,
            merge_provider: provider.clone(),
            merge_model,
            page_before: false,
            question: None,
            with_page: false,
            glossary: None,
            questions: None,
            resolution: None,
            question_set: None,
        }
    }

    /// What a set-up as chosen sends: only what its model takes. No prompt for a model that
    /// takes none; speakers and their times, names to spell and English for a transcription
    /// model that gives them; the page before for an analysis (the engine keeps it for records
    /// alone); the page's image for a correction by a model that reads images; the question for
    /// a set-up that follows *Does it speak of my question?*; a table of contents' combining
    /// model.
    pub fn request(&self, task: Task, choice: &SetupChoice) -> SetupRequest {
        let model = self.model(&choice.provider, &choice.model);
        let transcribes = task == Task::AudioTranscription;
        let accepts_prompt = model.is_none_or(|m| m.accepts_prompt);
        let vocabulary = if transcribes && model.is_some_and(|m| m.vocabulary) {
            vocabulary_of(&choice.vocabulary)
        } else {
            String::new()
        };
        let reads_images = model.is_some_and(|m| m.reads_images_for(task));
        let asks_question = task == Task::Analysis
            && choice.preset_id.as_deref() == Some(SCREENING_PRESET)
            && accepts_prompt;
        let question = choice
            .question
            .as_deref()
            .map(str::trim)
            .filter(|q| asks_question && !q.is_empty());
        let label = choice.label.trim();
        SetupRequest {
            // The saved set's name, for provenance alone: no cache key holds it.
            question_set: choice
                .question_set
                .as_deref()
                .map(str::trim)
                .filter(|n| task == Task::QuickDecision && !n.is_empty())
                .map(str::to_string),
            provider: choice.provider.clone(),
            model: choice.model.clone(),
            preset_id: choice.preset_id.clone().filter(|_| accepts_prompt),
            label: (!label.is_empty()).then(|| label.to_string()),
            options: SetupOptions {
                temperature: None,
                diarize: transcribes && choice.diarize && model.is_none_or(|m| m.speakers),
                timestamps: transcribes && choice.timestamps && model.is_none_or(|m| m.timestamps),
                speakers: None,
                reasoning: choice.reasoning.clone(),
                vocabulary: (!vocabulary.is_empty()).then_some(vocabulary),
                translate: transcribes && model.is_some_and(|m| m.translates) && choice.translate,
                question: question.map(str::to_string),
                themes: None,
                page_before: task == Task::Analysis && choice.page_before,
                counter_reading: false,
                with_page: task == Task::TextCorrection && choice.with_page && reads_images,
                glossary: choice
                    .glossary
                    .as_deref()
                    .filter(|_| task == Task::Translation)
                    .and_then(kalamu_core::glossary::settled),
                // A quick decision's questions and the resolution its pages are read at; the
                // engine checks the questions and settles the resolution when the job is made.
                questions: choice
                    .questions
                    .clone()
                    .filter(|_| task == Task::QuickDecision),
                resolution: choice
                    .resolution
                    .clone()
                    .filter(|_| task == Task::QuickDecision),
            },
            merge: (task == Task::Contents && !choice.merge_model.is_empty()).then(|| MergeModel {
                provider: choice.merge_provider.clone(),
                model: choice.merge_model.clone(),
            }),
        }
    }

    /// The formats to offer for set-ups of a task: a searchable PDF, ALTO and PAGE XML only when
    /// a chosen model reports where text sits on the page or a text correction reads a placed
    /// extraction (#262), subtitles of a translation only when it reads a transcript that kept
    /// its times. Without `sources` (a pipeline, whose texts come later) those formats stay, and
    /// the engine leaves them out of a job whose sources lack them.
    pub fn offered_formats(
        &self,
        task: Task,
        choices: &[SetupChoice],
        sources: Option<&[SourceFile]>,
    ) -> Vec<ExportFormat> {
        let placed = |s: &SourceFile| s.derived_from.as_ref().is_some_and(|d| d.placed);
        let timed = |s: &SourceFile| s.derived_from.as_ref().is_some_and(|d| d.timed);
        let layout = choices
            .iter()
            .any(|c| self.model(&c.provider, &c.model).is_some_and(|m| m.layout))
            || (task == Task::TextCorrection && sources.is_none_or(|s| s.iter().any(placed)));
        let times = sources.is_none_or(|s| task != Task::Translation || s.iter().any(timed));
        task.formats()
            .iter()
            .copied()
            .filter(|f| (!f.needs_layout() || layout) && (!f.needs_times() || times))
            .collect()
    }

    /// Moves `choice` onto the offline model last started for `task` when that model is still
    /// offered for `needs` and `usable` right now (#379); `None` otherwise.
    pub fn on_last_offline(
        &self,
        task: Task,
        choice: &SetupChoice,
        last_provider: &ProviderId,
        last_model: &str,
        needs: &[String],
        usable: &dyn Fn(&ModelInfo) -> bool,
    ) -> Option<SetupChoice> {
        let model = self
            .offered_for(task, needs)
            .into_iter()
            .find(|m| &m.provider == last_provider && m.id == last_model)?;
        if !usable(model) {
            return None;
        }
        let merge_model = self
            .merge_choice_for(task, &model.provider, &model.id)
            .map_or_else(String::new, |m| m.id.clone());
        Some(SetupChoice {
            provider: model.provider.clone(),
            model: model.id.clone(),
            merge_provider: model.provider.clone(),
            merge_model,
            ..choice.clone()
        })
    }

    /// Moves `choice` onto a provider in this catalogue when its provider (or merge provider) is
    /// absent from it (for example, a cloud set-up carried into a project kept on this computer,
    /// #282); `None` when `choice` already stays within this catalogue.
    pub fn within_catalog(
        &self,
        task: Task,
        choice: &SetupChoice,
        needs: &[String],
        usable: &dyn Fn(&ModelInfo) -> bool,
        used: &[String],
    ) -> Option<SetupChoice> {
        let listed = |provider: &ProviderId| {
            provider.as_str().is_empty() || self.providers.iter().any(|p| &p.id == provider)
        };
        if listed(&choice.provider)
            && (choice.merge_model.is_empty() || listed(&choice.merge_provider))
        {
            return None;
        }
        if listed(&choice.provider) {
            let merge_model = self
                .merge_choice_for(task, &choice.provider, &choice.model)
                .or_else(|| self.merge_choice_usable(task, &choice.provider, usable))
                .map_or_else(String::new, |m| m.id.clone());
            return Some(SetupChoice {
                merge_provider: choice.provider.clone(),
                merge_model,
                ..choice.clone()
            });
        }
        let next = self.new_choice(task, choice.preset_id.as_deref(), needs, usable, used);
        Some(SetupChoice {
            label: choice.label.clone(),
            vocabulary: choice.vocabulary.clone(),
            question: choice.question.clone(),
            glossary: choice.glossary.clone(),
            questions: choice.questions.clone(),
            question_set: choice.question_set.clone(),
            ..next
        })
    }

    /// Everything a form needs to pick models for `task` and `needs`, computed once (#498).
    /// `why_not` says why a model cannot run now, nothing for one that can.
    pub fn task_choices(
        &self,
        task: Task,
        needs: &[String],
        why_not: &dyn Fn(&ModelInfo) -> Option<CannotRun>,
        used: &[String],
        preset_id: Option<&str>,
        last_offline: Option<(&ProviderId, &str)>,
    ) -> TaskChoices {
        let usable = &|m: &ModelInfo| why_not(m).is_none();
        let all_offered = self.offered_for(task, needs);
        let mut cannot_run: BTreeMap<String, BTreeMap<String, CannotRun>> = BTreeMap::new();
        let mut note = |m: &ModelInfo| {
            if let Some(reason) = why_not(m) {
                cannot_run
                    .entry(m.provider.as_str().to_string())
                    .or_default()
                    .insert(m.id.clone(), reason);
            }
        };
        all_offered.iter().for_each(|m| note(m));
        let offered_count = all_offered.len();
        let mut providers = Vec::new();
        let mut offered = BTreeMap::new();
        let mut provider_defaults = BTreeMap::new();
        for p in &self.providers {
            let list: Vec<String> = all_offered
                .iter()
                .filter(|m| m.provider == p.id)
                .map(|m| m.id.clone())
                .collect();
            if list.is_empty() {
                continue;
            }
            if let Some(default_model) = self.provider_choice(task, &p.id, needs, usable) {
                provider_defaults.insert(p.id.as_str().to_string(), default_model.id.clone());
            }
            offered.insert(p.id.as_str().to_string(), list);
            providers.push(p.id.clone());
        }

        let base_choice = self.new_choice(task, preset_id, needs, usable, used);
        let (first_choice, used_last_offline) = match last_offline
            .and_then(|(lp, lm)| self.on_last_offline(task, &base_choice, lp, lm, needs, usable))
        {
            Some(moved) => (moved, true),
            None => (base_choice, false),
        };
        let first_key = format!("{}/{}", first_choice.provider.as_str(), first_choice.model);
        let first_choice_fresh = !first_choice.model.is_empty()
            && self
                .model(&first_choice.provider, &first_choice.model)
                .is_some_and(usable)
            && !used.contains(&first_key);

        let mut merge_providers = Vec::new();
        let mut merge_offered = BTreeMap::new();
        let mut merge_defaults = BTreeMap::new();
        if task == Task::Contents {
            let all_merge = self.merge_models();
            for p in &self.providers {
                let list: Vec<String> = all_merge
                    .iter()
                    .filter(|m| m.provider == p.id && self.replacement(m).is_none() && !m.retired)
                    .inspect(|m| note(m))
                    .map(|m| m.id.clone())
                    .collect();
                if list.is_empty() {
                    continue;
                }
                if let Some(default_merge) = self.merge_choice_usable(task, &p.id, usable) {
                    merge_defaults.insert(p.id.as_str().to_string(), default_merge.id.clone());
                }
                merge_offered.insert(p.id.as_str().to_string(), list);
                merge_providers.push(p.id.clone());
            }
        }

        TaskChoices {
            needs: needs.to_vec(),
            providers,
            offered,
            offered_count,
            provider_defaults,
            first_choice,
            first_choice_fresh,
            used_last_offline,
            merge_providers,
            merge_offered,
            merge_defaults,
            cannot_run,
        }
    }
}
