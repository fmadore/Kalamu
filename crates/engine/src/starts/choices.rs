//! Model choice for a form (#498): which models can run now, the models a task and its files
//! are offered, and chosen set-ups turned into the requests a job is made of.

use kalamu_catalog::{
    Blocker, CannotRun, Readiness, ResolvedSetups, ResolvedSetupsAsk, SetupBlocker, TaskChoices,
    TaskChoicesAsk,
};
use kalamu_core::{ExportFormat, LanguageChoice, ProviderError, ProviderId, SetupRequest};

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
        self.why_not(provider, model).is_none()
    }

    /// Why a model cannot be chosen to run now, for a form to say (#498); nothing for one that
    /// can: a provider this engine does not have, a key not saved, an offline model not
    /// downloaded or one nothing here runs. The languages are chosen in a step of their own, so
    /// a model that waits for them (Tesseract) can run.
    pub fn why_not(&self, provider: &ProviderId, model: &str) -> Option<CannotRun> {
        let Ok(found) = self.provider(provider) else {
            return Some(CannotRun::Unavailable);
        };
        if self.key_for(provider).is_err() {
            return Some(CannotRun::KeyMissing);
        }
        match found.check_ready(model, &LanguageChoice::Auto) {
            Ok(()) | Err(ProviderError::InvalidRequest(_)) => None,
            Err(ProviderError::NotInstalled(_)) => Some(CannotRun::NotDownloaded),
            Err(_) => Some(CannotRun::Unavailable),
        }
    }

    /// Whether a transcription as it would be sent waits for the models that tell speakers
    /// apart on this computer: its model is ready, and its provider answers that something
    /// else is not downloaded once the speakers are asked for.
    fn speakers_missing(&self, request: &SetupRequest) -> bool {
        let languages = LanguageChoice::Auto;
        self.provider(&request.provider).is_ok_and(|p| {
            p.check_ready(&request.model, &languages).is_ok()
                && matches!(
                    p.check_ready_with_options(&request.model, &languages, &request.options),
                    Err(ProviderError::NotInstalled(_))
                )
        })
    }

    /// Everything a form needs to pick models for a task and its files (#498).
    pub fn task_choices(&self, ask: &TaskChoicesAsk) -> TaskChoices {
        self.catalog().choices(
            ask,
            Readiness {
                model: &|provider, model| self.why_not(provider, model),
                speakers_missing: &|request| self.speakers_missing(request),
            },
        )
    }

    /// Brings chosen set-ups within the allowed catalogue and input requirements, turns them into
    /// [`SetupRequest`]s ready to send, lists the export formats they can write, and says what
    /// keeps them from starting (#498). BibTeX, RIS and CSL JSON are among those formats when a
    /// set-up's prompt reads bibliographies.
    pub fn resolve_setups(&self, ask: &ResolvedSetupsAsk) -> ResolvedSetups {
        let mut resolved = self.catalog().resolved(
            ask,
            Readiness {
                model: &|provider, model| self.why_not(provider, model),
                speakers_missing: &|request| self.speakers_missing(request),
            },
        );
        if self.reads_references(ask.task, &resolved.requests) {
            let offered = &resolved.offered_formats;
            let with_theirs = |f: &ExportFormat| offered.contains(f) || f.needs_references();
            let formats = ask.task.formats().iter().copied().filter(with_theirs);
            resolved.offered_formats = formats.collect();
        }
        // What the catalogue cannot tell, and a new job would refuse: files with no text yet
        // for a prompt that quotes it; and where pages can be chosen.
        let sources = ask.sources.as_deref().unwrap_or(&[]);
        resolved.paged = self.paged(ask.task, sources, &resolved.requests);
        for (setup, request) in resolved.requests.iter().enumerate() {
            if let Ok(Some(_)) = self.without_text(ask.task, request, sources) {
                resolved.ready = false;
                resolved.blockers.push(SetupBlocker {
                    setup,
                    merge: false,
                    reason: Blocker::NeedsText,
                });
            }
        }
        resolved.blockers.sort_by_key(|b| b.setup);
        resolved
    }
}
