//! Which model a set-up starts with, among those offered for its task and files, and a set-up
//! moved onto another when its own is not to be had.

use kalamu_core::{ProviderId, Task};

use super::{CannotRun, SetupChoice, reads_input};
use crate::{Catalog, ModelInfo};

/// Of `models`, the one suggested for the task: the recommended one, then a provider's default,
/// then the first.
fn suggested<'a>(task: Task, models: &[&'a ModelInfo]) -> Option<&'a ModelInfo> {
    models
        .iter()
        .find(|m| m.is_recommended_for(task))
        .or_else(|| models.iter().find(|m| m.is_provider_default_for(task)))
        .or_else(|| models.first())
        .copied()
}

impl Catalog {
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
            .filter(|m| !self.is_used(m, used))
            .collect();
        suggested(task, &fresh).or_else(|| {
            usable
                .iter()
                .find(|m| m.is_recommended_for(task))
                .or_else(|| usable.first())
                .or_else(|| offered.first())
                .copied()
        })
    }

    /// Whether `model` is among those `used` (`provider/model`), under the id the catalogue
    /// writes now or one it once gave it: a job keeps the id it was made with.
    pub(super) fn is_used(&self, model: &ModelInfo, used: &[String]) -> bool {
        used.iter()
            .filter_map(|u| u.split_once('/'))
            .any(|(p, id)| {
                p == model.provider.as_str() && self.canonical_id(&model.provider, id) == model.id
            })
    }

    /// The model finished work is compared with when every one that can run now is among those it
    /// `used` ([`super::TaskChoicesAsk::another_model`]): one a key or a download would let run,
    /// before one nothing here runs. None when every model offered was used.
    pub(super) fn unused_model(
        &self,
        task: Task,
        needs: &[String],
        why_not: &dyn Fn(&ModelInfo) -> Option<CannotRun>,
        used: &[String],
    ) -> Option<&ModelInfo> {
        let fresh: Vec<&ModelInfo> = self
            .offered_for(task, needs)
            .into_iter()
            .filter(|m| !self.is_used(m, used))
            .collect();
        let within_reach: Vec<&ModelInfo> = fresh
            .iter()
            .copied()
            .filter(|m| why_not(m) != Some(CannotRun::Unavailable))
            .collect();
        suggested(task, &within_reach).or_else(|| suggested(task, &fresh))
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
    /// #282); `None` when `choice` already stays within this catalogue. Only its models change:
    /// what the researcher chose is kept, and what the new one does not take is not sent
    /// ([`Catalog::request`]).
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
            provider: next.provider,
            model: next.model,
            merge_provider: next.merge_provider,
            merge_model: next.merge_model,
            ..choice.clone()
        })
    }
}
