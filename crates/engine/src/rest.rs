//! After a sample (#215): the job that reads the rest of its documents with one of its set-ups.
//! The comparison of another model on the same pages is [`crate::compare_with`]'s.
//!
//! It is a job like any other, made here from the sample rather than from New job, so that
//! the set-up the sample ran is copied as it was frozen: the same provider, model, prompt
//! and options give the same cache keys ([`kalamu_core::CacheKey::compute`] leaves out the
//! set-up's id and the sample), and the pages the sample read are taken from the cache at no
//! cost when the new job runs, those that came in a project file with the sample too
//! ([`crate::brought`]). A prompt edited since the sample does not change them.

use std::collections::HashSet;

use kalamu_core::records::context;
use kalamu_core::{
    CacheKey, Job, JobId, PieceRef, Setup, SetupId, SetupRequest, SourceId, StoreError,
};
use serde::Serialize;
use ts_rs::TS;

use crate::page_before::chained;
use crate::served::AskedOf;
use crate::{Engine, EngineError, Estimate, EstimateRequest};

/// What reading every page of a sample's documents with one of its set-ups would cost: the
/// pages the sample read come from the cache, priced at nothing.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct RestEstimate {
    /// The whole job, the pages already read left out of its price.
    pub estimate: Estimate,
    /// Pages the sample read under this set-up whose answers the cache still holds.
    pub cached_pages: u32,
}

impl Engine {
    /// The set-up `setup` of the job `sample`, as it was frozen.
    fn sample_setup(&self, sample: JobId, setup: SetupId) -> Result<(Job, Setup), EngineError> {
        let job = self.store.job(sample)?;
        crate::imported::read_by_a_model(&job)?;
        let found = job
            .setups
            .iter()
            .find(|s| s.id == setup)
            .cloned()
            .ok_or(EngineError::Store(StoreError::NotFound))?;
        Ok((job, found))
    }

    /// How many pages `setup` of `sample` read whose answers the cache still holds: those the
    /// job reading the rest takes from it.
    fn cached_pages(&self, sample: &Job, setup: SetupId) -> Result<u32, EngineError> {
        let mut cached = 0;
        let Some(chosen) = sample.setups.iter().find(|s| s.id == setup) else {
            return Ok(0);
        };
        // Pages spread through a document that is read each with the page before: the whole job
        // asks for them with a page the sample did not read, but for those it read from the first.
        let spread = sample.settings.sample_spread;
        let in_a_chain: HashSet<SourceId> = (sample.sources.iter())
            .filter(|source| spread && chained(chosen, source))
            .map(|source| source.id)
            .collect();
        let mut last: Option<(SourceId, PieceRef)> = None;
        for piece in self.store.pieces(sample.id)? {
            let page = matches!(
                piece.piece,
                PieceRef::Page { .. } | PieceRef::Passage { .. }
            );
            if piece.setup_id != setup || !piece.status.is_finished() || !page {
                continue;
            }
            let Some(key) = piece.cache_key else { continue };
            let from_the_first = context::begins(&piece.piece)
                || (last.as_ref()).is_some_and(|(source, before)| {
                    *source == piece.source_id && context::follows(before, &piece.piece)
                });
            if in_a_chain.contains(&piece.source_id) && !from_the_first {
                continue;
            }
            // A page cut off at a smaller longest answer than asked for now is read again.
            if self.would_serve(AskedOf::setup(sample.task, chosen), &CacheKey(key))? {
                cached += 1;
                last = Some((piece.source_id, piece.piece));
            }
        }
        Ok(cached)
    }

    /// What [`Engine::rest_of_sample`] would cost before it is made.
    pub fn rest_estimate(
        &self,
        sample: JobId,
        setup: SetupId,
    ) -> Result<RestEstimate, EngineError> {
        let (job, chosen) = self.sample_setup(sample, setup)?;
        let cached_pages = self.cached_pages(&job, setup)?;
        let request = EstimateRequest {
            task: job.task,
            sources: job.sources.clone(),
            setups: vec![request_of(job.task, &chosen)],
            sample_pages: None,
            sample_spread: false,
        };
        Ok(RestEstimate {
            estimate: self.estimate_beyond(&request, cached_pages),
            cached_pages,
        })
    }

    /// A job named `name` that reads every page of the sample's documents with its set-up
    /// `setup`, as frozen, and the sample's other settings; not started. The pages the sample
    /// read come from the cache when it runs.
    pub fn rest_of_sample(
        &self,
        sample: JobId,
        setup: SetupId,
        name: String,
    ) -> Result<Job, EngineError> {
        let (job, mut chosen) = self.sample_setup(sample, setup)?;
        self.provider(&chosen.provider)?;
        // Its files are the sample's, and the projects they are documents of the same.
        let providers: Vec<_> = std::iter::once(chosen.provider.clone())
            .chain(chosen.merge.as_ref().map(|m| m.provider.clone()))
            .collect();
        let project = self.job_project(sample)?;
        self.refuse_leaving(project, Some(sample), &job.sources, &providers)?;
        self.check_consent(&providers)?;
        chosen.id = SetupId::new();
        let mut settings = job.settings.clone();
        settings.sample_pages = None;
        settings.sample_spread = false;
        settings.answers_of = self.answers_of(sample)?;
        let rest_est = self.rest_estimate(sample, setup).ok();
        // The whole document's files take over the sample's names, which were a first look.
        let made = self.insert_job_continuing(
            name,
            job.task,
            job.sources,
            vec![chosen],
            settings,
            job.output,
            Some(sample),
        )?;
        if let Some(rest_est) = rest_est {
            let _ = self.preset_estimate(made.id, job.settings.pace, &rest_est.estimate);
        }
        Ok(made)
    }
}

/// A frozen set-up as New job would have asked for it, for the estimate and the checks: a
/// table of contents with the model that combines its pages.
pub(crate) fn request_of(task: kalamu_core::Task, setup: &Setup) -> SetupRequest {
    SetupRequest {
        // A quick decision's set keeps the name it was frozen under.
        question_set: (task == kalamu_core::Task::QuickDecision
            && setup.prompt.preset_name != crate::setup::UNNAMED_QUESTIONS)
            .then(|| setup.prompt.preset_name.clone()),
        provider: setup.provider.clone(),
        model: setup.model.clone(),
        preset_id: setup.prompt.preset_id.clone(),
        label: Some(setup.label.clone()),
        options: setup.options.clone(),
        merge: setup
            .merge
            .as_ref()
            .filter(|_| task == kalamu_core::Task::Contents)
            .map(|m| kalamu_core::MergeModel {
                provider: m.provider.clone(),
                model: m.model.clone(),
            }),
    }
}
