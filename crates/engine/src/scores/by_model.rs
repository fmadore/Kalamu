//! Which model reads a project's documents with the fewest errors (#588): their extractions,
//! transcriptions and corrections gathered by what was asked (a model, its prompt and the options
//! that shape its answer), each measured against every page the researcher checked, in whichever
//! job they checked it. The rates are those of the jobs' own pages, by the same code
//! ([`super::against`]); nothing is asked of a model.
//!
//! A rate says as much of the pages as of the model: one read clean typescripts, another stained
//! letters. Two models are therefore told apart on the pages both read, and only there. A
//! translation has no one right text, and is left out.

mod table;

use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap};

use kalamu_core::fingerprint::sha256_hex;
use kalamu_core::{
    DocumentId, DocumentLink, FrozenReference, Job, JobId, KEEP_LAYOUT_PRESET, LineBreaks, Priced,
    ProviderId, Setup, SetupId, SourceId, StoreError, TRANSLATED_SPEECH_PRESETS, Task, Timestamp,
    VISUAL_NOTES_PRESET,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::against::{Against, Compared};
use super::{Scored, as_scored, scored_text};
use crate::compare::Tally;
use crate::cuts::{reading_order, share};
use crate::{Engine, EngineError};

/// How many pages two models must both have read for one of them to be said to read best: on
/// fewer, one difficult page decides.
pub const ENOUGH_PAGES: u32 = 10;

/// The tasks whose answer has one right text, each a table of its own.
const TASKS: [Task; 3] = [
    Task::TextExtraction,
    Task::AudioTranscription,
    Task::TextCorrection,
];

/// What a model was asked with beside its prompt, where it shapes the answer. Two readings that
/// differ in one of these are two rows.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AskedWith {
    /// How much it thinks before it answers, in its provider's words.
    pub reasoning: Option<String>,
    pub temperature: Option<f32>,
    pub line_breaks: Option<LineBreaks>,
    /// Several pages in one call.
    pub several_pages: bool,
    /// The page's image beside the text to correct.
    pub with_page: bool,
    /// A list of names and words to spell as the researcher does, whatever it held.
    pub names_given: bool,
    /// Who speaks.
    pub speakers: bool,
    /// When each turn begins.
    pub timestamps: bool,
}

impl AskedWith {
    fn of(job: &Job, setup: &Setup) -> Self {
        let options = &setup.options;
        Self {
            reasoning: options.reasoning.clone(),
            temperature: options.temperature,
            line_breaks: job.settings.line_breaks,
            several_pages: job
                .settings
                .pages_per_call
                .is_some_and(|pages| pages != kalamu_core::PagesPerCall::One),
            with_page: options.with_page,
            names_given: options.vocabulary.is_some(),
            speakers: options.diarize,
            timestamps: options.timestamps,
        }
    }
}

/// One model with its prompt and options, over every document of a project it read.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ModelScore {
    /// What it was asked, as one short word: the same from one reading of the table to the next.
    pub id: String,
    pub provider: ProviderId,
    pub model: String,
    /// `None` for a model that takes no prompt.
    pub preset_id: Option<String>,
    pub prompt: String,
    /// The day this wording of the prompt was first used, when the table holds another wording
    /// of the same prompt.
    pub prompt_since: Option<Timestamp>,
    pub asked_with: AskedWith,
    /// The pages, or parts of a recording, that it read and the researcher checked: what its
    /// rates are taken over, each once.
    pub checked: u32,
    /// Character error rate over them; `None` when none is checked.
    pub cer: Option<f64>,
    /// Word error rate, likewise.
    pub wer: Option<f64>,
    /// Parts of a recording checked in another cut than its own, which cannot be compared.
    pub unscored: u32,
    /// What a page was billed on average, or an hour of a recording; `None` when nothing was.
    pub cost_usd: Option<f64>,
    /// The last job it read one of the documents in.
    pub last_job: JobId,
    pub last_job_name: String,
    pub last_used: Timestamp,
    /// It was compared with another on enough of the same pages, and none it was compared with
    /// so made fewer errors.
    pub reads_best: bool,
}

/// How one of two models read the pages both did.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OnSamePages {
    pub id: String,
    pub cer: f64,
    pub wer: f64,
}

/// Two models over the pages both read and the researcher checked.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SamePages {
    pub pages: u32,
    /// The one that made fewer errors on them.
    pub fewer: OnSamePages,
    pub more: OnSamePages,
    /// Neither did: both read them equally well.
    pub even: bool,
}

/// The models used for one task.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TaskScores {
    pub task: Task,
    /// Those with the most pages checked first, then the last used.
    pub models: Vec<ModelScore>,
    /// Every two that read some of the same checked pages: those with the most of them first, and
    /// on as many, those with the fewest errors.
    pub same_pages: Vec<SamePages>,
}

/// The models that read a project's documents, task by task.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ModelScores {
    pub tasks: Vec<TaskScores>,
    /// [`ENOUGH_PAGES`], for the screens.
    pub enough_pages: u32,
}

/// What the text asked for is like. A correction of running text is no right text for a reading
/// that keeps the page's lines, nor a transcript for one that also says what the picture shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Wanted {
    Running,
    Lines,
    VisualNotes,
}

impl Wanted {
    fn of(job: &Job) -> Self {
        let follows = |preset: &str| {
            let mut prompts = job.setups.iter().map(|s| s.prompt.preset_id.as_deref());
            prompts.any(|id| id == Some(preset))
        };
        if job.settings.line_breaks == Some(LineBreaks::AsOnPage) || follows(KEEP_LAYOUT_PRESET) {
            Self::Lines
        } else if follows(VISUAL_NOTES_PRESET) {
            Self::VisualNotes
        } else {
            Self::Running
        }
    }
}

/// Whether a transcription was asked for in another language than the one spoken.
fn translates(setup: &Setup) -> bool {
    let preset = setup.prompt.preset_id.as_deref();
    setup.options.translate
        || TRANSLATED_SPEECH_PRESETS
            .iter()
            .any(|id| preset == Some(*id))
}

/// A row in the making.
struct Row {
    task: Task,
    score: ModelScore,
    /// The prompt's wording, which its name does not tell.
    wording: String,
    first_used: Timestamp,
    priced: Priced,
    tally: Tally,
}

/// What one job made of one document under one set-up.
struct Reading {
    row: usize,
    job: usize,
    source: SourceId,
    setup: SetupId,
}

/// The readings one right text serves: those of the same content, asked for the same kind of
/// text.
#[derive(Default)]
struct Shared {
    readings: Vec<Reading>,
    checked: bool,
}

/// A job read once, without its list of files, and the reference it was given if it is a
/// comparison made from finished work.
struct ReadJob {
    job: Job,
    references: Vec<FrozenReference>,
}

/// The table in the making.
#[derive(Default)]
struct Table {
    rows: Vec<Row>,
    by_id: HashMap<String, usize>,
    /// The edits of two rows on the pages both read.
    pairs: BTreeMap<(usize, usize), (Tally, Tally)>,
}

impl Table {
    /// The row a set-up of a job belongs to.
    fn row(&mut self, job: &Job, setup: &Setup) -> usize {
        let asked_with = AskedWith::of(job, setup);
        let prompt = &setup.prompt;
        // What was sent beside it, the languages for one, says nothing of the prompt.
        let wording = sha256_hex(format!("{}\0{}", prompt.template, prompt.user_prompt).as_bytes());
        let asked = serde_json::json!([
            job.task,
            setup.provider,
            setup.model,
            prompt.preset_id,
            wording,
            asked_with,
        ]);
        let mut id = sha256_hex(asked.to_string().as_bytes());
        id.truncate(12);
        if let Some(row) = self.by_id.get(&id) {
            return *row;
        }
        self.by_id.insert(id.clone(), self.rows.len());
        self.rows.push(Row {
            task: job.task,
            score: ModelScore {
                id,
                provider: setup.provider.clone(),
                model: setup.model.clone(),
                preset_id: prompt.preset_id.clone(),
                prompt: prompt.preset_name.clone(),
                prompt_since: None,
                asked_with,
                checked: 0,
                cer: None,
                wer: None,
                unscored: 0,
                cost_usd: None,
                last_job: job.id,
                last_job_name: job.name.clone(),
                last_used: job.created_at,
                reads_best: false,
            },
            wording,
            first_used: job.created_at,
            priced: Priced::default(),
            tally: Tally::default(),
        });
        self.rows.len() - 1
    }

    /// Counts a job's reading of a document under a row, checked or not.
    fn used(&mut self, row: usize, job: &Job, priced: Option<&Priced>) {
        let row = &mut self.rows[row];
        if job.created_at > row.score.last_used {
            row.score.last_used = job.created_at;
            row.score.last_job = job.id;
            row.score.last_job_name = job.name.clone();
        }
        row.first_used = row.first_used.min(job.created_at);
        if let Some(priced) = priced {
            row.priced.merge(priced);
        }
    }

    fn finished(self) -> ModelScores {
        let Self { rows, pairs, .. } = self;
        let mut order: Vec<usize> = (0..rows.len()).collect();
        order.sort_by_key(|at| rows[*at].place());
        let mut tasks = Vec::new();
        for task in TASKS {
            let of_task = order.iter().copied().filter(|at| rows[*at].task == task);
            let of_task: Vec<usize> = of_task.collect();
            let same_pages = same_pages(&rows, &of_task, &pairs);
            let models = of_task
                .iter()
                .map(|at| rows[*at].scored(&rows, &same_pages));
            let models: Vec<ModelScore> = models.collect();
            if !models.is_empty() {
                tasks.push(TaskScores {
                    task,
                    models,
                    same_pages,
                });
            }
        }
        ModelScores {
            tasks,
            enough_pages: ENOUGH_PAGES,
        }
    }
}

impl Row {
    /// Where it stands in its table: those with the most pages checked first, then the last used.
    fn place(&self) -> (Reverse<u32>, Reverse<Timestamp>, String) {
        let score = &self.score;
        (
            Reverse(self.tally.pages),
            Reverse(score.last_used),
            score.id.clone(),
        )
    }

    fn scored(&self, rows: &[Row], same_pages: &[SamePages]) -> ModelScore {
        let scored = self.tally.pages > 0;
        let another_wording = rows.iter().any(|other| {
            other.task == self.task
                && other.score.preset_id == self.score.preset_id
                && other.score.prompt == self.score.prompt
                && other.wording != self.wording
        });
        let id = &self.score.id;
        let compared = same_pages
            .iter()
            .filter(|p| p.pages >= ENOUGH_PAGES && (p.fewer.id == *id || p.more.id == *id));
        let read_worse = |p: &SamePages| !p.even && p.more.id == *id;
        let (worse, not_worse): (Vec<&SamePages>, Vec<_>) = compared.partition(|p| read_worse(p));
        ModelScore {
            prompt_since: another_wording.then_some(self.first_used),
            checked: self.tally.pages,
            cer: scored.then(|| self.tally.cer()),
            wer: scored.then(|| self.tally.wer()),
            unscored: self.tally.unscored,
            cost_usd: self.cost(),
            reads_best: worse.is_empty() && !not_worse.is_empty(),
            ..self.score.clone()
        }
    }

    /// What a page was billed, or an hour of a recording.
    fn cost(&self) -> Option<f64> {
        let read = match self.task {
            Task::AudioTranscription => self.priced.ms as f64 / 3_600_000.0,
            _ => f64::from(self.priced.pieces),
        };
        (read > 0.0).then_some(self.priced.cost_usd / read)
    }
}

/// Each two of the rows of a table, in its `order`, that read some of the same checked pages.
fn same_pages(
    rows: &[Row],
    order: &[usize],
    pairs: &BTreeMap<(usize, usize), (Tally, Tally)>,
) -> Vec<SamePages> {
    let on = |row: usize, tally: &Tally| OnSamePages {
        id: rows[row].score.id.clone(),
        cer: tally.cer(),
        wer: tally.wer(),
    };
    let errors = |tally: &Tally| (tally.char_edits, tally.word_edits);
    let mut out: Vec<SamePages> = Vec::new();
    for (at, a) in order.iter().enumerate() {
        for b in &order[at + 1..] {
            let kept = pairs.get(&(*a, *b)).map(|(one, other)| (one, other));
            let turned = || pairs.get(&(*b, *a)).map(|(other, one)| (one, other));
            let Some((one, other)) = kept.or_else(turned) else {
                continue;
            };
            let (one, other) = ((*a, one), (*b, other));
            // Over the same right text, fewer edits are a lower rate.
            let (fewer, more) = match errors(one.1) <= errors(other.1) {
                true => (one, other),
                false => (other, one),
            };
            out.push(SamePages {
                pages: one.1.pages,
                even: errors(fewer.1) == errors(more.1),
                fewer: on(fewer.0, fewer.1),
                more: on(more.0, more.1),
            });
        }
    }
    // On as many pages, those with the fewest errors: the best beside the next best.
    out.sort_by(|p, q| {
        let rates = |pair: &SamePages| (pair.fewer.cer, pair.more.cer);
        let ((fewer, more), (fewer_too, more_too)) = (rates(p), rates(q));
        (q.pages.cmp(&p.pages))
            .then(fewer.total_cmp(&fewer_too))
            .then(more.total_cmp(&more_too))
    });
    out
}

/// A row's own reading of a document: each part of it once, as the first of `results` that read
/// it did.
fn own<'a>(pieces: &'a [Scored], results: &[SetupId]) -> Vec<&'a Scored> {
    let mut own: Vec<&Scored> = Vec::new();
    for result in results {
        let before = own.len();
        for piece in pieces.iter().filter(|p| p.setup_id == *result) {
            let read_already = own[..before].iter().any(|o| share(&o.piece, &piece.piece));
            if piece.ai_text.is_some() && !read_already {
                own.push(piece);
            }
        }
    }
    own.sort_by_key(|p| reading_order(&p.piece));
    own
}

/// The edits of two readings of a document on the parts both were scored on, or over all of a
/// recording when one of them cut it otherwise and both were scored on all of it.
fn on_both(a: &Compared, b: &Compared, all_parts: Option<usize>) -> Option<(Tally, Tally)> {
    if a.whole.is_none() && b.whole.is_none() {
        let mut both = (Tally::default(), Tally::default());
        for (part, tally) in &a.parts {
            if let Some(other) = b.parts.get(part) {
                both.0.merge(tally);
                both.1.merge(other);
            }
        }
        return (both.0.pages > 0).then_some(both);
    }
    let whole = |read: &Compared| {
        let every_part = Some(read.parts.len()) == all_parts;
        (read.whole.is_some() || every_part).then(|| read.total())
    };
    Some((whole(a)?, whole(b)?))
}

impl Engine {
    /// The models that read the documents `links` ties to jobs, each against the pages of them
    /// the researcher checked. A page checked in one job serves every reading of the same page of
    /// the same file: its newest correction is its right text, or else the newest text marked
    /// reviewed as it stood.
    pub fn model_scores(&self, links: &[DocumentLink]) -> Result<ModelScores, EngineError> {
        let mut by_job: BTreeMap<JobId, Vec<(DocumentId, SourceId)>> = BTreeMap::new();
        for link in links {
            let read = by_job.entry(link.job_id).or_default();
            read.push((link.document_id, link.source_id));
        }
        let mut table = Table::default();
        let mut jobs: Vec<ReadJob> = Vec::new();
        let mut shared: HashMap<(DocumentId, Task, String, Wanted), Shared> = HashMap::new();
        for (id, read) in by_job {
            let mut job = match self.store.job(id) {
                // No model read an imported transcript.
                Ok(job) if TASKS.contains(&job.task) && !job.is_imported() => job,
                Ok(_) | Err(StoreError::NotFound) => continue,
                Err(e) => return Err(e.into()),
            };
            let content: HashMap<SourceId, String> = std::mem::take(&mut job.sources)
                .into_iter()
                .map(|source| (source.id, source.sha256))
                .collect();
            let counts = self.store.result_counts(id, None)?;
            let prices = self.store.result_prices(id)?;
            let references = self.store.references(id)?;
            for (document, source) in read {
                let Some(sha256) = content.get(&source) else {
                    continue;
                };
                let same = (document, job.task, sha256.clone(), Wanted::of(&job));
                for setup in job.setups.iter().filter(|s| !translates(s)) {
                    let Some(counted) = counts
                        .get(&(setup.id, source))
                        .filter(|counted| counted.finished > 0)
                    else {
                        continue;
                    };
                    let row = table.row(&job, setup);
                    table.used(row, &job, prices.get(&(setup.id, source)));
                    let shared = shared.entry(same.clone()).or_default();
                    shared.checked |= counted.reviewed > 0
                        || counted.corrected > 0
                        || references.iter().any(|r| r.source_id == source);
                    shared.readings.push(Reading {
                        row,
                        job: jobs.len(),
                        source,
                        setup: setup.id,
                    });
                }
            }
            jobs.push(ReadJob { job, references });
        }
        for shared in shared.into_values().filter(|s| s.checked) {
            self.measure(&jobs, shared.readings, &mut table)?;
        }
        Ok(table.finished())
    }

    /// Adds to `table` what the readings of one document come to against its checked pages.
    fn measure(
        &self,
        jobs: &[ReadJob],
        mut readings: Vec<Reading>,
        table: &mut Table,
    ) -> Result<(), EngineError> {
        // The newest job first: what a row read twice is taken from it.
        readings.sort_by_key(|r| (Reverse(jobs[r.job].job.created_at), r.job, r.source));
        let mut pieces: Vec<Scored> = Vec::new();
        // Each result under an id of its own: one file can be twice in a job.
        let mut cuts: Vec<SetupId> = Vec::new();
        let mut by_row: BTreeMap<usize, Vec<SetupId>> = BTreeMap::new();
        for of_job in readings.chunk_by(|a, b| (a.job, a.source) == (b.job, b.source)) {
            let Some(Reading { job, source, .. }) = of_job.first() else {
                continue;
            };
            let ReadJob { job, references } = &jobs[*job];
            let mut results: HashMap<SetupId, SetupId> = HashMap::new();
            for reading in of_job {
                let id = SetupId::new();
                results.insert(reading.setup, id);
                by_row.entry(reading.row).or_default().push(id);
                cuts.push(id);
            }
            let read = as_scored(job.task, self.scored_pieces(job, *source)?);
            pieces.extend(read.into_iter().filter_map(|piece| {
                Some(Scored {
                    setup_id: *results.get(&piece.setup_id)?,
                    ..piece
                })
            }));
            let given: Vec<&FrozenReference> = references
                .iter()
                .filter(|r| r.source_id == *source)
                .collect();
            let frozen = SetupId::new();
            for reference in &given {
                pieces.extend(reference.pieces().map(|(piece, text)| Scored {
                    setup_id: frozen,
                    index: 0,
                    piece: piece.clone(),
                    ai_text: None,
                    corrected_text: Some(scored_text(job.task, text)),
                    reviewed: true,
                    checked_at: Some(reference.snapshot.created_at),
                    cost_usd: None,
                }));
            }
            if !given.is_empty() && given.iter().all(|r| r.whole()) {
                cuts.push(frozen);
            }
        }
        pieces.sort_by_key(|p| (reading_order(&p.piece), Reverse(p.checked_at)));
        let against = Against::new(&cuts, &pieces, None);
        let mut measured: Vec<(usize, Compared)> = Vec::new();
        for (row, results) in by_row {
            let own = own(&pieces, &results);
            let mut compared = against.compared(&own);
            // A page it never read is not one it could not be scored on.
            compared
                .left
                .retain(|left| own.iter().any(|p| share(&p.piece, left)));
            table.rows[row].tally.merge(&compared.total());
            for (earlier, other) in &measured {
                if let Some((one, two)) = on_both(other, &compared, against.whole_parts()) {
                    let pair = table.pairs.entry((*earlier, row)).or_default();
                    pair.0.merge(&one);
                    pair.1.merge(&two);
                }
            }
            measured.push((row, compared));
        }
        Ok(())
    }
}
