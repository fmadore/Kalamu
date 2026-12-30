//! The passages a document shares with the others of its project (#672): an article reprinted,
//! shortened or used again, a communiqué several newspapers carried, a formula or a masthead.
//! Kalamu shows what is the same and what differs, and the researcher says what it is: nothing
//! here tells which text came first, nor who wrote it. Nothing is sent.
//!
//! The document asked about is read once, then every other in turn: a document is looked at more
//! closely only where runs of its words are the first one's too ([`chain`]), and set side by
//! side with it only there ([`beside`]).

use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use kalamu_core::fingerprint::sha256_hex;
use kalamu_core::{
    Document, DocumentId, JobId, PieceRef, ProjectId, SetupId, SourceId, StoreError, TEXT_TASKS,
    Task,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

mod beside;
mod chain;
mod decided;
mod gather;
mod reading;
mod table;

pub use beside::ReuseKind;
pub use decided::{DecidedReuse, ReuseMark, ReuseSaid, ReuseSource};
pub use table::{decisions_table, reuse_pages};

use crate::quotations::draft::within_marks;
use crate::texts::{TextCoverage, TextScope, Texts};
use crate::{Search, SearchError};
use beside::{Run, beside};
use chain::{GAP, Sought};
use decided::{Decisions, boilerplate};
use gather::{Found, Gathered, Other};
use reading::{Reading, Standing, compared};

/// The most passages listed; all are counted.
pub const MAX_REUSED: usize = 500;
/// The words before and after a passage given with it.
const AROUND: usize = 40;
/// The fewest words two texts can be asked to share, and how many they are asked to when nothing
/// is said: under that, in a collection of West African newspapers, most of what is found is
/// titles, formulas and the names of institutions
/// (docs/decisions/2026-12-30-reprints-and-reused-passages.md).
pub const LEAST: u32 = 8;
pub const USUAL_LEAST: u32 = 25;

/// The passages asked for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReuseRequest {
    /// The document whose text is looked for in the others: its preferred reading, or its only
    /// one.
    pub document: DocumentId,
    /// Some of its words, as they stand in it; none for the whole of it.
    pub passage: Option<String>,
    /// The documents looked through.
    pub scope: TextScope,
    /// The fewest words two texts must share in one stretch, [`LEAST`] at the least; none for
    /// [`USUAL_LEAST`], or half the words of a passage shorter than two of those.
    pub least: Option<u32>,
}

/// Where a shared passage stands in one of the two documents.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReusePlace {
    pub document_id: DocumentId,
    pub title: String,
    pub date: Option<String>,
    /// Its key in the researcher's bibliography.
    pub citation_key: Option<String>,
    pub job_id: JobId,
    pub setup_id: SetupId,
    pub source_id: SourceId,
    /// The page or part it begins on, and the one it ends on.
    pub index: u32,
    pub piece: PieceRef,
    pub last_index: u32,
    pub last_piece: PieceRef,
    /// Where it begins in the text of the first page and ends in that of the last, in
    /// characters.
    pub start: u32,
    pub end: u32,
    #[ts(type = "number | null")]
    pub at_ms: Option<u64>,
    /// The words the review looks for to open it there, and which of their occurrences it is.
    pub words: String,
    pub nth: u32,
    pub reviewed: bool,
    /// The words before it and after it, up to where the document begins or ends.
    pub before: String,
    pub after: String,
    pub from_start: bool,
    pub to_end: bool,
    /// Words of the document, or of the passage asked about, and how many in a hundred of them
    /// the other has too.
    pub of: u32,
    pub share: u32,
    /// It begins between quotation marks: the document quotes it.
    pub quoted: bool,
}

/// A stretch of a shared passage, as each document writes it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReuseStretch {
    pub kind: ReuseKind,
    /// The words of the document asked about; empty where it does not have the other's.
    pub own: String,
    /// The other's; empty where it does not have them.
    pub other: String,
}

/// A passage the document asked about shares with another.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReusedPassage {
    /// What names it: the same while both documents write it so.
    pub id: String,
    pub own: ReusePlace,
    pub other: ReusePlace,
    /// Words that are the same in both, those a letter or two apart, and the longest run of the
    /// same words with nothing changed.
    pub shared: u32,
    pub near: u32,
    pub longest: u32,
    /// How many other documents share most of these words with the one asked about.
    pub also_in: u32,
    /// Nearly all of them were said to be boilerplate, here or in another passage.
    pub known_boilerplate: bool,
    pub stretches: Vec<ReuseStretch>,
    /// What the researcher said of it.
    pub mark: Option<ReuseMark>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReuseReport {
    pub document_id: DocumentId,
    pub title: String,
    /// Words looked for: the document's, or the passage's.
    pub words: u32,
    /// The passages found, the most telling first, those whose words are known for boilerplate
    /// last.
    pub passages: Vec<ReusedPassage>,
    /// Every passage found, listed or not, and the documents they stand in.
    pub found: u32,
    pub documents: u32,
    /// The tolerances they were found with: the fewest words shared in one stretch, and the most
    /// other words between two runs of them.
    pub least: u32,
    pub gap: u32,
    pub coverage: TextCoverage,
}

impl Search {
    /// The passages a document of the project shares with the others of `request`'s scope.
    /// `stop` and `progress` as for [`Search::search`].
    pub fn reused(
        &self,
        project: ProjectId,
        request: &ReuseRequest,
        stop: &dyn Fn() -> bool,
        progress: &dyn Fn(u32, u32),
    ) -> Result<ReuseReport, SearchError> {
        self.check_project(project)?;
        let task = request.scope.task;
        let (own, reading) = self.own_text(project, request.document, task, stop, progress)?;
        let within = match request.passage.as_deref().map(str::trim) {
            None | Some("") => 0..reading.words.len(),
            Some(passage) => reading
                .find(&compared(passage))
                .ok_or(SearchError::PassageGone)?,
        };
        let usual = USUAL_LEAST.min(within.len() as u32 / 2);
        let least = request.least.unwrap_or(usual).max(LEAST);
        if within.len() < least as usize {
            return Err(SearchError::PassageShort {
                words: within.len() as u32,
                least,
            });
        }

        let texts = self.texts(project, &request.scope, stop, progress)?;
        let sought = Sought::new(&reading.words, within.clone());
        let gathered = self.gather(request.document, &texts, &sought, least, stop)?;

        let said = self.projects.reuse_decisions(project)?;
        let known = boilerplate(&said, reading.words.len(), &sought);
        let decisions = Decisions::of(&said, request.document, task);
        let mut order: Vec<(bool, f64, &Found)> = gathered
            .found
            .iter()
            .map(|found| {
                let words = &found.shared.pairs;
                let known = words.iter().filter(|p| known[p.0 as usize]).count();
                let boilerplate = 5 * known >= 4 * words.len();
                (boilerplate, gathered.weight(found), found)
            })
            .collect();
        order.sort_by(|(known, weight, found), (after, less, next)| {
            known
                .cmp(after)
                .then(less.total_cmp(weight))
                .then(found.document.cmp(&next.document))
                .then(found.shared.pairs.cmp(&next.shared.pairs))
        });
        let asked = (&own, &reading, &within);
        let passages = order
            .into_iter()
            .take(MAX_REUSED)
            .filter_map(|(known_boilerplate, _, found)| {
                let passage = side_by_side(asked, &texts, found)?;
                Some(ReusedPassage {
                    also_in: gathered.also_in(found),
                    known_boilerplate,
                    mark: decisions.mark(&passage),
                    ..passage
                })
            })
            .collect();
        Ok(ReuseReport {
            document_id: request.document,
            title: own.documents[0].title.clone(),
            words: within.len() as u32,
            passages,
            found: gathered.count,
            documents: gathered.documents,
            least,
            gap: GAP as u32,
            coverage: texts.coverage,
        })
    }

    /// Reads every document but the one asked about, and keeps what each shares with it.
    fn gather(
        &self,
        asked: DocumentId,
        texts: &Texts,
        sought: &Sought,
        least: u32,
        stop: &dyn Fn() -> bool,
    ) -> Result<Gathered, SearchError> {
        let mut gathered = Gathered::new(sought.words());
        let mut other: Option<Other> = None;
        let mut stopped = false;
        self.index.visit(&[], &texts.jobs, &mut |passage| {
            if stop() {
                stopped = true;
                return false;
            }
            let documents = texts.documents_of_passage(&passage).iter().copied();
            let documents: Vec<usize> = documents
                .filter(|d| texts.documents[*d].id != asked)
                .collect();
            if documents.is_empty() {
                return true;
            }
            let k = &passage.key;
            let key = (k.job_id, k.setup_id, k.source_id);
            if let Some(read) = other.take_if(|o| o.key != key) {
                gathered.close(read, sought, least as usize);
            }
            other
                .get_or_insert_with(|| Other::new(key, documents))
                .push(passage, sought);
            true
        })?;
        if stopped {
            return Err(SearchError::Stopped);
        }
        if let Some(read) = other {
            gathered.close(read, sought, least as usize);
        }
        Ok(gathered)
    }

    /// The text of the document asked about: the same reading of it as the others are read in.
    fn own_text(
        &self,
        project: ProjectId,
        document: DocumentId,
        task: Option<Task>,
        stop: &dyn Fn() -> bool,
        progress: &dyn Fn(u32, u32),
    ) -> Result<(Texts, Reading), SearchError> {
        let documents = self.projects.documents(project)?.into_iter();
        let own: Vec<Document> = documents.filter(|d| d.id == document).collect();
        if own.is_empty() {
            return Err(SearchError::NotFound);
        }
        let (own, mut read) = self.readings(project, own, task, stop, progress)?;
        if !own.coverage.undecided.is_empty() {
            return Err(SearchError::Undecided);
        }
        match read.remove(&document) {
            Some(reading) if !reading.words.is_empty() => Ok((own, reading)),
            _ => Err(SearchError::NoText),
        }
    }

    /// The text of each of these documents that has one.
    fn readings(
        &self,
        project: ProjectId,
        documents: Vec<Document>,
        task: Option<Task>,
        stop: &dyn Fn() -> bool,
        progress: &dyn Fn(u32, u32),
    ) -> Result<(Texts, HashMap<DocumentId, Reading>), SearchError> {
        let texts = self.texts_of(project, documents, task, stop, progress)?;
        let mut read: HashMap<DocumentId, Reading> = HashMap::new();
        let mut stopped = false;
        self.index.visit(&[], &texts.jobs, &mut |passage| {
            stopped = stop();
            let passage = Arc::new(passage);
            for document in texts.documents_of_passage(&passage) {
                let document = texts.documents[*document].id;
                read.entry(document).or_default().push(&passage);
            }
            !stopped
        })?;
        if stopped {
            return Err(SearchError::Stopped);
        }
        Ok((texts, read))
    }
}

/// A document of a project that a result reads: where its words can be looked for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReadDocument {
    pub document_id: DocumentId,
    pub project_id: ProjectId,
    pub project: String,
    /// The text its words are in, as [`TextScope::task`] names it.
    pub task: Option<Task>,
}

impl Search {
    /// The documents a job's file is, in every project it is tied to; none for a job whose
    /// result is no text.
    pub fn documents_read(
        &self,
        job: JobId,
        source: SourceId,
    ) -> Result<Vec<ReadDocument>, SearchError> {
        let task = self.jobs.job(job).map_err(SearchError::Jobs)?.task;
        let mut out = Vec::new();
        if !task.yields_text() {
            return Ok(out);
        }
        for link in self.projects.links_of(job, source)? {
            let document = match self.projects.document(link.document_id) {
                Ok(document) => document,
                Err(StoreError::NotFound) => continue,
                Err(e) => return Err(e.into()),
            };
            out.push(ReadDocument {
                document_id: document.id,
                project_id: document.project_id,
                project: self.projects.project(document.project_id)?.name,
                task: (!TEXT_TASKS.contains(&task)).then_some(task),
            });
        }
        Ok(out)
    }
}

/// A passage found set side by side, `asked` being the document asked about, its text and the
/// words of it looked for.
fn side_by_side(
    asked: (&Texts, &Reading, &Range<usize>),
    texts: &Texts,
    found: &Found,
) -> Option<ReusedPassage> {
    let (own, here, within) = asked;
    let mut there = Reading::default();
    for page in &found.pages {
        there.push(page);
    }
    let pairs: Vec<(u32, u32)> = found
        .shared
        .pairs
        .iter()
        .map(|(a, b)| (*a, b - found.skipped as u32))
        .collect();
    // Nothing past the words asked about is set beside the other's.
    let words = &here.words[..within.end];
    let runs: Vec<Run> = beside(words, &there.words, &pairs)
        .into_iter()
        .filter_map(|r| clipped(r, within.start))
        .collect();
    let (first, last) = (runs.first()?, runs.last()?);
    let (here_at, there_at) = (
        first.here.start..last.here.end,
        first.there.start..last.there.end,
    );
    let count = |kind| {
        let runs = runs.iter().filter(move |r| r.kind == kind);
        runs.map(|r| r.here.len() as u32)
    };
    let shared: u32 = count(ReuseKind::Same).sum();
    let stretches: Vec<ReuseStretch> = runs
        .iter()
        .enumerate()
        .map(|(n, r)| {
            let on = n + 1 < runs.len();
            ReuseStretch {
                kind: r.kind,
                own: here.text(r.here.clone(), on),
                other: there.text(r.there.clone(), on),
            }
        })
        .collect();
    let own = placed(
        (own, 0),
        (here, 0, here.words.len()),
        here_at,
        (within.len(), shared),
    )?;
    let other = placed(
        (texts, found.document),
        (&there, found.skipped, found.of),
        there_at,
        (found.of, shared),
    )?;
    Some(ReusedPassage {
        id: named(&own, &other, &stretches),
        own,
        other,
        shared,
        near: count(ReuseKind::Near).sum(),
        longest: count(ReuseKind::Same).max().unwrap_or_default(),
        also_in: 0,
        known_boilerplate: false,
        stretches,
        mark: None,
    })
}

fn named(own: &ReusePlace, other: &ReusePlace, stretches: &[ReuseStretch]) -> String {
    let mut parts = vec![own.document_id.to_string(), other.document_id.to_string()];
    parts.extend(stretches.iter().map(|s| format!("{}\n{}", s.own, s.other)));
    let mut id = sha256_hex(parts.join("\n").as_bytes());
    id.truncate(12);
    id
}

/// A stretch without what comes before the words asked about.
fn clipped(mut run: Run, from: usize) -> Option<Run> {
    if run.here.start >= from {
        return Some(run);
    }
    if run.here.end <= from || run.here.len() != run.there.len() {
        return None;
    }
    let cut = from - run.here.start;
    run.here.start += cut;
    run.there.start += cut;
    Some(run)
}

/// Where a passage stands in one of the two documents. `text` is what was read of it, with the
/// words that come before and those the whole has; `of`, how many words it is a part of, and how
/// many of them are shared.
fn placed(
    (texts, document): (&Texts, usize),
    (text, skipped, whole): (&Reading, usize, usize),
    words: Range<usize>,
    (of, shared): (usize, u32),
) -> Option<ReusePlace> {
    let at: Standing = text.standing(words.clone())?;
    let named = &texts.documents[document];
    let key = &at.first.key;
    let before = words.start.saturating_sub(AROUND)..words.start;
    let after = words.end..(words.end + AROUND).min(text.words.len());
    let page: Vec<char> = at.first.parts.first()?.text.chars().collect();
    Some(ReusePlace {
        document_id: named.id,
        title: named.title.clone(),
        date: texts.date_text(document).map(str::to_string),
        citation_key: named.reference.as_ref().and_then(|r| r.key.clone()),
        job_id: key.job_id,
        setup_id: key.setup_id,
        source_id: key.source_id,
        index: key.index,
        piece: at.first.piece.clone(),
        last_index: at.last.key.index,
        last_piece: at.last.piece.clone(),
        start: at.start as u32,
        end: at.end as u32,
        at_ms: at.at_ms,
        quoted: within_marks(&page, at.start),
        words: at.words,
        nth: at.nth,
        reviewed: at.reviewed,
        from_start: before.start + skipped == 0,
        to_end: after.end + skipped == whole,
        before: text.text(before, true).trim_end().to_string(),
        after: text.text(after, false),
        of: of as u32,
        share: (100 * shared / of.max(1) as u32).min(100),
    })
}
