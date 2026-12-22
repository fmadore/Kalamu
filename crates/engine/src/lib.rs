//! Job orchestration: the one place that calls providers, so every call is cached, resumable,
//! retried and reported.
//!
//! A job runs one or more set-ups over its sources. Each piece (page or segment) is recorded in
//! the store before and after its call; a result is keyed by everything that shapes the answer,
//! so re-running a folder, adding a set-up or resuming after a crash only pays for new work.

mod agreement;
mod aligned;
mod asked;
mod attention;
mod batch;
mod batched;
mod check;
mod cited;
mod compare;
mod compare_asked;
mod compare_with;
mod consent;
mod contents;
mod control;
mod cross_interview;
mod decisions;
mod disk;
mod document;
mod error;
mod estimate;
mod failure;
mod gate;
mod group;
mod held;
mod identity;
mod in_flight;
mod kept;
mod later;
mod length;
mod library;
mod listen;
mod loaded;
mod meaning;
mod output;
mod page_before;
mod passage;
mod piece;
mod placed;
mod plain_text;
mod plan;
mod prepared;
mod progress;
mod project_call;
mod qda;
mod realign;
mod record;
mod recording;
mod reference;
mod region_reading;
mod regions;
mod rest;
mod retry;
mod review;
mod rules;
mod run;
mod sample;
mod scores;
mod sent;
mod served;
mod setup;
mod snapshot;
mod spending;
mod starts;
mod units;
mod windows;
mod workflow;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, RwLock, Weak};
use std::time::Duration;

use crate::control::lock;
use kalamu_catalog::Catalog;
use kalamu_core::{
    ApiKey, Correction, InputKind, InputWarning, Job, JobId, JobStore, JobSummary, ProgressEvent,
    Provider, ProviderId, SetupId, SourceDocuments, SourceFile, SourceId, SpeakerNames, Timestamp,
};
use kalamu_media::{Ffmpeg, OpenSource, Playback};
use kalamu_prompts::PromptLibrary;
use tokio::sync::broadcast;

pub use asked::PassageEstimate;
pub use batched::AtOnce;
pub use cited::{CitedSource, TextTooLong};
pub use compare::{DiffKind, DiffSpan, diff, error_rate};
pub use compare_asked::{CompareAsked, CompareDocuments};
pub use compare_with::{CompareEstimate, CompareRequest};
pub use consent::AgreedForNow;
pub(crate) use control::Control;
pub use cross_interview::{
    CrossInterviewEstimate, CrossPassage, NextInterviewBrief, NextInterviewRequest,
    ThemeSynthesisRequest, ThemeSynthesisResult,
};
pub use decisions::{
    DecisionSort, DecisionTable, SetupDecisions, SortedFile, SourceDecisions, exact_model,
};
pub use error::EngineError;
pub use estimate::{Estimate, EstimateRequest, EstimateRow, PageBeforeCost};
pub use kalamu_core::SetupRequest;
pub use kalamu_core::{AgreementMeasure, FieldAgreement, JobAgreement, PairAgreement};
pub use kalamu_core::{FileProgress, JobProgress};
pub use library::LibraryPage;
pub use listen::{LISTENING_CACHE_BYTES, PieceAudio};
pub use meaning::{
    AnswerAsk, AnswerEstimate, AnswerPassage, AnswerQuote, AnswerSentence, Meaning, MeaningError,
    MeaningProgress, MeaningStatus, MediaCounts, ProjectAnswer, Ready,
};
pub use output::Exported;
pub use prepared::{PageChange, PageToPrepare, PreparationsSaved, PreparedView};
pub use qda::{ProjectQdaDoc, ProjectQdaInput};
pub use recording::RecordingPieces;
pub use reference::{MeasuredAgainst, ReviewedSource};
pub use rest::RestEstimate;
pub use review::{ListedAdded, PieceAsLeft, PieceCorrected, PieceView, PieceWarning};
pub use rules::{ModelRef, PageReading, TaskRules, task_rules};
pub use scores::{ComparisonReport, JobScores, PageComparison, SetupScore, SourceScores};
pub use setup::{ImageDocument, NewJob};
pub use snapshot::{DerivedState, Freshness};
pub use spending::SpendingRules;
pub use starts::{
    ExampleWorkflowAsk, INTERVIEW_FORMATS, INTERVIEW_NAME, InterviewAsk, LastOfflineChoice,
    PresetPipelineAsk, ResolvedSetups, ResolvedSetupsAsk, ScreeningAsk, TaskChoicesAsk, Usual,
    WorkflowExample, example_workflow, interview_formats, interview_job, interview_setup,
    preset_pipeline, screening_job, screening_setup, suggested_name,
};
pub use units::rules::format_pages;
pub use units::{SeedReport, UnitEdit, UnitView, UnitsView};
pub use workflow::{JobStep, RunView, StartRun, StepView};

/// Where the engine gets API keys; the app reads them from the system keychain.
pub trait KeySource: Send + Sync {
    fn key(&self, provider: &ProviderId) -> Option<ApiKey>;
}

#[derive(Debug, Clone)]
pub struct EngineConfig {
    /// Pieces sent at the same time, across set-ups and across the job's files. zmo-ai-pipelines
    /// defaults to 2.
    pub concurrency: usize,
    /// Calls per piece before it is marked as failed.
    pub max_attempts: u32,
    /// First retry delay; doubled on each attempt.
    pub base_delay: Duration,
    /// Version written into provenance.
    pub app_version: String,
    /// The interface written into provenance when it is not the app's window: `command line`
    /// for `kalamu-cli`; `None` for the app.
    pub interface: Option<String>,
    /// The bundled FFmpeg, for recordings and videos; `None` when it was not found.
    pub ffmpeg: Option<Ffmpeg>,
    /// How often a waiting batch is asked about, in economy mode.
    pub batch_poll: Duration,
    /// Where pieces converted for listening in the review view are kept.
    pub listening_cache: PathBuf,
    /// What the review view's player plays, given by the app for the webview it runs in.
    pub playback: Playback,
    /// Where frozen copies of corrected text are kept for later jobs to read.
    pub snapshots: PathBuf,
    /// How long after a job's last correction or speakers' names its files are written again.
    pub write_delay: Duration,
    /// The most prepared input one economy batch carries, whatever the provider allows: a
    /// larger job is sent as several batches. A batch's body is held in memory while it is
    /// uploaded, and a failed upload is sent again whole, so neither should reach the hundreds
    /// of megabytes a provider may accept.
    pub max_batch_bytes: usize,
    /// The free space on the disk that holds a path, asked before a job starts; `None` asks
    /// nothing (the tests' default). The app gives the system's answer.
    pub free_space: Option<FreeSpace>,
}

/// The free space on the disk that holds a path that exists, in bytes.
pub type FreeSpace = fn(&std::path::Path) -> std::io::Result<u64>;

/// 48 MiB of prepared input, about 64 MB once pages are written in base64: a few dozen scans
/// a batch, uploaded in under ten minutes at 1 Mbit/s.
pub const MAX_BATCH_BYTES: usize = 48 * 1024 * 1024;

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            concurrency: 2,
            max_attempts: 4,
            base_delay: Duration::from_secs(5),
            app_version: "0.0.0".into(),
            interface: None,
            ffmpeg: None,
            batch_poll: Duration::from_secs(60),
            listening_cache: std::env::temp_dir().join("kalamu-listening"),
            playback: Playback::default(),
            snapshots: std::env::temp_dir().join("kalamu-snapshots"),
            write_delay: Duration::from_secs(3),
            max_batch_bytes: MAX_BATCH_BYTES,
            free_space: None,
        }
    }
}

pub struct Engine {
    pub(crate) store: Arc<dyn JobStore>,
    /// Replaced whole when the researcher adds, changes or removes a server of their own
    /// ([`Engine::set_providers`]); each lookup takes the list as it is then.
    pub(crate) providers: RwLock<Arc<[Arc<dyn Provider>]>>,
    /// The catalogue as the shell gave it, replaced whole when refreshed.
    pub(crate) listed: RwLock<Arc<Catalog>>,
    /// The same as the engine prices work with it ([`spending::priced_here`]): made again from
    /// `listed` and the providers whenever either is replaced. Shared, so a call reads it
    /// without copying it.
    pub(crate) catalog: RwLock<Arc<Catalog>>,
    pub(crate) prompts: Mutex<PromptLibrary>,
    pub(crate) keys: Arc<dyn KeySource>,
    pub(crate) config: EngineConfig,
    pub(crate) events: broadcast::Sender<ProgressEvent>,
    pub(crate) running: Mutex<HashMap<JobId, Arc<Mutex<Control>>>>,
    /// Held while a workflow run decides which steps to start.
    pub(crate) workflows: Mutex<()>,
    /// Held while a result's files are built and written, so a rewrite of its provenance never
    /// lands after a fuller write from older state, nor the other way round.
    pub(crate) writing: Mutex<()>,
    /// The project documents a source is, named in its results' provenance; none until the app
    /// gives them.
    pub(crate) documents: OnceLock<Arc<dyn SourceDocuments>>,
    /// What the researcher agreed to send their files to, as the shell keeps it; nothing is
    /// agreed until the shell gives it ([`consent`]).
    pub(crate) consents: OnceLock<Arc<dyn kalamu_core::Consents>>,
    /// Consent given for now and never recorded, by provider, counted by who holds it
    /// ([`Engine::consent_for_now`]).
    pub(crate) agreed_for_now: Mutex<HashMap<ProviderId, u32>>,
    /// Files out of date, written once the researcher stops saving.
    pub(crate) later: Arc<later::Later>,
    /// The engine itself, for the task that writes them.
    pub(crate) me: Weak<Engine>,
    /// What the review keeps between two of its requests ([`regions::Review`]).
    pub(crate) review: regions::Review,
    /// The single calls waited on for the researcher, by kind and id, to stop waiting for
    /// ([`asked::WaitingCalls`]).
    pub(crate) waiting: asked::WaitingCalls,
    /// Each provider's pace, shared by every call to it ([`gate`]).
    pub(crate) gates: Mutex<gate::Gates>,
    /// Jobs Kalamu paused itself, by id, with why ([`held`]).
    pub(crate) holds: Mutex<HashMap<JobId, held::Held>>,
    /// What each running job's providers said of their models at its start ([`identity`]).
    pub(crate) identities: Mutex<identity::Identities>,
    /// The models whose load was asked in each running job's run ([`loaded`]).
    pub(crate) loads_asked: Mutex<loaded::Asked>,
    /// How long a page takes each model, once read from its answers ([`loaded`]).
    pub(crate) paces: Mutex<loaded::Paces>,
    /// Work running at once, which needs the computer awake.
    pub(crate) awake: tokio::sync::watch::Sender<u32>,
    /// The researcher's spending choices ([`spending`]).
    pub(crate) spending: spending::Rules,
    /// This month's spending, kept between two readings of the ledger ([`spending`]).
    pub(crate) month: spending::Month,
    /// Every job's calls in flight, counted against a ceiling before another is sent
    /// ([`in_flight`]).
    pub(crate) in_flight: Arc<in_flight::Book>,
    /// The call under way for each project call's cache key ([`project_call`]).
    pub(crate) project_calls: project_call::InFlightCalls,
}

impl Engine {
    pub fn new(
        store: Arc<dyn JobStore>,
        providers: Vec<Arc<dyn Provider>>,
        catalog: Catalog,
        prompts: PromptLibrary,
        keys: Arc<dyn KeySource>,
        config: EngineConfig,
    ) -> Arc<Self> {
        let (events, _) = broadcast::channel(1024);
        Arc::new_cyclic(|me| Self {
            store,
            catalog: RwLock::new(Arc::new(spending::priced_here(&catalog, &providers))),
            listed: RwLock::new(Arc::new(catalog)),
            providers: RwLock::new(providers.into()),
            prompts: Mutex::new(prompts),
            keys,
            config,
            events,
            running: Mutex::new(HashMap::new()),
            workflows: Mutex::new(()),
            writing: Mutex::new(()),
            documents: OnceLock::new(),
            consents: OnceLock::new(),
            agreed_for_now: Mutex::default(),
            later: Arc::default(),
            me: me.clone(),
            review: regions::Review::default(),
            waiting: asked::WaitingCalls::default(),
            gates: Mutex::default(),
            holds: Mutex::default(),
            identities: Mutex::default(),
            loads_asked: Mutex::default(),
            paces: Mutex::default(),
            awake: tokio::sync::watch::channel(0).0,
            spending: spending::Rules::default(),
            month: spending::Month::default(),
            in_flight: Arc::default(),
            project_calls: Mutex::default(),
        })
    }

    /// Where the documents a source is are read from, for its results' provenance. Set once,
    /// at startup; a second call changes nothing.
    pub fn set_source_documents(&self, documents: Arc<dyn SourceDocuments>) {
        let _ = self.documents.set(documents);
    }

    /// Call once at startup: jobs that were running when the app closed become resumable.
    pub fn recover(&self) -> Result<Vec<JobId>, EngineError> {
        Ok(self.store.mark_running_as_interrupted()?)
    }

    pub fn subscribe(&self) -> broadcast::Receiver<ProgressEvent> {
        self.events.subscribe()
    }

    pub(crate) fn emit(&self, event: ProgressEvent) {
        // No subscriber (no window open) is fine: progress is also in the store.
        let _ = self.events.send(event);
    }

    /// The catalogue in use, as the shell gave it: shared, so asking costs a count and never a
    /// copy of every model. A caller that changes one clones it (`Catalog::clone(&…)`).
    pub fn catalog(&self) -> Arc<Catalog> {
        self.listed
            .read()
            .map(|c| Arc::clone(&c))
            .unwrap_or_else(|p| Arc::clone(&p.into_inner()))
    }

    /// The catalogue in use, shared: what the engine reads several times per piece.
    pub(crate) fn current_catalog(&self) -> Arc<Catalog> {
        self.catalog
            .read()
            .map(|c| Arc::clone(&c))
            .unwrap_or_else(|p| Arc::clone(&p.into_inner()))
    }

    pub fn set_catalog(&self, catalog: Catalog) {
        let priced = spending::priced_here(&catalog, &self.current_providers());
        *self.listed.write().unwrap_or_else(|p| p.into_inner()) = Arc::new(catalog);
        *self.catalog.write().unwrap_or_else(|p| p.into_inner()) = Arc::new(priced);
    }

    pub fn with_prompts<T>(&self, f: impl FnOnce(&mut PromptLibrary) -> T) -> T {
        let mut guard = lock(&self.prompts);
        f(&mut guard)
    }

    /// Replaces the providers, as [`Engine::set_catalog`] replaces the catalogue: the shell
    /// calls it with the fixed providers and one per server of the researcher's own whenever
    /// a server is added, changed or removed, so a server is usable at once. A call already
    /// sent keeps the provider it was sent to; every later lookup, a running job's next piece
    /// included, finds the new list, and a provider no longer in it is an unknown provider.
    pub fn set_providers(&self, providers: Vec<Arc<dyn Provider>>) {
        let listed = self.catalog();
        let priced = spending::priced_here(&listed, &providers);
        *self.providers.write().unwrap_or_else(|p| p.into_inner()) = providers.into();
        *self.catalog.write().unwrap_or_else(|p| p.into_inner()) = Arc::new(priced);
    }

    /// The providers in use, shared.
    pub(crate) fn current_providers(&self) -> Arc<[Arc<dyn Provider>]> {
        self.providers
            .read()
            .map(|p| Arc::clone(&p))
            .unwrap_or_else(|p| Arc::clone(&p.into_inner()))
    }

    pub fn provider(&self, id: &ProviderId) -> Result<Arc<dyn Provider>, EngineError> {
        self.current_providers()
            .iter()
            .find(|p| &p.id() == id)
            .cloned()
            .ok_or_else(|| EngineError::UnknownProvider(id.to_string()))
    }

    /// Every job, each Kalamu paused itself with why, and each stopped one that waits for an
    /// offline model to be downloaded.
    pub fn jobs(&self) -> Result<Vec<JobSummary>, EngineError> {
        let mut jobs = self.store.list_jobs()?;
        // Holds about spending outlive the app, in the job database; the others are in memory.
        let kept: HashMap<JobId, kalamu_core::JobHold> =
            self.store.kept_holds()?.into_iter().collect();
        // Each provider is asked once for a model in this listing, however many stopped jobs
        // read with it.
        let mut asked = held::Asked::default();
        for job in &mut jobs {
            self.listed(job, &kept, &mut asked);
        }
        Ok(jobs)
    }

    /// One job as [`Engine::jobs`] lists it, read for that job alone: what a list already shown
    /// patches while the job runs, without counting every other job's pieces again.
    pub fn job_summary(&self, id: JobId) -> Result<JobSummary, EngineError> {
        let mut job = self.store.job_summary(id)?;
        let kept: HashMap<JobId, kalamu_core::JobHold> =
            self.store.kept_holds()?.into_iter().collect();
        self.listed(&mut job, &kept, &mut held::Asked::default());
        Ok(job)
    }

    /// What the engine adds to a stored summary: why Kalamu paused the job, or the offline
    /// model a stopped one waits for.
    fn listed(
        &self,
        job: &mut JobSummary,
        kept: &HashMap<JobId, kalamu_core::JobHold>,
        asked: &mut held::Asked,
    ) {
        // What the job has cost by now, calls paid after the pause included.
        job.hold = self
            .hold_of(job.id)
            .or_else(|| kept.get(&job.id).cloned())
            .map(|hold| hold.spent_by_now(job.cost_usd));
        // Held, so not running: a disk too full to record the pause leaves the stored
        // status behind.
        if job.hold.is_some() && job.status == kalamu_core::JobStatus::Running {
            job.status = kalamu_core::JobStatus::Paused;
        }
        // A stopped job whose offline model is not downloaded says so (#379), whoever
        // stopped it and however long ago: after a restart, or the model removed since.
        if job.hold.is_none()
            && matches!(
                job.status,
                kalamu_core::JobStatus::Paused | kalamu_core::JobStatus::Interrupted
            )
        {
            job.hold = self
                .store
                .job(job.id)
                .ok()
                .and_then(|full| self.not_downloaded(&full, asked));
        }
    }

    /// The jobs whose record this version cannot read, left out of [`Engine::jobs`].
    pub fn unreadable_jobs(&self) -> Result<Vec<kalamu_core::UnreadableJob>, EngineError> {
        Ok(self.store.unreadable_jobs()?)
    }

    /// The names of every job's sources, for finding a job by a file it read.
    pub fn job_sources(&self) -> Result<Vec<kalamu_core::JobSources>, EngineError> {
        Ok(self.store.job_sources()?)
    }

    pub fn job(&self, id: JobId) -> Result<Job, EngineError> {
        Ok(self.store.job(id)?)
    }

    /// Renames a job, running or not: the name is only its label, and the files it writes are
    /// named after their sources. A blank name leaves the old one.
    pub fn rename_job(&self, id: JobId, name: &str) -> Result<(), EngineError> {
        let name = name.trim();
        if name.is_empty() {
            return Ok(());
        }
        Ok(self.store.rename_job(id, name)?)
    }

    pub fn delete_job(&self, id: JobId) -> Result<(), EngineError> {
        self.delete_jobs(&[id])
    }

    /// Deletes several jobs, each stopped first, all or none: a selection deleted is never
    /// left deleted in part.
    pub fn delete_jobs(&self, ids: &[JobId]) -> Result<(), EngineError> {
        for &id in ids {
            self.cancel(id);
            self.release_hold(id);
        }
        Ok(self.store.delete_jobs(ids)?)
    }

    /// Deletes jobs as the researcher deletes them, from the app's Jobs page or `kalamu-cli
    /// delete`: each stopped, then its batches still waiting at the provider stopped there, so a
    /// deleted job is not billed for answers nobody will read (a failure to reach the provider
    /// only logged: the job goes all the same), then all deleted or none. The files the jobs
    /// wrote are left where they are.
    pub async fn delete_jobs_and_batches(&self, ids: &[JobId]) -> Result<(), EngineError> {
        for &id in ids {
            self.cancel(id);
            if let Err(e) = self.cancel_batches(id).await {
                tracing::warn!(job = %id, error = %e, "batches not cancelled");
            }
        }
        self.delete_jobs(ids)
    }

    /// Inspects files for a new job: hash, kind, page count or length, and the input checks.
    pub fn inspect(
        &self,
        paths: &[impl AsRef<Path>],
    ) -> Vec<Result<(SourceFile, Vec<InputWarning>), EngineError>> {
        let ffmpeg = self.config.ffmpeg.as_ref();
        paths
            .iter()
            .map(|p| {
                let mut source = kalamu_media::inspect(p.as_ref(), ffmpeg)?;
                // A photograph prepared before (#53) shows it in New job. The job reads the
                // database again when it is made, so a failure here only hides it.
                let _ = self.attach_preparations(&mut source);
                let warnings = match source.kind {
                    InputKind::Audio | InputKind::Video => {
                        kalamu_media::recording_warnings(&source, ffmpeg)
                    }
                    _ => OpenSource::open(&source, ffmpeg)
                        .map(|open| open.warnings(source.id))
                        .unwrap_or_default(),
                };
                Ok((source, warnings))
            })
            .collect()
    }

    /// The photographs among sources already inspected, checked against each other in the
    /// order given: the same page photographed twice, a blurred photograph
    /// ([`kalamu_media::check_photos`]). Local only; stops when `stop` is raised.
    pub fn check_photos(
        &self,
        sources: &[SourceFile],
        stop: &kalamu_core::StopSignal,
    ) -> Result<kalamu_media::PhotoReport, EngineError> {
        Ok(kalamu_media::check_photos(sources, stop)?)
    }

    /// Image files already inspected, made one document of pages named `name`: in the natural
    /// order of their names, each page tied to its file, with what their numbers say (gaps,
    /// repeats) and the checks of every page, numbered as the document numbers them. Nothing
    /// is hashed again.
    pub fn image_document(
        &self,
        name: &str,
        sources: &[SourceFile],
    ) -> Result<ImageDocument, EngineError> {
        let mut pages = Vec::new();
        for source in sources {
            let page = kalamu_core::PageFile::of(source)
                .ok_or_else(|| EngineError::UnsupportedSource(source.file_name.clone()))?;
            pages.push(page);
        }
        if pages.is_empty() {
            return Err(EngineError::EmptyJob);
        }
        pages.sort_by(|a, b| {
            kalamu_core::natural_cmp(&a.file_name, &b.file_name)
                .then_with(|| kalamu_core::natural_cmp(&a.path, &b.path))
        });
        let notes = kalamu_core::page_notes(&pages);
        // Unnamed, the document takes its folder's name.
        let folder = Path::new(&pages[0].path)
            .parent()
            .and_then(Path::file_name)
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let name = if name.trim().is_empty() {
            folder.as_str()
        } else {
            name
        };
        let mut source = SourceFile::image_document(name, pages);
        self.attach_preparations(&mut source)?;
        let warnings = OpenSource::open(&source, None)
            .map(|open| open.warnings(source.id))
            .unwrap_or_default();
        Ok(ImageDocument {
            source,
            notes,
            warnings,
        })
    }

    /// Groups standalone image sources among `sources` into one naturally ordered multi-page
    /// document at the first image's position (matching New job's *Read as one document*, #52,
    /// #345), leaving non-image sources in place. When `first_label` is given, page 1 receives
    /// that label and subsequent pages count on with [`kalamu_core::ordered::labels_after`].
    pub fn group_image_sources(
        &self,
        sources: Vec<SourceFile>,
        task: kalamu_core::Task,
        name: Option<&str>,
        first_label: Option<&str>,
    ) -> Result<Vec<SourceFile>, EngineError> {
        let allows_pages = self
            .task_rules()
            .into_iter()
            .find(|r| r.task == task)
            .is_some_and(|r| r.page_documents);
        if !allows_pages {
            return Err(EngineError::UnsupportedSource(format!(
                "{} does not read multi-page documents",
                task.as_str()
            )));
        }
        let is_standalone_image = |s: &SourceFile| {
            s.kind == InputKind::Image && s.derived_from.is_none() && s.pages.is_empty()
        };
        let images: Vec<SourceFile> = sources
            .iter()
            .filter(|s| is_standalone_image(s))
            .cloned()
            .collect();
        if images.len() < 2 {
            return Err(EngineError::UnsupportedSource(
                "at least two images are needed to read them as one document".into(),
            ));
        }
        let mut doc = self.image_document(name.unwrap_or(""), &images)?;
        if let Some(start) = first_label.map(str::trim).filter(|s| !s.is_empty())
            && !doc.source.pages.is_empty()
        {
            doc.source.pages[0].label = Some(start.to_string());
            let rest = doc.source.pages.len().saturating_sub(1);
            if rest > 0
                && let Some(counted) = kalamu_core::ordered::labels_after(start, rest)
            {
                for (page, label) in doc.source.pages[1..].iter_mut().zip(counted) {
                    page.label = Some(label);
                }
            }
        }
        let first_pos = sources.iter().position(is_standalone_image).unwrap_or(0);
        let mut out: Vec<SourceFile> = sources
            .into_iter()
            .filter(|s| !is_standalone_image(s))
            .collect();
        out.insert(first_pos.min(out.len()), doc.source);
        Ok(out)
    }

    /// YouTube links pasted for a new job, each checked and turned into a source. The video is
    /// not fetched: its length and whether it is public are known when the provider reads it.
    pub fn inspect_links(&self, links: &[impl AsRef<str>]) -> Vec<Result<SourceFile, EngineError>> {
        links
            .iter()
            .map(|link| {
                let link = link.as_ref();
                SourceFile::youtube(link).ok_or_else(|| EngineError::NotYouTube(link.to_string()))
            })
            .collect()
    }

    /// The bundled FFmpeg, for the app's previews.
    pub fn ffmpeg(&self) -> Option<&Ffmpeg> {
        self.config.ffmpeg.as_ref()
    }

    /// Saves the user's correction or review mark for one piece. Its source's files are
    /// marked out of date with it and written once the researcher stops saving
    /// ([`Engine::write_outdated`]), or sooner when they are listed or exported.
    pub fn save_correction(&self, correction: Correction) -> Result<(), EngineError> {
        self.keep_correction(correction).map(|_| ())
    }

    /// [`Engine::save_correction`], with the correction as it was stored.
    pub(crate) fn keep_correction(
        &self,
        correction: Correction,
    ) -> Result<Correction, EngineError> {
        let mut correction = correction;
        // A cited field's quotations are only ever some of those the model's answer holds.
        self.settle_cited(&mut correction)?;
        correction.updated_at = Timestamp::now();
        self.store.put_correction(&correction)?;
        self.write_later(correction.job_id);
        Ok(correction)
    }

    /// Saves the names given to one set-up's speakers in one recording; its files are written
    /// again with them as after a correction.
    pub fn save_speaker_names(
        &self,
        job_id: JobId,
        names: SpeakerNames,
    ) -> Result<(), EngineError> {
        self.store.put_speaker_names(job_id, &names)?;
        self.write_later(job_id);
        Ok(())
    }

    /// Deletes the stored answers no job's pieces refer to any more, those of deleted jobs
    /// above all, and gives the space back to the disk: how many, and how many bytes. Safe
    /// while a job runs, since a piece records its key before its answer is stored; the
    /// database is held while it is compacted, which on a large one takes a while.
    pub fn prune_results(&self) -> Result<kalamu_core::PrunedResults, EngineError> {
        Ok(self.store.prune_results()?)
    }

    /// The outputs for one source and set-up, written again from stored results.
    pub fn export(
        &self,
        job_id: JobId,
        setup_id: SetupId,
        source_id: SourceId,
    ) -> Result<Vec<String>, EngineError> {
        let job = self.store.job(job_id)?;
        self.write_outputs(&job, setup_id, source_id)
    }
}

/// A source's file name without its extension, for the names of what is made from it (a page
/// sent to a provider, an output file); `fallback` for a name that has none (`.pdf`, empty).
pub(crate) fn source_stem(file_name: &str, fallback: &str) -> String {
    Path::new(file_name).file_stem().map_or_else(
        || fallback.to_string(),
        |s| s.to_string_lossy().into_owned(),
    )
}

#[cfg(test)]
mod tests;
