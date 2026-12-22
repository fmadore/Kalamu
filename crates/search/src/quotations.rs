//! The quotations of a draft checked against the documents' text (#478): where each stands,
//! whether word for word, and if not, which words differ. The draft is never changed, and
//! nothing is sent.
//!
//! The texts are read once for all the quotations. A passage is a candidate for a quotation by
//! the words they share, and by those that follow each other in both, so that a page misread in
//! places is found all the same; the closest few are then set against it word by word
//! ([`aligned`]).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use kalamu_core::draft::Draft;
use kalamu_core::{
    CsvCells, DescriptionField, DocumentId, JobId, Passage, PassagePart, PieceRef, ProjectId,
    SetupId, SourceId, Table,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

mod aligned;
mod draft;

pub use aligned::{Stretch, Verdict};

use crate::concordance::{clock, placed};
use crate::texts::{TextCoverage, TextScope, Texts};
use crate::words::{Spelling, key};
use crate::{Search, SearchError};
use aligned::{Aligned, Lettered, align, pieces, verdict};
use draft::{Quoted, pages, quotations};

/// How many passages are set word by word against a quotation.
const CLOSEST: usize = 10;
/// How many words of the page before are read with a page, for a quotation that runs over.
const CARRIED: usize = 80;
/// How many other documents holding a quotation are named.
const MAX_OTHERS: usize = 5;

/// How the page a draft cites compares with the one a quotation was found on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum PageCheck {
    Agrees,
    /// Off by as much as the document's other quotations: its printed pages are numbered
    /// otherwise than its file's.
    Shifted,
    Differs,
    /// The numbers differ, with nothing to tell whether the numbering or the citation is why.
    Unsure,
}

/// Where a quotation stands in a document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct QuotedPassage {
    pub document_id: DocumentId,
    pub title: String,
    pub date: Option<String>,
    pub job_id: JobId,
    pub setup_id: SetupId,
    pub source_id: SourceId,
    pub index: u32,
    pub piece: PieceRef,
    #[ts(type = "number | null")]
    pub at_ms: Option<u64>,
    /// The words the review looks for to open it there, and which of their occurrences it is.
    pub words: String,
    pub nth: u32,
    pub reviewed: bool,
    pub verdict: Verdict,
    /// How many words differ.
    pub differing: u32,
    pub stretches: Vec<Stretch>,
    /// It stands between quotation marks there too: the document quotes it from elsewhere.
    pub quoted_there: bool,
    /// None when the draft cites no page, or the document has none.
    pub page: Option<PageCheck>,
}

/// The note a quotation stands in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NoteRef {
    pub number: u32,
    pub endnote: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CheckedQuotation {
    /// Its place among the draft's quotations, from 1.
    pub number: u32,
    pub text: String,
    /// The paragraph it stands in, from 1: the text's, or its note's.
    pub paragraph: u32,
    pub note: Option<NoteRef>,
    /// What the draft cites for it, as written there.
    pub cited: Option<String>,
    pub verdict: Verdict,
    pub found: Option<QuotedPassage>,
    /// The other documents that hold it as closely.
    pub others: Vec<QuotedPassage>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct QuotationReport {
    pub quotations: Vec<CheckedQuotation>,
    pub exact: u32,
    pub close: u32,
    pub differs: u32,
    pub not_found: u32,
    pub coverage: TextCoverage,
}

/// A passage's text, with the end of the page before it.
struct Read {
    text: Lettered,
    /// The first word of the passage itself.
    own: usize,
    before: Option<Arc<Passage>>,
    passage: Arc<Passage>,
    part: usize,
}

/// A passage that may hold a stretch of a quotation, by the words they share.
struct Candidate {
    score: u32,
    read: Arc<Read>,
}

/// A stretch of a quotation looked for as a whole.
struct Looked {
    text: Lettered,
    /// Its distinct words, and its pairs of words that follow each other.
    words: usize,
    pairs: usize,
    closest: Vec<Candidate>,
}

/// The words of a text as candidates are told by: accents and old spellings set aside, those
/// broken across lines joined.
fn plain(text: &Lettered) -> Vec<Vec<char>> {
    let spelling = Spelling {
        any_accent: true,
        case: false,
        old: true,
    };
    text.words
        .iter()
        .map(|w| {
            let mut out = Vec::new();
            key(&text.text[w.start..w.end], spelling, &mut out);
            out
        })
        .collect()
}

/// The stretches looked for, by the words and the pairs of words each holds.
struct Wanted {
    looked: Vec<Looked>,
    ids: HashMap<Vec<char>, u32>,
    words: HashMap<u32, Vec<usize>>,
    pairs: HashMap<(u32, u32), Vec<usize>>,
}

impl Wanted {
    fn new(stretches: impl Iterator<Item = String>) -> Self {
        let mut out = Self {
            looked: Vec::new(),
            ids: HashMap::new(),
            words: HashMap::new(),
            pairs: HashMap::new(),
        };
        for (at, text) in stretches.enumerate() {
            let text = Lettered::new(&text);
            let ids: Vec<u32> = plain(&text)
                .into_iter()
                .map(|w| {
                    let next = out.ids.len() as u32;
                    *out.ids.entry(w).or_insert(next)
                })
                .collect();
            let words: HashSet<u32> = ids.iter().copied().collect();
            let pairs: HashSet<(u32, u32)> = ids.windows(2).map(|w| (w[0], w[1])).collect();
            out.looked.push(Looked {
                text,
                words: words.len(),
                pairs: pairs.len(),
                closest: Vec::new(),
            });
            for w in words {
                out.words.entry(w).or_default().push(at);
            }
            for p in pairs {
                out.pairs.entry(p).or_default().push(at);
            }
        }
        out
    }

    /// Keeps a passage for the stretches it may hold.
    fn offer(&mut self, read: Read) {
        let ids: Vec<Option<u32>> = plain(&read.text)
            .iter()
            .map(|w| self.ids.get(w).copied())
            .collect();
        let words: HashSet<u32> = ids.iter().flatten().copied().collect();
        if words.is_empty() {
            return;
        }
        let pairs: HashSet<(u32, u32)> = ids
            .windows(2)
            .filter_map(|w| Some((w[0]?, w[1]?)))
            .collect();
        // The words count one each and the pairs two: a page of common words shares few pairs.
        let mut shared: HashMap<usize, (u32, u32)> = HashMap::new();
        for w in &words {
            for at in self.words.get(w).into_iter().flatten() {
                shared.entry(*at).or_default().0 += 1;
            }
        }
        for p in &pairs {
            for at in self.pairs.get(p).into_iter().flatten() {
                shared.entry(*at).or_default().1 += 1;
            }
        }
        let read = Arc::new(read);
        for (at, (words, pairs)) in shared {
            let looked = &mut self.looked[at];
            // A passage called the same, differing by half its words at most, shares half of
            // them, and one pair unless every other word was misread.
            if (words as usize) * 5 < looked.words * 2 || (pairs == 0 && looked.pairs > 0) {
                continue;
            }
            let score = words + 2 * pairs;
            let place = looked.closest.partition_point(|c| c.score >= score);
            if place < CLOSEST {
                looked.closest.insert(
                    place,
                    Candidate {
                        score,
                        read: read.clone(),
                    },
                );
                looked.closest.truncate(CLOSEST);
            }
        }
    }
}

/// A quotation, or a stretch of it, in one document.
struct Hit {
    read: Arc<Read>,
    aligned: Aligned,
}

impl Hit {
    fn passage(&self) -> &Arc<Passage> {
        match &self.read.before {
            Some(before) if self.aligned.from < self.read.own => before,
            _ => &self.read.passage,
        }
    }
}

impl Search {
    /// Checks one quotation, typed or pasted.
    pub fn check_quotation(
        &self,
        project: ProjectId,
        text: &str,
        scope: &TextScope,
        stop: &dyn Fn() -> bool,
        progress: &dyn Fn(u32, u32),
    ) -> Result<QuotationReport, SearchError> {
        let text = text.trim().trim_matches(draft::mark).trim();
        if crate::words::count(text) == 0 {
            return Err(SearchError::NoWord);
        }
        let quoted = Quoted {
            text: text.to_string(),
            paragraph: 1,
            ..Quoted::default()
        };
        self.check(project, vec![quoted], scope, stop, progress)
    }

    /// Checks every quotation of a draft.
    pub fn check_draft(
        &self,
        project: ProjectId,
        draft: &Draft,
        scope: &TextScope,
        stop: &dyn Fn() -> bool,
        progress: &dyn Fn(u32, u32),
    ) -> Result<QuotationReport, SearchError> {
        self.check(project, quotations(draft), scope, stop, progress)
    }

    fn check(
        &self,
        project: ProjectId,
        quoted: Vec<Quoted>,
        scope: &TextScope,
        stop: &dyn Fn() -> bool,
        progress: &dyn Fn(u32, u32),
    ) -> Result<QuotationReport, SearchError> {
        let texts = self.texts(project, scope, stop, progress)?;
        let cut: Vec<Vec<String>> = quoted.iter().map(|q| pieces(&q.text)).collect();
        let mut wanted = Wanted::new(cut.iter().flatten().cloned());
        let mut before: Option<Arc<Passage>> = None;
        let mut stopped = false;
        if !quoted.is_empty() {
            self.index.visit(&[], &texts.jobs, &mut |passage| {
                if stop() {
                    stopped = true;
                    return false;
                }
                if texts.documents_of_passage(&passage).is_empty() {
                    return true;
                }
                let passage = Arc::new(passage);
                for part in 0..passage.parts.len() {
                    wanted.offer(read(&passage, part, before.as_ref()));
                }
                before = Some(passage);
                true
            })?;
        }
        if stopped {
            return Err(SearchError::Stopped);
        }

        let mut looked = wanted.looked.iter();
        let mut checked = Vec::with_capacity(quoted.len());
        for (i, (q, cut)) in quoted.into_iter().zip(&cut).enumerate() {
            if stop() {
                return Err(SearchError::Stopped);
            }
            let stretches: Vec<&Looked> = looked.by_ref().take(cut.len()).collect();
            let mut places = places(&texts, &stretches, &q.cited);
            let found = (!places.is_empty()).then(|| places.remove(0));
            let verdict = found.as_ref().map_or(Verdict::NotFound, |f| f.verdict);
            places.retain(|p| p.verdict == verdict);
            places.truncate(MAX_OTHERS);
            checked.push(CheckedQuotation {
                number: i as u32 + 1,
                text: q.text,
                paragraph: q.paragraph,
                note: q.note.map(|(number, endnote)| NoteRef { number, endnote }),
                cited: Some(q.cited).filter(|c| !c.is_empty()),
                verdict,
                found,
                others: places,
            });
        }
        check_pages(&mut checked);
        let count = |v| checked.iter().filter(|c| c.verdict == v).count() as u32;
        Ok(QuotationReport {
            exact: count(Verdict::Exact),
            close: count(Verdict::Close),
            differs: count(Verdict::Differs),
            not_found: count(Verdict::NotFound),
            quotations: checked,
            coverage: texts.coverage,
        })
    }
}

/// A passage read with the end of the one before it, when it follows it in the same source.
fn read(passage: &Arc<Passage>, part: usize, before: Option<&Arc<Passage>>) -> Read {
    let follows = before.filter(|b| {
        let (a, b) = (&b.key, &passage.key);
        part == 0
            && (a.job_id, a.setup_id, a.source_id) == (b.job_id, b.setup_id, b.source_id)
            && a.index + 1 == b.index
    });
    let own = &passage.parts[part].text;
    let end = follows.and_then(|b| b.parts.last()).map(|p| {
        let text = Lettered::new(&p.text);
        let from = text.words.len().saturating_sub(CARRIED);
        let start = text.words.get(from).map_or(0, |w| w.start);
        (
            text.text[start..].iter().collect::<String>(),
            text.words.len() - from,
        )
    });
    match end {
        // A word broken across the pages is left in two: rare, and never hidden.
        Some((end, words)) => Read {
            text: Lettered::new(&format!(
                "{}\n\n{own}",
                end.trim_end_matches(['-', '\u{ad}'])
            )),
            own: words,
            before: follows.cloned(),
            passage: passage.clone(),
            part,
        },
        None => Read {
            text: Lettered::new(own),
            own: 0,
            before: None,
            passage: passage.clone(),
            part,
        },
    }
}

/// The documents that hold a quotation, given the stretches it is cut in, the closest first:
/// then the one the draft names, one that does not itself quote it, and the first by title.
fn places(texts: &Texts, stretches: &[&Looked], cited: &str) -> Vec<QuotedPassage> {
    // In each document, where each stretch stands best.
    let mut in_document: HashMap<usize, Vec<Option<Hit>>> = HashMap::new();
    for (at, looked) in stretches.iter().enumerate() {
        for candidate in &looked.closest {
            let read = &candidate.read;
            let boundary = (read.own > 0).then_some(read.own);
            let Some(aligned) = align(&looked.text, &read.text, boundary) else {
                continue;
            };
            // Wholly on the page before, it was found there.
            if verdict(aligned.differing, aligned.words) == Verdict::NotFound
                || aligned.to <= read.own
            {
                continue;
            }
            for d in texts.documents_of_passage(&read.passage) {
                let hits = in_document
                    .entry(*d)
                    .or_insert_with(|| stretches.iter().map(|_| None).collect());
                if hits[at]
                    .as_ref()
                    .is_none_or(|h| aligned.differing < h.aligned.differing)
                {
                    hits[at] = Some(Hit {
                        read: read.clone(),
                        aligned: aligned.clone(),
                    });
                }
            }
        }
    }
    let mut out: Vec<(bool, usize, QuotedPassage)> = in_document
        .into_iter()
        .filter_map(|(d, hits)| {
            let place = quoted_passage(texts, d, stretches, &hits)?;
            Some((named(texts, d, cited), d, place))
        })
        .collect();
    out.sort_by(|(named_a, a, x), (named_b, b, y)| {
        x.verdict
            .cmp(&y.verdict)
            .then(named_b.cmp(named_a))
            .then(x.quoted_there.cmp(&y.quoted_there))
            .then(x.differing.cmp(&y.differing))
            .then(a.cmp(b))
    });
    out.into_iter().map(|(_, _, place)| place).collect()
}

fn quoted_passage(
    texts: &Texts,
    document: usize,
    stretches: &[&Looked],
    hits: &[Option<Hit>],
) -> Option<QuotedPassage> {
    let first = hits.iter().flatten().next()?;
    let mut all: Vec<Stretch> = Vec::new();
    let (mut differing, mut words) = (0, 0);
    for (looked, hit) in stretches.iter().zip(hits) {
        if !all.is_empty() {
            all.push(Stretch {
                same: true,
                draft: "[…]".into(),
                source: "[…]".into(),
            });
        }
        let count = looked.text.words.len();
        words += count as u32;
        match hit {
            Some(hit) => {
                differing += hit.aligned.differing;
                all.extend(hit.aligned.stretches.iter().cloned());
            }
            None => {
                differing += count as u32;
                all.push(Stretch {
                    same: false,
                    draft: looked.text.said(0, count),
                    source: String::new(),
                });
            }
        }
    }
    // Whether two or three words are the quotation is not asked: they were found as written.
    let verdict = verdict(differing, words);
    if verdict == Verdict::NotFound {
        return None;
    }

    // The first words of it, on the page it begins on, for the review to open there.
    let (read, aligned) = (&first.read, &first.aligned);
    let passage = first.passage();
    let on_before = aligned.from < read.own;
    let until = if on_before { read.own } else { usize::MAX };
    let to = aligned.to.min(until).min(aligned.from + 8);
    let part: &PassagePart = if on_before {
        passage.parts.last()?
    } else {
        &passage.parts[read.part]
    };
    let said = read.text.said(aligned.from, to);
    // Where the passage itself starts in the text read, and what the page before keeps out.
    let start = read.text.words[aligned.from].start;
    let (own_len, part_len) = if on_before {
        let end = read.text.words[read.own - 1].end;
        let whole = Lettered::new(&part.text);
        (end, whole.words.last().map_or(0, |w| w.end))
    } else {
        (read.text.text.len(), part.text.chars().count())
    };
    let start = (start + part_len).saturating_sub(own_len);
    let (nth, at_ms) = placed(passage, part, &said, start);
    let text: Vec<char> = part.text.chars().collect();
    let document = &texts.documents[document];
    let at = texts.documents.iter().position(|d| d.id == document.id)?;
    Some(QuotedPassage {
        document_id: document.id,
        title: document.title.clone(),
        date: texts.date_text(at).map(str::to_string),
        job_id: passage.key.job_id,
        setup_id: passage.key.setup_id,
        source_id: passage.key.source_id,
        index: passage.key.index,
        piece: passage.piece.clone(),
        at_ms,
        words: said,
        nth,
        reviewed: passage.reviewed,
        verdict,
        differing,
        stretches: all,
        quoted_there: draft::within_marks(&text, start),
        page: None,
    })
}

/// Whether what the draft cites names a document: its author's name, or most of the long words
/// of its title.
fn named(texts: &Texts, document: usize, cited: &str) -> bool {
    let long = |text: &str| -> HashSet<Vec<char>> {
        plain(&Lettered::new(text))
            .into_iter()
            .filter(|w| w.len() >= 4)
            .collect()
    };
    let cited = long(cited);
    if cited.is_empty() {
        return false;
    }
    let document = &texts.documents[document];
    let creator = document.source_description.get(&DescriptionField::Creator);
    if creator.is_some_and(|c| !long(c).is_disjoint(&cited)) {
        return true;
    }
    let title = long(&document.title);
    !title.is_empty() && title.intersection(&cited).count() * 2 > title.len()
}

/// Compares the pages cited with those found. A file's pages are numbered from 1, a journal's
/// often are not: a document's quotations off by the same count agree with each other.
fn check_pages(checked: &mut [CheckedQuotation]) {
    let page = |q: &CheckedQuotation| -> Option<(DocumentId, i64, i64, i64)> {
        let found = q.found.as_ref()?;
        let PieceRef::Page { number, .. } = found.piece else {
            return None;
        };
        let (a, b) = pages(q.cited.as_deref()?)?;
        Some((found.document_id, i64::from(number), a.into(), b.into()))
    };
    // How many of each document's quotations are off by each count.
    let mut off: HashMap<DocumentId, HashMap<i64, u32>> = HashMap::new();
    for (document, number, a, _) in checked.iter().filter_map(page) {
        *off.entry(document)
            .or_default()
            .entry(a - number)
            .or_default() += 1;
    }
    for q in checked {
        let Some((document, number, a, b)) = page(q) else {
            continue;
        };
        let off = &off[&document];
        let all: u32 = off.values().sum();
        let usual = off
            .iter()
            .find(|(_, n)| **n >= 2 && **n * 2 > all)
            .map(|(by, _)| *by);
        let check = match usual {
            _ if (a..=b).contains(&number) => PageCheck::Agrees,
            Some(by) if (a..=b).contains(&(number + by)) => PageCheck::Shifted,
            Some(_) => PageCheck::Differs,
            None => PageCheck::Unsure,
        };
        if let Some(found) = &mut q.found {
            found.page = Some(check);
        }
    }
}

impl QuotationReport {
    /// The report as a table, a row for each quotation.
    pub fn table(&self) -> Table {
        let headings = [
            "number",
            "where",
            "quotation",
            "cited",
            "verdict",
            "document",
            "date",
            "place",
            "source_text",
            "words_differing",
            "page",
            "quoted_there",
            "reviewed",
            "also_in",
        ];
        let rows = self
            .quotations
            .iter()
            .map(|q| {
                let place = match &q.note {
                    Some(n) if n.endnote => format!("endnote {}", n.number),
                    Some(n) => format!("footnote {}", n.number),
                    None => format!("paragraph {}", q.paragraph),
                };
                let mut row = vec![
                    q.number.to_string(),
                    place,
                    q.text.clone(),
                    q.cited.clone().unwrap_or_default(),
                    match q.verdict {
                        Verdict::Exact => "exact",
                        Verdict::Close => "close",
                        Verdict::Differs => "differs",
                        Verdict::NotFound => "not found",
                    }
                    .to_string(),
                ];
                let Some(f) = &q.found else {
                    row.resize(headings.len(), String::new());
                    return row;
                };
                let yes = |b: bool| if b { "yes" } else { "no" }.to_string();
                let source: Vec<&str> = f
                    .stretches
                    .iter()
                    .map(|s| s.source.as_str())
                    .filter(|s| !s.is_empty())
                    .collect();
                row.extend([
                    f.title.clone(),
                    f.date.clone().unwrap_or_default(),
                    f.place(),
                    source.join(" "),
                    f.differing.to_string(),
                    match f.page {
                        Some(PageCheck::Agrees) => "agrees",
                        Some(PageCheck::Shifted) => "agrees, numbered otherwise",
                        Some(PageCheck::Differs) => "differs",
                        Some(PageCheck::Unsure) => "to check",
                        None => "",
                    }
                    .to_string(),
                    yes(f.quoted_there),
                    yes(f.reviewed),
                    q.others
                        .iter()
                        .map(|o| o.title.as_str())
                        .collect::<Vec<_>>()
                        .join("; "),
                ]);
                row
            })
            .collect();
        Table {
            headings: headings.map(String::from).to_vec(),
            rows,
            cells: CsvCells::Guarded,
        }
    }
}

impl QuotedPassage {
    /// Its page, or its time in a recording.
    pub fn place(&self) -> String {
        match (self.at_ms, self.piece.label()) {
            (Some(at), _) => clock(at),
            (None, label) if label.is_empty() => (self.index + 1).to_string(),
            (None, label) => label,
        }
    }
}
