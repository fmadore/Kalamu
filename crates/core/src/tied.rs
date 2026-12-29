//! The results tied to a project's documents: each set-up of each job read from a document's
//! source, and which of them the researcher preferred. Worked out here once for what reads a
//! project's results (export profiles, the review queue, search and the dictionary), so that
//! each reads the jobs once, skips a job deleted since it was tied, and returns any other
//! failure of the job store rather than counting it as nothing read.

use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, HashMap, HashSet};

use crate::{
    DocumentId, DocumentLink, Job, JobId, PreferredResult, SetupId, SourceFile, SourceId,
    StoreError, Task,
};

/// One result of a document: a set-up of a job over the document's source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TiedResult {
    pub document_id: DocumentId,
    pub job_id: JobId,
    pub setup_id: SetupId,
    pub source_id: SourceId,
    pub task: Task,
    /// The researcher chose it as the document's result for its task.
    pub preferred: bool,
}

/// Every result tied to some of a project's documents, with the jobs they belong to.
#[derive(Debug, Clone, Default)]
pub struct TiedResults {
    jobs: HashMap<JobId, Job>,
    results: Vec<TiedResult>,
    /// Each document's results, by their place in `results`: a project of thousands asks of
    /// each document in turn.
    of: HashMap<DocumentId, Vec<usize>>,
    preferences: HashMap<(DocumentId, Task), PreferredResult>,
}

/// The tasks whose text a document is read in, in the order they are tried: a correction is the
/// researcher's best text of a page, then the page or the recording read. A translation is not:
/// a passage quoted from it would not be the document's own words.
pub const TEXT_TASKS: [Task; 3] = [
    Task::TextCorrection,
    Task::TextExtraction,
    Task::AudioTranscription,
];

/// What a project's document is read in, when its text is wanted: chosen by `projects`, read by
/// the engine and the shells.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextOf {
    /// A result's corrected text, to be frozen before it is sent.
    Result {
        job_id: JobId,
        setup_id: SetupId,
        source_id: SourceId,
    },
    /// The document is a text file that no task has read: its own words, sent as they are.
    Own(Box<SourceFile>),
    /// Several results of the first task that has any, none preferred: the researcher chooses
    /// one in the document first.
    Undecided,
    /// Nothing has been read into text from it yet.
    Nothing,
}

/// The one result a document is read in for a task, or why there is none.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Pick<'a> {
    One(&'a TiedResult),
    /// Several results and none preferred: Kalamu never chooses between two readings the
    /// researcher has not.
    Several,
    Nothing,
}

impl TiedResults {
    /// The result a document is read in for `task`: the one preferred, or the only one
    /// `finished` says holds something. A choice whose result has gone since chooses nothing:
    /// Kalamu never picks another.
    pub fn pick(
        &self,
        document: DocumentId,
        task: Task,
        finished: impl Fn(&TiedResult) -> bool,
    ) -> Pick<'_> {
        let mut seen = HashSet::new();
        let candidates: Vec<&TiedResult> = self
            .of(document, task)
            .filter(|r| finished(r))
            .filter(|r| seen.insert((r.job_id, r.setup_id, r.source_id)))
            .collect();
        match self.preference(document, task) {
            Some(p) => candidates
                .into_iter()
                .find(|r| r.job_id == p.job_id && r.setup_id == p.setup_id)
                .map_or(Pick::Nothing, Pick::One),
            None => match candidates.as_slice() {
                [] => Pick::Nothing,
                [only] => Pick::One(only),
                _ => Pick::Several,
            },
        }
    }

    /// The result whose text a document is read in: the first of `tasks` that has any
    /// ([`TEXT_TASKS`] for the document's own words).
    pub fn text_of(
        &self,
        document: DocumentId,
        tasks: &[Task],
        finished: impl Fn(&TiedResult) -> bool,
    ) -> Pick<'_> {
        tasks
            .iter()
            .map(|task| self.pick(document, *task, &finished))
            .find(|p| *p != Pick::Nothing)
            .unwrap_or(Pick::Nothing)
    }

    /// Reads, through `load`, each job tied by `links` to a document `keep` accepts, once. A
    /// job deleted since it was tied is left out; any other failure is returned. The results
    /// are in the order of the links, then of each job's set-ups.
    pub fn read(
        links: &[DocumentLink],
        preferred: &[PreferredResult],
        keep: impl Fn(DocumentId) -> bool,
        mut load: impl FnMut(JobId) -> Result<Job, StoreError>,
    ) -> Result<Self, StoreError> {
        let mut preferences = HashMap::new();
        for p in preferred {
            preferences
                .entry((p.document_id, p.task))
                .or_insert_with(|| p.clone());
        }
        let mut jobs: HashMap<JobId, Option<Job>> = HashMap::new();
        let mut results: Vec<TiedResult> = Vec::new();
        let mut of: HashMap<DocumentId, Vec<usize>> = HashMap::new();
        let mut seen = HashSet::new();
        for link in links.iter().filter(|l| keep(l.document_id)) {
            let job = match jobs.entry(link.job_id) {
                Entry::Occupied(known) => known.into_mut(),
                Entry::Vacant(slot) => slot.insert(match load(link.job_id) {
                    Ok(job) => Some(job),
                    Err(StoreError::NotFound) => None,
                    Err(e) => return Err(e),
                }),
            };
            let Some(job) = job.as_ref() else {
                continue;
            };
            for setup in &job.setups {
                if !seen.insert((link.document_id, job.id, setup.id, link.source_id)) {
                    continue;
                }
                of.entry(link.document_id).or_default().push(results.len());
                results.push(TiedResult {
                    document_id: link.document_id,
                    job_id: job.id,
                    setup_id: setup.id,
                    source_id: link.source_id,
                    task: job.task,
                    preferred: preferences
                        .get(&(link.document_id, job.task))
                        .is_some_and(|p| p.job_id == job.id && p.setup_id == setup.id),
                });
            }
        }
        Ok(Self {
            jobs: jobs
                .into_iter()
                .filter_map(|(id, job)| Some((id, job?)))
                .collect(),
            results,
            of,
            preferences,
        })
    }

    pub fn job(&self, id: JobId) -> Option<&Job> {
        self.jobs.get(&id)
    }

    /// The jobs read, by id, so that what depends on their order is the same each time.
    pub fn jobs(&self) -> Vec<&Job> {
        let mut jobs: Vec<&Job> = self.jobs.values().collect();
        jobs.sort_by_key(|j| j.id);
        jobs
    }

    /// Every result, in the order of the links.
    pub fn all(&self) -> &[TiedResult] {
        &self.results
    }

    /// A document's results, in the order of the links.
    pub fn of_document(&self, document: DocumentId) -> impl Iterator<Item = &TiedResult> {
        self.of
            .get(&document)
            .into_iter()
            .flatten()
            .map(|at| &self.results[*at])
    }

    /// A document's results for a task.
    pub fn of(&self, document: DocumentId, task: Task) -> impl Iterator<Item = &TiedResult> {
        self.of_document(document).filter(move |r| r.task == task)
    }

    /// The tasks a document has results of, in the order tasks are listed.
    pub fn tasks(&self, document: DocumentId) -> Vec<Task> {
        let mut tasks: Vec<Task> = self.of_document(document).map(|r| r.task).collect();
        tasks.sort_by_key(|t| Task::ALL.iter().position(|x| x == t));
        tasks.dedup();
        tasks
    }

    /// The choice the researcher made for a document's task, even if its job or set-up has gone
    /// since.
    pub fn preference(&self, document: DocumentId, task: Task) -> Option<&PreferredResult> {
        self.preferences.get(&(document, task))
    }

    /// The result the researcher preferred for a document's task, while it still exists.
    pub fn preferred(&self, document: DocumentId, task: Task) -> Option<&TiedResult> {
        self.of(document, task).find(|r| r.preferred)
    }

    /// Every document's results, task by task, the documents in id order and the tasks in the
    /// order tasks are listed.
    pub fn by_document_and_task(&self) -> BTreeMap<(DocumentId, usize), Vec<&TiedResult>> {
        let mut out: BTreeMap<(DocumentId, usize), Vec<&TiedResult>> = BTreeMap::new();
        for r in &self.results {
            let order = Task::ALL.iter().position(|t| *t == r.task).unwrap_or(0);
            out.entry((r.document_id, order)).or_default().push(r);
        }
        out
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::{
        JobSettings, JobStatus, OutputSettings, PromptSnapshot, ProviderId, Setup, SetupOptions,
        Timestamp,
    };

    fn setup() -> Setup {
        Setup {
            id: SetupId::new(),
            label: "a".into(),
            provider: ProviderId::new("gemini"),
            model: "gemini-flash".into(),
            prompt: PromptSnapshot {
                preset_id: None,
                preset_name: "Printed".into(),
                template: String::new(),
                text: String::new(),
                user_prompt: String::new(),
                schema: None,
            },
            options: SetupOptions::default(),
            merge: None,
            pages_cap: None,
            windows: None,
        }
    }

    fn job(task: Task, setups: usize) -> Job {
        Job {
            id: JobId::new(),
            name: "job".into(),
            task,
            created_at: Timestamp::now(),
            sources: Vec::new(),
            setups: (0..setups).map(|_| setup()).collect(),
            settings: JobSettings::default(),
            output: OutputSettings::default(),
            status: JobStatus::Completed,
        }
    }

    fn link(document: DocumentId, job: &Job) -> DocumentLink {
        DocumentLink {
            document_id: document,
            job_id: job.id,
            source_id: SourceId::new(),
            linked_at: Timestamp::now(),
        }
    }

    #[test]
    fn reads_each_job_once_and_skips_deleted_ones() {
        let (a, b) = (DocumentId::new(), DocumentId::new());
        let compared = job(Task::TextExtraction, 2);
        let gone = job(Task::Analysis, 1);
        let links = [link(a, &compared), link(b, &compared), link(a, &gone)];
        let preferred = [PreferredResult {
            document_id: a,
            task: Task::TextExtraction,
            job_id: compared.id,
            setup_id: compared.setups[1].id,
        }];
        let mut loads = 0;
        let tied = TiedResults::read(
            &links,
            &preferred,
            |_| true,
            |id| {
                loads += 1;
                if id == compared.id {
                    Ok(compared.clone())
                } else {
                    Err(StoreError::NotFound)
                }
            },
        )
        .unwrap();
        assert_eq!(loads, 2);
        assert_eq!(tied.all().len(), 4);
        assert_eq!(tied.tasks(a), [Task::TextExtraction]);
        let chosen = tied.preferred(a, Task::TextExtraction).unwrap();
        assert_eq!(chosen.setup_id, compared.setups[1].id);
        assert!(tied.preferred(b, Task::TextExtraction).is_none());
        assert!(tied.preference(a, Task::TextExtraction).is_some());
        assert_eq!(tied.by_document_and_task().len(), 2);
    }

    #[test]
    fn keeps_only_the_documents_asked_for_and_returns_other_failures() {
        let (a, b) = (DocumentId::new(), DocumentId::new());
        let j = job(Task::Analysis, 1);
        let links = [link(a, &j), link(b, &j)];
        let tied = TiedResults::read(&links, &[], |d| d == b, |_| Ok(j.clone())).unwrap();
        assert!(tied.all().iter().all(|r| r.document_id == b));
        let failed = TiedResults::read(
            &links,
            &[],
            |_| true,
            |_| Err(StoreError::Database("locked".into())),
        );
        assert!(failed.is_err());
    }

    #[test]
    fn merged_document_with_two_sources_from_one_job_keeps_finished_and_flags_ambiguity() {
        let doc = DocumentId::new();
        let j = job(Task::TextExtraction, 1);
        let first = link(doc, &j);
        let second = link(doc, &j);
        let links = [first.clone(), second.clone()];
        let tied = TiedResults::read(&links, &[], |_| true, |_| Ok(j.clone())).unwrap();

        // First source failed, second succeeded: the finished result must not be dropped.
        assert_eq!(
            tied.pick(doc, Task::TextExtraction, |r| r.source_id
                == second.source_id),
            Pick::One(&TiedResult {
                document_id: doc,
                job_id: j.id,
                setup_id: j.setups[0].id,
                source_id: second.source_id,
                task: Task::TextExtraction,
                preferred: false,
            })
        );

        // Both sources succeeded with no preference: ambiguous, never silently picks one.
        assert_eq!(
            tied.pick(doc, Task::TextExtraction, |_| true),
            Pick::Several
        );
    }
}
