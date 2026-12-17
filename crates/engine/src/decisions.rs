//! A quick decision's answers, file by file, as the job's page shows them and `kalamu-cli`
//! prints them: each file's answer to each question combined from its pieces, and each piece's
//! own, read by `core::decision::read_source` (and through it `source_answer`, the reading the
//! exported table uses) from what the store holds. A job still running gives what is read so far.

use kalamu_core::decision::{PieceGiven, PieceStanding, Question, SourceRead, read_source};
use kalamu_core::{JobId, PieceState, PieceStatus, SetupId, SourceId, StoredResult, Task};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{Engine, EngineError};

/// The reason a provider's refusal is stored under: Google's filters blocked the page.
const BLOCKED: &str = "provider.blocked";

/// A quick decision job's answers, one table per set-up.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DecisionTable {
    pub job_id: JobId,
    /// Empty for a job of another task.
    pub setups: Vec<SetupDecisions>,
}

/// One set-up's answers: its questions, and each file's answers to them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SetupDecisions {
    pub setup_id: SetupId,
    pub label: String,
    /// The question set's name, as the job's record keeps it.
    pub question_set: String,
    /// The level of detail its pictures and pages were read at, in its provider's words.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub resolution: Option<String>,
    pub questions: Vec<Question>,
    pub sources: Vec<SourceDecisions>,
}

/// One file's answers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SourceDecisions {
    pub source_id: SourceId,
    pub file_name: String,
    pub read: SourceRead,
}

impl Engine {
    /// The answers of a quick decision's job, read from what is stored; no set-up for a job of
    /// another task.
    pub fn decision_table(&self, job_id: JobId) -> Result<DecisionTable, EngineError> {
        let job = self.store.job(job_id)?;
        if job.task != Task::QuickDecision {
            return Ok(DecisionTable {
                job_id,
                setups: Vec::new(),
            });
        }
        let states = self.store.pieces(job_id)?;
        let mut results: Vec<Option<StoredResult>> = Vec::with_capacity(states.len());
        for state in &states {
            results.push(if state.status.is_finished() {
                self.store.finished_result(state)?
            } else {
                None
            });
        }
        let setups = job
            .setups
            .iter()
            .map(|setup| {
                let questions = setup
                    .options
                    .questions
                    .as_ref()
                    .map(|q| q.questions.clone())
                    .unwrap_or_default();
                let sources = job
                    .sources
                    .iter()
                    .map(|source| {
                        let given: Vec<PieceGiven<'_>> = states
                            .iter()
                            .zip(&results)
                            .filter(|(s, _)| s.setup_id == setup.id && s.source_id == source.id)
                            .map(|(state, result)| given(state, result.as_ref()))
                            .collect();
                        SourceDecisions {
                            source_id: source.id,
                            file_name: source.file_name.clone(),
                            read: read_source(&questions, &given),
                        }
                    })
                    .collect();
                SetupDecisions {
                    setup_id: setup.id,
                    label: setup.label.clone(),
                    question_set: setup.prompt.preset_name.clone(),
                    resolution: setup.options.resolution.clone(),
                    questions,
                    sources,
                }
            })
            .collect();
        Ok(DecisionTable { job_id, setups })
    }
}

/// A piece as `read_source` takes it: read once its result is stored, refused when its provider
/// blocked it, failed, or not read yet.
fn given<'a>(state: &'a PieceState, result: Option<&'a StoredResult>) -> PieceGiven<'a> {
    let standing = match (state.status, result) {
        (_, Some(_)) => PieceStanding::Read,
        (PieceStatus::Failed, _) if state.reason.as_ref().is_some_and(|r| r.id == BLOCKED) => {
            PieceStanding::Blocked
        }
        (PieceStatus::Failed, _) => PieceStanding::Failed,
        _ => PieceStanding::Waiting,
    };
    PieceGiven {
        index: state.index,
        piece: &state.piece,
        standing,
        error: state
            .error
            .as_deref()
            .filter(|_| matches!(standing, PieceStanding::Failed | PieceStanding::Blocked)),
        reason: state
            .reason
            .as_ref()
            .filter(|_| matches!(standing, PieceStanding::Failed | PieceStanding::Blocked)),
        decisions: result.map_or(&[], |r| r.output.decisions.as_slice()),
    }
}
