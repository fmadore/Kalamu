//! The text a cited analysis read, as the review shows its quotations in place, and which of them
//! that text no longer holds once its source was corrected or read again: the frozen text and
//! the answers made from it stay as they are, and each quotation says whether it still stands.

use std::collections::{HashMap, HashSet};

use kalamu_core::analysis::cited::{self, Evidence, Since};
use kalamu_core::{
    Anchor, CacheKey, FieldAnswer, JobId, PieceRef, SetupId, SourceFile, SourceId, Turn,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::cites;
use crate::document::Rows;
use crate::{Engine, EngineError};

/// The text a cited analysis read, for the review to show its quotations in place: the
/// snapshot it was frozen in (none for a text file given directly), the text's hash, the text,
/// and its turns as the quotations number them (`turns[evidence.turn - 1]`), with the page each
/// lies on when the text was read from pages.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CitedSource {
    pub snapshot_id: Option<String>,
    pub sha256: String,
    pub text: String,
    pub turns: Vec<Turn>,
    /// Each turn's page number, in the order of `turns`; empty for a text with no pages (a
    /// transcript, a text file).
    #[serde(default)]
    pub pages: Vec<Option<u32>>,
    /// Where each turn's page is among the pieces of the result the text was frozen from, from
    /// 0, to open that page beside its text; in the order of `turns`, empty when the text was
    /// read from no pages or that result is gone.
    #[serde(default)]
    pub opens: Vec<Option<u32>>,
    /// Where the quotations stand that the result this text was frozen from no longer holds as
    /// they were read: it was corrected, or read again, since. Of every set-up of the job.
    #[serde(default)]
    pub changed: Vec<Anchor>,
}

impl Engine {
    /// The text one source of a cited analysis read, with its turns.
    pub fn cited_source(
        &self,
        job_id: JobId,
        source_id: SourceId,
    ) -> Result<CitedSource, EngineError> {
        let job = self.store.job(job_id)?;
        let source = job
            .sources
            .iter()
            .find(|s| s.id == source_id)
            .ok_or(EngineError::Store(kalamu_core::StoreError::NotFound))?;
        let quotable = self
            .quotable_text(source)
            .map_err(|_| EngineError::CitedNeedsText(source.file_name.clone()))?;
        let places: Vec<Option<PieceRef>> = (1..=quotable.turns.len() as u32)
            .map(|turn| cited::page_of(&quotable.parts, &quotable.turns, turn))
            .collect();
        let opens = self.pages_in_review(source, &places)?;
        let number = |place: &Option<PieceRef>| match place {
            Some(PieceRef::Page { number, .. }) => Some(*number),
            _ => None,
        };
        let mut answers = Vec::new();
        for setup in job.setups.iter().filter(|setup| cites(setup)) {
            answers.extend(self.answers_as_left(job_id, setup.id, source_id)?);
        }
        let changed =
            self.changed_passages(source, answers.iter().map(|fields| fields.as_slice()))?;
        Ok(CitedSource {
            snapshot_id: source.derived_from.as_ref().map(|d| d.snapshot_id.clone()),
            sha256: source.sha256.clone(),
            text: quotable.text,
            turns: quotable.turns,
            pages: unless_none(places.iter().map(number)),
            opens,
            changed,
        })
    }

    /// Where these pages are among the pieces of the result `source` was frozen from.
    fn pages_in_review(
        &self,
        source: &SourceFile,
        places: &[Option<PieceRef>],
    ) -> Result<Vec<Option<u32>>, EngineError> {
        let Some(from) = &source.derived_from else {
            return Ok(Vec::new());
        };
        let pieces = self
            .store
            .source_pieces(from.job_id, from.setup_id, from.source_id)?;
        let pages: HashMap<&PieceRef, u32> = pieces
            .iter()
            .filter(|state| matches!(state.piece, PieceRef::Page { .. }))
            .map(|state| (&state.piece, state.index))
            .collect();
        let at = |place: &Option<PieceRef>| pages.get(place.as_ref()?).copied();
        Ok(unless_none(places.iter().map(at)))
    }

    /// Where the quotations of these answers stand that the result `source` was frozen from no
    /// longer holds as they were read; none for a text file, or while that result says the same.
    /// The answers themselves are never touched: they were made from the text as it was.
    pub(crate) fn changed_passages<'a>(
        &self,
        source: &SourceFile,
        answers: impl IntoIterator<Item = &'a [FieldAnswer]>,
    ) -> Result<Vec<Anchor>, EngineError> {
        let quotations: Vec<&Evidence> = answers
            .into_iter()
            .flatten()
            .filter_map(|answer| answer.value.cited())
            .flat_map(|value| &value.entries)
            .flat_map(|entry| &entry.evidence)
            .collect();
        if quotations.is_empty() {
            return Ok(Vec::new());
        }
        let Some(now) = self.text_now(source)? else {
            return Ok(Vec::new());
        };
        let since = Since::new(now.doc());
        let mut seen = HashSet::new();
        Ok(quotations
            .into_iter()
            .filter(|e| seen.insert(&e.anchor) && !since.holds(e))
            .map(|e| e.anchor.clone())
            .collect())
    }

    /// One set-up's finished answers of a source, as the researcher left them.
    fn answers_as_left(
        &self,
        job_id: JobId,
        setup_id: SetupId,
        source_id: SourceId,
    ) -> Result<Vec<Vec<FieldAnswer>>, EngineError> {
        let rows = Rows::of(self.store.as_ref(), job_id, setup_id, source_id)?;
        let mut answers = Vec::new();
        for state in rows.states.iter().filter(|s| !s.piece.is_window()) {
            let corrected = rows.corrections.of(state).and_then(|c| c.fields.clone());
            answers.extend(match (corrected, &state.cache_key) {
                (Some(corrected), _) => Some(corrected),
                (None, Some(key)) => self
                    .store
                    .cached_result(&CacheKey(key.clone()))?
                    .map(|result| result.output.fields),
                (None, None) => None,
            });
        }
        Ok(answers)
    }
}

/// The turns' pages, or nothing when no turn has one.
fn unless_none(pages: impl Iterator<Item = Option<u32>>) -> Vec<Option<u32>> {
    let pages: Vec<Option<u32>> = pages.collect();
    if pages.iter().any(Option::is_some) {
        pages
    } else {
        Vec::new()
    }
}
