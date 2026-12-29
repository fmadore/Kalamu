//! What a pipeline was given before, and what is new, gone or changed in what it is given now: a
//! document whose very text an earlier job of this version read is not given again.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{Handoff, HandoffDocument, HandoffInput, Outcome};
use crate::{DocumentId, HandoffId, JobId, SourceId, Timestamp};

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
    /// The pipeline asks otherwise than when it was given some of these documents (another
    /// model, option, setting or prompt): those are given to it again.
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

/// What a pipeline was given before of the documents it is given now.
#[derive(Debug, Clone, PartialEq)]
pub struct Earlier {
    /// The run compared with: the last selection of every document kept; where there was none,
    /// the first of documents named one by one.
    pub last: Handoff,
    /// The selections of documents named one by one since, the newest first.
    pub named: Vec<Handoff>,
}

impl From<Handoff> for Earlier {
    fn from(last: Handoff) -> Self {
        Self {
            last,
            named: Vec::new(),
        }
    }
}

/// What was last given of a document, by which job, and to which version of the pipeline.
struct Given<'a> {
    job: JobId,
    source: SourceId,
    input: &'a HandoffInput,
    version: &'a str,
}

impl Earlier {
    /// What these documents alone were given, for a selection that names them.
    pub fn only(mut self, documents: &HashSet<DocumentId>) -> Self {
        for run in std::iter::once(&mut self.last).chain(&mut self.named) {
            run.documents.retain(|d| documents.contains(&d.document_id));
        }
        self
    }

    /// The oldest first.
    fn runs(&self) -> impl Iterator<Item = &Handoff> {
        std::iter::once(&self.last).chain(self.named.iter().rev())
    }

    /// What was last given of each document.
    fn given(&self) -> HashMap<DocumentId, Given<'_>> {
        let mut out = HashMap::new();
        for run in self.runs() {
            for (document, (job, source, input)) in run.given() {
                let version = run.pipeline.version.as_str();
                out.insert(
                    document,
                    Given {
                        job,
                        source,
                        input,
                        version,
                    },
                );
            }
        }
        out
    }
}

/// Compares what goes forward now with what went forward before, document by document, and
/// leaves out of the job, unless they are asked for `again`, those an earlier run already gave,
/// text for text, to this very version of the pipeline: they are said to be read by that run's
/// job. `version` is the pipeline's now; `read` says what became of a source of an earlier job.
pub fn compare(
    earlier: &Earlier,
    version: &str,
    again: bool,
    read: impl Fn(JobId, SourceId) -> EarlierRead,
    now: &mut [HandoffDocument],
) -> SinceEarlier {
    let given = earlier.given();
    let Handoff {
        id,
        approved_at,
        job_id,
        job_name,
        ..
    } = &earlier.last;
    let mut out = SinceEarlier {
        handoff_id: *id,
        approved_at: *approved_at,
        job_id: *job_id,
        job_name: job_name.clone(),
        pipeline_changed: given.values().any(|then| then.version != version),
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
        let Some(then) = before else {
            out.added.push(d.document_id);
            continue;
        };
        if !then.input.same_as(input) {
            out.changed.push(d.document_id);
            continue;
        }
        let made = read(then.job, then.source);
        if made == EarlierRead::Unread {
            out.unread.push(d.document_id);
            continue;
        }
        out.unchanged.push(d.document_id);
        if !again && then.version == version {
            d.outcome = Outcome::ReadBefore {
                job_id: then.job,
                source_id: then.source,
                input: input.clone(),
                waiting: made == EarlierRead::Waiting,
            };
        }
    }
    let mut seen: HashSet<DocumentId> = now.iter().map(|d| d.document_id).collect();
    for d in earlier.runs().flat_map(|run| &run.documents) {
        if given.contains_key(&d.document_id) && seen.insert(d.document_id) {
            out.removed.push(Removed {
                document_id: d.document_id,
                title: d.title.clone(),
                why: RemovedWhy::Gone,
            });
        }
    }
    out
}
