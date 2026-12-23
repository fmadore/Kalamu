//! Everything a form asks to pick models for a task and its files, answered at once (#498).

use std::collections::BTreeMap;

use kalamu_core::{ProviderId, Task};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{CannotRun, SetupChoice};
use crate::{Catalog, ModelInfo};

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

impl Catalog {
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
