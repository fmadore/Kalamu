//! A project kept on this computer (#282): work on its documents that would send them off the
//! computer is refused here, where work is created and started, whatever path asked for it.
//!
//! Whether a set-up leaves the computer is asked of its provider ([`Provider::reach`]): an
//! engine inside Kalamu and a server of the researcher's own at an address on this computer
//! stay; a company's service and a server elsewhere on the network leave. Which work touches a
//! kept project is read from the projects as they stand when it is asked for
//! ([`kalamu_core::SourceDocuments::kept_here`]): a source linked to a kept project's document,
//! holding the same bytes as one, or a text frozen from a result of either; and work made for a
//! kept project by name (New job opened from it, its dictionary, its search by meaning). A job
//! of several projects' documents is refused when any of them is kept.

use std::collections::HashSet;

use kalamu_core::{
    JobId, KeptHere, KeptProject, ProjectId, Provider, ProviderId, Reach, RunId, SourceFile,
    SourceId, StoreError,
};

use crate::{Engine, EngineError, NewJob, StartRun};

/// How far a text frozen from a result is followed back to what was first read: a workflow's
/// steps, each reading the one before, are a few deep.
const DEPTH: usize = 32;

impl Engine {
    /// The projects kept on this computer as they stand; none until the app gives the engine
    /// its projects ([`Engine::set_source_documents`]).
    pub fn kept_here(&self) -> Result<KeptHere, StoreError> {
        match self.documents.get() {
            Some(documents) => documents.kept_here(),
            None => Ok(KeptHere::default()),
        }
    }

    /// The first of `providers` that sends files off this computer, by its name in the
    /// catalogue. A provider the engine does not know is refused as unknown.
    fn leaving(&self, providers: &[ProviderId]) -> Result<Option<String>, EngineError> {
        for id in providers {
            let provider: std::sync::Arc<dyn Provider> = self.provider(id)?;
            if provider.reach() != Reach::ThisComputer {
                let name = self
                    .current_catalog()
                    .provider(id)
                    .map_or_else(|| id.to_string(), |p| p.name.clone());
                return Ok(Some(name));
            }
        }
        Ok(None)
    }

    /// The kept project, if any, that `project` is or that one of `sources` (of `job`, once it
    /// exists) belongs to.
    fn kept_among(
        &self,
        kept: &KeptHere,
        project: Option<ProjectId>,
        job: Option<JobId>,
        sources: &[SourceFile],
    ) -> Option<KeptProject> {
        if let Some(found) = project.and_then(|p| kept.project(p)) {
            return Some(found.clone());
        }
        sources
            .iter()
            .find_map(|source| self.kept_source(kept, job, source))
    }

    /// The kept project a source belongs to: by its link, its bytes, those of any of its pictures
    /// for a document made of several, or, for a text frozen from a result, those of the source
    /// the result was read from, back to the first.
    fn kept_source(
        &self,
        kept: &KeptHere,
        job: Option<JobId>,
        source: &SourceFile,
    ) -> Option<KeptProject> {
        let mut job = job;
        let mut source = source.clone();
        let mut seen: HashSet<(JobId, SourceId)> = HashSet::new();
        for _ in 0..DEPTH {
            if let Some(found) = job
                .and_then(|j| kept.linked(j, source.id))
                .or_else(|| kept.holding(&source.sha256))
                .or_else(|| source.pages.iter().find_map(|p| kept.holding(&p.sha256)))
                .or_else(|| {
                    source
                        .origin_sha256
                        .as_deref()
                        .and_then(|hash| kept.holding(hash))
                })
            {
                return Some(found.clone());
            }
            let from = source.derived_from.as_ref()?;
            if !seen.insert((from.job_id, from.source_id)) {
                return None;
            }
            // A job since deleted holds nothing to follow: its links went with it.
            let earlier = self.store.job(from.job_id).ok()?;
            let next = earlier
                .sources
                .into_iter()
                .find(|s| s.id == from.source_id)?;
            job = Some(from.job_id);
            source = next;
        }
        None
    }

    /// Refuses work for `providers` over `sources` (of `job`, once it exists), or for
    /// `project`, when one of the providers sends files off this computer and the work touches
    /// a project kept on it. Nothing is read of the projects when every provider stays.
    pub(crate) fn refuse_leaving(
        &self,
        project: Option<ProjectId>,
        job: Option<JobId>,
        sources: &[SourceFile],
        providers: &[ProviderId],
    ) -> Result<(), EngineError> {
        let Some(provider) = self.leaving(providers)? else {
            return Ok(());
        };
        let kept = self.kept_here()?;
        if kept.is_empty() {
            return Ok(());
        }
        match self.kept_among(&kept, project, job, sources) {
            Some(found) => Err(EngineError::KeptHere {
                project: found.name,
                provider,
            }),
            None => Ok(()),
        }
    }

    /// Refuses a new job, made for `project` when it is named, whose set-ups (the step that
    /// combines included) would send a kept project's files off this computer. The shell asks
    /// it before consent; [`Engine::create_job_for`] asks it again.
    pub fn check_kept_new(
        &self,
        new: &NewJob,
        project: Option<ProjectId>,
    ) -> Result<(), EngineError> {
        let providers: Vec<ProviderId> = new
            .setups
            .iter()
            .flat_map(|s| {
                std::iter::once(s.provider.clone())
                    .chain(s.merge.as_ref().map(|m| m.provider.clone()))
            })
            .collect();
        self.refuse_leaving(project, None, &new.sources, &providers)
    }

    /// The workflow run's project for `id`, if `id` is a step of a run tied to a project.
    pub(crate) fn job_project(&self, id: JobId) -> Result<Option<ProjectId>, StoreError> {
        Ok(match self.store.run_of_job(id)? {
            Some((run, _)) => self.store.run(run)?.project,
            None => None,
        })
    }

    /// Refuses starting, resuming or retrying the job `id` when what it, or a workflow step it
    /// may start, sends to would take a kept project's files off this computer: its documents
    /// may have joined a kept project since it was made, or the project been kept since.
    pub fn check_kept_job(&self, id: JobId) -> Result<(), EngineError> {
        self.check_kept_sends(id, &self.providers_ahead(id)?)
    }

    /// Refuses the job `id` sending to `providers` when that would take a kept project's files
    /// off this computer.
    pub(crate) fn check_kept_sends(
        &self,
        id: JobId,
        providers: &[ProviderId],
    ) -> Result<(), EngineError> {
        if self.leaving(providers)?.is_none() {
            return Ok(());
        }
        let job = self.store.job(id)?;
        let project = self.job_project(id)?;
        self.refuse_leaving(project, Some(id), &job.sources, providers)
    }

    /// Refuses going on with the workflow run `id` (a step approved) when the steps it may
    /// start would take a kept project's files off this computer.
    pub fn check_kept_run(&self, id: RunId) -> Result<(), EngineError> {
        let providers = self.run_providers_ahead(id)?;
        if self.leaving(&providers)?.is_none() {
            return Ok(());
        }
        let run = self.store.run(id)?;
        self.refuse_leaving(run.project, None, &run.sources, &providers)
    }

    /// Refuses a workflow run whose steps would take a kept project's files off this computer.
    pub fn check_kept_start(&self, start: &StartRun) -> Result<(), EngineError> {
        let providers: Vec<ProviderId> = start
            .workflow
            .steps
            .iter()
            .flat_map(|step| step.pipeline.setups.iter())
            .flat_map(|s| {
                std::iter::once(s.provider.clone())
                    .chain(s.merge.as_ref().map(|m| m.provider.clone()))
            })
            .collect();
        self.refuse_leaving(start.project, None, &start.sources, &providers)
    }

    /// Refuses a request from the review (a passage corrected, a region read again) to
    /// `provider` on a source of a kept project's documents.
    pub fn check_kept_ask(
        &self,
        job: JobId,
        source: SourceId,
        provider: &ProviderId,
    ) -> Result<(), EngineError> {
        if self.leaving(std::slice::from_ref(provider))?.is_none() {
            return Ok(());
        }
        let found = self.store.job(job)?;
        let sources: Vec<SourceFile> = found
            .sources
            .into_iter()
            .filter(|s| s.id == source)
            .collect();
        let project = self.job_project(job)?;
        self.refuse_leaving(project, Some(job), &sources, std::slice::from_ref(provider))
    }

    /// Refuses `providers` for work derived from `job` (a sample's next step or a comparison,
    /// restricted to `sources` when given) when it touches a project kept on this computer.
    /// Asked by the shell before provider consent so `project.kept_here` takes precedence.
    pub fn check_kept_from_job(
        &self,
        job: JobId,
        sources: Option<&[SourceId]>,
        providers: &[ProviderId],
    ) -> Result<(), EngineError> {
        if self.leaving(providers)?.is_none() {
            return Ok(());
        }
        let found = self.store.job(job)?;
        let filtered: Vec<SourceFile> = match sources {
            None => found.sources,
            Some(ids) => found
                .sources
                .into_iter()
                .filter(|s| ids.contains(&s.id))
                .collect(),
        };
        let project = self.job_project(job)?;
        self.refuse_leaving(project, Some(job), &filtered, providers)
    }

    /// Refuses work made for `project` by name (its dictionary's proposals) with `setup`, when
    /// the project is kept on this computer and the set-up, or the step that combines, leaves.
    pub fn check_kept_project(
        &self,
        project: ProjectId,
        setup: &kalamu_core::SetupRequest,
    ) -> Result<(), EngineError> {
        let providers: Vec<ProviderId> = std::iter::once(setup.provider.clone())
            .chain(setup.merge.as_ref().map(|m| m.provider.clone()))
            .collect();
        self.refuse_leaving(Some(project), None, &[], &providers)
    }

    /// The kept project the work asked of the job `id` would touch, as the checks above read
    /// it: a passage or region asked from its review (of `source` alone, when named), or its
    /// sample's next steps. The interface offers only engines on this computer then; whatever
    /// it offers, the checks refuse any other. Nothing is read of the job when no project is
    /// kept.
    pub fn job_kept_here(
        &self,
        id: JobId,
        source: Option<SourceId>,
    ) -> Result<Option<KeptProject>, EngineError> {
        let kept = self.kept_here()?;
        if kept.is_empty() {
            return Ok(None);
        }
        let job = self.store.job(id)?;
        let sources: Vec<SourceFile> = job
            .sources
            .into_iter()
            .filter(|s| source.is_none_or(|one| s.id == one))
            .collect();
        let project = self.job_project(id)?;
        Ok(self.kept_among(&kept, project, Some(id), &sources))
    }

    /// The kept project files chosen for new work belong to, by the same bytes as one of its
    /// documents or, for a text frozen from a result, by what that result was read from: New job
    /// and a workflow's start, given files from anywhere (a folder, an earlier job's results),
    /// offer only engines on this computer then. Whatever they offer, the checks refuse any
    /// other. Nothing is read when no project is kept.
    pub fn sources_kept_here(
        &self,
        sources: &[SourceFile],
    ) -> Result<Option<KeptProject>, EngineError> {
        let kept = self.kept_here()?;
        if kept.is_empty() {
            return Ok(None);
        }
        Ok(self.kept_among(&kept, None, None, sources))
    }

    /// The kept project `project` is, when it is: the search by meaning asks before it sends
    /// the project's text or a question to a model off this computer.
    pub fn kept_project(&self, project: ProjectId) -> Result<Option<KeptProject>, StoreError> {
        Ok(self.kept_here()?.project(project).cloned())
    }

    /// Refuses sending data belonging to `project` to `provider` when `project` is kept here
    /// and `provider` sends off this computer.
    pub fn check_kept_project_provider(
        &self,
        project: ProjectId,
        provider: &ProviderId,
    ) -> Result<(), EngineError> {
        self.refuse_leaving(Some(project), None, &[], std::slice::from_ref(provider))
    }
}
