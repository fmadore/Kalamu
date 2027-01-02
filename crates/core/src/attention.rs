//! The review queue ([#85](https://github.com/fmadore/Kalamu/issues/85)): across a project's
//! documents, the pages and answers that need the researcher, each with its reason.
//!
//! The queue is gathered from what is already stored (pieces that failed or are not read yet,
//! answers cut off at the model's limit, set-ups of a job that read a piece differently, inputs
//! frozen from a result that has changed since, answers not yet reviewed); it never calls a
//! model. Nothing in it approves anything: a piece is reviewed only when the researcher marks it
//! so, and agreement between models is no more than the absence of one reason.
//!
//! The project chooses which results the queue reads ([`ReviewScope`]); the engine, which knows
//! the stored pieces, says what each needs ([`ReviewQueue`]).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{
    CutReason, DocumentId, FailureReason, JobId, PieceRef, SampleCounts, SampleSpec, SetupId,
    SourceId, Task, Timestamp,
};

/// One result the queue reads: a set-up of a job over the source that is a document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReviewTarget {
    pub document_id: DocumentId,
    /// The document's title, to name it in the queue.
    pub document: String,
    pub job_id: JobId,
    pub source_id: SourceId,
    pub setup_id: SetupId,
    /// The researcher's preferred result for the document's task.
    pub preferred: bool,
}

/// What the queue covers: how many documents are in scope, and the results it reads from them.
/// A document with several results is still one document.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReviewScope {
    pub documents: u32,
    pub targets: Vec<ReviewTarget>,
    /// A random sample of the pages nothing flags, asked for in this scope.
    #[serde(default)]
    pub sample: Option<SampleSpec>,
    /// The items the researcher kept aside, with their notes.
    #[serde(default)]
    pub kept: Vec<KeptAside>,
}

/// An item the researcher kept aside for later, with a note: it stays listed, apart. Kept for
/// one answer (`revision`): a new answer to the same piece is not kept aside with it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct KeptAside {
    pub job_id: JobId,
    pub setup_id: SetupId,
    pub source_id: SourceId,
    /// The piece, or `None` for the result as a whole.
    pub index: Option<u32>,
    /// The answer it was kept aside with, as the queue names it ([`QueueItem::revision`]).
    pub revision: Option<String>,
    pub note: String,
    pub kept_at: Timestamp,
}

impl KeptAside {
    /// Whether it was kept aside for this item, whatever answer the item now holds.
    pub fn is_for(&self, item: &QueueItem) -> bool {
        self.job_id == item.job_id
            && self.setup_id == item.setup_id
            && self.source_id == item.source_id
            && self.index == item.index
    }
}

/// What the researcher said when keeping an item aside.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct KeptNote {
    pub note: String,
    pub kept_at: Timestamp,
    /// Kept aside with the answer the item holds now. When `false`, it was kept aside with an
    /// earlier answer, and the new one is not: it is listed with the others again.
    pub current: bool,
}

/// Why a piece, or a result as a whole, is in the queue.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum Signal {
    /// Processing failed, with the reason stored (in English, and as an id the interface
    /// words when it had one); nothing was read to review.
    Failed {
        error: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        reason: Option<FailureReason>,
    },
    /// Not read yet: waiting, being read, with the provider in a batch, or never started.
    NotRead,
    /// The answer stopped before its end, at the model's output limit or for the reason the
    /// provider gave: the end may be missing.
    Truncated { reason: CutReason },
    /// A transcript that says nothing for a minute or more, once or several times
    /// ([`crate::timed::wordless`]): the recording is silent there, or the model left speech
    /// out. `longest_ms` is how long the longest lasts, and `from_ms` where it begins, from the
    /// start of the recording.
    Wordless {
        stretches: u32,
        #[ts(type = "number")]
        longest_ms: u64,
        #[ts(type = "number")]
        from_ms: u64,
    },
    /// An analysis that cites its text, with something for the researcher to settle
    /// ([`crate::analysis::cited::unsettled`]): answers set apart since no passage shows them,
    /// and entries whose passage stands in several places of the text.
    Passages { left_out: u32, unsure: u32 },
    /// References of a bibliography that begin on the page and are still to check: the model was
    /// unsure of them, or what it read does not hold together
    /// ([`crate::bibliography::CitedReference::to_check`]).
    References { to_check: u32 },
    /// A translation to read against its original at some places ([`crate::translated`]):
    /// paragraphs that nothing seems to translate, numbers and terms of the glossary that it does
    /// not hold, and its length, in percent of what is usual, where it is far from it. Those the
    /// researcher found right are not counted.
    Translation {
        paragraphs: u32,
        numbers: u32,
        terms: u32,
        length: Option<u32>,
    },
    /// Open findings from a register check set attached to this records job
    /// ([`crate::records::checks`]): broken rules and incomplete input kept apart.
    RegisterChecks { broken: u32, incomplete: u32 },
    /// Other set-ups of the same job read it differently: their labels, how many words
    /// differ from the one that differs most (texts), and the fields answered differently
    /// (analyses and tables of contents). Prose fields are not compared, since two models
    /// never word a summary alike.
    Disagrees {
        with: Vec<String>,
        words: u32,
        fields: Vec<String>,
    },
    /// Read from a text frozen from an earlier result that has been corrected or read further
    /// since (`gone` when that result's job was deleted), or, with `unit`, from a document
    /// unit's pages since changed (`gone` when the unit was deleted): this answer read an
    /// earlier version.
    Stale { gone: bool, unit: bool },
    /// Read, and not yet marked as reviewed by the researcher.
    NotReviewed,
}

impl Signal {
    /// Every kind of signal, as serialised, in the order the queue lists its reasons: the
    /// interface reads them from `src/lib/coreLists.json` rather than keeping its own copy.
    pub const KINDS: [&'static str; 11] = [
        "failed",
        "not_read",
        "truncated",
        "wordless",
        "passages",
        "references",
        "translation",
        "register_checks",
        "disagrees",
        "stale",
        "not_reviewed",
    ];

    /// A processing problem: nothing was read, so there is no answer to review.
    pub fn is_processing(&self) -> bool {
        matches!(self, Self::Failed { .. } | Self::NotRead)
    }
}

/// One line of the queue: a piece of a result, or the result as a whole, with its reasons.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct QueueItem {
    pub document_id: DocumentId,
    pub document: String,
    pub job_id: JobId,
    pub job_name: String,
    pub task: Task,
    pub source_id: SourceId,
    pub setup_id: SetupId,
    pub setup_label: String,
    pub model: String,
    pub preferred: bool,
    /// The page, passage, segment or whole document read; `None` for the result as a whole:
    /// never started, or read from an input that has changed since.
    pub piece: Option<PieceRef>,
    /// The piece's position in its source, from 0, to open the review there.
    pub index: Option<u32>,
    /// The stored answer: the first characters of its fingerprint, and when it was stored. A
    /// new answer is a new revision, and its review starts afresh.
    pub revision: Option<String>,
    pub answered_at: Option<Timestamp>,
    /// Why it is listed; empty only for a page drawn into the sample that nothing flags.
    pub signals: Vec<Signal>,
    /// Marked as reviewed by the researcher; corrected by them.
    pub reviewed: bool,
    pub corrected: bool,
    /// A processing problem, kept apart from answers that need review.
    pub processing: bool,
    /// Still needs the researcher: a processing problem or a changed input, or an answer not
    /// reviewed. A reviewed item stays listed, as resolved, for as long as its reasons hold.
    pub open: bool,
    /// When the researcher last saved a correction or a review of it.
    pub decided_at: Option<Timestamp>,
    /// Drawn at random into the sample of pages nothing flags: listed for that, not for a
    /// problem.
    pub sample: bool,
    /// Kept aside by the researcher, with their note.
    pub kept: Option<KeptNote>,
}

impl QueueItem {
    /// Flagged for a reason beyond not being reviewed yet.
    pub fn flagged(&self) -> bool {
        self.signals.iter().any(|s| *s != Signal::NotReviewed)
    }
}

/// The queue's coverage: what the counts are out of is said with them, and filtering the items
/// never changes them.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct QueueCounts {
    /// Documents in scope, and those of them with at least one piece read in the results kept.
    pub documents: u32,
    pub documents_read: u32,
    /// Results kept (a set-up of a job over a document), and their pieces.
    pub results: u32,
    pub pieces: u32,
    /// Pieces read; failed; not read yet; marked as reviewed.
    pub processed: u32,
    pub failed: u32,
    pub not_read: u32,
    pub reviewed: u32,
    /// Items flagged for a reason beyond not being reviewed, and those of them still open.
    pub flagged: u32,
    pub unresolved: u32,
    /// Items carrying each reason, whatever the interface shows.
    pub reasons: ReasonCounts,
}

/// How many items carry each reason, by the reason's kind as [`Signal`] serialises it: counted
/// here so the interface does not count them again.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReasonCounts {
    pub failed: u32,
    pub not_read: u32,
    pub truncated: u32,
    #[serde(default)]
    pub wordless: u32,
    #[serde(default)]
    pub passages: u32,
    #[serde(default)]
    pub references: u32,
    #[serde(default)]
    pub translation: u32,
    #[serde(default)]
    pub register_checks: u32,
    pub disagrees: u32,
    pub stale: u32,
    pub not_reviewed: u32,
}

impl ReasonCounts {
    pub fn add(&mut self, signal: &Signal) {
        let count = match signal {
            Signal::Failed { .. } => &mut self.failed,
            Signal::NotRead => &mut self.not_read,
            Signal::Truncated { .. } => &mut self.truncated,
            Signal::Wordless { .. } => &mut self.wordless,
            Signal::Passages { .. } => &mut self.passages,
            Signal::References { .. } => &mut self.references,
            Signal::Translation { .. } => &mut self.translation,
            Signal::RegisterChecks { .. } => &mut self.register_checks,
            Signal::Disagrees { .. } => &mut self.disagrees,
            Signal::Stale { .. } => &mut self.stale,
            Signal::NotReviewed => &mut self.not_reviewed,
        };
        *count += 1;
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReviewQueue {
    pub counts: QueueCounts,
    /// In the order of the scope's results, each result's pieces in their order; then the pages
    /// of the sample nothing else listed, in the order they were drawn.
    pub items: Vec<QueueItem>,
    /// The sample asked for in this scope, as it stands.
    pub sample: Option<SampleCounts>,
}

impl ReviewQueue {
    /// Marks the items the researcher kept aside, with whether they were kept with the answer
    /// they hold now.
    pub fn mark_kept(&mut self, kept: &[KeptAside]) {
        for item in &mut self.items {
            item.kept = kept.iter().find(|k| k.is_for(item)).map(|k| KeptNote {
                note: k.note.clone(),
                kept_at: k.kept_at,
                current: k.revision == item.revision,
            });
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn every_signal_kind_is_listed_once_in_order() {
        let one_of_each = [
            Signal::Failed {
                error: None,
                reason: None,
            },
            Signal::NotRead,
            Signal::Truncated {
                reason: CutReason::Limit,
            },
            Signal::Wordless {
                stretches: 1,
                longest_ms: 60_000,
                from_ms: 0,
            },
            Signal::Passages {
                left_out: 1,
                unsure: 0,
            },
            Signal::References { to_check: 1 },
            Signal::Translation {
                paragraphs: 1,
                numbers: 0,
                terms: 0,
                length: None,
            },
            Signal::RegisterChecks {
                broken: 1,
                incomplete: 0,
            },
            Signal::Disagrees {
                with: Vec::new(),
                words: 0,
                fields: Vec::new(),
            },
            Signal::Stale {
                gone: false,
                unit: false,
            },
            Signal::NotReviewed,
        ];
        let kinds: Vec<String> = one_of_each
            .iter()
            .map(|s| {
                serde_json::to_value(s).unwrap()["kind"]
                    .as_str()
                    .unwrap()
                    .to_string()
            })
            .collect();
        assert_eq!(kinds, Signal::KINDS);
    }
}
