//! Model choice for a form (#498): which models can run now, the models a task and its files
//! are offered, and chosen set-ups turned into the requests a job is made of.

use std::sync::Arc;

use kalamu_catalog::{ModelInfo, SetupChoice, TaskChoices, merge_needs, reads_input};
use kalamu_core::{
    ExportFormat, LanguageChoice, ProviderError, ProviderId, SetupRequest, SourceFile, Task,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// The offline model a job of a task was last started with (#379), sent to [`Engine::task_choices`]
/// so a new job starts from it again while it is still offered and downloaded.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LastOfflineChoice {
    pub provider: ProviderId,
    pub model: String,
}

/// What a form asks [`Engine::task_choices`] for when picking models for a task (#498).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TaskChoicesAsk {
    pub task: Task,
    #[serde(default)]
    pub sources: Vec<SourceFile>,
    #[serde(default)]
    pub needs: Vec<String>,
    #[serde(default)]
    pub kept_here: bool,
    #[serde(default)]
    pub used: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub preset_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub last_offline: Option<LastOfflineChoice>,
}

/// What a form sends to [`Engine::resolve_setups`] to turn chosen set-ups into requests, offered
/// formats, and (when `kept_here` or inputs changed) adjusted set-ups (#498).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ResolvedSetupsAsk {
    pub task: Task,
    pub setups: Vec<SetupChoice>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub sources: Option<Vec<SourceFile>>,
    #[serde(default)]
    pub needs: Vec<String>,
    #[serde(default)]
    pub kept_here: bool,
}

/// The result of [`Engine::resolve_setups`]: set-ups brought within the allowed catalogue and
/// input requirements, their [`SetupRequest`]s ready to send, and the formats they can write.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ResolvedSetups {
    pub setups: Vec<SetupChoice>,
    pub requests: Vec<SetupRequest>,
    pub offered_formats: Vec<ExportFormat>,
}

impl crate::Engine {
    /// Whether a model can run now, as New job's `canRun` asks before choosing one: its provider
    /// known, its key there (none needed on this computer), and, offline, its model and the
    /// data for `languages` downloaded. A model of the researcher's own server is tried when it
    /// runs.
    pub fn can_run(
        &self,
        provider: &kalamu_core::ProviderId,
        model: &str,
        languages: &LanguageChoice,
    ) -> bool {
        self.provider(provider)
            .is_ok_and(|p| p.check_ready(model, languages).is_ok())
            && self.key_for(provider).is_ok()
    }
    /// Whether a model can be offered as runnable in a form (#498): its provider known, its key
    /// present, and offline models downloaded. Unlike [`Self::can_run`] (which checks a concrete
    /// language choice before starting), models that require explicit language selection
    /// (Tesseract) still count as chooseable here since languages are picked in a separate step.
    pub fn can_choose(&self, provider: &ProviderId, model: &str) -> bool {
        self.key_for(provider).is_ok()
            && self.provider(provider).is_ok_and(|p| {
                matches!(
                    p.check_ready(model, &LanguageChoice::Auto),
                    Ok(()) | Err(ProviderError::InvalidRequest(_))
                )
            })
    }

    /// Everything a form needs to pick models for a task and its files (#498).
    pub fn task_choices(&self, ask: &TaskChoicesAsk) -> TaskChoices {
        let full = self.catalog();
        let catalog = if ask.kept_here {
            Arc::new(full.on_this_computer())
        } else {
            full
        };
        let needs = merge_needs(ask.task, &ask.sources, &ask.needs);
        let usable = |m: &ModelInfo| self.can_choose(&m.provider, &m.id);
        let last_offline = ask
            .last_offline
            .as_ref()
            .map(|l| (&l.provider, l.model.as_str()));
        catalog.task_choices(
            ask.task,
            &needs,
            &usable,
            &ask.used,
            ask.preset_id.as_deref(),
            last_offline,
        )
    }

    /// Brings chosen set-ups within the allowed catalogue and input requirements, turns them into
    /// [`SetupRequest`]s ready to send, and lists the export formats they can write (#498).
    pub fn resolve_setups(&self, ask: &ResolvedSetupsAsk) -> ResolvedSetups {
        let full = self.catalog();
        let catalog = if ask.kept_here {
            Arc::new(full.on_this_computer())
        } else {
            full
        };
        let needs = merge_needs(ask.task, ask.sources.as_deref().unwrap_or(&[]), &ask.needs);
        let usable = |m: &ModelInfo| self.can_choose(&m.provider, &m.id);
        let mut setups = ask.setups.clone();
        if ask.kept_here {
            for i in 0..setups.len() {
                let used: Vec<String> = setups
                    .iter()
                    .enumerate()
                    .filter(|(j, _)| *j != i)
                    .map(|(_, s)| format!("{}/{}", s.provider.as_str(), s.model))
                    .collect();
                if let Some(moved) =
                    catalog.within_catalog(ask.task, &setups[i], &needs, &usable, &used)
                {
                    setups[i] = moved;
                }
            }
        }
        if !needs.is_empty() {
            for setup in &mut setups {
                if setup.model.is_empty() {
                    continue;
                }
                let ok = catalog
                    .model(&setup.provider, &setup.model)
                    .is_some_and(|m| reads_input(m, &needs));
                if !ok
                    && let Some(next) =
                        catalog.provider_choice(ask.task, &setup.provider, &needs, &usable)
                {
                    setup.model = next.id.clone();
                }
            }
        }
        let requests = setups
            .iter()
            .map(|choice| catalog.request(ask.task, choice))
            .collect();
        let offered_formats = catalog.offered_formats(ask.task, &setups, ask.sources.as_deref());
        ResolvedSetups {
            setups,
            requests,
            offered_formats,
        }
    }
}
