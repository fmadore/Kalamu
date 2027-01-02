use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{
    ExportFormat, ExportOptions, InputKind, JobId, LanguageChoice, PageSample, Setup, SetupId,
    SourceFile, SourceId, Task, Timestamp,
};

/// Settings shared by every set-up in a job.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JobSettings {
    #[serde(default)]
    pub languages: LanguageChoice,
    /// Process only so many pages of each document, for trying a sample: the first ones, or
    /// with `sample_spread` pages spread through it ([`crate::PageSample`]).
    pub sample_pages: Option<u32>,
    /// A sample's pages are spread through each document, its first page left out, rather than
    /// the first ones: typical pages, as New job's *Try on a few pages first* asks.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<bool>", optional)]
    pub sample_spread: bool,
    /// How a text extraction lays out lines; `None` leaves it to the prompt.
    #[serde(default)]
    pub line_breaks: Option<LineBreaks>,
    /// Whether cloud calls go one by one or as a cheaper batch.
    #[serde(default)]
    pub pace: Pace,
    /// How many pages of a PDF a text extraction sends in one call; one unless chosen.
    #[serde(default, skip_serializing_if = "is_one")]
    #[ts(optional)]
    pub pages_per_call: Option<crate::PagesPerCall>,
    /// The saved pipeline a job was made with, by its id: what tells the files it has already
    /// been given from those new in a folder, whatever was changed in the pipeline since. Set
    /// when the job is made from it, never read from the pipeline's own settings; absent for a
    /// job made otherwise, and in jobs made before it was kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub pipeline: Option<String>,
    /// The job this one was made from (the rest of its sample, a comparison), when some of what
    /// that job read came in a project file: this one takes those answers too, which no other
    /// job is given ([`crate::brought`]). Set when it is made; absent for every other job.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub answers_of: Option<JobId>,
}

fn is_one(pages: &Option<crate::PagesPerCall>) -> bool {
    matches!(pages, None | Some(crate::PagesPerCall::One))
}

/// How a job's cloud calls are sent. Offline engines and models without a batch service run
/// at once whatever the choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Pace {
    /// One call per piece, results as they come.
    #[default]
    Fast,
    /// Every piece sent together to the provider's batch service, at about half the price;
    /// results can take up to a day.
    Economy,
}

/// How extracted text keeps the source's lines. The two serve different work: checking against
/// the scan, or reading and searching.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum LineBreaks {
    /// One line of text per line in the source, end-of-line hyphens kept.
    AsOnPage,
    /// Lines joined into paragraphs and words split across lines rejoined.
    RunningText,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(tag = "kind", content = "path", rename_all = "snake_case")]
#[ts(export)]
pub enum OutputDestination {
    /// Next to each source file.
    #[default]
    BesideSources,
    /// Into one chosen folder.
    Folder(String),
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OutputSettings {
    pub formats: Vec<ExportFormat>,
    #[serde(default)]
    pub destination: OutputDestination,
    #[serde(default)]
    pub options: ExportOptions,
    /// The files carry the set-up's label after the source's name, as a comparison's do
    /// (`issue.lightonocr-3-1b.txt`): when the job was recorded, another job still kept would
    /// write one of its sources' plain names, or a file of the researcher's had it. Settled once,
    /// by the engine, so a job resumed or written again keeps its names; absent in jobs made
    /// before it, which keep their plain names.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub labelled: bool,
    /// The files carry ` (n)` after the set-up's label (`issue.gemini-4-hydrogen (2).txt`):
    /// when the job was recorded, the labelled names were taken too, as by a comparison with the
    /// same models. Settled once with `labelled`; absent in jobs made before it, and whenever
    /// the labelled names are free.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub numbered: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum JobStatus {
    /// Created, not started yet.
    Pending,
    Running,
    /// Stopped by the user; resumable.
    Paused,
    /// Stopped because the app closed or crashed; resumable.
    Interrupted,
    Completed,
    /// Finished, but some pieces failed and can be retried.
    CompletedWithErrors,
    Cancelled,
}

impl JobStatus {
    /// Jobs the app offers to resume on the next launch.
    pub fn is_unfinished(self) -> bool {
        matches!(
            self,
            Self::Pending | Self::Running | Self::Paused | Self::Interrupted
        )
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Running => "running",
            Self::Paused => "paused",
            Self::Interrupted => "interrupted",
            Self::Completed => "completed",
            Self::CompletedWithErrors => "completed_with_errors",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "pending" => Self::Pending,
            "running" => Self::Running,
            "paused" => Self::Paused,
            "interrupted" => Self::Interrupted,
            "completed" => Self::Completed,
            "completed_with_errors" => Self::CompletedWithErrors,
            "cancelled" => Self::Cancelled,
            _ => return None,
        })
    }
}

/// One run of a task over a set of sources, with one or more set-ups.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Job {
    pub id: JobId,
    pub name: String,
    pub task: Task,
    pub created_at: Timestamp,
    pub sources: Vec<SourceFile>,
    /// One set-up for a normal job, several in comparison mode.
    pub setups: Vec<Setup>,
    #[serde(default)]
    pub settings: JobSettings,
    #[serde(default)]
    pub output: OutputSettings,
    pub status: JobStatus,
}

impl Job {
    pub fn is_comparison(&self) -> bool {
        self.setups.len() > 1
    }

    /// The source of this id, when the job has it.
    pub fn source(&self, id: SourceId) -> Option<&SourceFile> {
        self.sources.iter().find(|s| s.id == id)
    }

    /// Its sources by id, for what looks up one after another.
    pub fn sources_by_id(&self) -> HashMap<SourceId, &SourceFile> {
        self.sources.iter().map(|s| (s.id, s)).collect()
    }

    /// The set-up of this id, when the job has it.
    pub fn setup(&self, id: SetupId) -> Option<&Setup> {
        self.setups.iter().find(|s| s.id == id)
    }

    /// Every call its set-ups make: each one's, then the call combining a document's pages,
    /// when it has one.
    pub fn steps(&self) -> impl Iterator<Item = crate::Step<'_>> {
        self.setups
            .iter()
            .flat_map(|s| std::iter::once(s.step()).chain(s.merge_step()))
    }

    /// How many pieces the job counts, from the start: those `recorded`, and for each source
    /// none of whose pieces is recorded yet (the engine records a source's pieces once it has
    /// opened it) as many as it is sure to give each set-up. A recording's parts or a long
    /// text's are known once it is opened, and the count grows then.
    pub fn pieces_total(&self, recorded: u32, opened: &HashSet<SourceId>) -> u32 {
        let setups = self.setups.len() as u32;
        self.sources
            .iter()
            .filter(|s| !opened.contains(&s.id))
            .map(|s| setups * self.pieces_before_opening(s))
            .fold(recorded, u32::saturating_add)
    }

    /// The fewest pieces a source not yet opened gives each set-up: its pages, when they are
    /// known and read one by one (all of them, or the sample tried); one otherwise, as a
    /// whole document analysed, a text or a recording.
    fn pieces_before_opening(&self, source: &SourceFile) -> u32 {
        let paged =
            matches!(source.kind, InputKind::Pdf | InputKind::Image) && self.task != Task::Analysis;
        let pages = match source.pages_to_read() {
            Some(pages) if paged && pages > 0 => pages,
            _ => return 1,
        };
        match self.settings.page_sample() {
            PageSample::All => pages,
            PageSample::First(n) => n.min(pages),
            // Spread through the document, its first page left out.
            PageSample::Spread(n) => n.min(pages.saturating_sub(1)),
        }
        .max(1)
    }
}

/// A job as listed in the queue and on the resume screen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JobSummary {
    pub id: JobId,
    pub name: String,
    pub task: Task,
    pub status: JobStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub source_count: u32,
    /// Its sources are YouTube videos: it is listed as *Read a YouTube video*, whichever of its
    /// tasks that was (a transcript, a description, a summary, closed questions).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub youtube: bool,
    /// It reads the works its publications cite: it is listed as *Extract bibliographic
    /// references* rather than as the analysis it is to the engine.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub references: bool,
    /// It holds a transcript imported from a subtitle file: it is listed as *Imported
    /// transcript*, with no model.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub imported: bool,
    pub setup_count: u32,
    pub pieces_total: u32,
    pub pieces_finished: u32,
    pub pieces_failed: u32,
    /// Finished pieces whose answer stopped at the model's output limit.
    #[serde(default)]
    pub pieces_truncated: u32,
    /// What the job's own calls cost over all its runs, in US dollars; `None` before any
    /// priced answer.
    #[serde(default)]
    pub cost_usd: Option<f64>,
    /// The models its set-ups called, each once, in set-up order, a table of contents'
    /// combining model after the one that read the pages.
    #[serde(default)]
    pub models: Vec<String>,
    /// The workflow it is a step of, by the name the run was started under.
    #[serde(default)]
    pub workflow: Option<String>,
    /// The ceiling it pauses at, in US dollars, over all its runs (#281): the one chosen at
    /// Start, or the default it took at its first start; `None` for none, and for a job not yet
    /// started that was given no ceiling of its own (it takes the default when it starts).
    #[serde(default)]
    pub ceiling_usd: Option<f64>,
    /// Why Kalamu paused it itself, while the app that paused it runs, or why a stopped job
    /// cannot go on (a model not downloaded); `None` for a job the researcher paused, and for
    /// every job the store lists (the engine adds it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub hold: Option<JobHold>,
}

/// A job as its own row names it, with nothing counted: what a caller that needs only which
/// jobs there are, their names and where each stands reads ([`crate::JobStore::job_heads`]),
/// where a [`JobSummary`] counts every piece and adds up every cost.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobHead {
    pub id: JobId,
    pub name: String,
    pub task: Task,
    pub status: JobStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl JobHead {
    /// What a summary says of the same job.
    pub fn of(summary: &JobSummary) -> Self {
        Self {
            id: summary.id,
            name: summary.name.clone(),
            task: summary.task,
            status: summary.status,
            created_at: summary.created_at,
            updated_at: summary.updated_at,
        }
    }
}

/// Why Kalamu paused a job itself rather than the researcher, which the interface words. The
/// job is paused as every job is (its pieces pending, nothing lost, resumed by Start); a hold
/// only says why, and whether Kalamu resumes it on its own.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum JobHold {
    /// Calls to `provider` failed in a row for want of a connection: the job resumes on its own
    /// once a request to it passes again.
    Unreachable { provider: crate::ProviderId },
    /// The job's cost reached the ceiling the researcher set (#281): it resumes on their word,
    /// with a new ceiling or none.
    Ceiling { limit_usd: f64, spent_usd: f64 },
    /// The job's cost passed its estimate by more than the margin
    /// ([`crate::spending::past_estimate`]): it resumes on the researcher's word, and is not
    /// paused for it again.
    PastEstimate { estimate_usd: f64, spent_usd: f64 },
    /// What every job spent this month, in the computer's own time zone, reached the monthly
    /// ceiling the researcher set in Settings (#281): it resumes on their word once the ceiling
    /// is raised or taken away, or in the next month. `spent_usd` is the month's spending, not
    /// the job's.
    Month {
        limit_usd: f64,
        spent_usd: f64,
        /// What other jobs' batches, still with their providers, were estimated to cost, when the
        /// ceiling is reached only with them.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        batches_usd: Option<f64>,
    },
    /// A disk Kalamu writes to is full, or too full to start: the job waits until the
    /// researcher frees space and starts it again ([`crate::disk`]).
    DiskFull {
        /// The folder whose disk is full, as the researcher would find it, when known.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        folder: Option<String>,
        /// What was free on it when the check before the job found it too full, in bytes.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional, type = "number")]
        free_bytes: Option<u64>,
    },
    /// An offline model the job reads with, or Tesseract's data for a language it reads, is not
    /// downloaded (#379): the job waits until the researcher downloads it in Settings › Offline
    /// models and starts it again. Found when the job starts, before anything is read, and for
    /// any job stopped while it is still missing.
    NotDownloaded {
        provider: crate::ProviderId,
        /// The model's id, or the language data's, as Settings › Offline models lists it.
        model: String,
    },
    /// The job needs the researcher's consent to send files to the provider: withdrawn while it
    /// waited for a connection or for its batches, or not asked for when it started, as it seemed
    /// to have nothing more to send there. It stays paused until they resume it and agree.
    NoConsent { provider: crate::ProviderId },
}

impl JobHold {
    /// Whether the hold is kept in the job database, so that it outlives the app: one about
    /// spending, whose cause a restart does not change.
    pub fn is_kept(&self) -> bool {
        matches!(
            self,
            Self::Ceiling { .. } | Self::PastEstimate { .. } | Self::Month { .. }
        )
    }

    /// A hold about spending saying what the job has cost by now, `spent_usd`, when that is
    /// more than when it was paused: calls already sent are paid when they come back, after
    /// the pause, and the notice and the check of a new ceiling must not use the cost before
    /// them (rc1's H6). Any other hold, or a figure no higher, is left as it is.
    pub fn spent_by_now(self, spent_usd: Option<f64>) -> Self {
        let Some(now) = spent_usd.filter(|s| s.is_finite()) else {
            return self;
        };
        match self {
            Self::Ceiling {
                limit_usd,
                spent_usd,
            } => Self::Ceiling {
                limit_usd,
                spent_usd: spent_usd.max(now),
            },
            Self::PastEstimate {
                estimate_usd,
                spent_usd,
            } => Self::PastEstimate {
                estimate_usd,
                spent_usd: spent_usd.max(now),
            },
            other => other,
        }
    }
}

/// A job whose stored record this version cannot read (written by a newer version, or
/// damaged): left out of the list, which still shows every other, and named apart. Its record
/// is kept as it is.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct UnreadableJob {
    /// Its id as stored, which may itself be what cannot be read.
    pub id: String,
    pub name: String,
    /// What could not be read, for the logs.
    pub reason: String,
}

/// A file a job was given, by what it holds: what says that a file met in a folder is in a job
/// already, whatever it is called and wherever it lies. A document of image files gives each of
/// its files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobContent {
    pub job_id: JobId,
    pub path: String,
    pub size_bytes: u64,
    /// As it was when hashed: a file still there with this size and date holds what it held.
    pub modified_ms: Option<i64>,
    pub sha256: String,
}

/// The names of a job's sources, for finding it on the Jobs page by a file it read: each
/// file's name, and a YouTube video's title when it was read.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JobSources {
    pub job_id: JobId,
    pub names: Vec<String>,
}

impl Job {
    /// Whether its sources are YouTube videos, which no job reads beside files.
    pub fn reads_youtube(&self) -> bool {
        !self.sources.is_empty() && self.sources.iter().all(|s| s.kind == InputKind::YouTube)
    }

    /// Whether it holds an imported transcript (#674) or placed PAGE/ALTO XML extraction (#699)
    /// rather than what a model read: it is finished as it is made, and nothing of it is ever
    /// sent to be read again.
    pub fn is_imported(&self) -> bool {
        self.sources.iter().any(|s| s.kind.is_imported())
    }

    /// Whether every one of its set-ups reads the works a publication cites (#664).
    pub fn reads_references(&self) -> bool {
        let of = |setup: &Setup| {
            let schema = setup.prompt.schema.as_ref();
            schema.is_some_and(crate::bibliography::is_bibliography)
        };
        !self.setups.is_empty() && self.setups.iter().all(of)
    }

    /// The models its set-ups call, each once, in set-up order: none for an imported transcript.
    pub fn models(&self) -> Vec<String> {
        let mut models: Vec<String> = Vec::new();
        let called = self
            .setups
            .iter()
            .flat_map(|s| std::iter::once(&s.model).chain(s.merge.as_ref().map(|m| &m.model)));
        for model in called.filter(|m| !m.is_empty()) {
            if !models.contains(model) {
                models.push(model.clone());
            }
        }
        models
    }
}
