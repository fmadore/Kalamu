//! What a saved pipeline would make of a reviewed selection, worked out before the researcher
//! approves it (#671): the text each result gives as it stands now, whether a document's own
//! file is still the one that was added, which files the pipeline's models take and which texts
//! are too long for them, which version of the pipeline it is, and what keeps it from running.
//!
//! Nothing is recorded here. A text is kept by its content beside the snapshots, as
//! [`Engine::text_sources`] keeps Kalamu's own, and becomes a snapshot only when the selection
//! is approved ([`Engine::keep_texts`]): the job reads the very text that was shown.

use std::collections::{HashMap, HashSet};

use kalamu_catalog::CannotRun;
use kalamu_core::fingerprint::sha256_hex;
use kalamu_core::{
    CannotReadWhy, HandoffPipeline, HandoffSetup, Job, JobId, OutputDestination, ProviderId, Reach,
    SetupId, Snapshot, SourceFile, SourceId, StoreError,
};
use kalamu_media::MediaError;
use kalamu_prompts::Pipeline;
use serde::Serialize;
use ts_rs::TS;

use crate::setup::{NewJob, settle_reading};
use crate::{Engine, EngineError};

/// A result's corrected text as a later job would read it, not recorded yet.
#[derive(Debug, Clone)]
pub struct ResultText {
    pub source: SourceFile,
    snapshot: Snapshot,
}

impl ResultText {
    /// The pages or parts not read, failed or still to do, numbered from 1: the text goes on
    /// without them.
    pub fn missing(&self) -> &[u32] {
        &self.snapshot.missing
    }
}

/// A model of a pipeline that cannot run now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct ModelMissing {
    pub provider: ProviderId,
    pub model: String,
    pub why: CannotRun,
}

/// The fingerprint of how a document's photographed pages are prepared, when some are.
pub fn prepared_as(source: &SourceFile) -> Option<String> {
    // Preparations are always written as JSON.
    (!source.prepared.is_empty())
        .then(|| sha256_hex(&serde_json::to_vec(&source.prepared).unwrap_or_default()))
}

impl Engine {
    /// The corrected text of each result as it stands now, in the order asked, each job read
    /// once; none for one nothing was read of, or that is no longer there.
    pub fn result_texts(
        &self,
        results: &[(JobId, SetupId, SourceId)],
    ) -> Result<Vec<Option<ResultText>>, EngineError> {
        let mut jobs: HashMap<JobId, Option<Job>> = HashMap::new();
        let mut out = Vec::with_capacity(results.len());
        for &(job_id, setup_id, source_id) in results {
            if let std::collections::hash_map::Entry::Vacant(entry) = jobs.entry(job_id) {
                entry.insert(match self.store.job(job_id) {
                    Ok(job) => Some(job),
                    Err(StoreError::NotFound) => None,
                    Err(e) => return Err(e.into()),
                });
            }
            let job = jobs.get(&job_id).and_then(Option::as_ref);
            let result = job.and_then(|job| {
                job.setups.iter().find(|s| s.id == setup_id)?;
                Some((job, job.sources.iter().find(|s| s.id == source_id)?))
            });
            out.push(match result {
                Some((job, source)) => self
                    .frozen_source(job, setup_id, source)?
                    .map(|(source, snapshot)| ResultText { source, snapshot }),
                None => None,
            });
        }
        Ok(out)
    }

    /// Records where these texts came from, once a job is to read them.
    pub fn keep_texts<'a>(
        &self,
        texts: impl IntoIterator<Item = &'a ResultText>,
    ) -> Result<(), EngineError> {
        for text in texts {
            self.store.put_snapshot(&text.snapshot)?;
        }
        Ok(())
    }

    /// A document's own file as a source of a new job, its photographed pages prepared as they
    /// are now; refused when the file is gone or no longer the one that was added.
    pub fn own_file(
        &self,
        source: &SourceFile,
    ) -> Result<Result<SourceFile, CannotReadWhy>, EngineError> {
        if let Err(e) = kalamu_media::check_as_added(source) {
            return Ok(Err(match e {
                MediaError::Changed | MediaError::PageChanged(_) => CannotReadWhy::FileChanged,
                _ => CannotReadWhy::FileMissing,
            }));
        }
        let mut own = source.clone();
        own.id = SourceId::new();
        own.settle_pages();
        self.attach_preparations(&mut own)?;
        settle_reading(&mut own);
        Ok(Ok(own))
    }

    /// Whether the file `source` was made of still holds what a job read of it: false only for
    /// one whose content changed, never for one that is not there to look at.
    pub fn file_changed(&self, source: &SourceFile) -> bool {
        source.derived_from.is_none()
            && matches!(
                kalamu_media::check_as_added(source),
                Err(MediaError::Changed | MediaError::PageChanged(_))
            )
    }

    /// Which of `sources` the pipeline takes, in order: of a kind its task and its models read,
    /// and with a text to quote where its prompt quotes one. Refused when it cannot be made
    /// into a job whatever it is given: a model no longer served, no language to translate
    /// into. Where its results would go is [`NewJob::needs_folder`]'s to say.
    pub fn taken(
        &self,
        pipeline: &Pipeline,
        sources: &[SourceFile],
    ) -> Result<Vec<bool>, EngineError> {
        let catalog = self.current_catalog();
        let mut new = NewJob::from_pipeline(pipeline, Vec::new());
        new.output.destination = OutputDestination::Folder(String::new());
        let mut out = Vec::with_capacity(sources.len());
        for source in sources {
            new.sources = vec![source.clone()];
            out.push(match self.check_new(&catalog, &new) {
                Ok(()) => true,
                Err(
                    EngineError::UnsupportedSource(_)
                    | EngineError::CannotRead { .. }
                    | EngineError::CitedNeedsText(_),
                ) => false,
                Err(e) => return Err(e),
            });
        }
        Ok(out)
    }

    /// Whether one of the pipeline's prompts quotes the text it reads, and so needs one.
    pub fn quotes(&self, pipeline: &Pipeline) -> Result<bool, EngineError> {
        for request in &pipeline.setups {
            if self.request_cites(pipeline.task, request)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The texts of a new job one of its models cannot read, and that would have it refused.
    pub fn too_long(&self, new: &NewJob) -> Result<HashSet<SourceId>, EngineError> {
        let catalog = self.current_catalog();
        let mut out = HashSet::new();
        for request in &new.setups {
            let cites = self.request_cites(new.task, request)?;
            let in_pages = self.reads_references(new.task, &new.setups);
            let long =
                self.unreadable_texts(&catalog, new.task, request, cites, in_pages, &new.sources);
            out.extend(long.into_iter().map(|(_, text)| text.source));
        }
        Ok(out)
    }

    /// The pipeline as a record keeps it: the models it sends to and whether they are off this
    /// computer, its prompts, and the fingerprint of all it asks of a document. The
    /// fingerprint is made of the set-ups as a job would freeze them now, so a prompt edited
    /// since changes it, and a new name, a format or a folder does not.
    pub fn pipeline_as_it_stands(
        &self,
        pipeline: &Pipeline,
    ) -> Result<HandoffPipeline, EngineError> {
        let catalog = self.current_catalog();
        let settings = &pipeline.settings;
        let frozen = self.freeze_setups(&catalog, pipeline.task, settings, &pipeline.setups)?;
        let mut setups = Vec::new();
        let mut asked = Vec::new();
        for setup in &frozen {
            let prompt = setup.prompt.fingerprint();
            let combined = setup.merge.as_ref().map(|step| {
                (
                    step.provider.clone(),
                    step.model.clone(),
                    step.prompt.fingerprint(),
                )
            });
            setups.push(HandoffSetup {
                provider: setup.provider.clone(),
                model: setup.model.clone(),
                prompt_name: setup.prompt.preset_name.clone(),
                prompt: prompt.clone(),
                leaves: self.leaves(&setup.provider),
                combines: false,
            });
            if let (Some(step), Some((provider, model, prompt))) = (&setup.merge, combined.clone())
            {
                setups.push(HandoffSetup {
                    leaves: self.leaves(&provider),
                    provider,
                    model,
                    prompt_name: step.prompt.preset_name.clone(),
                    prompt,
                    combines: true,
                });
            }
            asked.push(serde_json::json!([
                setup.provider,
                setup.model,
                prompt,
                setup.options,
                combined,
            ]));
        }
        let version = sha256_hex(
            serde_json::json!({
                "task": pipeline.task,
                "setups": asked,
                "languages": settings.languages,
                "sample_pages": settings.sample_pages,
                "sample_spread": settings.sample_spread,
                "line_breaks": settings.line_breaks,
                "pages_per_call": settings.pages_per_call,
            })
            .to_string()
            .as_bytes(),
        );
        Ok(HandoffPipeline {
            id: pipeline.id.clone(),
            name: pipeline.name.clone(),
            task: pipeline.task,
            saved_at: pipeline.updated_at,
            version,
            setups,
        })
    }

    /// Whether work given to `provider` leaves this computer; one the engine does not know is
    /// sent nothing.
    pub fn leaves(&self, provider: &ProviderId) -> bool {
        self.provider(provider)
            .is_ok_and(|p| p.reach() != Reach::ThisComputer)
    }

    /// The pipeline's models that cannot run now, the one that combines included, each once.
    pub fn models_missing(&self, pipeline: &Pipeline) -> Vec<ModelMissing> {
        let mut out: Vec<ModelMissing> = Vec::new();
        let models = pipeline.setups.iter().flat_map(|s| {
            std::iter::once((&s.provider, &s.model))
                .chain(s.merge.as_ref().map(|m| (&m.provider, &m.model)))
        });
        for (provider, model) in models {
            if out
                .iter()
                .any(|m| m.provider == *provider && m.model == *model)
            {
                continue;
            }
            if let Some(why) = self.why_not(provider, model) {
                out.push(ModelMissing {
                    provider: provider.clone(),
                    model: model.clone(),
                    why,
                });
            }
        }
        out
    }
}
