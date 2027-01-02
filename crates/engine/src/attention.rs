//! What each result of a review queue needs (#85), from what is stored: no model is called.
//!
//! The project chooses the results ([`ReviewScope`]); here each of their pieces is looked at
//! once. A piece that failed or is not read yet is a processing problem, kept apart from the
//! answers. An answer is listed when it stopped at the model's limit, when a transcript says
//! nothing for a minute or more ([`kalamu_core::timed::wordless`]), when it cites its text and
//! left answers no passage shows or passages that stand in several places, when references of a
//! bibliography that begin there are still to check, when a translation is worth reading against
//! its original at some places ([`crate::translated`]), when another set-up
//! of its job read the piece differently (the words the comparison review highlights, or the
//! fields its sigla tell apart), when it read a frozen text that has changed since, and while
//! the researcher has not marked it reviewed. Marking it reviewed resolves it; nothing else
//! does, and agreement between models is never taken for a review.
//!
//! Where the researcher asked for one, a random sample of the pages nothing flags is drawn
//! ([`crate::sample`]) and listed apart; items kept aside are marked with their note.

use std::collections::hash_map::Entry;
use std::collections::{BTreeSet, HashMap, HashSet};

use kalamu_core::analysis::cited;
use kalamu_core::bibliography::{PageRows, gathered, is_bibliography};
use kalamu_core::list_items::item_key;
use kalamu_core::sample::page_identity;
use kalamu_core::table_tags::blanked;
use kalamu_core::translated::signal;
use kalamu_core::{
    AnalysisSchema, Correction, DocumentId, FieldAnswer, FieldKind, FieldValue, Job, JobId,
    JobReading, PieceRef, PieceState, PieceStatus, QueueCounts, QueueItem, ReviewQueue,
    ReviewScope, ReviewTarget, Setup, SetupId, Signal, SourceFile, SourceId, StopSignal,
    StoreError, StoredResult, Task,
};

use crate::compare::words_apart;
use crate::cuts::part_of;
use crate::references::ReadPage;
use crate::sample::Pool;
use crate::snapshot::Freshness;
use crate::warnings::left_wordless;
use crate::{Engine, EngineError};

/// How many characters of a stored answer's fingerprint name its revision.
const REVISION: usize = 12;

/// What the queue reads of one job, loaded once however many of its results are in scope.
pub(crate) struct Loaded {
    pub job: Job,
    /// Its pieces by result, and its corrections by the piece each was made to.
    pub reading: JobReading,
    /// The stored answers of its finished pieces, by fingerprint, for the sources in scope.
    pub results: HashMap<String, StoredResult>,
    /// Sources read from a frozen text, and how that text stands.
    /// With whether the input was a document unit's pages.
    pub freshness: HashMap<SourceId, (Freshness, bool)>,
    /// The translated pages to read against their originals, by set-up, source and place.
    pub translation: HashMap<(SetupId, SourceId, u32), Signal>,
    /// Open register-check findings per page, by set-up, source and place.
    pub register_checks: HashMap<(SetupId, SourceId, u32), Signal>,
}

impl Loaded {
    fn result(&self, piece: &PieceState) -> Option<&StoredResult> {
        if !piece.status.is_finished() {
            return None;
        }
        piece.cache_key.as_ref().and_then(|k| self.results.get(k))
    }
}

impl Engine {
    /// The review queue over the results a project chose: every piece that needs the
    /// researcher, with its reasons, and the coverage the counts are out of.
    pub fn review_queue(&self, scope: &ReviewScope) -> Result<ReviewQueue, EngineError> {
        let mut sources: HashMap<JobId, HashSet<SourceId>> = HashMap::new();
        for target in &scope.targets {
            let of_job = sources.entry(target.job_id).or_default();
            of_job.insert(target.source_id);
        }
        let mut jobs: HashMap<JobId, Option<Loaded>> = HashMap::new();
        let mut queue = ReviewQueue {
            counts: QueueCounts {
                documents: scope.documents,
                ..QueueCounts::default()
            },
            items: Vec::new(),
            sample: None,
        };
        let mut read: HashSet<DocumentId> = HashSet::new();
        let mut pool = scope.sample.map(|_| Pool::default());
        for target in &scope.targets {
            let loaded = match jobs.entry(target.job_id) {
                Entry::Occupied(known) => known.into_mut(),
                Entry::Vacant(new) => {
                    let asked = sources.remove(&target.job_id).unwrap_or_default();
                    new.insert(self.load(target.job_id, &asked)?)
                }
            };
            // A job deleted meanwhile has nothing left to review.
            let Some(loaded) = loaded.as_ref() else {
                continue;
            };
            if assess(loaded, target, &mut queue, pool.as_mut()) {
                read.insert(target.document_id);
            }
        }
        queue.counts.documents_read = read.len() as u32;
        if let (Some(spec), Some(pool)) = (&scope.sample, pool) {
            queue.sample = Some(pool.draw_into(spec, &mut queue));
        }
        queue.mark_kept(&scope.kept);
        let c = &mut queue.counts;
        for item in &queue.items {
            if item.flagged() {
                c.flagged += 1;
                c.unresolved += u32::from(item.open);
            }
            for signal in &item.signals {
                c.reasons.add(signal);
            }
        }
        Ok(queue)
    }

    fn load(&self, id: JobId, sources: &HashSet<SourceId>) -> Result<Option<Loaded>, EngineError> {
        let job = match self.store.job(id) {
            Ok(job) => job,
            Err(StoreError::NotFound) => return Ok(None),
            Err(e) => return Err(e.into()),
        };
        let reading = JobReading::read(self.store.as_ref(), id)?;
        let mut results = HashMap::new();
        for piece in reading.pieces() {
            if sources.contains(&piece.source_id)
                && let Some(result) = self.store.finished_result(piece)?
            {
                results.insert(result.cache_key.clone(), result);
            }
        }
        let freshness = self
            .states_of(&job, Some(sources))?
            .into_iter()
            .map(|d| (d.source_id, (d.freshness, d.from.unit.is_some())))
            .collect();
        let translation = self.translation_signals(&job, sources, &reading, &results)?;
        let register_checks = self.register_check_signals(&job, sources, &reading, &results)?;
        Ok(Some(Loaded {
            job,
            reading,
            results,
            freshness,
            translation,
            register_checks,
        }))
    }

    /// The translated pages of `sources` that something is still to be looked at in, whether
    /// or not they are marked reviewed: several documents are read at once.
    fn translation_signals(
        &self,
        job: &Job,
        sources: &HashSet<SourceId>,
        reading: &JobReading,
        results: &HashMap<String, StoredResult>,
    ) -> Result<HashMap<(SetupId, SourceId, u32), Signal>, EngineError> {
        let Some(looked) = self.looked(job)? else {
            return Ok(HashMap::new());
        };
        let sources = job.sources.iter().filter(|s| sources.contains(&s.id));
        let sources: Vec<&SourceFile> = sources.collect();
        let signals = |source: &&SourceFile| {
            let before = self.text_before(job, Some(source));
            let pages = looked.document(source, &before, reading, results)?;
            let signals = pages.iter().filter_map(|page| {
                let at = (page.state.setup_id, source.id, page.state.index);
                Some((at, signal(&page.doubts)?))
            });
            Ok::<_, EngineError>(signals.collect::<Vec<_>>())
        };
        let stop = StopSignal::default();
        let told = kalamu_media::parallel(&sources, kalamu_media::workers(), &stop, signals)?;
        let mut out = HashMap::new();
        for signals in told {
            out.extend(signals?);
        }
        Ok(out)
    }
}

/// Adds one result's items and counts to the queue, and its pages to the sample's `pool` when
/// one is drawn; whether any of its pieces was read.
pub(crate) fn assess(
    loaded: &Loaded,
    target: &ReviewTarget,
    queue: &mut ReviewQueue,
    mut pool: Option<&mut Pool>,
) -> bool {
    let job = &loaded.job;
    let Some(setup) = job.setup(target.setup_id) else {
        return false;
    };
    let pieces: Vec<&PieceState> = loaded.reading.of(setup.id, target.source_id).collect();
    let others = Others::of(loaded, setup, target.source_id);
    let counts = &mut queue.counts;
    counts.results += 1;
    counts.pieces += pieces.len() as u32;

    let item = |piece: Option<&PieceState>, signals: Vec<Signal>| {
        let result = piece.and_then(|p| loaded.result(p));
        let correction = piece.and_then(|p| loaded.reading.correction(p));
        QueueItem {
            document_id: target.document_id,
            document: target.document.clone(),
            job_id: job.id,
            job_name: job.name.clone(),
            task: job.task,
            source_id: target.source_id,
            setup_id: setup.id,
            setup_label: setup.label.clone(),
            model: setup.model.clone(),
            preferred: target.preferred,
            piece: piece.map(|p| p.piece.clone()),
            index: piece.map(|p| p.index),
            revision: result.map(|r| r.cache_key.chars().take(REVISION).collect()),
            answered_at: result.map(|r| r.created_at),
            reviewed: false,
            corrected: correction.is_some_and(|c| c.changes()),
            processing: signals.iter().any(Signal::is_processing),
            open: true,
            signals,
            decided_at: correction
                .filter(|c| c.reviewed || c.text.is_some() || c.fields.is_some())
                .map(|c| c.updated_at),
            sample: false,
            kept: None,
        }
    };

    if pieces.is_empty() {
        queue.items.push(item(None, vec![Signal::NotRead]));
        return false;
    }

    let stale = match loaded.freshness.get(&target.source_id) {
        Some(&(Freshness::Changed, unit)) => Some(Signal::Stale { gone: false, unit }),
        Some(&(Freshness::Gone, unit)) => Some(Signal::Stale { gone: true, unit }),
        Some((Freshness::Current, _)) | None => None,
    };
    // A result read in one piece carries its changed input itself; one of several pieces says
    // so once, for the whole.
    if let Some(signal) = &stale
        && pieces.len() > 1
    {
        queue.items.push(item(None, vec![signal.clone()]));
    }

    // A table of contents is reviewed as its combined entries: its pages are reviewed with them.
    let combined_reviewed = job.task == Task::Contents
        && pieces
            .iter()
            .find(|p| p.piece == PieceRef::Whole)
            .and_then(|p| loaded.reading.correction(p))
            .is_some_and(|c| c.reviewed);

    let doubted = references_to_check(loaded, setup, &pieces);
    let mut any_read = false;
    for piece in &pieces {
        let reviewable = match job.task {
            Task::QuickDecision => false,
            Task::Contents => piece.piece == PieceRef::Whole,
            _ => true,
        };
        let reviewed = if reviewable {
            loaded.reading.correction(piece).is_some_and(|c| c.reviewed)
        } else {
            combined_reviewed
        };
        let mut signals = Vec::new();
        match piece.status {
            PieceStatus::Failed => {
                queue.counts.failed += 1;
                signals.push(Signal::Failed {
                    error: piece.error.clone(),
                    reason: piece.reason.clone(),
                });
            }
            status if !status.is_finished() => {
                queue.counts.not_read += 1;
                signals.push(Signal::NotRead);
            }
            _ => {
                any_read = true;
                queue.counts.processed += 1;
                queue.counts.reviewed += u32::from(reviewed);
                if let Some(result) = loaded.result(piece) {
                    if result.output.truncated {
                        signals.push(Signal::Truncated {
                            reason: result.output.cut_reason,
                        });
                    }
                    let corrected = loaded.reading.correction(piece);
                    signals.extend(without_words(
                        job,
                        target.source_id,
                        piece,
                        result,
                        corrected,
                    ));
                    let left = corrected.and_then(|c| c.fields.as_deref());
                    let (left_out, unsure) =
                        cited::unsettled(left.unwrap_or(&result.output.fields));
                    if left_out + unsure > 0 {
                        signals.push(Signal::Passages { left_out, unsure });
                    }
                    if let Some(&to_check) = doubted.get(&piece.index) {
                        signals.push(Signal::References { to_check });
                    }
                    let at = (setup.id, target.source_id, piece.index);
                    signals.extend(loaded.translation.get(&at).cloned());
                    signals.extend(loaded.register_checks.get(&at).cloned());
                    if let Some(signal) = others.disagreement(setup, piece, result) {
                        signals.push(signal);
                    }
                }
                if pieces.len() == 1
                    && let Some(signal) = &stale
                {
                    signals.push(signal.clone());
                }
                if reviewable && !reviewed {
                    signals.push(Signal::NotReviewed);
                }
            }
        }
        let shown = !signals.is_empty();
        let mut row = item(Some(piece), signals);
        row.reviewed = reviewed;
        row.open = row.processing
            || !reviewed
            || row
                .signals
                .iter()
                .any(|s| matches!(s, Signal::Stale { .. }));
        // The sample draws reviewable pages: a table of contents' are reviewed as its whole.
        if let Some(pool) = pool.as_deref_mut()
            && reviewable
        {
            if row.processing || stale.is_some() {
                pool.exclude(page_identity(target.document_id, job.task, &piece.piece));
            } else {
                let at = shown.then_some(queue.items.len());
                pool.offer(&piece.piece, row.flagged(), row.clone(), at);
            }
        }
        if shown {
            queue.items.push(row);
        }
    }
    any_read
}

/// Where a transcript says nothing for a minute or more, whether or not it is marked reviewed:
/// how many times, and the longest, placed in its recording.
fn without_words(
    job: &Job,
    source: SourceId,
    piece: &PieceState,
    result: &StoredResult,
    correction: Option<&Correction>,
) -> Option<Signal> {
    let source = job.source(source);
    let stretches = left_wordless(job, source, &piece.piece, result, correction);
    let longest = stretches
        .iter()
        .max_by_key(|s| (s.lasts_ms(), std::cmp::Reverse(s.from_ms)))?;
    let begins = match piece.piece {
        PieceRef::Segment { start_ms, .. } => start_ms,
        _ => 0,
    };
    Some(Signal::Wordless {
        stretches: stretches.len() as u32,
        longest_ms: longest.lasts_ms(),
        from_ms: begins + longest.from_ms,
    })
}

/// How many references still to check begin on each page of a document, by the page's place;
/// none for a set-up that reads no bibliography.
fn references_to_check(
    loaded: &Loaded,
    setup: &Setup,
    pieces: &[&PieceState],
) -> HashMap<u32, u32> {
    let schema = setup.prompt.schema.as_ref();
    let Some(schema) = schema.filter(|s| is_bibliography(s)) else {
        return HashMap::new();
    };
    let read: Vec<ReadPage> = pieces
        .iter()
        .map(|p| ReadPage::of(p, loaded.result(p), loaded.reading.correction(p)))
        .collect();
    let pages: Vec<PageRows> = read.iter().map(ReadPage::rows).collect();
    let mut begin: HashMap<u32, u32> = HashMap::new();
    for reference in gathered(schema, &pages, None).iter().filter(|r| r.to_check) {
        if let Some(first) = reference.rows.first() {
            *begin.entry(first.index).or_default() += 1;
        }
    }
    begin
}

/// What the other set-ups of a job read of one document, each by the part of it a piece is
/// ([`part_of`]), whatever its number among theirs.
struct Others<'a>(Vec<(&'a Setup, HashMap<PieceRef, &'a StoredResult>)>);

impl<'a> Others<'a> {
    fn of(loaded: &'a Loaded, setup: &Setup, source: SourceId) -> Self {
        let others = loaded.job.setups.iter().filter(|s| s.id != setup.id);
        Self(
            others
                .map(|other| {
                    let read = loaded.reading.of(other.id, source);
                    let parts = read.filter_map(|p| Some((part_of(&p.piece), loaded.result(p)?)));
                    (other, parts.collect())
                })
                .collect(),
        )
    }

    /// Those that read `piece`'s part of the document otherwise than `result` does.
    fn disagreement(
        &self,
        setup: &Setup,
        piece: &PieceState,
        result: &StoredResult,
    ) -> Option<Signal> {
        let mut with = Vec::new();
        let mut words = 0;
        let mut fields: BTreeSet<String> = BTreeSet::new();
        let part = part_of(&piece.piece);
        for (other, parts) in &self.0 {
            let Some(theirs) = parts.get(&part) else {
                continue;
            };
            let (mine, their) = (&result.output, &theirs.output);
            let differs = if mine.fields.is_empty() && their.fields.is_empty() {
                let n = differing_words(&mine.text, &their.text);
                words = words.max(n);
                n > 0
            } else {
                let schema = setup.prompt.schema.as_ref();
                let found = differing_fields(schema, &mine.fields, &their.fields);
                let any = !found.is_empty();
                fields.extend(found);
                any
            };
            if differs {
                with.push(other.label.clone());
            }
        }
        (!with.is_empty()).then(|| Signal::Disagrees {
            with,
            words,
            fields: fields.into_iter().collect(),
        })
    }
}

/// Words that only one of two texts has, as the comparison review highlights them; a table's
/// tags are none.
pub(crate) fn differing_words(a: &str, b: &str) -> u32 {
    words_apart(&blanked(a), &blanked(b))
}

/// A field's values as a set, each as [`item_key`] compares it, as the analysis review's sigla
/// match them; a table of contents' entries by their titles. `None` for prose, which two models
/// never word alike.
fn values(kind: Option<&FieldKind>, value: &FieldValue) -> Option<BTreeSet<String>> {
    let set = |items: &[String]| {
        items
            .iter()
            .map(|s| item_key(s))
            .filter(|s| !s.is_empty())
            .collect()
    };
    match (kind, value) {
        (Some(FieldKind::Text) | None, FieldValue::Text(_)) => None,
        (_, FieldValue::Text(t)) => Some(set(std::slice::from_ref(t))),
        (_, FieldValue::List(items)) => Some(set(items)),
        (_, FieldValue::Entries(entries)) => Some(
            entries
                .iter()
                .filter_map(|e| e.first().map(|a| item_key(&a.value.joined())))
                .collect(),
        ),
        // Entries that cite the text by their first field (a theme's name), as a group's.
        (_, FieldValue::Cited(cited)) => Some(
            cited
                .entries
                .iter()
                .filter_map(|e| e.answers.first().map(|a| item_key(&a.value.joined())))
                .collect(),
        ),
    }
}

/// The labels of the fields two answers give differently, prose left aside.
pub(crate) fn differing_fields(
    schema: Option<&AnalysisSchema>,
    a: &[FieldAnswer],
    b: &[FieldAnswer],
) -> Vec<String> {
    let mut keys: Vec<&str> = Vec::new();
    for answer in a.iter().chain(b) {
        if !keys.contains(&answer.key.as_str()) {
            keys.push(&answer.key);
        }
    }
    let field = |key: &str| schema.and_then(|s| s.fields.iter().find(|f| f.key == key));
    let empty = FieldValue::List(Vec::new());
    keys.into_iter()
        .filter(|key| {
            let kind = field(key).map(|f| &f.kind);
            let of = |answers: &[FieldAnswer]| {
                let value = answers
                    .iter()
                    .find(|x| x.key == *key)
                    .map_or(&empty, |x| &x.value);
                values(kind, value)
            };
            match (of(a), of(b)) {
                (Some(x), Some(y)) => x != y,
                // One answered in prose what the other listed.
                (Some(x), None) | (None, Some(x)) => !x.is_empty(),
                (None, None) => false,
            }
        })
        .map(|key| field(key).map_or_else(|| key.to_string(), |f| f.label.clone()))
        .collect()
}

#[cfg(test)]
mod tests {
    use kalamu_core::Field;

    use super::*;

    fn answer(key: &str, value: FieldValue) -> FieldAnswer {
        FieldAnswer {
            key: key.into(),
            value,
            reason: None,
            inferred: None,
            context: None,
        }
    }

    fn list(items: &[&str]) -> FieldValue {
        FieldValue::List(items.iter().map(|s| (*s).to_string()).collect())
    }

    #[test]
    fn texts_disagree_by_the_words_the_review_highlights() {
        assert_eq!(differing_words("le 3 mai 1957", "le 3 mai 1957"), 0);
        assert_eq!(differing_words("le 3 mai\n1957", "le 3 mai 1957"), 0);
        assert_eq!(differing_words("le 3 mai 1957", "le 5 mai 1957"), 2);
    }

    #[test]
    fn analyses_disagree_on_names_and_choices_not_on_prose() {
        let schema = AnalysisSchema {
            fields: vec![
                Field {
                    key: "summary".into(),
                    label: "Summary".into(),
                    instructions: String::new(),
                    kind: FieldKind::Text,
                    reason: false,
                    no_dictionary: false,
                    part: None,
                },
                Field {
                    key: "people".into(),
                    label: "People".into(),
                    instructions: String::new(),
                    kind: FieldKind::List { max: None },
                    reason: false,
                    no_dictionary: false,
                    part: None,
                },
                Field {
                    key: "tone".into(),
                    label: "Tone".into(),
                    instructions: String::new(),
                    kind: FieldKind::Choice {
                        values: vec!["positive".into(), "neutral".into()],
                    },
                    reason: false,
                    no_dictionary: false,
                    part: None,
                },
            ],
        };
        let a = vec![
            answer("summary", FieldValue::Text("A letter to the imam.".into())),
            answer("people", list(&["Père Éric", "Imam Ouédraogo"])),
            answer("tone", FieldValue::Text("neutral".into())),
        ];
        // Other prose, the same names in another order and capitals, the same tone.
        let same = vec![
            answer("summary", FieldValue::Text("The father writes.".into())),
            answer("people", list(&["imam ouédraogo ", "Père Éric"])),
            answer("tone", FieldValue::Text("Neutral".into())),
        ];
        assert!(differing_fields(Some(&schema), &a, &same).is_empty());
        let other = vec![
            answer("summary", FieldValue::Text("A letter to the imam.".into())),
            answer("people", list(&["Père Éric"])),
            answer("tone", FieldValue::Text("positive".into())),
        ];
        assert_eq!(
            differing_fields(Some(&schema), &a, &other),
            vec!["People".to_string(), "Tone".to_string()]
        );
    }
}
