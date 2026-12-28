//! What a form asks while models are chosen, and whether what it holds can run now (#498): the
//! two questions every form asks ([`TaskChoicesAsk`], [`ResolvedSetupsAsk`]), answered here once
//! for both shells from the catalogue and from what the shell knows of this computer
//! ([`Readiness`]: a key saved, a model downloaded). The interface words a reason; it never
//! works one out.

use kalamu_core::{ExportFormat, ProviderId, SetupRequest, SourceFile, Task};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{SetupChoice, TaskChoices, merge_needs, reads_input};
use crate::{Catalog, ModelInfo};

/// Why a model cannot run now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum CannotRun {
    /// Its provider needs a key and none is saved.
    KeyMissing,
    /// An offline model whose files are not on this computer yet.
    NotDownloaded,
    /// Nothing here runs it: a provider this copy of Kalamu does not have, an offline engine it
    /// was built without, or a processor that cannot run it.
    Unavailable,
}

/// Why a set-up as chosen cannot start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Blocker {
    /// No model is chosen.
    NoModel,
    /// See [`CannotRun::KeyMissing`].
    KeyMissing,
    /// See [`CannotRun::NotDownloaded`].
    NotDownloaded,
    /// See [`CannotRun::Unavailable`].
    Unavailable,
    /// The model does not read one of the files' formats.
    CannotRead,
    /// Speakers are to be labelled on this computer, and the models that tell them apart are
    /// not downloaded.
    SpeakersNotDownloaded,
    /// The prompt quotes the text it reads, and one of the files is not a text yet: a scan, a
    /// PDF, a recording. Said by the engine, which has the prompts.
    NeedsText,
}

impl From<CannotRun> for Blocker {
    fn from(reason: CannotRun) -> Self {
        match reason {
            CannotRun::KeyMissing => Self::KeyMissing,
            CannotRun::NotDownloaded => Self::NotDownloaded,
            CannotRun::Unavailable => Self::Unavailable,
        }
    }
}

/// One thing that keeps a set-up from starting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SetupBlocker {
    /// The set-up's place among those resolved.
    pub setup: usize,
    /// About the model that combines a table of contents' pages, not the pages' own.
    pub merge: bool,
    pub reason: Blocker,
}

/// What a shell knows of this computer, asked while models are chosen.
#[derive(Clone, Copy)]
pub struct Readiness<'a> {
    /// Why a provider's model cannot run now; nothing for one that can.
    pub model: &'a dyn Fn(&ProviderId, &str) -> Option<CannotRun>,
    /// Whether a transcription as it would be sent waits for the models that tell speakers
    /// apart on this computer.
    pub speakers_missing: &'a dyn Fn(&SetupRequest) -> bool,
}

impl Readiness<'_> {
    fn why_not(&self, model: &ModelInfo) -> Option<CannotRun> {
        (self.model)(&model.provider, &model.id)
    }
}

/// The offline model a job of a task was last started with (#379), sent with
/// [`TaskChoicesAsk`] so a new job starts from it again while it is still offered and
/// downloaded.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LastOfflineChoice {
    pub provider: ProviderId,
    pub model: String,
}

/// What a form asks when picking models for a task (#498), answered by [`Catalog::choices`].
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
    /// The models already chosen (`provider/model`), which the first choice avoids.
    #[serde(default)]
    pub used: Vec<String>,
    /// Asked by *Compare with another model*, on finished work: when every model that can run
    /// now is among those `used`, the first choice is one that is not, which then says what it
    /// waits for (a key, a download), rather than one the comparison would refuse (#607). New
    /// job leaves it out: a model asked twice there is another prompt to try.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub another_model: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub preset_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub last_offline: Option<LastOfflineChoice>,
}

/// What a form sends to turn chosen set-ups into requests, offered formats, and (when
/// `kept_here` or inputs changed) adjusted set-ups (#498), answered by [`Catalog::resolved`].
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

/// The answer to a [`ResolvedSetupsAsk`]: set-ups brought within the allowed catalogue and
/// input requirements, each model under the id the catalogue writes now, their
/// [`SetupRequest`]s ready to send, the formats they can write, and whether they can start.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ResolvedSetups {
    pub setups: Vec<SetupChoice>,
    pub requests: Vec<SetupRequest>,
    pub offered_formats: Vec<ExportFormat>,
    /// The set-ups, by their place in `setups`, whose model does not report where its text sits
    /// on the page while others' do: the formats that need it are offered, and written for the
    /// others only (#607).
    #[serde(default)]
    pub unplaced: Vec<usize>,
    /// The sources, by their place in those asked about, read page by page, or passage by
    /// passage, so that pages can be chosen in them (#664).
    #[serde(default)]
    pub paged: Vec<usize>,
    /// At least one set-up, and nothing in `blockers`.
    pub ready: bool,
    /// What keeps the set-ups from starting, in their order.
    pub blockers: Vec<SetupBlocker>,
}

impl Catalog {
    /// The catalogue a project's choices are made in: kept on this computer (#282), only what
    /// is on it.
    pub(super) fn for_project(&self, kept_here: bool) -> std::borrow::Cow<'_, Self> {
        if kept_here {
            std::borrow::Cow::Owned(self.on_this_computer())
        } else {
            std::borrow::Cow::Borrowed(self)
        }
    }

    /// Everything a form needs to pick models for a task and its files (#498).
    pub fn choices(&self, ask: &TaskChoicesAsk, ready: Readiness<'_>) -> TaskChoices {
        let catalog = self.for_project(ask.kept_here);
        let needs = merge_needs(ask.task, &ask.sources, &ask.needs);
        let last_offline = ask
            .last_offline
            .as_ref()
            .map(|l| (&l.provider, l.model.as_str()));
        let mut found = catalog.task_choices(
            ask.task,
            &needs,
            &|m| ready.why_not(m),
            &ask.used,
            ask.preset_id.as_deref(),
            last_offline,
        );
        if ask.another_model
            && !found.first_choice_fresh
            && let Some(model) =
                catalog.unused_model(ask.task, &needs, &|m| ready.why_not(m), &ask.used)
        {
            let preset = ask.preset_id.as_deref();
            found.first_choice = catalog.choice_of(ask.task, &model.provider, &model.id, preset);
            found.used_last_offline = false;
        }
        found
    }

    /// Brings chosen set-ups within the allowed catalogue and input requirements, turns them
    /// into [`SetupRequest`]s ready to send, lists the export formats they can write, and says
    /// what keeps them from starting (#498).
    pub fn resolved(&self, ask: &ResolvedSetupsAsk, ready: Readiness<'_>) -> ResolvedSetups {
        let catalog = self.for_project(ask.kept_here);
        let needs = merge_needs(ask.task, ask.sources.as_deref().unwrap_or(&[]), &ask.needs);
        let usable = |m: &ModelInfo| ready.why_not(m).is_none();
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
        for setup in &mut setups {
            // A model under an id the catalogue once gave it is written as it is now.
            setup.model = catalog
                .canonical_id(&setup.provider, &setup.model)
                .to_string();
            setup.merge_model = catalog
                .canonical_id(&setup.merge_provider, &setup.merge_model)
                .to_string();
            if needs.is_empty() || setup.model.is_empty() {
                continue;
            }
            let ok = catalog
                .model(&setup.provider, &setup.model)
                .is_some_and(|m| reads_input(m, ask.task, &needs));
            if !ok
                && let Some(next) =
                    catalog.provider_choice(ask.task, &setup.provider, &needs, &usable)
            {
                setup.model = next.id.clone();
            }
        }
        let requests: Vec<SetupRequest> = setups
            .iter()
            .map(|choice| catalog.request(ask.task, choice))
            .collect();
        let offered_formats = catalog.offered_formats(ask.task, &setups, ask.sources.as_deref());
        let unplaced = catalog.unplaced(ask.task, &setups);
        let blockers = catalog.blockers(ask.task, &setups, &requests, &needs, ready);
        ResolvedSetups {
            ready: !setups.is_empty() && blockers.is_empty(),
            setups,
            requests,
            offered_formats,
            unplaced,
            // The engine's to say, which reads the prompts.
            paged: Vec::new(),
            blockers,
        }
    }

    /// What keeps each set-up from starting: no model, one that cannot run now or does not read
    /// the files, a table of contents' combining model that cannot run, speakers to label
    /// with models not downloaded.
    fn blockers(
        &self,
        task: Task,
        setups: &[SetupChoice],
        requests: &[SetupRequest],
        needs: &[String],
        ready: Readiness<'_>,
    ) -> Vec<SetupBlocker> {
        let mut found = Vec::new();
        for (setup, (choice, request)) in setups.iter().zip(requests).enumerate() {
            let mut block = |merge: bool, reason: Blocker| {
                found.push(SetupBlocker {
                    setup,
                    merge,
                    reason,
                });
            };
            if choice.model.is_empty() {
                block(false, Blocker::NoModel);
            } else {
                let cannot = (ready.model)(&choice.provider, &choice.model);
                if let Some(reason) = cannot {
                    block(false, reason.into());
                }
                let reads = needs.is_empty()
                    || self
                        .model(&choice.provider, &choice.model)
                        .is_some_and(|m| reads_input(m, task, needs));
                if !reads {
                    block(false, Blocker::CannotRead);
                }
                if cannot.is_none()
                    && task == Task::AudioTranscription
                    && request.options.diarize
                    && (ready.speakers_missing)(request)
                {
                    block(false, Blocker::SpeakersNotDownloaded);
                }
            }
            if task != Task::Contents {
                continue;
            }
            if choice.merge_model.is_empty() {
                block(true, Blocker::NoModel);
            } else if let Some(reason) = (ready.model)(&choice.merge_provider, &choice.merge_model)
            {
                block(true, reason.into());
            }
        }
        found
    }
}
