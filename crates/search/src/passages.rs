//! Passages made from the store, and the index brought up to date with it.
//!
//! A passage is stamped with what it was made from: the stored answer's key, when the
//! researcher last corrected or reviewed the piece, and the names given to its speakers. The
//! stamps are read without reading any answer, so checking a project costs little, and only
//! the pieces whose stamp changed are read and indexed again.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use kalamu_core::analysis::answer_text;
use kalamu_core::captions::lines as cue_lines;
use kalamu_core::contents::TITLE;
use kalamu_core::fingerprint::sha256_hex;
use kalamu_core::list_items::by_hand;
use kalamu_core::speakers::{rename_segments, text_as_left};
use kalamu_core::{
    FieldAnswer, FieldValue, Job, JobReading, Passage, PassageKey, PassagePart, PieceRef,
    PieceState, SetupId, SourceId, SpeakerIndex, Task,
};

use crate::fold::{self, folded};
use crate::{Search, SearchError};

/// Raised whenever what a passage holds, or how it is folded, changes: every passage is then
/// made again at the next search. 3: every mark that is not a letter, a digit or a space set
/// between spaces, for words of two letters. 4: the names a researcher listed by hand marked
/// in their answer, so that a match in one is said to be theirs. 5: its words counted. 6: the
/// tags of a table no words. 7: a letter found however it is drawn.
const VERSION: u32 = 7;

/// How many passages are indexed together, between which a newer search can stop this one and
/// the review can use the store.
const BATCH: usize = 64;

/// Stands between the parts of a passage in the index, so that no phrase runs from one answer
/// into the next. A private-use character, which no query holds.
const BETWEEN: char = '\u{E000}';

/// Whether a piece is searched: a table of contents is searched in its combined entries, every
/// other task in each of its pieces.
pub(crate) fn searched(task: Task, piece: &PieceRef) -> bool {
    // A long text's parts are read on the way to the whole, which stands for it.
    (task != Task::Contents || *piece == PieceRef::Whole) && !piece.is_window()
}

/// What one job holds that its passages are made from.
pub(crate) struct Stored {
    /// Its pieces, every one, and its corrections by piece.
    pub(crate) reading: JobReading,
    pub(crate) speakers: SpeakerIndex,
    /// The speakers' names of each result as a stamp holds them, made once for all its pieces.
    names: RefCell<HashMap<(SetupId, SourceId), Rc<str>>>,
}

impl Stored {
    pub(crate) fn new(reading: JobReading, speakers: SpeakerIndex) -> Self {
        Self {
            reading,
            speakers,
            names: RefCell::default(),
        }
    }

    pub(crate) fn stamp(&self, task: Task, piece: &PieceState) -> Option<String> {
        let key = piece.cache_key.as_deref()?;
        if !piece.status.is_finished() {
            return None;
        }
        let corrected = self.reading.correction(piece).map_or(0, |c| c.updated_at.0);
        let names = self.names_stamp(piece.setup_id, piece.source_id);
        Some(format!(
            "{VERSION}:{}:{key}:{corrected}:{names}",
            task.as_str()
        ))
    }

    /// The hash of the names given to one result's speakers; empty when none was given.
    fn names_stamp(&self, setup: SetupId, source: SourceId) -> Rc<str> {
        Rc::clone(
            self.names
                .borrow_mut()
                .entry((setup, source))
                .or_insert_with(|| {
                    let names = self.speakers.of(setup, source);
                    if names.is_empty() {
                        Rc::from("")
                    } else {
                        let written = serde_json::to_string(names).unwrap_or_default();
                        Rc::from(sha256_hex(written.as_bytes()))
                    }
                }),
        )
    }
}

/// The answers as parts: each field's answer and reason, and each field of a table of
/// contents' entries under the entry's title. `hand`: the items of each list answer the
/// researcher wrote ([`by_hand`]), marked in their part.
fn answer_parts(
    answers: &[FieldAnswer],
    entry: Option<(&str, u32)>,
    hand: &[(String, Vec<String>)],
    out: &mut Vec<PassagePart>,
) {
    for answer in answers {
        let part = |text: String, reason: bool| PassagePart {
            field: Some(answer.key.clone()),
            entry: entry
                .map(|(title, _)| title)
                .filter(|t| !t.is_empty())
                .map(str::to_string),
            entry_number: entry.map(|(_, n)| n),
            reason,
            text,
            lines: Vec::new(),
            by_hand: Vec::new(),
        };
        match &answer.value {
            FieldValue::Entries(entries) => {
                for (i, e) in entries.iter().enumerate() {
                    let title = answer_text(e, TITLE);
                    answer_parts(e, Some((title.as_str(), i as u32 + 1)), &[], out);
                }
            }
            value => {
                let text = value.joined();
                if !text.trim().is_empty() {
                    let own = hand
                        .iter()
                        .find(|(key, _)| *key == answer.key)
                        .map_or(&[][..], |(_, items)| items.as_slice());
                    let by_hand = match value {
                        FieldValue::List(items) => items_written(items, own),
                        _ => Vec::new(),
                    };
                    out.push(PassagePart {
                        by_hand,
                        ..part(text, false)
                    });
                }
            }
        }
        if let Some(reason) = answer.reason.as_ref().filter(|r| !r.trim().is_empty()) {
            out.push(part(reason.clone(), true));
        }
    }
}

/// Where the items `own` stand in a list answer's text, as [`FieldValue::joined`] writes it,
/// each `[start, end)` in characters.
pub(crate) fn items_written(items: &[String], own: &[String]) -> Vec<(usize, usize)> {
    const BETWEEN_ITEMS: usize = "; ".len();
    let mut at = 0;
    let mut out = Vec::new();
    for item in items {
        let end = at + item.chars().count();
        if own.contains(item) {
            out.push((at, end));
        }
        at = end + BETWEEN_ITEMS;
    }
    out
}

/// A passage's text as the index holds it: its parts folded, kept apart, and spaced
/// ([`fold::index_text`]).
pub(crate) fn index_text(passage: &Passage) -> String {
    fold::index_text(
        &passage
            .parts
            .iter()
            .map(|p| folded(&p.text))
            .collect::<Vec<_>>()
            .join(&BETWEEN.to_string()),
    )
}

impl Search {
    /// What a job's passages are made from besides its answers: its pieces and corrections,
    /// and the names given to its speakers.
    pub(crate) fn stored(&self, job: &Job) -> Result<Stored, SearchError> {
        Ok(Stored::new(
            JobReading::read(self.jobs.as_ref(), job.id)?,
            self.jobs.speakers(job.id)?,
        ))
    }

    /// The piece as the review shows it; none when its answer is no longer stored.
    pub(crate) fn passage(
        &self,
        job: &Job,
        piece: &PieceState,
        stored: &Stored,
        stamp: String,
    ) -> Result<Option<Passage>, SearchError> {
        let Some(result) = self.jobs.finished_result(piece)? else {
            return Ok(None);
        };
        let correction = stored.reading.correction(piece);
        let parts = if job.task.yields_text() {
            let names = stored.speakers.of(piece.setup_id, piece.source_id);
            let corrected = correction.and_then(|c| c.text.as_deref());
            let text = text_as_left(corrected, &result.output.text, names);
            let lines = rename_segments(&result.output.segments, names);
            // A correction replaces the text; the model's timings no longer match it, but those
            // of imported subtitles do while it keeps their paragraphs.
            let lines = match corrected {
                None => lines,
                Some(_) if cue_lines::are_cues(&lines) => {
                    cue_lines::as_corrected(&lines, &text).unwrap_or_default()
                }
                Some(_) => Vec::new(),
            };
            vec![PassagePart {
                field: None,
                entry: None,
                entry_number: None,
                reason: false,
                text,
                lines: lines.into_iter().map(|s| (s.start_ms, s.text)).collect(),
                by_hand: Vec::new(),
            }]
        } else {
            let corrected = correction.and_then(|c| c.fields.as_deref());
            let hand = corrected.map_or_else(Vec::new, |c| by_hand(&result.output.fields, c));
            let answers = corrected.map_or(result.output.fields, <[FieldAnswer]>::to_vec);
            let mut parts = Vec::new();
            answer_parts(&answers, None, &hand, &mut parts);
            parts
        };
        Ok(Some(Passage {
            key: PassageKey {
                job_id: piece.job_id,
                setup_id: piece.setup_id,
                source_id: piece.source_id,
                index: piece.index,
            },
            stamp,
            piece: piece.piece.clone(),
            reviewed: correction.is_some_and(|c| c.reviewed),
            corrected: correction.is_some_and(|c| c.changes()),
            words: parts.iter().map(|p| crate::words::count(&p.text)).sum(),
            parts,
        }))
    }

    /// What bringing the index up to date with one job for the results `wanted` (set-ups over
    /// sources) needs: passages of pieces no longer read are removed at once, and those whose
    /// stamp changed are listed, to be made again by [`Search::apply`].
    fn plan(&self, job: &Job, wanted: &HashSet<(SetupId, SourceId)>) -> Result<Plan, SearchError> {
        let stored = self.stored(job)?;
        let pieces = stored.reading.pieces();
        let indexed: HashMap<PassageKey, String> = self.index.stamps(job.id)?.into_iter().collect();
        let mut current = HashMap::new();
        for (i, piece) in pieces.iter().enumerate() {
            let key = PassageKey {
                job_id: piece.job_id,
                setup_id: piece.setup_id,
                source_id: piece.source_id,
                index: piece.index,
            };
            let stamp = if searched(job.task, &piece.piece) {
                stored.stamp(job.task, piece)
            } else {
                None
            };
            current.insert(key, (i, stamp));
        }

        // Passages of pieces gone, failed again or no longer searched; those of results not
        // wanted now are kept for another search.
        let gone: Vec<PassageKey> = indexed
            .keys()
            .filter(|k| current.get(k).is_none_or(|(_, stamp)| stamp.is_none()))
            .copied()
            .collect();
        if !gone.is_empty() {
            self.index.remove_passages(&gone)?;
        }

        let mut changed: Vec<(usize, String)> = current
            .iter()
            .filter(|(k, _)| wanted.contains(&(k.setup_id, k.source_id)))
            .filter_map(|(k, (i, stamp))| {
                let stamp = stamp.as_ref()?;
                (indexed.get(k) != Some(stamp)).then(|| (*i, stamp.clone()))
            })
            .collect();
        changed.sort_by_key(|(i, _)| {
            let p = &pieces[*i];
            (p.setup_id, p.source_id, p.index)
        });
        Ok(Plan { stored, changed })
    }

    /// Makes again the passages a plan lists, in batches, telling `prepared` how many after
    /// each.
    fn apply(
        &self,
        job: &Job,
        plan: &Plan,
        stop: &dyn Fn() -> bool,
        prepared: &mut dyn FnMut(u32),
    ) -> Result<(), SearchError> {
        for batch in plan.changed.chunks(BATCH) {
            if stop() {
                return Err(SearchError::Stopped);
            }
            let mut passages = Vec::with_capacity(batch.len());
            for (i, stamp) in batch {
                let piece = &plan.stored.reading.pieces()[*i];
                if let Some(passage) = self.passage(job, piece, &plan.stored, stamp.clone())? {
                    let text = index_text(&passage);
                    passages.push((passage, text));
                }
            }
            self.index.put_passages(&passages)?;
            prepared(batch.len() as u32);
        }
        Ok(())
    }

    /// Brings the index up to date with each job for its results wanted, telling `progress`
    /// how many pieces of how many have been prepared, after each batch and once before the
    /// first when there is any. Returns each job's pieces, in the same order.
    pub(crate) fn refresh(
        &self,
        jobs: &[(&Job, &HashSet<(SetupId, SourceId)>)],
        stop: &dyn Fn() -> bool,
        progress: &dyn Fn(u32, u32),
    ) -> Result<Vec<Vec<PieceState>>, SearchError> {
        let mut plans = Vec::with_capacity(jobs.len());
        for (job, wanted) in jobs {
            if stop() {
                return Err(SearchError::Stopped);
            }
            plans.push(self.plan(job, wanted)?);
        }
        let total: u32 = plans.iter().map(|p| p.changed.len() as u32).sum();
        let mut done = 0;
        if total > 0 {
            progress(done, total);
        }
        for ((job, _), plan) in jobs.iter().zip(&plans) {
            self.apply(job, plan, stop, &mut |n| {
                done += n;
                progress(done, total);
            })?;
        }
        Ok(plans
            .into_iter()
            .map(|p| p.stored.reading.into_pieces())
            .collect())
    }
}

/// What bringing the index up to date with one job needs.
struct Plan {
    /// The job's pieces, with what their passages are made from.
    stored: Stored,
    /// The pieces whose passage must be made again, by position among the job's pieces, with
    /// their stamp.
    changed: Vec<(usize, String)>,
}
