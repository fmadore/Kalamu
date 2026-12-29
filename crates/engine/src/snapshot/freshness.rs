//! Whether the text a job read has changed since it was frozen, as the job's page, the review
//! queue and the project search say it.
//!
//! The text is made again only when something it is made from has changed. What that was when it
//! was frozen stands in the source itself ([`DerivedFrom::made_from`]), so a text nobody touched
//! is known to be the same without reading any answer. Any other (corrected since, frozen before
//! that was kept, or come in a project file, whose answers take keys of their own) is made once,
//! and its fingerprint kept while Kalamu is open ([`Remade`]).

use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

use kalamu_core::analysis::cited::CitedText;
use kalamu_core::fingerprint::sha256_hex;
use kalamu_core::units::FrozenUnit;
use kalamu_core::{DerivedFrom, Job, JobId, SnapshotPart, SourceFile, SourceId, StoreError, Turn};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::Frozen;
use crate::control::lock;
use crate::document::Rows;
use crate::{Engine, EngineError};

/// Whether the result a source was frozen from has changed since.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Freshness {
    /// The corrected text is still the one frozen.
    Current,
    /// Corrected or read further since: this job read an earlier version.
    Changed,
    /// The job it came from was deleted; the frozen copy still stands.
    Gone,
}

/// A source of a job that read a snapshot, and how its snapshot stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DerivedState {
    pub source_id: SourceId,
    pub from: DerivedFrom,
    pub freshness: Freshness,
}

/// The text a result gives now, with its parts and its turns.
pub(crate) struct TextNow {
    text: String,
    parts: Vec<SnapshotPart>,
    turns: Vec<Turn>,
}

impl TextNow {
    pub fn doc(&self) -> CitedText<'_> {
        CitedText {
            text: &self.text,
            parts: &self.parts,
            turns: &self.turns,
        }
    }
}

/// The SHA-256 of each text made again since Kalamu was opened, by what it was made from
/// ([`Rows::made_from`]).
#[derive(Default)]
pub(crate) struct Remade(Mutex<HashMap<String, String>>);

/// A job sources were frozen from, with the sources it has.
struct Upstream {
    job: Job,
    sources: HashSet<SourceId>,
}

impl Engine {
    /// For each source of a job read from a snapshot, whether the text it was frozen from has
    /// changed since.
    pub fn derived_states(&self, job_id: JobId) -> Result<Vec<DerivedState>, EngineError> {
        self.states_of(&self.store.job(job_id)?, None)
    }

    /// [`Engine::derived_states`] of these sources alone, for a list that shows a few of the
    /// job's documents.
    pub fn derived_states_of(
        &self,
        job_id: JobId,
        sources: &HashSet<SourceId>,
    ) -> Result<Vec<DerivedState>, EngineError> {
        self.states_of(&self.store.job(job_id)?, Some(sources))
    }

    /// What the text `source` was frozen from says now, when it was corrected or read again
    /// since; none while it says the same, and none where the two cannot be told apart passage by
    /// passage: the job it came from was deleted, the frozen text is a pseudonymised copy, or
    /// the source is a unit's pages.
    pub(crate) fn text_now(&self, source: &SourceFile) -> Result<Option<TextNow>, EngineError> {
        let Some(from) = &source.derived_from else {
            return Ok(None);
        };
        if from.unit.is_some() || from.pseudonymised {
            return Ok(None);
        }
        let Some(read_from) = self.upstream(from.job_id)? else {
            return Ok(None);
        };
        if self.text_freshness(source, from, &read_from)? != Freshness::Changed {
            return Ok(None);
        }
        let Frozen {
            text, parts, turns, ..
        } = self.frozen_text(&read_from.job, from.setup_id, from.source_id)?;
        Ok(Some(TextNow { text, parts, turns }))
    }

    pub(crate) fn states_of(
        &self,
        job: &Job,
        only: Option<&HashSet<SourceId>>,
    ) -> Result<Vec<DerivedState>, EngineError> {
        let mut out = Vec::new();
        // The jobs read from, each read once however many of this job's sources it gave.
        let mut upstream: HashMap<JobId, Option<Upstream>> = HashMap::new();
        for source in &job.sources {
            let Some(from) = &source.derived_from else {
                continue;
            };
            if only.is_some_and(|only| !only.contains(&source.id)) {
                continue;
            }
            let freshness = if let Some(frozen) = &from.unit {
                self.unit_freshness(frozen)?
            } else {
                let read_from = match upstream.entry(from.job_id) {
                    Entry::Occupied(entry) => entry.into_mut(),
                    Entry::Vacant(entry) => entry.insert(self.upstream(from.job_id)?),
                };
                match read_from {
                    Some(read_from) => self.text_freshness(source, from, read_from)?,
                    None => Freshness::Gone,
                }
            };
            out.push(DerivedState {
                source_id: source.id,
                from: from.clone(),
                freshness,
            });
        }
        Ok(out)
    }

    /// The job a text was frozen from; none once it is deleted.
    fn upstream(&self, job: JobId) -> Result<Option<Upstream>, EngineError> {
        match self.store.job(job) {
            Ok(job) => Ok(Some(Upstream {
                sources: job.sources.iter().map(|s| s.id).collect(),
                job,
            })),
            Err(StoreError::NotFound) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// A unit's pages are out of date when the unit now has other pages; its title only names
    /// the files.
    fn unit_freshness(&self, frozen: &FrozenUnit) -> Result<Freshness, EngineError> {
        match self.store.unit(frozen.id) {
            Ok(unit) if unit.pages == frozen.pages => Ok(Freshness::Current),
            Ok(_) => Ok(Freshness::Changed),
            Err(StoreError::NotFound) => Ok(Freshness::Gone),
            Err(e) => Err(e.into()),
        }
    }

    /// Whether the text `source` holds, frozen `from` a result of `read_from`, is still the one
    /// that result gives.
    fn text_freshness(
        &self,
        source: &SourceFile,
        from: &DerivedFrom,
        read_from: &Upstream,
    ) -> Result<Freshness, EngineError> {
        if !read_from.sources.contains(&from.source_id)
            || !read_from.job.setups.iter().any(|s| s.id == from.setup_id)
        {
            return Ok(Freshness::Gone);
        }
        let rows = Rows::of(
            self.store.as_ref(),
            from.job_id,
            from.setup_id,
            from.source_id,
        )?;
        let made_from = rows.made_from()?;
        if from.made_from.as_ref() == Some(&made_from) {
            return Ok(Freshness::Current);
        }
        let known = lock(&self.remade.0).get(&made_from).cloned();
        let now = match known {
            Some(sha256) => sha256,
            // Made without holding the lock: a long document takes a while.
            None => match self.frozen_text(&read_from.job, from.setup_id, from.source_id) {
                Ok(Frozen {
                    text, made_from, ..
                }) => {
                    let sha256 = sha256_hex(text.as_bytes());
                    lock(&self.remade.0).insert(made_from, sha256.clone());
                    sha256
                }
                Err(EngineError::Store(StoreError::NotFound)) => return Ok(Freshness::Gone),
                Err(e) => return Err(e),
            },
        };
        let expected = from.upstream_sha256.as_ref().unwrap_or(&source.sha256);
        Ok(if now == *expected {
            Freshness::Current
        } else {
            Freshness::Changed
        })
    }
}
