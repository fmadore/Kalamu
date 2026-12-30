//! A quick decision's files sorted at thresholds, as the job page's *Sort and decide* shows
//! them and `kalamu-cli decide` prints them: each file's answers to the questions sorted by read
//! from the job's table ([`Engine::decision_table`]) and placed by [`sort_files`], the one
//! rule, the files given highest first. Nothing is tagged here: giving the decisions to a
//! project's documents is the shell's (`crates/shell/src/decided.rs`), which organises projects.

use kalamu_core::decision::{
    Group, GroupCounts, PieceStanding, Placed, Question, QuestionKind, SortAsked, Together,
    WhyCheck, YES,
};
use kalamu_core::{InputKind, JobId, SetupId, SourceId, StoreError};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::sort_rule::{FileGiven, Sorted, questions_asked, sort_files};
use super::{SetupDecisions, SourceDecisions};
use crate::{Engine, EngineError};

/// A set-up's files sorted at thresholds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DecisionSort {
    pub job_id: JobId,
    pub setup_id: SetupId,
    /// What the files were sorted by, in the order asked: at least one question.
    pub criteria: Vec<SortedBy>,
    /// What several say together.
    pub together: Together,
    /// Highest first; a file with no answer last; equal ones in the job's order.
    pub files: Vec<SortedFile>,
    /// How many files fall in each group, by all the questions together.
    pub counts: GroupCounts,
    /// The exact models the answers came from: more than one, and a threshold set on one does
    /// not carry to the other.
    pub models: Vec<String>,
    /// The question set's name, as the job's record keeps it.
    pub question_set: String,
}

/// A question the files were sorted by.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SortedBy {
    /// The question, as it was asked.
    pub question: Question,
    /// The answer measured: a choice's option, or `no` for a yes or no sorted by its no.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub option: Option<String>,
    pub keep_at: f64,
    pub set_aside_below: f64,
    /// How many files this question alone puts in each group.
    pub counts: GroupCounts,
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
    /// Where it falls, by all the questions together.
    pub group: Group,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub why: Option<WhyCheck>,
    /// Where each question puts it, in their order.
    pub by: Vec<Placed>,
    /// Every piece of it was read: its values will not change.
    pub complete: bool,
    /// The piece the file is shown by, from 0: the page most likely to say yes to the first yes
    /// or no it was sorted by; the first otherwise.
    pub piece: u32,
}

/// The piece `source` is shown by, sorted by `questions`.
fn shown_by(source: &SourceDecisions, questions: &[&Question]) -> u32 {
    questions
        .iter()
        .find_map(|question| {
            let answers = &source.read.answers;
            let at = answers
                .iter()
                .find(|a| a.key == question.key)?
                .piece
                .as_ref()?;
            source.read.pieces.iter().find(|p| &p.piece == at)
        })
        .map_or(0, |p| p.index)
}

/// Each file as the rule takes it, sorted by `questions`.
fn given<'a>(setup: &'a SetupDecisions, questions: &[&Question]) -> Vec<FileGiven<'a>> {
    let said = |source: &'a SourceDecisions, question: &&Question| {
        let answers = &source.read.answers;
        let answer = answers.iter().find(|a| a.key == question.key)?;
        answer.said.as_ref()
    };
    setup
        .sources
        .iter()
        .map(|source| {
            let pieces = &source.read.pieces;
            FileGiven {
                said: questions.iter().map(|q| said(source, q)).collect(),
                complete: !pieces.is_empty()
                    && pieces.iter().all(|p| p.standing == PieceStanding::Read),
            }
        })
        .collect()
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
        let questions = questions_asked(&setup.questions, asked)?;
        let given = given(&setup, &questions);
        let sorted = sort_files(&setup.questions, asked, &given)?;
        let mut files: Vec<(Sorted, SortedFile)> = setup
            .sources
            .iter()
            // decision_table preserves the order of the job's sources.
            .zip(&job.sources)
            .zip(sorted.files)
            .zip(&given)
            .map(|(((source, from), sorted), given)| {
                debug_assert_eq!(source.source_id, from.id);
                let file = SortedFile {
                    source_id: source.source_id,
                    file_name: source.file_name.clone(),
                    path: from.path.clone(),
                    kind: from.kind,
                    group: sorted.group,
                    why: sorted.why,
                    by: sorted.by.clone(),
                    complete: given.complete,
                    piece: shown_by(source, &questions),
                };
                (sorted, file)
            })
            .collect();
        // Equal ones stay in the job's order.
        files.sort_by(|(a, _), (b, _)| a.before(b));
        let criteria = asked
            .criteria
            .iter()
            .zip(&questions)
            .zip(sorted.by)
            .map(|((criterion, question), counts)| SortedBy {
                question: (*question).clone(),
                // A yes or no named by its yes is one with nothing named.
                option: criterion.option.clone().filter(|option| {
                    option != YES || !matches!(question.kind, QuestionKind::YesNo { .. })
                }),
                keep_at: criterion.keep_at,
                set_aside_below: criterion.set_aside_below,
                counts,
            })
            .collect();
        Ok(DecisionSort {
            job_id,
            setup_id: setup.setup_id,
            criteria,
            together: asked.together,
            files: files.into_iter().map(|(_, file)| file).collect(),
            counts: sorted.counts,
            models: setup.models,
            question_set: setup.question_set,
        })
    }
}
