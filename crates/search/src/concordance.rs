//! A concordance (#479): every place a word stands in the documents' text, one line each with
//! the words before and after, and how often it occurs by document and over time.
//!
//! The search's index only says which passages may hold it; the words themselves are then
//! compared one by one ([`crate::words`]), so an accent counts and `union` is not found inside
//! `réunion`. Every occurrence is counted. Of a very common word, the lines shown are taken one
//! page from each document in turn, so that a few long documents do not fill the list.

use std::cmp::{Ordering, Reverse};
use std::collections::{BTreeMap, BinaryHeap, HashMap};

use kalamu_core::dated::{ReadDate, TimeStep};
use kalamu_core::{
    CsvCells, DocumentId, JobId, Passage, PassagePart, PieceRef, ProjectId, SetupId, SourceId,
    Table,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::fold::{fold, folded, index_term, long_enough, spots};
use crate::terms::{clusters, written};
use crate::texts::{TextCoverage, TextScope, Texts};
use crate::words::{Pattern, Spelling, Word, key, words};
use crate::{MatchMode, Search, SearchError};

/// The most lines the interface is given; every occurrence is counted.
pub const MAX_LINES: usize = 1000;
/// How many words on each side are looked at for the words that keep the term company.
const COMPANY: usize = 5;
/// The fewest times a word stands near the term to be listed.
const MIN_COMPANY: u32 = 3;
const MAX_COMPANY: usize = 50;

/// How the lines are put in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum LineOrder {
    /// By document, then as they are read.
    #[default]
    Document,
    /// By the word before, then the one before it.
    Before,
    /// By the words after.
    After,
    /// By the words found, for a star that finds several.
    Found,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ConcordanceRequest {
    /// A word, or words that stand together; `*` for any letters; `OR` or `OU` in capitals
    /// between alternatives.
    pub query: String,
    /// Each word, or words between quotes, within this many words of the others.
    pub near: Option<u32>,
    /// Accents set aside.
    pub any_accent: bool,
    /// Capitals told apart.
    pub case: bool,
    /// The spellings of early print taken as one, and words broken across lines joined.
    pub old_spelling: bool,
    /// How many words are shown on each side.
    pub context: u32,
    pub order: LineOrder,
    pub scope: TextScope,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Concordance {
    pub lines: Vec<ConcordanceLine>,
    /// Every occurrence, listed or not.
    pub total: u32,
    /// The words of every text read.
    #[ts(type = "number")]
    pub words: u64,
    /// The documents it stands in, the one where it is most frequent for its length first.
    pub documents: Vec<TermDocument>,
    pub by_year: TermChart,
    pub by_decade: TermChart,
    /// The words that stand near it more often than elsewhere on the same pages, the
    /// strongest first.
    pub company: Vec<Companion>,
    pub coverage: TextCoverage,
}

/// One occurrence.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ConcordanceLine {
    pub document_id: DocumentId,
    pub title: String,
    /// The document's date as described.
    pub date: Option<String>,
    pub job_id: JobId,
    pub setup_id: SetupId,
    pub source_id: SourceId,
    pub index: u32,
    pub piece: PieceRef,
    pub before: String,
    pub words: String,
    pub after: String,
    /// Which match of `words` it is in its piece, as the review's search counts them.
    pub nth: u32,
    /// In a recording, when its line begins, in milliseconds.
    #[ts(type = "number | null")]
    pub at_ms: Option<u64>,
    pub reviewed: bool,
}

/// How often the term stands in one document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TermDocument {
    pub document_id: DocumentId,
    pub title: String,
    pub date: Option<String>,
    pub count: u32,
    #[ts(type = "number")]
    pub words: u64,
    /// Occurrences per 10,000 words.
    pub rate: f64,
}

/// How often the term occurs over time, by the documents' dates.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TermChart {
    /// The years or decades with a text read, in order.
    pub bars: Vec<TermBar>,
    /// The documents with no date, one that could not be read, or one that runs over several
    /// bars.
    pub outside: TermCount,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TermBar {
    /// Its first year.
    pub start: i32,
    pub count: TermCount,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TermCount {
    pub documents: u32,
    pub count: u32,
    #[ts(type = "number")]
    pub words: u64,
    pub rate: f64,
}

impl TermCount {
    fn add(&mut self, count: u32, words: u64) {
        self.documents += 1;
        self.count += count;
        self.words += words;
        self.rate = rate(self.count, self.words);
    }
}

/// A word that keeps the term company.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Companion {
    pub word: String,
    /// How many times it stands within five words of the term.
    pub near: u32,
    /// How many times more frequent it is there than elsewhere on the same pages; none when it
    /// stands nowhere else on them.
    pub times: Option<f64>,
}

fn rate(count: u32, words: u64) -> f64 {
    if words == 0 {
        0.0
    } else {
        f64::from(count) * 10_000.0 / words as f64
    }
}

/// What is looked for: groups that must all stand near each other (one, for words that stand
/// together), each of alternatives, each of words that follow one another.
struct Looked {
    groups: Vec<Vec<Vec<Pattern>>>,
    near: u32,
    spelling: Spelling,
}

impl Looked {
    fn read(request: &ConcordanceRequest) -> Result<Self, SearchError> {
        let spelling = Spelling {
            any_accent: request.any_accent,
            case: request.case,
            old: request.old_spelling,
        };
        let mode = match request.near {
            Some(_) => MatchMode::Near,
            None => MatchMode::Phrase,
        };
        let groups: Vec<Vec<Vec<Pattern>>> = written(&request.query, mode, true)
            .into_iter()
            .map(|alternatives| {
                alternatives
                    .iter()
                    .map(|a| Pattern::read(a, spelling))
                    // Stars alone would find every word.
                    .filter(|words| words.iter().any(Pattern::says))
                    .collect::<Vec<_>>()
            })
            .filter(|alternatives| !alternatives.is_empty())
            .collect();
        if groups.is_empty() {
            return Err(SearchError::NoWord);
        }
        Ok(Self {
            groups,
            near: request.near.unwrap_or_default(),
            spelling,
        })
    }

    /// The terms the index is asked for: passages without them hold no match. Empty when it
    /// cannot help (words too short, or the spellings of early print), and every text is read.
    fn index_terms(&self) -> Vec<Vec<String>> {
        if self.spelling.old {
            return Vec::new();
        }
        let mut out = Vec::new();
        for alternatives in &self.groups {
            let mut each: Vec<Vec<String>> = alternatives.iter().map(|a| runs(a)).collect();
            match each.as_mut_slice() {
                // One alternative: all its words are required.
                [only] => out.extend(only.drain(..).map(|run| vec![run])),
                // Several: the longest word of each, if each has one.
                several => {
                    let longest: Option<Vec<String>> = several
                        .iter()
                        .map(|runs| runs.iter().max_by_key(|r| r.chars().count()).cloned())
                        .collect();
                    out.extend(longest);
                }
            }
        }
        out
    }
}

/// What the index can look for of words that follow one another.
fn runs(words: &[Pattern]) -> Vec<String> {
    let mut out = Vec::new();
    for pattern in words {
        for run in &pattern.typed {
            let needle: Vec<char> = folded(run).chars().collect();
            // Beside a star, two letters are not a word on its own.
            if long_enough(&needle) && (needle.len() > 2 || !pattern.has_star()) {
                out.push(index_term(&needle));
            }
        }
    }
    out
}

/// A text with its words as they are compared, one after another in one list.
struct Read {
    text: Vec<char>,
    words: Vec<Word>,
    keys: Vec<char>,
    ends: Vec<usize>,
}

impl Read {
    fn new(text: &str, spelling: Spelling) -> Self {
        let text: Vec<char> = text.chars().collect();
        let words = words(&text, spelling.old);
        let mut keys = Vec::with_capacity(text.len());
        let mut ends = Vec::with_capacity(words.len());
        let mut one = Vec::new();
        for w in &words {
            key(&text[w.start..w.end], spelling, &mut one);
            keys.extend_from_slice(&one);
            ends.push(keys.len());
        }
        Self {
            text,
            words,
            keys,
            ends,
        }
    }

    fn key(&self, word: usize) -> &[char] {
        let from = word.checked_sub(1).map_or(0, |w| self.ends[w]);
        &self.keys[from..self.ends[word]]
    }

    /// Where one of `alternatives` stands, as its first word and its last, none overlapping
    /// and the longest at each place.
    fn places(&self, alternatives: &[Vec<Pattern>]) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        let mut at = 0;
        while at < self.words.len() {
            let longest = alternatives
                .iter()
                .filter(|a| at + a.len() <= self.words.len())
                .filter(|a| a.iter().enumerate().all(|(i, p)| p.takes(self.key(at + i))))
                .map(Vec::len)
                .max();
            match longest {
                Some(n) => {
                    out.push((at, at + n - 1));
                    at += n;
                }
                None => at += 1,
            }
        }
        out
    }

    /// Every occurrence, as its first word and its last.
    fn occurrences(&self, looked: &Looked) -> Vec<(usize, usize)> {
        if let [alternatives] = looked.groups.as_slice() {
            return self.places(alternatives);
        }
        let mut places: Vec<(usize, u32, u32)> = Vec::new();
        for (g, alternatives) in looked.groups.iter().enumerate() {
            let found = self.places(alternatives);
            if found.is_empty() {
                return Vec::new();
            }
            places.extend(found.iter().map(|(a, b)| (g, *a as u32, *b as u32)));
        }
        places.sort_by_key(|(g, first, _)| (*first, *g));
        clusters(&places, looked.groups.len(), looked.near)
            .into_iter()
            .filter_map(|chosen| {
                let first = chosen.iter().map(|i| places[*i].1).min()?;
                let last = chosen.iter().map(|i| places[*i].2).max()?;
                Some((first as usize, last as usize))
            })
            .collect()
    }

    /// The text from one word to another, on one line.
    fn between(&self, from: usize, to: usize) -> String {
        self.text[from..to]
            .iter()
            .collect::<String>()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// A line kept while the texts are read: those of the lowest turn are kept, each document's
/// pages taking a turn.
struct Kept {
    turn: (u32, usize, u32),
    line: ConcordanceLine,
}

impl PartialEq for Kept {
    fn eq(&self, other: &Self) -> bool {
        self.turn == other.turn
    }
}
impl Eq for Kept {}
impl PartialOrd for Kept {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Kept {
    fn cmp(&self, other: &Self) -> Ordering {
        self.turn.cmp(&other.turn)
    }
}

/// How often each word stands near the term, and in all, on the pages that hold it.
#[derive(Default)]
struct Company {
    seen: HashMap<Vec<char>, (u32, u32)>,
    near: u64,
    all: u64,
}

impl Company {
    fn read(&mut self, read: &Read, occurrences: &[(usize, usize)]) {
        let mut one = Vec::new();
        let mut next = 0;
        for w in 0..read.words.len() {
            while occurrences
                .get(next)
                .is_some_and(|(_, last)| last + COMPANY < w)
            {
                next += 1;
            }
            // The term's own words keep no one company.
            let around = occurrences[next..]
                .iter()
                .take_while(|(first, _)| *first <= w + COMPANY);
            let mut near = false;
            let mut own = false;
            for (first, last) in around {
                own |= (*first..=*last).contains(&w);
                near = true;
            }
            if own {
                continue;
            }
            self.all += 1;
            self.near += u64::from(near);
            let word = &read.words[w];
            key(
                &read.text[word.start..word.end],
                Spelling::default(),
                &mut one,
            );
            match self.seen.get_mut(one.as_slice()) {
                Some(counts) => {
                    counts.0 += u32::from(near);
                    counts.1 += 1;
                }
                None => {
                    self.seen.insert(one.clone(), (u32::from(near), 1));
                }
            }
        }
    }

    /// The words more frequent near the term than elsewhere, by how surprising that is
    /// (Dunning's log-likelihood), so that a word frequent everywhere does not come first.
    fn strongest(self) -> Vec<Companion> {
        let (near, far) = (self.near as f64, (self.all - self.near) as f64);
        let mut out: Vec<(f64, Companion)> = self
            .seen
            .into_iter()
            .filter(|(word, (n, _))| {
                *n >= MIN_COMPANY && word.len() > 1 && !word.iter().all(char::is_ascii_digit)
            })
            .filter_map(|(word, (n, all))| {
                let (a, b) = (f64::from(n), f64::from(all - n));
                let share = (a + b) / (near + far);
                let (ea, eb) = (near * share, far * share);
                if a <= ea {
                    return None;
                }
                let part = |o: f64, e: f64| if o > 0.0 { o * (o / e).ln() } else { 0.0 };
                Some((
                    2.0 * (part(a, ea) + part(b, eb)),
                    Companion {
                        word: word.into_iter().collect(),
                        near: n,
                        times: (b > 0.0).then(|| (a / near) / (b / far)),
                    },
                ))
            })
            .collect();
        out.sort_by(|(a, x), (b, y)| b.total_cmp(a).then_with(|| x.word.cmp(&y.word)));
        out.truncate(MAX_COMPANY);
        out.into_iter().map(|(_, c)| c).collect()
    }
}

/// Which match of the words it is in the piece as the review's search counts them, and when the
/// line it stands in begins.
pub(crate) fn placed(
    passage: &Passage,
    part: &PassagePart,
    words: &str,
    start: usize,
) -> (u32, Option<u64>) {
    let needle: Vec<char> = folded(words).chars().collect();
    let found = spots(&fold(&part.text), &needle);
    let nth = found.iter().filter(|s| s.span.0 < start).count();
    let PieceRef::Segment { start_ms, .. } = passage.piece else {
        return (nth as u32, None);
    };
    // As the search places a match: when the lines hold as many as the text, one for one.
    let lines: Vec<u64> = part
        .lines
        .iter()
        .flat_map(|(at, line)| spots(&fold(line), &needle).into_iter().map(move |_| *at))
        .collect();
    let at = (lines.len() == found.len())
        .then(|| lines.get(nth))
        .flatten();
    (nth as u32, at.map(|at| start_ms + at))
}

fn in_order(lines: &mut [ConcordanceLine], order: LineOrder) {
    match order {
        // By document, as they are kept.
        LineOrder::Document => {}
        LineOrder::Before => lines.sort_by_cached_key(|l| {
            let before = folded(&l.before);
            let mut words: Vec<String> = before.split(' ').map(str::to_string).collect();
            words.reverse();
            (words, folded(&l.after))
        }),
        LineOrder::After => lines.sort_by_cached_key(|l| {
            let after = folded(&l.after);
            let from = after.trim_start_matches(|c: char| !c.is_alphanumeric());
            (from.to_string(), folded(&l.words))
        }),
        LineOrder::Found => {
            lines.sort_by_cached_key(|l| (folded(&l.words), folded(&l.after)));
        }
    }
}

/// The chart of what each document counts, for one width of bar.
fn chart(texts: &Texts, counted: &[(u32, u64)], step: TimeStep) -> TermChart {
    let mut bars: BTreeMap<i32, TermCount> = BTreeMap::new();
    let mut outside = TermCount::default();
    for (document, (count, words)) in counted.iter().enumerate() {
        if *words == 0 {
            continue;
        }
        let bar = match texts.date(document) {
            ReadDate::Read(date) => date.bar(step),
            ReadDate::Undated | ReadDate::Unread => None,
        };
        match bar {
            Some(start) => bars.entry(start).or_default(),
            None => &mut outside,
        }
        .add(*count, *words);
    }
    TermChart {
        bars: bars
            .into_iter()
            .map(|(start, count)| TermBar { start, count })
            .collect(),
        outside,
    }
}

impl Search {
    /// Every occurrence of `request.query` in the documents' text, counted, and at most `limit`
    /// of them listed ([`MAX_LINES`] for the interface; none for a file). `stop` and `progress`
    /// as for [`Search::search`].
    pub fn concordance(
        &self,
        project: ProjectId,
        request: &ConcordanceRequest,
        limit: Option<usize>,
        stop: &dyn Fn() -> bool,
        progress: &dyn Fn(u32, u32),
    ) -> Result<Concordance, SearchError> {
        let looked = Looked::read(request)?;
        let texts = self.texts(project, &request.scope, stop, progress)?;

        // Each document's occurrences and words.
        let mut counted = vec![(0u32, 0u64); texts.documents.len()];
        for w in self.index.words(&texts.jobs)? {
            let key = (w.key.job_id, w.key.setup_id, w.key.source_id);
            for d in texts.documents_of(key, w.reviewed) {
                counted[*d].1 += u64::from(w.words);
            }
        }

        let limit = limit.unwrap_or(usize::MAX);
        let context = request.context as usize;
        let mut kept: BinaryHeap<Kept> = BinaryHeap::new();
        let mut turns = vec![0u32; texts.documents.len()];
        let mut company = Company::default();
        let mut stopped = false;
        self.index
            .visit(&looked.index_terms(), &texts.jobs, &mut |passage| {
                if stop() {
                    stopped = true;
                    return false;
                }
                let documents = texts.documents_of_passage(&passage);
                if documents.is_empty() {
                    return true;
                }
                let mut nth_line = 0;
                for part in &passage.parts {
                    let read = Read::new(&part.text, looked.spelling);
                    let occurrences = read.occurrences(&looked);
                    if occurrences.is_empty() {
                        continue;
                    }
                    company.read(&read, &occurrences);
                    for (first, last) in &occurrences {
                        let (start, end) = (read.words[*first].start, read.words[*last].end);
                        for d in documents {
                            counted[*d].0 += 1;
                            let turn = (turns[*d], *d, nth_line);
                            if kept.len() >= limit
                                && kept.peek().is_none_or(|worst| turn >= worst.turn)
                            {
                                continue;
                            }
                            let words = read.between(start, end);
                            let (nth, at_ms) = placed(&passage, part, &words, start);
                            let from = first
                                .checked_sub(context)
                                .map_or(0, |w| read.words[w].start);
                            let to = read
                                .words
                                .get(last + context)
                                .map_or(read.text.len(), |w| w.end);
                            let document = &texts.documents[*d];
                            kept.push(Kept {
                                turn,
                                line: ConcordanceLine {
                                    document_id: document.id,
                                    title: document.title.clone(),
                                    date: texts.date_text(*d).map(str::to_string),
                                    job_id: passage.key.job_id,
                                    setup_id: passage.key.setup_id,
                                    source_id: passage.key.source_id,
                                    index: passage.key.index,
                                    piece: passage.piece.clone(),
                                    before: read.between(from.min(start), start),
                                    after: read.between(end, to.max(end)),
                                    words,
                                    nth,
                                    at_ms,
                                    reviewed: passage.reviewed,
                                },
                            });
                            if kept.len() > limit {
                                kept.pop();
                            }
                        }
                        nth_line += 1;
                    }
                }
                if nth_line > 0 {
                    for d in documents {
                        turns[*d] += 1;
                    }
                }
                true
            })?;
        if stopped {
            return Err(SearchError::Stopped);
        }

        let mut kept = kept.into_vec();
        kept.sort_by_key(|k| (k.turn.1, k.line.index, k.turn.2));
        let mut lines: Vec<ConcordanceLine> = kept.into_iter().map(|k| k.line).collect();
        in_order(&mut lines, request.order);
        let mut documents: Vec<TermDocument> = counted
            .iter()
            .enumerate()
            .filter(|(_, (count, _))| *count > 0)
            .map(|(d, (count, words))| TermDocument {
                document_id: texts.documents[d].id,
                title: texts.documents[d].title.clone(),
                date: texts.date_text(d).map(str::to_string),
                count: *count,
                words: *words,
                rate: rate(*count, *words),
            })
            .collect();
        // Those as frequent stay in title order.
        documents.sort_by(|a, b| {
            b.rate
                .total_cmp(&a.rate)
                .then(Reverse(a.count).cmp(&Reverse(b.count)))
        });
        Ok(Concordance {
            lines,
            total: counted.iter().map(|(count, _)| count).sum(),
            words: counted.iter().map(|(_, words)| words).sum(),
            documents,
            by_year: chart(&texts, &counted, TimeStep::Year),
            by_decade: chart(&texts, &counted, TimeStep::Decade),
            company: company.strongest(),
            coverage: texts.coverage,
        })
    }
}

/// `1:02:03`, or `2:03` within the first hour.
pub(crate) fn clock(ms: u64) -> String {
    let s = ms / 1000;
    let (h, m, s) = (s / 3600, s / 60 % 60, s % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

fn number(value: f64) -> String {
    format!("{value:.2}")
}

impl Concordance {
    /// The lines as a table, the words found in a column of their own.
    pub fn lines_table(&self) -> Table {
        Table {
            headings: [
                "document", "date", "place", "before", "words", "after", "reviewed",
            ]
            .map(String::from)
            .to_vec(),
            rows: self
                .lines
                .iter()
                .map(|l| {
                    let place = match (l.at_ms, l.piece.label()) {
                        (Some(at), _) => clock(at),
                        (None, label) if label.is_empty() => (l.index + 1).to_string(),
                        (None, label) => label,
                    };
                    vec![
                        l.title.clone(),
                        l.date.clone().unwrap_or_default(),
                        place,
                        l.before.clone(),
                        l.words.clone(),
                        l.after.clone(),
                        if l.reviewed { "yes" } else { "no" }.to_string(),
                    ]
                })
                .collect(),
            cells: CsvCells::Guarded,
        }
    }

    /// How often the term occurs in each document it stands in.
    pub fn documents_table(&self) -> Table {
        Table {
            headings: ["document", "date", "count", "words", "per_10000_words"]
                .map(String::from)
                .to_vec(),
            rows: self
                .documents
                .iter()
                .map(|d| {
                    vec![
                        d.title.clone(),
                        d.date.clone().unwrap_or_default(),
                        d.count.to_string(),
                        d.words.to_string(),
                        number(d.rate),
                    ]
                })
                .collect(),
            cells: CsvCells::Guarded,
        }
    }
}
