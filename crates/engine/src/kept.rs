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
//!
//! A document may be a kept project's and another's too. What another project sends of its texts
//! outside a job, or summed up in one (its search by meaning prepared, an answer from the
//! passages found, a synthesis, a brief, its dictionary's proposals), says what it was read from
//! ([`ReadFrom`]) and is refused when some of it was read from such a document
//! ([`Engine::check_kept_text`]).

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use kalamu_core::{
    DocumentId, JobId, JobStore, KeptHere, KeptProject, ProjectId, Provider, ProviderId, Reach,
    RunId, SourceFile, SourceId, StoreError,
};

use crate::{Engine, EngineError, NewJob, StartRun};

/// How far a frozen text is followed back to what it was read from: a page transcribed, then
/// corrected, then translated is three steps, and a workflow has eight at most.
const DEPTH: usize = 32;

/// What a text about to be sent for a project was read from. Its documents as a whole unless
/// said otherwise: a text whose documents are not named is refused as soon as one of the
/// project's is kept.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum ReadFrom {
    /// The project's documents as a whole: what sums them up (its themes so far, its
    /// dictionary's names).
    #[default]
    Project,
    /// These sources of these jobs, read for its documents.
    Results(Vec<(JobId, SourceId)>),
    /// These of its documents, whose own files are sent.
    Documents(Vec<DocumentId>),
}

/// A document of a project that is not kept on this computer, and of one that is: what a text
/// of the first was read from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SharedDocument {
    pub title: String,
    /// How many more documents of the kept project the text was read from.
    pub others: u32,
}

/// Why nothing of a kept project is sent, in English: `sending` is what `provider` would do
/// with it, and `document` the one another project shares with it, when the text is that
/// project's.
pub(crate) fn refusal(
    project: &str,
    provider: &str,
    document: Option<&SharedDocument>,
    sending: &str,
) -> String {
    let Some(SharedDocument { title, others }) = document else {
        return format!(
            "“{project}” is kept on this computer: {provider} would {sending}. Choose an engine \
             on this computer, or lift the lock in the project"
        );
    };
    let (are, them) = if *others == 0 {
        ("is", "it")
    } else {
        ("are", "them")
    };
    let more = match others {
        0 => String::new(),
        1 => " and one more document".to_string(),
        n => format!(" and {n} more documents"),
    };
    format!(
        "“{title}”{more} {are} also in “{project}”, which is kept on this computer: {provider} \
         would be sent text read from {them}. Choose an engine on this computer, take {them} \
         out of one of the two projects, or lift the lock in “{project}”"
    )
}

/// The jobs one check follows texts back to, each read once: thousands of texts taken from the
/// results of one job lead back to it one after the other.
struct Earlier<'a> {
    store: &'a dyn JobStore,
    jobs: RefCell<HashMap<JobId, HashMap<SourceId, SourceFile>>>,
}

impl Earlier<'_> {
    /// A source of `job`; none of a job since deleted, whose links went with it.
    fn source(&self, job: JobId, source: SourceId) -> Result<Option<SourceFile>, StoreError> {
        let mut jobs = self.jobs.borrow_mut();
        let sources = match jobs.entry(job) {
            std::collections::hash_map::Entry::Occupied(read) => read.into_mut(),
            std::collections::hash_map::Entry::Vacant(unread) => {
                let read = match self.store.job(job) {
                    Ok(job) => job.sources,
                    Err(StoreError::NotFound) => Vec::new(),
                    Err(e) => return Err(e),
                };
                unread.insert(read.into_iter().map(|s| (s.id, s)).collect())
            }
        };
        Ok(sources.get(&source).cloned())
    }
}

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
                return Ok(Some(self.provider_name(id)));
            }
        }
        Ok(None)
    }

    /// A provider's name in the catalogue, its id when the catalogue does not list it.
    pub(crate) fn provider_name(&self, id: &ProviderId) -> String {
        self.current_catalog().provider_name(id).to_string()
    }

    /// The kept project, if any, that `project` is or that one of `sources` (of `job`, once it
    /// exists) belongs to.
    fn kept_among(
        &self,
        kept: &KeptHere,
        project: Option<ProjectId>,
        job: Option<JobId>,
        sources: &[SourceFile],
    ) -> Result<Option<KeptProject>, StoreError> {
        if let Some(found) = project.and_then(|p| kept.project(p)) {
            return Ok(Some(found.clone()));
        }
        let earlier = self.earlier();
        for source in sources {
            if let Some(found) = kept_source(kept, &earlier, job, source)? {
                return Ok(Some(found));
            }
        }
        Ok(None)
    }

    /// The jobs a check follows texts back to, none read yet.
    fn earlier(&self) -> Earlier<'_> {
        Earlier {
            store: self.store.as_ref(),
            jobs: RefCell::default(),
        }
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
        if let Some(found) = self.kept_among(&kept, project, job, sources)? {
            return Err(EngineError::KeptHere {
                project: found.name,
                provider,
                document: None,
            });
        }
        // The names of a project's dictionary, read from its documents.
        match sources.iter().find_map(|s| kept.summing_up(&s.sha256)) {
            Some(project) => self.refuse_text(&kept, project, &ReadFrom::Project, provider),
            None => Ok(()),
        }
    }

    /// Refuses a text of `project`, read `from` its documents, to `provider` (by its name),
    /// which is off this computer: when the project is kept on it, or when one of the documents
    /// the text was read from is a document of a project that is.
    fn refuse_text(
        &self,
        kept: &KeptHere,
        project: ProjectId,
        from: &ReadFrom,
        provider: String,
    ) -> Result<(), EngineError> {
        if let Some(found) = kept.project(project) {
            return Err(EngineError::KeptHere {
                project: found.name.clone(),
                provider,
                document: None,
            });
        }
        let mut shared = self.shared_with(kept, project, from)?.into_iter();
        let Some((title, found)) = shared.next() else {
            return Ok(());
        };
        let others = shared.filter(|(_, p)| p.id == found.id).count() as u32;
        Err(EngineError::KeptHere {
            project: found.name,
            provider,
            document: Some(SharedDocument { title, others }),
        })
    }

    /// The documents of `project` that a text read `from` them was read from and that a kept
    /// project has too, by title, each with that project. A document is told as a job's source
    /// is ([`kept_source`]): by its own file, and by the sources of the jobs it is tied to. A
    /// result tied to none of its documents any more (taken out of the project since) is told
    /// by itself, under its file's name; one of a job deleted since, whose links went with it, may
    /// have been read from any of them.
    fn shared_with(
        &self,
        kept: &KeptHere,
        project: ProjectId,
        from: &ReadFrom,
    ) -> Result<Vec<(String, KeptProject)>, StoreError> {
        let Some(projects) = self.documents.get() else {
            return Ok(Vec::new());
        };
        if matches!(from, ReadFrom::Results(r) if r.is_empty())
            || matches!(from, ReadFrom::Documents(d) if d.is_empty())
        {
            return Ok(Vec::new());
        }
        let (documents, links) = projects.material(project)?;
        let mut results: HashSet<(JobId, SourceId)> = match from {
            ReadFrom::Results(results) => results.iter().copied().collect(),
            ReadFrom::Project | ReadFrom::Documents(_) => HashSet::new(),
        };
        let named: HashSet<DocumentId> = match from {
            ReadFrom::Project => documents.iter().map(|d| d.id).collect(),
            ReadFrom::Documents(ids) => ids.iter().copied().collect(),
            ReadFrom::Results(_) => links
                .iter()
                .filter(|l| results.contains(&(l.job_id, l.source_id)))
                .map(|l| l.document_id)
                .collect(),
        };
        let mut tied: HashMap<DocumentId, Vec<(JobId, SourceId)>> = HashMap::new();
        for link in links.iter().filter(|l| named.contains(&l.document_id)) {
            let result = (link.job_id, link.source_id);
            tied.entry(link.document_id).or_default().push(result);
            results.remove(&result);
        }
        let earlier = self.earlier();
        let mut shared = Vec::new();
        for document in documents.into_iter().filter(|d| named.contains(&d.id)) {
            let mut found = kept_source(kept, &earlier, None, &document.source)?;
            for (job, source) in tied.remove(&document.id).into_iter().flatten() {
                if found.is_some() {
                    break;
                }
                if let Some(source) = earlier.source(job, source)? {
                    found = kept_source(kept, &earlier, Some(job), &source)?;
                }
            }
            shared.extend(found.map(|project| (document.title, project)));
        }
        for (job, source) in results {
            let Some(source) = earlier.source(job, source)? else {
                return self.shared_with(kept, project, &ReadFrom::Project);
            };
            let found = kept_source(kept, &earlier, Some(job), &source)?;
            shared.extend(found.map(|project| (source.file_name, project)));
        }
        Ok(shared)
    }

    /// Refuses `provider` a text of `project`, read `from` its documents, when the provider is
    /// off this computer and the project is kept on it, or one of the documents the text was
    /// read from is a document of a project that is.
    pub(crate) fn check_kept_text(
        &self,
        project: ProjectId,
        provider: &ProviderId,
        from: &ReadFrom,
    ) -> Result<(), EngineError> {
        match self.leaving(std::slice::from_ref(provider))? {
            Some(name) => self.check_kept_text_off(project, from, name),
            None => Ok(()),
        }
    }

    /// The same for a provider known to be off this computer, by its name: what the search by
    /// meaning asks, whose models say themselves where they run.
    pub(crate) fn check_kept_text_off(
        &self,
        project: ProjectId,
        from: &ReadFrom,
        provider: String,
    ) -> Result<(), EngineError> {
        let kept = self.kept_here()?;
        if kept.is_empty() {
            return Ok(());
        }
        self.refuse_text(&kept, project, from, provider)
    }

    /// Refuses a new job, made for `project` when it is named, whose set-ups (the step that
    /// combines included) would send a kept project's files off this computer. The shell asks
    /// it before consent; [`Engine::create_job_for`] asks it again.
    pub fn check_kept_new(
        &self,
        new: &NewJob,
        project: Option<ProjectId>,
    ) -> Result<(), EngineError> {
        let providers = NewJob::providers_of(&new.setups);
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
            Some(ids) => {
                let ids: HashSet<&SourceId> = ids.iter().collect();
                let named = found.sources.into_iter();
                named.filter(|s| ids.contains(&s.id)).collect()
            }
        };
        let project = self.job_project(job)?;
        self.refuse_leaving(project, Some(job), &filtered, providers)
    }

    /// Refuses a job on texts that sum up `project`'s documents (its dictionary's proposals)
    /// with `setup`, when the set-up, or the step that combines, leaves this computer and the
    /// project, or one that has a document of it too, is kept on it.
    pub fn check_kept_project(
        &self,
        project: ProjectId,
        setup: &kalamu_core::SetupRequest,
    ) -> Result<(), EngineError> {
        for provider in NewJob::providers_of([setup]) {
            self.check_kept_text(project, &provider, &ReadFrom::Project)?;
        }
        Ok(())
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
        Ok(self.kept_among(&kept, project, Some(id), &sources)?)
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
        Ok(self.kept_among(&kept, None, None, sources)?)
    }
}

/// The kept project a source belongs to: by its link, its bytes, those of any of its pictures
/// for a document made of several, those of the recording paired with it for a transcript
/// imported, or, for a text frozen from a result, those of the source the result was read from,
/// back to the first.
fn kept_source(
    kept: &KeptHere,
    earlier: &Earlier<'_>,
    job: Option<JobId>,
    source: &SourceFile,
) -> Result<Option<KeptProject>, StoreError> {
    let mut job = job;
    let mut source = source.clone();
    let mut seen: HashSet<(JobId, SourceId)> = HashSet::new();
    for _ in 0..DEPTH {
        if let Some(found) = job
            .and_then(|j| kept.linked(j, source.id))
            .or_else(|| kept.holding(&source.sha256))
            .or_else(|| source.pages.iter().find_map(|p| kept.holding(&p.sha256)))
            .or_else(|| kept.holding(&source.recording()?.sha256))
            .or_else(|| kept.holding(&source.scan()?.sha256))
            .or_else(|| {
                source
                    .scan()?
                    .pages
                    .iter()
                    .find_map(|p| kept.holding(&p.sha256))
            })
            .or_else(|| kept.holding(source.origin_sha256.as_deref()?))
        {
            return Ok(Some(found.clone()));
        }
        let Some(from) = &source.derived_from else {
            return Ok(None);
        };
        if !seen.insert((from.job_id, from.source_id)) {
            return Ok(None);
        }
        let read_from = from.job_id;
        let Some(next) = earlier.source(from.job_id, from.source_id)? else {
            return Ok(None);
        };
        job = Some(read_from);
        source = next;
    }
    Ok(None)
}
