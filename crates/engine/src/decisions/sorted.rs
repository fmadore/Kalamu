//! A quick decision's files sorted at a threshold, as the job page's *Sort and decide* shows
//! them and `kalamu-cli decide` prints them: each file's answer to one question read from the
//! job's table ([`Engine::decision_table`]) and placed by [`sort_files`], the one
//! rule, the files given highest first. Nothing is tagged here: giving the decisions to a
//! project's documents is the shell's (`headless/decided.rs`), which organises projects.

use kalamu_core::decision::{GroupCounts, PieceStanding, Placed, Question, SortAsked};
use kalamu_core::{InputKind, JobId, SetupId, SourceId, StoreError};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::sort_rule::{FileGiven, question_asked, sort_files};
use crate::{Engine, EngineError};

/// A set-up's files sorted at a threshold.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DecisionSort {
    pub job_id: JobId,
    pub setup_id: SetupId,
    /// The question sorted by, as it was asked.
    pub question: Question,
    /// For a choice, the option measured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub option: Option<String>,
    pub keep_at: f64,
    pub set_aside_below: f64,
    /// Highest first; a file with no answer last; equal ones in the job's order.
    pub files: Vec<SortedFile>,
    pub counts: GroupCounts,
    /// The exact models the answers came from: more than one, and a threshold set on one does
    /// not carry to the other.
    pub models: Vec<String>,
    /// The question set's name, as the job's record keeps it.
    pub question_set: String,
}

/// One file, where it falls.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SortedFile {
    pub source_id: SourceId,
    pub file_name: String,
    /// Where the file is, as the job read it: what `kalamu-cli decide --list` prints.
    pub path: String,
    pub kind: InputKind,
    pub placed: Placed,
    /// Every piece of it was read: its value will not change.
    pub complete: bool,
    /// The piece the file is shown by, from 0: for a yes or no, the one its answer is (the
    /// page most likely to say yes); the first otherwise.
    pub piece: u32,
}

impl Engine {
    /// The files of `job_id`'s set-up (its first when none is named) sorted by `asked`; refused
    /// when the set-up has no such question or option, or the thresholds cannot be.
    pub fn decision_sort(
        &self,
        job_id: JobId,
        setup: Option<SetupId>,
        asked: &SortAsked,
    ) -> Result<DecisionSort, EngineError> {
        let job = self.store.job(job_id)?;
        let table = self.decision_table(job_id)?;
        let setup = match setup {
            Some(id) => table.setups.into_iter().find(|s| s.setup_id == id),
            None => table.setups.into_iter().next(),
        }
        .ok_or(EngineError::Store(StoreError::NotFound))?;
        let question = question_asked(&setup.questions, asked)?.clone();
        let given: Vec<FileGiven<'_>> = setup
            .sources
            .iter()
            .map(|source| FileGiven {
                said: source
                    .read
                    .answers
                    .iter()
                    .find(|a| a.key == question.key)
                    .and_then(|a| a.said.as_ref()),
                complete: !source.read.pieces.is_empty()
                    && source
                        .read
                        .pieces
                        .iter()
                        .all(|p| p.standing == PieceStanding::Read),
            })
            .collect();
        let (placed, counts) = sort_files(&setup.questions, asked, &given)?;
        let mut files: Vec<(usize, SortedFile)> = setup
            .sources
            .iter()
            // decision_table preserves the order of the job's sources.
            .zip(&job.sources)
            .zip(placed)
            .zip(&given)
            .enumerate()
            .map(|(i, (((source, from), placed), given))| {
                debug_assert_eq!(source.source_id, from.id);
                let piece = source
                    .read
                    .answers
                    .iter()
                    .find(|a| a.key == question.key)
                    .and_then(|a| a.piece.as_ref())
                    .and_then(|at| source.read.pieces.iter().find(|p| &p.piece == at))
                    .map_or(0, |p| p.index);
                (
                    i,
                    SortedFile {
                        source_id: source.source_id,
                        file_name: source.file_name.clone(),
                        path: from.path.clone(),
                        kind: from.kind,
                        placed,
                        complete: given.complete,
                        piece,
                    },
                )
            })
            .collect();
        files.sort_by(|(i, a), (j, b)| match (a.placed.value, b.placed.value) {
            (Some(x), Some(y)) => y.total_cmp(&x).then(i.cmp(j)),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => i.cmp(j),
        });
        Ok(DecisionSort {
            job_id,
            setup_id: setup.setup_id,
            question,
            option: asked.option.clone(),
            keep_at: asked.keep_at,
            set_aside_below: asked.set_aside_below,
            files: files.into_iter().map(|(_, f)| f).collect(),
            counts,
            models: setup.models,
            question_set: setup.question_set,
        })
    }
}
