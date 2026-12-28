//! A reviewed selection handed on to a job (#671): the documents of a project the researcher
//! kept, given to a saved pipeline, with what was decided of every document they were chosen
//! from, whose decision it was, what the question's model had said of it, and the very text or
//! file the job reads of it.
//!
//! Three things are kept apart. A model's answer is a suggestion and never sends a document on
//! ([`AskedOf`]). A decision is the researcher's, given by hand or by applying a quick decision's
//! thresholds ([`DecidedBy`]). A document that cannot be read is neither: it stays behind, and
//! is said ([`Outcome::CannotRead`]).
//!
//! The record ([`Handoff`]) is frozen when the researcher approves it, before the job starts:
//! tags given, texts corrected and a pipeline edited later change nothing in it. What a later
//! run of the same pipeline finds new, gone or changed is told from it ([`compare`]).
//!
//! Gathered by `projects`, its texts frozen by the engine, put together by the shell. Nothing
//! here reads a file or a database.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::decision::Said;
use crate::fingerprint::sha256_hex;
use crate::{
    CollectionId, DocumentId, Field, HandoffId, JobId, MemoId, ProjectId, ProviderId, SetupId,
    SourceId, TEXT_TASKS, Task, Timestamp,
};

/// The decision a document's tags carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum TagDecision {
    Keep,
    SetAside,
    /// Both, given in two languages or by two people: a conflict to settle, read the same in
    /// every language.
    Both,
}

/// What the job reads of each document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum HandoffReads {
    /// Its text, corrected: the reading preferred, or the only one. A document nothing has been
    /// read into text from goes as its file, where the pipeline reads such a file.
    Texts,
    /// The file itself: the scan, the recording, the text file.
    Files,
}

impl HandoffReads {
    /// What a pipeline of `task` can be given, the usual first: a task that reads pages or
    /// recordings is given the files.
    pub fn offered(task: Task) -> &'static [Self] {
        match task {
            Task::TextExtraction | Task::Contents | Task::AudioTranscription => &[Self::Files],
            Task::TextCorrection | Task::Translation | Task::Analysis | Task::QuickDecision => {
                &[Self::Texts, Self::Files]
            }
        }
    }
}

/// The tasks whose results are a document's text for a pipeline of `task`, in the order they
/// are tried. A correction is given what was extracted or transcribed, never an earlier
/// correction: its own results would otherwise be what its next run reads.
pub fn text_tasks(task: Task) -> &'static [Task] {
    if task == Task::TextCorrection {
        &TEXT_TASKS[1..]
    } else {
        &TEXT_TASKS
    }
}

/// Whose decision a document carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum DecidedBy {
    /// The researcher, for this document.
    Hand,
    /// A quick decision applied at a threshold, whose record is among [`Handoff::sorts`].
    Sort { memo_id: MemoId },
}

/// What came of the question for a document: what a model said, never a decision.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum AskedOf {
    /// An analysis's choice, as corrected.
    Answer { job_id: JobId, value: String },
    /// A quick decision's answer, with its probabilities.
    Decision { job_id: JobId, said: Said },
    /// Asked, and no answer came: the document could not be read, or the model gave none.
    Failed { job_id: JobId },
    /// Asked, and not read yet: its job waits, is paused or was stopped.
    Waiting { job_id: JobId },
}

impl AskedOf {
    /// The job that asked it.
    pub fn job_id(&self) -> JobId {
        match self {
            Self::Answer { job_id, .. }
            | Self::Decision { job_id, .. }
            | Self::Failed { job_id }
            | Self::Waiting { job_id } => *job_id,
        }
    }

    /// Whether a model said something of the document.
    pub fn answered(&self) -> bool {
        matches!(self, Self::Answer { .. } | Self::Decision { .. })
    }
}

/// Where what the job reads comes from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum InputFrom {
    /// The corrected text of one result.
    Reading {
        job_id: JobId,
        setup_id: SetupId,
        source_id: SourceId,
        job_name: String,
        task: Task,
        model: String,
    },
    /// The document's own file.
    File,
}

/// What the job reads of a document, by its fingerprint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HandoffInput {
    pub from: InputFrom,
    pub file_name: String,
    pub sha256: String,
    /// The pages or parts of a reading that were not read, numbered from 1: the text goes on
    /// without them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<u32>>")]
    pub missing: Vec<u32>,
    /// The fingerprint of how its photographed pages were prepared (turned, cropped, split),
    /// when some were: the same file prepared otherwise is read otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub prepared: Option<String>,
}

impl HandoffInput {
    /// Whether a model given `other` is given the very same thing.
    pub fn same_as(&self, other: &Self) -> bool {
        self.sha256 == other.sha256 && self.prepared == other.prepared
    }
}

/// Why a document kept cannot be read as asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum CannotReadWhy {
    /// Nothing has been read into text from it, and the pipeline does not read its file.
    NoText,
    /// The pipeline does not read files of its kind.
    OtherKind,
    /// Its file is no longer where it was added.
    FileMissing,
    /// Its file is not the one that was added: its content has changed since.
    FileChanged,
    /// Its text is longer than the pipeline's model reads.
    TooLong,
}

impl CannotReadWhy {
    /// A stable word for a table's cell.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NoText => "no_text",
            Self::OtherKind => "other_kind",
            Self::FileMissing => "file_missing",
            Self::FileChanged => "file_changed",
            Self::TooLong => "too_long",
        }
    }
}

/// What becomes of a document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum Outcome {
    /// Kept, and read by the job, as this source of it.
    Reads {
        source_id: SourceId,
        input: HandoffInput,
    },
    /// Kept, and not given again: this very text was given to this very version of the pipeline
    /// by an earlier job, as this source of it.
    ReadBefore {
        job_id: JobId,
        source_id: SourceId,
        input: HandoffInput,
        /// That job has not read it yet: it waits, or was stopped, and is resumed instead.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        #[ts(optional, as = "Option<bool>")]
        waiting: bool,
    },
    /// Kept, and left behind: it was read several times and no reading is preferred. Kalamu
    /// never chooses one for the researcher.
    NoReadingChosen { readings: Vec<InputFrom> },
    /// Kept, and left behind: it cannot be read as asked.
    CannotRead { why: CannotReadWhy },
    /// The researcher set it aside.
    SetAside,
    /// No decision, or two that contradict each other.
    Undecided,
}

impl Outcome {
    /// What the job, or an earlier one, reads of the document.
    pub fn input(&self) -> Option<&HandoffInput> {
        match self {
            Self::Reads { input, .. } | Self::ReadBefore { input, .. } => Some(input),
            _ => None,
        }
    }

    /// A stable word for a table's cell.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Reads { .. } => "read_by_the_job",
            Self::ReadBefore { .. } => "read_by_an_earlier_job",
            Self::NoReadingChosen { .. } => "no_reading_chosen",
            Self::CannotRead { .. } => "cannot_be_read",
            Self::SetAside => "set_aside",
            Self::Undecided => "undecided",
        }
    }
}

/// One document the selection was made from, and what became of it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HandoffDocument {
    pub document_id: DocumentId,
    pub title: String,
    /// The document's own file, as it was added to the project, and its fingerprint.
    pub file_name: String,
    pub sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub decision: Option<TagDecision>,
    /// Whose it is; none without a decision, and for two that contradict each other.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub decided_by: Option<DecidedBy>,
    /// What came of the question; none when it was not asked of this document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub asked: Option<AskedOf>,
    /// What the question was answered from is no longer the document's: its text was corrected
    /// or read again since, or its file changed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub changed: bool,
    pub outcome: Outcome,
}

/// The question the documents were judged by, as it was asked.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HandoffQuestion {
    /// The newest job that asked it, its set-up, and the field's or the question's key.
    pub job_id: JobId,
    pub setup_id: SetupId,
    pub key: String,
    pub job_name: String,
    /// An analysis, or a quick decision.
    pub task: Task,
    /// In the researcher's words; for an analysis asked none, the label of its choice.
    pub text: String,
    pub provider: ProviderId,
    pub model: String,
    /// The fingerprint of the wording it was asked in: an analysis's prompt, or a quick
    /// decision's question.
    pub version: String,
    pub first_asked: Timestamp,
    /// An analysis's choice, and its ready-made prompt, for its answers to be said in the
    /// interface's language.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub field: Option<Field>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub preset_id: Option<String>,
}

/// A quick decision applied at a threshold, as its record said when the selection was approved:
/// the question, the thresholds, the models and the counts, in the record's own words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HandoffSort {
    pub memo_id: MemoId,
    pub job_id: JobId,
    pub applied_at: Timestamp,
    pub title: String,
    pub text: String,
}

/// One model the pipeline sends to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HandoffSetup {
    pub provider: ProviderId,
    pub model: String,
    pub prompt_name: String,
    /// The fingerprint of the prompt it froze ([`crate::PromptSnapshot::fingerprint`]).
    pub prompt: String,
    /// It sends what it reads off this computer.
    pub leaves: bool,
    /// It combines what the model before it read of each page (a table of contents).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub combines: bool,
}

/// The saved pipeline, as it stood.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HandoffPipeline {
    pub id: String,
    pub name: String,
    pub task: Task,
    pub saved_at: Timestamp,
    /// The fingerprint of what it asks of a document: its task, models, options, settings and
    /// prompts. Its name, its formats and where it writes are not in it.
    pub version: String,
    pub setups: Vec<HandoffSetup>,
}

/// A collection, by the name it had.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HandoffCollection {
    pub id: CollectionId,
    pub name: String,
}

/// What went forward: a reviewed selection as the researcher approved it, and the job made of
/// it. Never changed once written.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Handoff {
    pub id: HandoffId,
    pub project_id: ProjectId,
    pub approved_at: Timestamp,
    pub job_id: JobId,
    pub job_name: String,
    /// The collection the documents were taken from; the whole project when none.
    pub collection: Option<HandoffCollection>,
    pub reads: HandoffReads,
    pub question: Option<HandoffQuestion>,
    pub sorts: Vec<HandoffSort>,
    pub pipeline: HandoffPipeline,
    /// The run it was compared with: the last one of this pipeline, from the same documents.
    pub earlier: Option<HandoffId>,
    /// Every document the selection was made from, in the project's order.
    pub documents: Vec<HandoffDocument>,
}

/// How many documents there are of each kind. `kept`, `set_aside` and `undecided` make up
/// `documents`; `reads`, `read_before`, `not_chosen` and `cannot_read` make up `kept`; the
/// others count some of them again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HandoffCounts {
    pub documents: u32,
    pub kept: u32,
    /// Kept by hand; the rest of `kept` by a quick decision's thresholds.
    pub kept_by_hand: u32,
    pub set_aside: u32,
    pub set_aside_by_hand: u32,
    pub undecided: u32,
    /// Undecided, and answered by the question's model: a suggestion waiting for the
    /// researcher.
    pub suggested: u32,
    /// Undecided, two decisions contradicting each other.
    pub contradictory: u32,
    pub reads: u32,
    pub read_before: u32,
    pub not_chosen: u32,
    pub cannot_read: u32,
    /// The question could not be answered for them, whatever was decided.
    pub question_failed: u32,
    /// Judged in another text or file than they have now, whatever was decided.
    pub changed: u32,
}

impl HandoffCounts {
    pub fn of(documents: &[HandoffDocument]) -> Self {
        let mut n = Self {
            documents: documents.len() as u32,
            ..Self::default()
        };
        for d in documents {
            let by_hand = d.decided_by == Some(DecidedBy::Hand);
            let answered = d.asked.as_ref().is_some_and(AskedOf::answered);
            match &d.outcome {
                Outcome::SetAside => {
                    n.set_aside += 1;
                    n.set_aside_by_hand += u32::from(by_hand);
                }
                Outcome::Undecided => {
                    n.undecided += 1;
                    if d.decision == Some(TagDecision::Both) {
                        n.contradictory += 1;
                    } else {
                        n.suggested += u32::from(answered);
                    }
                }
                kept => {
                    n.kept += 1;
                    n.kept_by_hand += u32::from(by_hand);
                    match kept {
                        Outcome::Reads { .. } => n.reads += 1,
                        Outcome::ReadBefore { .. } => n.read_before += 1,
                        Outcome::NoReadingChosen { .. } => n.not_chosen += 1,
                        _ => n.cannot_read += 1,
                    }
                }
            }
            n.question_failed += u32::from(matches!(d.asked, Some(AskedOf::Failed { .. })));
            n.changed += u32::from(d.changed);
        }
        n
    }

    /// Kept, and left behind: no reading is chosen for them, or they cannot be read as asked.
    pub fn left_behind(&self) -> u32 {
        self.not_chosen + self.cannot_read
    }
}

/// A record in a list: which run it was, without its documents.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HandoffSummary {
    pub id: HandoffId,
    pub project_id: ProjectId,
    pub approved_at: Timestamp,
    pub job_id: JobId,
    pub job_name: String,
    pub collection: Option<HandoffCollection>,
    pub reads: HandoffReads,
    pub pipeline_id: String,
    pub pipeline_name: String,
    pub counts: HandoffCounts,
}

impl Handoff {
    pub fn summary(&self) -> HandoffSummary {
        HandoffSummary {
            id: self.id,
            project_id: self.project_id,
            approved_at: self.approved_at,
            job_id: self.job_id,
            job_name: self.job_name.clone(),
            collection: self.collection.clone(),
            reads: self.reads,
            pipeline_id: self.pipeline.id.clone(),
            pipeline_name: self.pipeline.name.clone(),
            counts: HandoffCounts::of(&self.documents),
        }
    }

    /// What was read of each document by this run's job or one before it: the job, its source,
    /// and what it was given.
    pub fn given(&self) -> HashMap<DocumentId, (JobId, SourceId, &HandoffInput)> {
        self.documents
            .iter()
            .filter_map(|d| {
                let (job, source, input) = match &d.outcome {
                    Outcome::Reads { source_id, input } => (self.job_id, *source_id, input),
                    Outcome::ReadBefore {
                        job_id,
                        source_id,
                        input,
                        ..
                    } => (*job_id, *source_id, input),
                    _ => return None,
                };
                Some((d.document_id, (job, source, input)))
            })
            .collect()
    }
}

/// Why a document that went forward last time does not now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum RemovedWhy {
    SetAside,
    Undecided,
    /// Still kept, and nothing of it can be read, or no reading is chosen.
    NotReadable,
    /// No longer in the project, or in the collection.
    Gone,
}

/// A document that went forward last time and does not now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Removed {
    pub document_id: DocumentId,
    pub title: String,
    pub why: RemovedWhy,
}

/// What changed in what goes forward since the last run of the same pipeline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SinceEarlier {
    pub handoff_id: HandoffId,
    pub approved_at: Timestamp,
    pub job_id: JobId,
    pub job_name: String,
    /// The pipeline asks otherwise than it did (another model, option, setting or prompt), so
    /// every document is given to it again.
    pub pipeline_changed: bool,
    pub added: Vec<DocumentId>,
    /// Read in another text or file than last time.
    pub changed: Vec<DocumentId>,
    /// Given then as they are now, and read, or still to be read by that job.
    pub unchanged: Vec<DocumentId>,
    /// Given then as they are now, and nothing came of it: that job could not read them, or was
    /// deleted with its answers. They go again.
    pub unread: Vec<DocumentId>,
    pub removed: Vec<Removed>,
}

/// What an earlier job made of a source it was given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EarlierRead {
    Read,
    /// It waits, is running or was stopped, and is resumed instead of given again.
    Waiting,
    /// It failed on it, was cancelled before it, or was deleted.
    Unread,
}

/// Compares what goes forward now with what went forward in `earlier`, document by document,
/// and leaves out of the job, unless they are asked for `again`, those the earlier run already
/// gave, text for text, to this very version of the pipeline: they are said to be read by that
/// run's job. `version` is the pipeline's now; `read` says what became of a source of an
/// earlier job.
pub fn compare(
    earlier: &Handoff,
    version: &str,
    again: bool,
    read: impl Fn(JobId, SourceId) -> EarlierRead,
    now: &mut [HandoffDocument],
) -> SinceEarlier {
    let given = earlier.given();
    let mut out = SinceEarlier {
        handoff_id: earlier.id,
        approved_at: earlier.approved_at,
        job_id: earlier.job_id,
        job_name: earlier.job_name.clone(),
        pipeline_changed: earlier.pipeline.version != version,
        added: Vec::new(),
        changed: Vec::new(),
        unchanged: Vec::new(),
        unread: Vec::new(),
        removed: Vec::new(),
    };
    for d in now.iter_mut() {
        let before = given.get(&d.document_id);
        let Some(input) = d.outcome.input() else {
            if before.is_some() {
                out.removed.push(Removed {
                    document_id: d.document_id,
                    title: d.title.clone(),
                    why: match d.outcome {
                        Outcome::SetAside => RemovedWhy::SetAside,
                        Outcome::Undecided => RemovedWhy::Undecided,
                        _ => RemovedWhy::NotReadable,
                    },
                });
            }
            continue;
        };
        let Some((job_id, source_id, then)) = before else {
            out.added.push(d.document_id);
            continue;
        };
        if !then.same_as(input) {
            out.changed.push(d.document_id);
            continue;
        }
        let made = read(*job_id, *source_id);
        if made == EarlierRead::Unread {
            out.unread.push(d.document_id);
            continue;
        }
        out.unchanged.push(d.document_id);
        if !again && !out.pipeline_changed {
            d.outcome = Outcome::ReadBefore {
                job_id: *job_id,
                source_id: *source_id,
                input: input.clone(),
                waiting: made == EarlierRead::Waiting,
            };
        }
    }
    let here: HashSet<DocumentId> = now.iter().map(|d| d.document_id).collect();
    for d in &earlier.documents {
        if given.contains_key(&d.document_id) && !here.contains(&d.document_id) {
            out.removed.push(Removed {
                document_id: d.document_id,
                title: d.title.clone(),
                why: RemovedWhy::Gone,
            });
        }
    }
    out
}

/// What a document's row says to the digest: everything shown of it but the job's own source
/// id, which is made anew each time the selection is gathered.
#[derive(Serialize)]
struct Seen<'a> {
    document: DocumentId,
    sha256: &'a str,
    decision: Option<TagDecision>,
    decided_by: Option<DecidedBy>,
    asked: &'a Option<AskedOf>,
    changed: bool,
    outcome: &'static str,
    input: Option<&'a HandoffInput>,
    before: Option<(JobId, SourceId, bool)>,
    readings: &'a [InputFrom],
    why: Option<CannotReadWhy>,
}

/// What a selection was shown with, for its [`digest`].
#[derive(Debug, Clone, Copy)]
pub struct Shown<'a> {
    pub reads: HandoffReads,
    pub question: Option<&'a HandoffQuestion>,
    pub sorts: &'a [HandoffSort],
    pub pipeline: &'a HandoffPipeline,
    /// The whole job's price, as estimated.
    pub total_usd: Option<f64>,
    pub documents: &'a [HandoffDocument],
}

/// The fingerprint of a selection as it was shown: which documents go forward and in which
/// text or file, what was decided of the others, the question and the thresholds, what the
/// pipeline asks of whom, and the price. Approving names it, so that whatever changed in
/// between (a decision given, a text corrected, a pipeline edited) is shown again before
/// anything is made.
pub fn digest(shown: &Shown<'_>) -> String {
    let documents: Vec<Seen<'_>> = shown
        .documents
        .iter()
        .map(|d| Seen {
            document: d.document_id,
            sha256: &d.sha256,
            decision: d.decision,
            decided_by: d.decided_by,
            asked: &d.asked,
            changed: d.changed,
            outcome: d.outcome.as_str(),
            input: d.outcome.input(),
            before: match &d.outcome {
                Outcome::ReadBefore {
                    job_id,
                    source_id,
                    waiting,
                    ..
                } => Some((*job_id, *source_id, *waiting)),
                _ => None,
            },
            readings: match &d.outcome {
                Outcome::NoReadingChosen { readings } => readings,
                _ => &[],
            },
            why: match d.outcome {
                Outcome::CannotRead { why } => Some(why),
                _ => None,
            },
        })
        .collect();
    let question = shown
        .question
        .map(|q| (q.job_id, q.setup_id, &q.key, &q.version));
    let sorts: Vec<_> = shown.sorts.iter().map(|s| (s.memo_id, &s.text)).collect();
    let pipeline = shown.pipeline;
    let everything = (
        shown.reads,
        question,
        sorts,
        (&pipeline.id, &pipeline.version, &pipeline.setups),
        shown.total_usd,
        documents,
    );
    // Values of the kinds above are always written as JSON.
    sha256_hex(&serde_json::to_vec(&everything).unwrap_or_default())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;
