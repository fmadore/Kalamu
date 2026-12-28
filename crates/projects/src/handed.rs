//! A reviewed selection gathered to be handed on to a saved pipeline (#671): the documents of a
//! project or of one of its collections, each with the decision its tags carry and whose it is,
//! what a question asked of them said, and the result a pipeline would read the text of. The
//! shell freezes those texts and puts the selection together with the engine
//! (`kalamu_shell::handoff`); what was handed on is `core`'s record ([`kalamu_core::Handoff`]).
//!
//! Read once from the stores as they stand. A model's answer is given as what a model said,
//! never as a decision; between two readings of a document none of which is preferred, nothing
//! is chosen.

use std::collections::HashMap;

use kalamu_core::decision::{Question, QuestionRead};
use kalamu_core::fingerprint::sha256_hex;
use kalamu_core::handoff::EarlierRead;
use kalamu_core::{
    AskedOf, CollectionId, Document, DocumentId, DocumentLink, HandoffCollection, HandoffQuestion,
    HandoffSort, InputFrom, JobId, MemoTarget, Pick, Project, ProjectError, ProjectId, ProviderId,
    ResultCounts, SetupId, SourceFile, SourceId, Task, TiedResult, handoff,
};

use crate::answered::{ChoiceAnswers, LoadedJob, alike, read_again};
use crate::gathered::{Decision, Gathered};
use crate::sorted::said_of;
use crate::{DecisionWords, Projects};

mod manifest;
mod records;

pub use manifest::SelectionManifest;

/// A question the documents were asked, and every job that asked it alike: an analysis's choice
/// asked with the same prompt of the same model, or a quick decision's question in the same
/// words, of the same model, at the same level of detail.
#[derive(Debug, Clone, PartialEq)]
pub struct QuestionAsked {
    pub question: HandoffQuestion,
    /// Asked to sort the documents: a quick decision's, or a question the researcher typed; not
    /// one field of an analysis of something else.
    pub sorts: bool,
    /// The newest first.
    pub by: Vec<(JobId, SetupId)>,
}

/// What quick decisions said of their jobs' sources, as the engine reads it from what is stored
/// (`Engine::decision_table`).
pub type DecisionsSaid = HashMap<(JobId, SetupId, SourceId), Vec<QuestionRead>>;

/// What came of a question for a document.
#[derive(Debug, Clone, PartialEq)]
pub struct Answered {
    pub of: AskedOf,
    /// What it was asked of: the source of its job the document is tied to.
    pub source: SourceFile,
    /// The document's text is another than the one read: another reading preferred since, or a
    /// text file read into text since. Its corrections and its file are the shell's to check.
    pub read_again: bool,
}

/// The result a document's text is read in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadIn {
    Text(InputFrom),
    /// Read several times and none preferred: the readings to choose from.
    Several(Vec<InputFrom>),
    /// Nothing has been read into text from it.
    Nothing,
}

/// The documents a selection is made from, with what has been read and decided of them, read
/// once.
pub struct Reviewed {
    pub(crate) of: Gathered,
    choices: Vec<ChoiceAnswers>,
}

impl Projects {
    /// The documents of `project`, or of `collection` alone, with what has been read and
    /// decided of them.
    pub fn reviewed(
        &self,
        project: ProjectId,
        collection: Option<CollectionId>,
    ) -> Result<Reviewed, ProjectError> {
        let of = self.gathered(project, collection, true)?;
        let choices = self.choice_answers(project, &of.jobs, &of.links)?;
        Ok(Reviewed { of, choices })
    }
}

/// The fingerprint of a quick decision's question as it was asked: its words, its kind, and the
/// level of detail its pages were read at.
fn question_version(question: &Question, resolution: Option<&str>) -> String {
    // A question is always written as JSON.
    sha256_hex(&serde_json::to_vec(&(question, resolution)).unwrap_or_default())
}

impl Reviewed {
    pub fn project(&self) -> &Project {
        &self.of.project
    }

    /// The collection the documents were taken from; none for the whole project.
    pub fn collection(&self) -> Option<&HandoffCollection> {
        self.of.collection.as_ref()
    }

    /// In the project's order.
    pub fn documents(&self) -> &[Document] {
        &self.of.documents
    }

    /// Every question the project's documents were asked, the one asked last first.
    pub fn questions(&self) -> Vec<QuestionAsked> {
        let mut out: Vec<QuestionAsked> = self.choices.iter().map(|c| self.choice(c)).collect();
        for LoadedJob { job, .. } in self.of.newest_first() {
            if job.task != Task::QuickDecision {
                continue;
            }
            for setup in &job.setups {
                let asked = setup.options.questions.iter().flat_map(|q| &q.questions);
                for question in asked {
                    let version = question_version(question, setup.options.resolution.as_deref());
                    let alike = |known: &&mut QuestionAsked| {
                        let q = &known.question;
                        q.task == Task::QuickDecision
                            && q.provider == setup.provider
                            && q.model == setup.model
                            && q.version == version
                    };
                    // Jobs come newest first: one met again is asked earlier.
                    if let Some(known) = out.iter_mut().find(alike) {
                        known.question.first_asked = job.created_at;
                        if !known.by.contains(&(job.id, setup.id)) {
                            known.by.push((job.id, setup.id));
                        }
                        continue;
                    }
                    out.push(QuestionAsked {
                        question: HandoffQuestion {
                            job_id: job.id,
                            setup_id: setup.id,
                            key: question.key.clone(),
                            job_name: job.name.clone(),
                            task: job.task,
                            text: question.instructions.clone(),
                            provider: setup.provider.clone(),
                            model: setup.model.clone(),
                            version,
                            first_asked: job.created_at,
                            field: None,
                            preset_id: None,
                        },
                        sorts: true,
                        by: vec![(job.id, setup.id)],
                    });
                }
            }
        }
        let asked_at = |q: &QuestionAsked| {
            let job = q.question.job_id;
            self.of
                .jobs
                .get(&job)
                .map(|read| (read.job.created_at, job))
        };
        // Two questions of one job keep the order it asked them in.
        out.sort_by_key(|q| std::cmp::Reverse(asked_at(q)));
        out
    }

    /// An analysis's choice as a question, with every analysis that asked it alike.
    fn choice(&self, c: &ChoiceAnswers) -> QuestionAsked {
        let head = self.of.setup(c.job_id, c.setup_id);
        let mut by = vec![(c.job_id, c.setup_id)];
        for LoadedJob { job, .. } in self.of.newest_first() {
            for setup in &job.setups {
                if job.task == Task::Analysis
                    && head.is_some_and(|head| alike(head, setup))
                    && !by.contains(&(job.id, setup.id))
                {
                    by.push((job.id, setup.id));
                }
            }
        }
        QuestionAsked {
            question: HandoffQuestion {
                job_id: c.job_id,
                setup_id: c.setup_id,
                key: c.field.key.clone(),
                job_name: c.job_name.clone(),
                task: Task::Analysis,
                text: c.question.clone().unwrap_or_else(|| c.field.label.clone()),
                provider: c.provider.clone(),
                model: c.model.clone(),
                version: c.prompt.clone(),
                first_asked: c.first_asked,
                field: Some(c.field.clone()),
                preset_id: c.preset_id.clone(),
            },
            sorts: c.question.is_some(),
            by,
        }
    }

    /// The question these documents' decisions most likely rest on: the one whose thresholds
    /// gave some of them (`sorts`, the oldest first), or else the last one asked to sort them;
    /// none when only wider analyses were made.
    pub fn suggested<'a>(
        &self,
        questions: &'a [QuestionAsked],
        sorts: &[HandoffSort],
    ) -> Option<&'a QuestionAsked> {
        let applied = sorts.iter().rev().find_map(|sort| {
            let asked = self.applied_question(sort)?;
            questions
                .iter()
                .find(|q| q.question.text == asked && q.by.iter().any(|(j, _)| *j == sort.job_id))
        });
        applied.or_else(|| questions.iter().find(|q| q.sorts))
    }

    /// The question a record says its thresholds were on, among those its job asked.
    fn applied_question(&self, sort: &HandoffSort) -> Option<String> {
        let job = &self.of.jobs.get(&sort.job_id)?.job;
        let asked = job
            .setups
            .iter()
            .flat_map(|s| s.options.questions.iter())
            .flat_map(|q| &q.questions);
        asked
            .map(|q| &q.instructions)
            .filter(|text| sort.title.ends_with(text.trim()))
            .max_by_key(|text| text.len())
            .cloned()
    }

    /// What became of a source an earlier selection gave a job.
    pub fn earlier(&self, job: JobId, source: SourceId) -> EarlierRead {
        // A job deleted, or taken out of the project with its results.
        let Some(read) = self.of.jobs.get(&job) else {
            return EarlierRead::Unread;
        };
        let every = |ok: fn(&ResultCounts) -> bool| {
            read.job
                .setups
                .iter()
                .all(|setup| read.counts.get(&(setup.id, source)).is_some_and(ok))
        };
        if every(|c| c.pieces > 0 && c.finished >= c.pieces) {
            EarlierRead::Read
        } else if read.job.status.is_unfinished() && !every(|c| c.pieces > 0 && c.failed > 0) {
            EarlierRead::Waiting
        } else {
            EarlierRead::Unread
        }
    }

    /// What came of `asked` for each document it was asked of: its newest answer where a job
    /// gave one, or else where the newest job stands. `said` holds the quick decisions' answers
    /// of the jobs that asked it.
    pub fn answers(
        &self,
        asked: &QuestionAsked,
        said: &DecisionsSaid,
    ) -> HashMap<DocumentId, Answered> {
        let key = &asked.question.key;
        let given: HashMap<(DocumentId, JobId), &str> = self
            .choices
            .iter()
            .filter(|c| c.job_id == asked.question.job_id)
            .filter(|c| c.setup_id == asked.question.setup_id && c.field.key == *key)
            .flat_map(|c| &c.answers)
            .map(|a| ((a.document, a.job_id), a.value.as_str()))
            .collect();
        let by_id: HashMap<DocumentId, &Document> =
            self.of.documents.iter().map(|d| (d.id, d)).collect();
        let mut tied: HashMap<JobId, Vec<&DocumentLink>> = HashMap::new();
        for link in &self.of.links {
            tied.entry(link.job_id).or_default().push(link);
        }
        let mut out: HashMap<DocumentId, Answered> = HashMap::new();
        for &(job_id, setup_id) in &asked.by {
            let Some(read) = self.of.jobs.get(&job_id) else {
                continue;
            };
            let sources: HashMap<SourceId, &SourceFile> =
                read.job.sources.iter().map(|s| (s.id, s)).collect();
            for link in tied.get(&job_id).into_iter().flatten() {
                let (Some(document), Some(source)) =
                    (by_id.get(&link.document_id), sources.get(&link.source_id))
                else {
                    continue;
                };
                let known = out.get(&document.id).map(|a| a.of.answered());
                if known == Some(true) {
                    continue;
                }
                let of = if let Some(value) = given.get(&(document.id, job_id)) {
                    AskedOf::Answer {
                        job_id,
                        value: (*value).to_string(),
                    }
                } else if let Some(said) = said
                    .get(&(job_id, setup_id, source.id))
                    .and_then(|answers| answers.iter().find(|a| a.key == *key))
                    .and_then(|a| a.said.clone())
                {
                    AskedOf::Decision { job_id, said }
                } else {
                    let counts = read
                        .counts
                        .get(&(setup_id, source.id))
                        .copied()
                        .unwrap_or_default();
                    // Every piece read and still nothing: the model gave no answer.
                    let all_told =
                        counts.pieces > 0 && counts.finished + counts.failed >= counts.pieces;
                    if read.job.status.is_unfinished() && !all_told {
                        AskedOf::Waiting { job_id }
                    } else {
                        AskedOf::Failed { job_id }
                    }
                };
                // An older job's answer stands before a newer one's failure.
                if known.is_none() || of.answered() {
                    let again =
                        read_again(&self.of.text_now(document), Some(source), &self.of.jobs);
                    out.insert(
                        document.id,
                        Answered {
                            of,
                            source: (*source).clone(),
                            read_again: again,
                        },
                    );
                }
            }
        }
        out
    }

    /// The decision each document carries and whose it is, with the records of the quick
    /// decisions that gave some of them, the oldest first.
    pub fn decisions(
        &self,
        words: &DecisionWords,
    ) -> (HashMap<DocumentId, Decision>, Vec<HandoffSort>) {
        let (decided, named) = self.of.decisions(words);
        let sorts = self
            .of
            .records
            .iter()
            .filter(|m| named.contains(&m.id))
            .filter_map(|memo| {
                let MemoTarget::Job { job_id } = memo.target else {
                    return None;
                };
                Some(HandoffSort {
                    memo_id: memo.id,
                    job_id,
                    applied_at: memo.created_at,
                    title: memo.title.clone(),
                    text: said_of(&memo.body).to_string(),
                })
            })
            .collect();
        (decided, sorts)
    }

    /// The text a pipeline of `task` reads of a document: the result preferred, or the only one,
    /// of the first task that has any.
    pub fn text_of(&self, document: DocumentId, task: Task) -> ReadIn {
        let tasks = handoff::text_tasks(task);
        match self.of.tied.text_of(document, tasks, |r| self.of.read(r)) {
            Pick::One(r) => self.reading(r).map_or(ReadIn::Nothing, ReadIn::Text),
            Pick::Nothing => ReadIn::Nothing,
            Pick::Several => {
                let several = |task: &&Task| {
                    self.of.tied.pick(document, **task, |r| self.of.read(r)) == Pick::Several
                };
                let mut readings: Vec<InputFrom> = Vec::new();
                if let Some(task) = tasks.iter().find(several) {
                    for result in self.of.tied.of(document, *task).filter(|r| self.of.read(r)) {
                        if let Some(reading) = self.reading(result)
                            && !readings.contains(&reading)
                        {
                            readings.push(reading);
                        }
                    }
                }
                ReadIn::Several(readings)
            }
        }
    }

    fn reading(&self, result: &TiedResult) -> Option<InputFrom> {
        let job = self.of.tied.job(result.job_id)?;
        let setup = job.setups.iter().find(|s| s.id == result.setup_id)?;
        Some(InputFrom::Reading {
            job_id: job.id,
            setup_id: setup.id,
            source_id: result.source_id,
            job_name: job.name.clone(),
            task: job.task,
            model: setup.model.clone(),
        })
    }

    /// The providers that have read something of a document, each once: whether handing it on
    /// sends it somewhere for the first time is told from them.
    pub fn read_by(&self, document: DocumentId) -> Vec<ProviderId> {
        let mut out: Vec<ProviderId> = Vec::new();
        for result in self.of.tied.of_document(document) {
            if !self.of.read(result) {
                continue;
            }
            if let Some(setup) = self.of.setup(result.job_id, result.setup_id)
                && !out.contains(&setup.provider)
            {
                out.push(setup.provider.clone());
            }
        }
        out
    }
}
