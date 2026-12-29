//! What the project screens show: the documents with what has been read from each, and one
//! document with all its results. Read from the job store as it stands, never stored twice.

use std::collections::{HashMap, HashSet};

use kalamu_core::{
    Collection, CollectionId, Document, DocumentId, DocumentLink, JobId, JobReading, JobStatus,
    Memberships, Project, ProjectError, ProjectId, ProviderId, SetupId, SourceId, Task, Timestamp,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::answered::{ChoiceAnswers, LoadedJob, LoadedJobs, asks_a_choice};
use crate::described::{Described, described};
use crate::documents::is_missing;
use crate::{Projects, missing};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProjectView {
    pub project: Project,
    pub collections: Vec<CollectionView>,
    pub documents: Vec<DocumentRow>,
    /// The tags its documents carry, sorted as a reader sorts, each with how many carry it.
    pub tags: Vec<TagView>,
    /// The jobs that read its documents, newest first: the project's activity.
    pub jobs: Vec<JobId>,
    /// The choices its analyses answered, each with the documents it answered: what the table
    /// of documents can be filtered by. Empty when no analysis has a choice.
    pub choices: Vec<ChoiceAnswers>,
    /// The files in the project's own folder in Kalamu's data folder, which deleting it removes
    /// (#274): the originals copied there when it was opened from a file, and the results
    /// written there. The confirmation says so. Organising never touches a file, so this is 0
    /// here; the shell, which knows the data folder, fills it in from the job database's
    /// `ProjectArchive::copied_originals`.
    pub copied_originals: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TagView {
    pub name: String,
    pub documents: u32,
}

/// The tags documents carry, each once and counted, sorted without regard to capitals.
fn tags_of<'a>(carried: impl IntoIterator<Item = &'a String>) -> Vec<TagView> {
    let mut tags: Vec<TagView> = Vec::new();
    // Two tags are one as `same_tag` says, each looked up by the words it compares.
    let mut places: HashMap<String, usize> = HashMap::new();
    for tag in carried {
        let place = *places.entry(tag.to_lowercase()).or_insert_with(|| {
            tags.push(TagView {
                name: tag.clone(),
                documents: 0,
            });
            tags.len() - 1
        });
        tags[place].documents += 1;
    }
    tags.sort_by_key(|t| (t.name.to_lowercase(), t.name.clone()));
    tags
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CollectionView {
    pub collection: Collection,
    pub documents: u32,
}

/// A document's line in the project's table.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DocumentRow {
    pub document: Document,
    pub collections: Vec<CollectionId>,
    /// What has been read from it, task by task.
    pub tasks: Vec<TaskBrief>,
    /// The file is no longer where it was added.
    pub missing: bool,
    /// Other documents of the project with the same content.
    pub same_content: u32,
    /// When a job that read it was last started.
    pub last_run: Option<Timestamp>,
    /// The researcher's decision, Keep or Set aside, read from its tags in every interface
    /// language by the shell, which knows the words ([`ProjectView::read_decisions`]); none
    /// until then, and for a document not decided.
    #[serde(default)]
    pub decision: Option<crate::TagDecision>,
}

impl DocumentRow {
    /// The file a new job reads for this document when it is chosen on the *Projects* page (its
    /// *New job with these* and *Run a workflow*): its original, where it was added.
    /// None when the file is no longer there, for a YouTube video, which has no file, and for a
    /// subtitle file, which no task reads: its transcript is read from its result. The
    /// interface's `selectionPaths` (`src/lib/projects.ts`) says the same for its selection bar.
    pub fn file_for_new_job(&self) -> Option<&str> {
        let kind = self.document.source.kind;
        (!self.missing && kind != kalamu_core::InputKind::YouTube && !kind.is_imported())
            .then_some(self.document.source.path.as_str())
    }
}

/// One task's results for a document, counted.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TaskBrief {
    pub task: Task,
    /// Set-ups of the jobs tied to the document: each is one result.
    pub results: u32,
    /// Results with every piece read.
    pub finished: u32,
    /// Results with every piece reviewed by the researcher.
    pub reviewed: u32,
    /// The researcher chose one of them as preferred.
    pub preferred: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DocumentBrief {
    pub id: DocumentId,
    pub title: String,
    pub path: String,
}

impl DocumentBrief {
    pub(crate) fn of(d: &Document) -> Self {
        Self {
            id: d.id,
            title: d.title.clone(),
            path: d.source.path.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DocumentDetail {
    pub document: Document,
    /// Its source's description as it stands: its own parts, else the project's.
    pub described: Vec<Described>,
    pub collections: Vec<CollectionId>,
    pub missing: bool,
    pub same_content: Vec<DocumentBrief>,
    /// Every result, newest job first.
    pub results: Vec<DocumentResult>,
    pub project: ProjectOutline,
}

/// What a document's page shows of its project, which it never reads whole: the name and the
/// description its documents share, with the collections and tags there are to choose from.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProjectOutline {
    pub project: Project,
    pub collections: Vec<Collection>,
    /// Sorted as a reader sorts.
    pub tags: Vec<String>,
}

/// One set-up of one job over the document: a result, with where it stands.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DocumentResult {
    pub job_id: JobId,
    pub job_name: String,
    pub job_status: JobStatus,
    pub task: Task,
    pub created_at: Timestamp,
    /// The job's source that is this document, to open its review.
    pub source_id: SourceId,
    /// Its file's name in the job: all that tells apart two files one set-up read in one job,
    /// once their documents are merged.
    pub file_name: String,
    pub setup_id: SetupId,
    pub setup_label: String,
    pub provider: ProviderId,
    pub model: String,
    pub pieces: u32,
    pub finished: u32,
    pub failed: u32,
    /// Pieces the researcher marked as reviewed, and those corrected.
    pub reviewed: u32,
    pub corrected: u32,
    /// What its own calls cost (not results reused from the cache).
    pub cost_usd: Option<f64>,
    pub preferred: bool,
}

/// The jobs a project's links name, each read once: its record and its results counted where
/// they are kept, never its pieces to count them here. A job deleted meanwhile is left out.
pub(crate) struct Loaded {
    pub(crate) jobs: LoadedJobs,
}

/// What is read of the jobs a project's links name.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Wanted {
    /// One document: the results of the files it is linked to alone.
    Document,
    /// The whole project: every result of each job counted, and, with `answers`, the pieces and
    /// corrections of each analysis that asked a choice, for the project's table to read its
    /// answers.
    Project { answers: bool },
}

impl Loaded {
    pub(crate) fn read(
        projects: &Projects,
        links: &[DocumentLink],
        wanted: Wanted,
    ) -> Result<Self, ProjectError> {
        let whole = wanted != Wanted::Document;
        let answers = wanted == Wanted::Project { answers: true };
        let store = projects.jobs.as_ref();
        let mut jobs = LoadedJobs::new();
        let mut gone = HashSet::new();
        for link in links {
            let id = link.job_id;
            if !jobs.contains_key(&id) && !gone.contains(&id) {
                match store.job(id) {
                    Ok(job) => {
                        let read = LoadedJob {
                            counts: if whole {
                                store.result_counts(id, None)?
                            } else {
                                HashMap::new()
                            },
                            reading: if answers && asks_a_choice(&job) {
                                Some(JobReading::read(store, id)?)
                            } else {
                                None
                            },
                            job,
                        };
                        jobs.insert(id, read);
                    }
                    Err(kalamu_core::StoreError::NotFound) => {
                        gone.insert(id);
                    }
                    Err(e) => return Err(e.into()),
                }
            }
            if let Some(read) = jobs.get_mut(&id).filter(|_| !whole) {
                read.counts
                    .extend(store.result_counts(id, Some(link.source_id))?);
            }
        }
        Ok(Self { jobs })
    }

    /// Each set-up's result over the linked source, without its cost nor its file's name.
    fn results(&self, link: &DocumentLink) -> Vec<DocumentResult> {
        let Some(LoadedJob { job, counts, .. }) = self.jobs.get(&link.job_id) else {
            return Vec::new();
        };
        job.setups
            .iter()
            .map(|setup| {
                let counted = counts
                    .get(&(setup.id, link.source_id))
                    .copied()
                    .unwrap_or_default();
                DocumentResult {
                    job_id: job.id,
                    job_name: job.name.clone(),
                    job_status: job.status,
                    task: job.task,
                    created_at: job.created_at,
                    source_id: link.source_id,
                    file_name: String::new(),
                    setup_id: setup.id,
                    setup_label: setup.label.clone(),
                    provider: setup.provider.clone(),
                    model: setup.model.clone(),
                    pieces: counted.pieces,
                    finished: counted.finished,
                    failed: counted.failed,
                    reviewed: counted.reviewed,
                    corrected: counted.corrected,
                    cost_usd: None,
                    preferred: false,
                }
            })
            .collect()
    }

    /// The linked source's file name, as its job holds it.
    fn file_name(&self, link: &DocumentLink) -> &str {
        self.jobs
            .get(&link.job_id)
            .and_then(|read| read.job.sources.iter().find(|s| s.id == link.source_id))
            .map_or("", |source| source.file_name.as_str())
    }
}

impl Projects {
    pub fn view(&self, id: ProjectId) -> Result<ProjectView, ProjectError> {
        let project = self.store.project(id).map_err(missing)?;
        let collections = self.store.collections(id)?;
        let documents = self.store.documents(id)?;
        let members = self.store.members(id)?;
        let links = self.store.links(id)?;
        let preferred = self.store.preferred(id)?;
        let loaded = Loaded::read(self, &links, Wanted::Project { answers: true })?;

        // Grouped once, each in the order it was listed: a document's links and collections,
        // the documents that share a content, the tasks a result is preferred for.
        let mut links_of: HashMap<DocumentId, Vec<&DocumentLink>> = HashMap::new();
        for link in &links {
            links_of.entry(link.document_id).or_default().push(link);
        }
        let collections_of = Memberships::new(&members);
        let mut held: HashMap<CollectionId, u32> = HashMap::new();
        for (collection, _) in &members {
            *held.entry(*collection).or_default() += 1;
        }
        let mut alike: HashMap<&str, u32> = HashMap::new();
        for document in &documents {
            *alike.entry(document.source.sha256.as_str()).or_default() += 1;
        }
        let preferred: HashSet<(DocumentId, Task)> =
            preferred.iter().map(|p| (p.document_id, p.task)).collect();

        let rows = documents
            .iter()
            .map(|document| {
                let mut tasks: Vec<TaskBrief> = Vec::new();
                let mut last_run: Option<Timestamp> = None;
                for link in links_of.get(&document.id).into_iter().flatten() {
                    for result in loaded.results(link) {
                        last_run =
                            Some(last_run.map_or(result.created_at, |t| t.max(result.created_at)));
                        let brief = match tasks.iter_mut().find(|t| t.task == result.task) {
                            Some(brief) => brief,
                            None => {
                                tasks.push(TaskBrief {
                                    task: result.task,
                                    results: 0,
                                    finished: 0,
                                    reviewed: 0,
                                    preferred: preferred.contains(&(document.id, result.task)),
                                });
                                let last = tasks.len() - 1;
                                &mut tasks[last]
                            }
                        };
                        brief.results += 1;
                        if result.pieces > 0 && result.finished == result.pieces {
                            brief.finished += 1;
                        }
                        if result.pieces > 0 && result.reviewed == result.pieces {
                            brief.reviewed += 1;
                        }
                    }
                }
                tasks.sort_by_key(|t| Task::ALL.iter().position(|x| *x == t.task));
                DocumentRow {
                    collections: collections_of.of(document.id).to_vec(),
                    tasks,
                    missing: is_missing(&document.source),
                    // The others with its content: all of them but itself.
                    same_content: alike
                        .get(document.source.sha256.as_str())
                        .map_or(0, |n| n.saturating_sub(1)),
                    last_run,
                    decision: None,
                    document: document.clone(),
                }
            })
            .collect();

        let mut jobs: Vec<(Timestamp, JobId)> = loaded
            .jobs
            .values()
            .map(|read| (read.job.created_at, read.job.id))
            .collect();
        jobs.sort_by(|a, b| b.cmp(a));
        let choices = self.choice_answers(id, &loaded.jobs, &links)?;
        Ok(ProjectView {
            collections: collections
                .into_iter()
                .map(|collection| CollectionView {
                    documents: held.get(&collection.id).copied().unwrap_or_default(),
                    collection,
                })
                .collect(),
            tags: tags_of(documents.iter().flat_map(|d| &d.tags)),
            documents: rows,
            jobs: jobs.into_iter().map(|(_, id)| id).collect(),
            choices,
            project,
            copied_originals: 0,
        })
    }

    pub fn document(
        &self,
        project: ProjectId,
        id: DocumentId,
    ) -> Result<DocumentDetail, ProjectError> {
        let document = self.document_in(project, id)?;
        let links = self.store.document_links(id)?;
        let preferred = self.store.preferred(project)?;
        let loaded = Loaded::read(self, &links, Wanted::Document)?;
        let mut results = Vec::new();
        for link in &links {
            let file_name = loaded.file_name(link);
            for mut result in loaded.results(link) {
                result.file_name = file_name.to_string();
                result.cost_usd =
                    self.jobs
                        .result_cost(result.job_id, result.setup_id, link.source_id)?;
                result.preferred = preferred.iter().any(|p| {
                    p.document_id == id
                        && p.job_id == result.job_id
                        && p.setup_id == result.setup_id
                });
                results.push(result);
            }
        }
        results.sort_by_key(|r| std::cmp::Reverse(r.created_at));
        let alike = self
            .store
            .documents_holding(project, &document.source.sha256)?;
        let outline = ProjectOutline {
            project: self.store.project(project).map_err(missing)?,
            collections: self.store.collections(project)?,
            tags: tags_of(&self.store.tags(project)?)
                .into_iter()
                .map(|t| t.name)
                .collect(),
        };
        Ok(DocumentDetail {
            described: described(&document, &outline.project.source_defaults),
            collections: self.store.document_collections(id)?,
            missing: is_missing(&document.source),
            same_content: alike
                .iter()
                .filter(|d| d.id != id)
                .map(DocumentBrief::of)
                .collect(),
            results,
            project: outline,
            document,
        })
    }
}
