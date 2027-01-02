//! A quick decision's answers, file by file, as the job's page shows them and `kalamu-cli`
//! prints them: each file's answer to each question combined from its pieces, and each piece's
//! own, read by [`read_rule::read_source`] (and through it `source_answer`, the reading the
//! exported table uses) from what the store holds. A job still running gives what is read so far.

use kalamu_core::decision::{PieceStanding, Question, SourceRead};
use kalamu_core::{JobId, PieceState, PieceStatus, SetupId, SourceId, StoredResult, Task};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{Engine, EngineError};

mod calibrate_multi;
mod calibrate_rule;
mod calibrated;
mod read_rule;
mod sort_rule;
mod sorted;

pub use calibrated::Calibration;
use read_rule::{PieceGiven, read_source};
pub use sorted::{DecisionSort, SortedBy, SortedFile};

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
    /// The exact models its answers came from, as each result's record names them
    /// ([`exact_model`]), the first met first. More than one when the job was resumed after
    /// its provider changed the model behind the name: a threshold set on one does not carry
    /// to the other.
    #[serde(default)]
    pub models: Vec<String>,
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
        // Preserve piece order without scanning the entire job once per file.
        let mut pieces = std::collections::HashMap::new();
        for (state, result) in states.iter().zip(&results) {
            pieces
                .entry((state.setup_id, state.source_id))
                .or_insert_with(Vec::new)
                .push(given(state, result.as_ref()));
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
                        let given = pieces
                            .get(&(setup.id, source.id))
                            .map(Vec::as_slice)
                            .unwrap_or_default();
                        SourceDecisions {
                            source_id: source.id,
                            file_name: source.file_name.clone(),
                            read: read_source(&questions, given),
                        }
                    })
                    .collect();
                let mut models: Vec<String> = Vec::new();
                for (state, result) in states.iter().zip(&results) {
                    if state.setup_id != setup.id {
                        continue;
                    }
                    if let Some(model) = result.as_ref().map(exact_model)
                        && !models.contains(&model)
                    {
                        models.push(model);
                    }
                }
                SetupDecisions {
                    models,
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

/// The exact model a result came from: the version its provider named in the answer, else
/// the model's name with the digest its server gave (`name@digest`), else its name alone.
pub fn exact_model(result: &StoredResult) -> String {
    if let Some(version) = result
        .output
        .model_version
        .as_deref()
        .filter(|v| !v.trim().is_empty())
    {
        return version.to_string();
    }
    let digest = result
        .read_on
        .as_ref()
        .and_then(|r| r.model.as_ref())
        .and_then(|m| m.digest.as_deref());
    match digest {
        Some(d) => format!("{}@{d}", result.model),
        None => result.model.clone(),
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
