//! Which of a document's readings by one analysis stands in the table.
//!
//! The one the researcher prefers does. Where none is preferred and all were read alike (the
//! same model under the same version of the prompt), the newest does, as a question asked again
//! adds to its answers. Between readings of different kinds nothing is chosen: the researcher
//! says it of the document, by preferring one, or of the whole table, by the kinds that stand,
//! the first of them that read it ([`MatrixAsk::stands`](super::MatrixAsk)).

use std::cmp::Reverse;
use std::collections::HashSet;

use kalamu_core::{DocumentId, JobId, SetupId, SourceId, Task, TiedResult};

use super::MatrixState;
use super::analyses::Analysis;
use crate::gathered::Gathered;

/// A reading of a document, by its result and the place of its kind among its analysis's.
#[derive(Clone, Copy)]
pub(super) struct Given<'a> {
    pub(super) result: &'a TiedResult,
    pub(super) kind: usize,
}

impl Given<'_> {
    pub(super) fn key(&self) -> ResultKey {
        (
            self.result.job_id,
            self.result.setup_id,
            self.result.source_id,
        )
    }
}

pub(super) type ResultKey = (JobId, SetupId, SourceId);

/// What an analysis made of a document: a state among the first five of [`MatrixState`].
pub(super) struct Standing<'a> {
    pub(super) state: MatrixState,
    /// The reading that stands, or the one waited for, or that failed.
    pub(super) of: Option<Given<'a>>,
    /// The other readings that hold answers, the newest first.
    pub(super) others: Vec<Given<'a>>,
}

impl Gathered {
    /// What an analysis made of a document, and which of its readings stands.
    pub(super) fn standing<'a>(
        &'a self,
        document: DocumentId,
        analysis: &Analysis<'_>,
        stands: &[String],
    ) -> Standing<'a> {
        let mut given: Vec<Given<'a>> = self
            .tied
            .of(document, Task::Analysis)
            .filter_map(|result| {
                let kind = analysis.setups.get(&(result.job_id, result.setup_id))?;
                Some(Given {
                    result,
                    kind: *kind,
                })
            })
            .collect();
        // The newest first, a job's set-ups in its own order.
        given.sort_by_key(|g| {
            let made = self
                .jobs
                .get(&g.result.job_id)
                .map(|read| read.job.created_at);
            Reverse((made, g.result.job_id))
        });
        let (mut read, mut waiting, mut failed) = (Vec::new(), None, None);
        let mut seen = HashSet::new();
        for one in given {
            match self.became(one.result) {
                // A file given to one job twice, as two sources, is one reading.
                Some(MatrixState::Read) => {
                    if seen.insert((one.result.job_id, one.result.setup_id)) {
                        read.push(one);
                    }
                }
                Some(MatrixState::Waiting) => waiting = waiting.or(Some(one)),
                Some(_) => failed = failed.or(Some(one)),
                None => {}
            }
        }
        let one = |state, of| Standing {
            state,
            of,
            others: Vec::new(),
        };
        let Some(newest) = read.first() else {
            return match (waiting, failed) {
                (Some(of), _) => one(MatrixState::Waiting, Some(of)),
                (None, Some(of)) => one(MatrixState::Failed, Some(of)),
                (None, None) => one(MatrixState::NotRead, None),
            };
        };
        let alike = read.iter().all(|r| r.kind == newest.kind);
        let chosen = read
            .iter()
            .position(|r| r.result.preferred)
            .or_else(|| alike.then_some(0))
            .or_else(|| {
                let of = |kind: &String| {
                    let kinds = &analysis.kinds;
                    read.iter().position(|r| kinds[r.kind].id == *kind)
                };
                stands.iter().find_map(of)
            });
        match chosen {
            Some(at) => {
                let of = read.remove(at);
                Standing {
                    state: MatrixState::Read,
                    of: Some(of),
                    others: read,
                }
            }
            None => Standing {
                state: MatrixState::ToChoose,
                of: None,
                others: read,
            },
        }
    }

    /// What became of a document given to a job: read, waiting or failed; none for one a
    /// cancelled job was never to read.
    fn became(&self, result: &TiedResult) -> Option<MatrixState> {
        let read = self.jobs.get(&result.job_id)?;
        let counts = read
            .counts
            .get(&(result.setup_id, result.source_id))
            .copied()
            .unwrap_or_default();
        if counts.finished > 0 {
            Some(MatrixState::Read)
        } else if read.job.status.is_unfinished() && counts.failed == 0 {
            Some(MatrixState::Waiting)
        } else if counts.failed > 0 {
            Some(MatrixState::Failed)
        } else {
            None
        }
    }
}
