//! What the engine's tests share: a provider that answers as told ([`Fake`]), an engine on an
//! in-memory store with real files in a temporary folder ([`fixture`]), a job run to its end
//! ([`run_to_end`], [`finished`]), and work taken to another computer in a project file
//! ([`opened_elsewhere`]).

use kalamu_core::{ArchivePlaces, ProjectArchive};

use super::*;

/// Pieces of a job by status.
pub(super) fn count(pieces: &[kalamu_core::PieceState], status: PieceStatus) -> usize {
    pieces.iter().filter(|p| p.status == status).count()
}

/// Answers with the page label; can be told to fail some pages a number of times.
pub(super) struct Fake {
    pub(super) calls: AtomicUsize,
    /// Page number → errors to return before succeeding.
    pub(super) failures: Mutex<HashMap<u32, Vec<ProviderError>>>,
    /// A page whose answer stops at the output limit (0: none).
    pub(super) cut_off: std::sync::atomic::AtomicU32,
    /// The texts analyses were sent, in order.
    pub(super) read: Mutex<Vec<String>>,
    /// What each call asked beyond the prompt.
    pub(super) tunings: Mutex<Vec<kalamu_core::Tuning>>,
    /// The page ranges sent together, in order.
    pub(super) groups: Mutex<Vec<(u32, u32)>>,
    /// A page a multi-page answer leaves unmarked (0: none).
    pub(super) unmarked: std::sync::atomic::AtomicU32,
    /// The page given by `cut_off` is stopped by a filter rather than the output limit.
    pub(super) cut_by_filter: std::sync::atomic::AtomicBool,
    /// Multi-page answers stop at the output limit.
    pub(super) cut_groups: std::sync::atomic::AtomicBool,
    /// Analyses answer every list empty.
    pub(super) empty_lists: std::sync::atomic::AtomicBool,
    /// Analyses answer every list empty when sent at `low` thinking, as GPT-6.2 Sol did.
    pub(super) empty_at_low: std::sync::atomic::AtomicBool,
    /// Its models are offline ones not downloaded yet, as `check_ready` says (#379).
    pub(super) not_downloaded: std::sync::atomic::AtomicBool,
    /// Milliseconds each call takes to answer, as a real provider's do (0: at once).
    pub(super) slow_ms: std::sync::atomic::AtomicU64,
    /// Transcriptions take recordings in Ogg too, as Gemini's do.
    pub(super) takes_audio: std::sync::atomic::AtomicBool,
    /// Quick decisions answer a scale with one level too few, as no question asked.
    pub(super) misfit: std::sync::atomic::AtomicBool,
    /// The next `check_ready` panics, once: a run broken off in the engine's own task.
    pub(super) breaks_once: std::sync::atomic::AtomicBool,
    /// How many times `check_ready` was asked.
    pub(super) asked_ready: AtomicUsize,
    /// What every page reads, in place of its model and number.
    pub(super) says: Mutex<Option<&'static str>>,
}

impl Fake {
    pub(super) fn new() -> Arc<Self> {
        Arc::new(Self {
            calls: AtomicUsize::new(0),
            failures: Mutex::new(HashMap::new()),
            cut_off: std::sync::atomic::AtomicU32::new(0),
            read: Mutex::new(Vec::new()),
            tunings: Mutex::new(Vec::new()),
            groups: Mutex::new(Vec::new()),
            unmarked: std::sync::atomic::AtomicU32::new(0),
            cut_groups: std::sync::atomic::AtomicBool::new(false),
            cut_by_filter: std::sync::atomic::AtomicBool::new(false),
            empty_lists: std::sync::atomic::AtomicBool::new(false),
            empty_at_low: std::sync::atomic::AtomicBool::new(false),
            not_downloaded: std::sync::atomic::AtomicBool::new(false),
            slow_ms: std::sync::atomic::AtomicU64::new(0),
            takes_audio: std::sync::atomic::AtomicBool::new(false),
            misfit: std::sync::atomic::AtomicBool::new(false),
            breaks_once: std::sync::atomic::AtomicBool::new(false),
            asked_ready: AtomicUsize::new(0),
            says: Mutex::new(None),
        })
    }

    pub(super) fn fail(&self, page: u32, errors: Vec<ProviderError>) {
        self.failures
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .insert(page, errors);
    }

    pub(super) fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

#[async_trait]
impl Provider for Fake {
    fn id(&self) -> ProviderId {
        ProviderId::new("fake")
    }

    fn check_ready(
        &self,
        model: &str,
        _languages: &kalamu_core::LanguageChoice,
    ) -> Result<(), ProviderError> {
        if self.breaks_once.swap(false, Ordering::SeqCst) {
            panic!("the run breaks off");
        }
        self.asked_ready.fetch_add(1, Ordering::SeqCst);
        if self.not_downloaded.load(Ordering::SeqCst) {
            return Err(ProviderError::NotInstalled(model.into()));
        }
        Ok(())
    }

    fn accepted_inputs(&self, task: Task) -> &'static [&'static str] {
        match task {
            Task::Analysis => &["application/pdf", "text/plain", kalamu_core::YOUTUBE_LINK],
            Task::AudioTranscription if self.takes_audio.load(Ordering::SeqCst) => {
                &[kalamu_core::YOUTUBE_LINK, "audio/ogg"]
            }
            Task::AudioTranscription => &[kalamu_core::YOUTUBE_LINK],
            Task::QuickDecision => &[
                "application/pdf",
                "image/png",
                "text/plain",
                "audio/wav",
                "video/mp4",
                kalamu_core::YOUTUBE_LINK,
            ],
            _ => &["application/pdf"],
        }
    }

    async fn process(
        &self,
        _key: &ApiKey,
        request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let slow = self.slow_ms.load(Ordering::SeqCst);
        if slow > 0 {
            tokio::time::sleep(Duration::from_millis(slow)).await;
        }
        self.tunings
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .push(request.tuning.clone());
        let PreparedInput {
            piece, bytes, mime, ..
        } = request.input;
        // A quick decision: probabilities for each question asked, and no text (for pages,
        // audio segments, whole videos, YouTube links or texts).
        if let Some(questions) = request.questions {
            if let kalamu_core::PieceRef::Page { number, .. } = piece {
                let next_error = {
                    let mut failures = self.failures.lock().unwrap_or_else(|p| p.into_inner());
                    failures.get_mut(number).and_then(|errs| {
                        if errs.is_empty() {
                            None
                        } else {
                            Some(errs.remove(0))
                        }
                    })
                };
                if let Some(err) = next_error {
                    return Err(err);
                }
            }
            let seq = match piece {
                kalamu_core::PieceRef::Page { number, .. } => *number,
                kalamu_core::PieceRef::Segment { index, .. } => index + 1,
                _ => 1,
            };
            return Ok(ProcessOutput {
                decisions: decisions::answers(questions, seq, self.misfit.load(Ordering::SeqCst)),
                usage: Usage {
                    input_tokens: 1000,
                    ..Usage::default()
                },
                ..ProcessOutput::default()
            });
        }
        // A YouTube video arrives as its link, and is transcribed with times in the text (or,
        // for an analysis, answered below).
        if mime == kalamu_core::YOUTUBE_LINK && request.analysis.is_none() {
            assert_eq!(&bytes[..], b"https://www.youtube.com/watch?v=dQw4w9WgXcQ");
            return Ok(ProcessOutput {
                text: "[00:00:05] Speaker 1: Bonjour.
[00:01:10] Speaker 2: Merci."
                    .into(),
                ..ProcessOutput::default()
            });
        }
        // An analysis reads the whole document, a PDF or a text, and answers each field.
        if let Some(schema) = request.analysis {
            assert_eq!(piece, &kalamu_core::PieceRef::Whole);
            if mime == "text/plain" || mime == kalamu_core::YOUTUBE_LINK {
                self.read
                    .lock()
                    .unwrap_or_else(|p| p.into_inner())
                    .push(String::from_utf8_lossy(bytes).into_owned());
            } else {
                assert!(bytes.starts_with(b"%PDF"), "a document arrives as a PDF");
            }
            let empty = self.empty_lists.load(Ordering::SeqCst)
                || (self.empty_at_low.load(Ordering::SeqCst)
                    && request.tuning.reasoning.as_deref() == Some("low"));
            let fields: Vec<FieldAnswer> = schema
                .fields
                .iter()
                .map(|f| FieldAnswer {
                    key: f.key.clone(),
                    value: match &f.kind {
                        FieldKind::List { .. } if empty => FieldValue::List(Vec::new()),
                        FieldKind::List { .. } => FieldValue::List(vec!["Bamako".into()]),
                        _ => FieldValue::Text(format!("{} answer", request.model)),
                    },
                    reason: None,
                    inferred: None,
                    context: None,
                })
                .collect();
            return Ok(ProcessOutput {
                text: schema.render(&fields),
                fields,
                usage: Usage {
                    input_tokens: 1000,
                    output_tokens: 100,
                    ..Usage::default()
                },
                ..ProcessOutput::default()
            });
        }
        if mime.starts_with("audio/") {
            return Ok(ProcessOutput {
                text: format!("{} {}", request.model, piece.label()),
                usage: Usage {
                    input_tokens: 1000,
                    output_tokens: 100,
                    ..Usage::default()
                },
                ..ProcessOutput::default()
            });
        }
        assert!(bytes.starts_with(b"%PDF"), "a page arrives as a PDF");
        // Several pages in one file: one text, each page after its mark.
        if let Some(range) = request
            .user_prompt
            .split("This file holds pages ")
            .nth(1)
            .and_then(|rest| rest.split(" of the document").next())
        {
            let mut bounds = range.split(" to ").filter_map(|n| n.parse::<u32>().ok());
            let (Some(first), Some(last)) = (bounds.next(), bounds.next()) else {
                return Err(ProviderError::Other("no range".into()));
            };
            self.groups
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .push((first, last));
            let unmarked = self.unmarked.load(Ordering::SeqCst);
            let text: String = (first..=last)
                .filter(|n| *n != unmarked)
                .map(|n| {
                    format!(
                        "{}\n{} page {n}\n",
                        kalamu_core::pages::marker(n),
                        request.model
                    )
                })
                .collect();
            return Ok(ProcessOutput {
                text,
                usage: Usage {
                    input_tokens: 1000,
                    output_tokens: 100,
                    ..Usage::default()
                },
                truncated: self.cut_groups.load(Ordering::SeqCst),
                ..ProcessOutput::default()
            });
        }
        let kalamu_core::PieceRef::Page { number, .. } = piece else {
            return Err(ProviderError::Other("not a page".into()));
        };
        let next_error = {
            let mut failures = self.failures.lock().unwrap_or_else(|p| p.into_inner());
            failures.get_mut(number).and_then(|errs| {
                if errs.is_empty() {
                    None
                } else {
                    Some(errs.remove(0))
                }
            })
        };
        if let Some(err) = next_error {
            return Err(err);
        }
        let says = *self.says.lock().unwrap_or_else(|p| p.into_inner());
        Ok(ProcessOutput {
            text: says.map_or_else(|| format!("{} page {number}", request.model), Into::into),
            usage: Usage {
                input_tokens: 1000,
                output_tokens: 100,
                ..Usage::default()
            },
            model_version: Some(format!("{}-001", request.model)),
            truncated: self.cut_off.load(Ordering::SeqCst) == *number,
            cut_reason: if self.cut_by_filter.load(Ordering::SeqCst) {
                kalamu_core::CutReason::Filter
            } else {
                kalamu_core::CutReason::Limit
            },
            ..ProcessOutput::default()
        })
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        Ok(vec!["fake-model".into()])
    }

    /// The level sent, as a provider records it, so the answer kept says what it was sent with.
    fn request_settings(
        &self,
        _task: Task,
        _model: &str,
        tuning: &kalamu_core::Tuning,
    ) -> Vec<kalamu_core::RequestSetting> {
        tuning
            .reasoning
            .iter()
            .map(|level| kalamu_core::RequestSetting::new("reasoning.effort", level))
            .collect()
    }
}

pub(super) struct Keys;

impl KeySource for Keys {
    fn key(&self, _provider: &ProviderId) -> Option<ApiKey> {
        Some(ApiKey::new("test"))
    }
}

pub(super) struct Fixture {
    pub(super) engine: Arc<Engine>,
    pub(super) fake: Arc<Fake>,
    pub(super) store: Arc<SqliteStore>,
    pub(super) dir: tempfile::TempDir,
}

pub(super) fn fixture() -> Fixture {
    fixture_with(None)
}

pub(super) fn fixture_with(ffmpeg: Option<kalamu_media::Ffmpeg>) -> Fixture {
    fixture_asking(ffmpeg).0
}

/// The fixture, whose provider is a company's service, with what the researcher agreed to:
/// every provider, until the test says otherwise (`tests/consent.rs`).
pub(super) fn fixture_asking(
    ffmpeg: Option<kalamu_media::Ffmpeg>,
) -> (Fixture, Arc<crate::consent::testing::Told>) {
    let store = Arc::new(SqliteStore::in_memory().unwrap_or_else(|_| panic!("store")));
    let fake = Fake::new();
    let dir = tempfile::tempdir().unwrap_or_else(|_| panic!("tempdir"));
    let engine = Engine::new(
        store.clone(),
        vec![fake.clone()],
        kalamu_catalog::Catalog::bundled(),
        PromptLibrary::in_memory(),
        Arc::new(Keys),
        EngineConfig {
            concurrency: 2,
            max_attempts: 3,
            base_delay: Duration::from_millis(5),
            app_version: "test".into(),
            ffmpeg,
            listening_cache: dir.path().join("listening"),
            snapshots: dir.path().join("snapshots"),
            ..EngineConfig::default()
        },
    );
    let consents = crate::consent::testing::Told::everything(&engine);
    let fixture = Fixture {
        engine,
        fake,
        store,
        dir,
    };
    (fixture, consents)
}

impl Fixture {
    pub(super) fn pdf(&self, name: &str, pages: usize) -> SourceFile {
        let path: PathBuf = self.dir.path().join(name);
        let bytes = kalamu_media::sample_pdf(&vec![(595.0, 842.0); pages], false);
        std::fs::write(&path, bytes).unwrap_or_else(|_| panic!("write pdf"));
        kalamu_media::inspect(&path, None).unwrap_or_else(|_| panic!("inspect"))
    }

    pub(super) fn new_job(&self, sources: Vec<SourceFile>, models: &[&str]) -> Job {
        self.new_job_for(Task::TextExtraction, sources, models)
    }

    pub(super) fn new_job_for(&self, task: Task, sources: Vec<SourceFile>, models: &[&str]) -> Job {
        let setups = models
            .iter()
            .map(|m| SetupRequest {
                question_set: None,
                provider: ProviderId::new("fake"),
                model: (*m).into(),
                preset_id: None,
                label: None,
                options: Default::default(),
                merge: None,
            })
            .collect();
        self.engine
            .create_job(NewJob {
                name: "Test".into(),
                task,
                sources,
                setups,
                settings: Default::default(),
                output: OutputSettings {
                    formats: vec![ExportFormat::Txt, ExportFormat::Json],
                    ..Default::default()
                },
            })
            .unwrap_or_else(|e| panic!("create job: {e}"))
    }

    pub(super) async fn run(&self, id: JobId) -> JobStatus {
        run_to_end(&self.engine, id).await
    }
}

/// One second of a 440 Hz tone as 16 kHz mono WAV.
pub(super) fn tone_wav() -> Vec<u8> {
    let samples: Vec<i16> = (0..16_000)
        .map(|i| ((i as f32 * 440.0 * std::f32::consts::TAU / 16_000.0).sin() * 8_000.0) as i16)
        .collect();
    let data = (samples.len() * 2) as u32;
    let mut wav = b"RIFF".to_vec();
    wav.extend((36 + data).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    wav.extend(1u16.to_le_bytes());
    wav.extend(1u16.to_le_bytes());
    wav.extend(16_000u32.to_le_bytes());
    wav.extend(32_000u32.to_le_bytes());
    wav.extend(2u16.to_le_bytes());
    wav.extend(16u16.to_le_bytes());
    wav.extend(b"data");
    wav.extend(data.to_le_bytes());
    wav.extend(samples.iter().flat_map(|s| s.to_le_bytes()));
    wav
}

/// The work of `jobs`, all of `from`, taken in a project file with its originals and opened in
/// `to`, the store of another computer: the jobs as they are there, in the same order. Each
/// store comes with the folder its engine writes in ([`test_config`]); the jobs' names differ.
pub(super) fn opened_elsewhere(
    from: (&Arc<SqliteStore>, &std::path::Path),
    jobs: &[&Job],
    to: (&Arc<SqliteStore>, &std::path::Path),
) -> Vec<Job> {
    let places = |dir: &std::path::Path| ArchivePlaces {
        snapshots: dir.join("snapshots"),
        originals: dir.join("originals"),
        working: dir.join("working"),
        app_version: "test".into(),
    };
    let projects = kalamu_projects::Projects::new(from.0.clone(), from.0.clone());
    let project = projects.create("Fonds", "").map(|p| p.id);
    let project = project.unwrap_or_else(|e| panic!("{e}"));
    let ids: Vec<JobId> = jobs.iter().map(|job| job.id).collect();
    if let Err(e) = projects.link_jobs(project, &ids, None) {
        panic!("{e}");
    }
    let file = from.1.join("Fonds.kalamu");
    if let Err(e) = from
        .0
        .save_project_file(project, &file, true, &places(from.1), &|_| {})
    {
        panic!("{e}");
    }
    let opened =
        to.0.open_project_file(&file, &places(to.1), &|_| {})
            .unwrap_or_else(|e| panic!("{e}"));
    let there: Vec<Job> = opened
        .job_ids
        .iter()
        .filter_map(|id| to.0.job(*id).ok())
        .collect();
    assert_eq!(there.len(), jobs.len());
    let named = |name: &str| there.iter().find(|job| job.name == name).cloned();
    jobs.iter()
        .map(|job| named(&job.name).unwrap_or_else(|| panic!("{} did not come", job.name)))
        .collect()
}

/// Waits for the run of job `id` to end, and says how; fails when nothing ends it.
pub(super) async fn finished(
    events: &mut tokio::sync::broadcast::Receiver<ProgressEvent>,
    id: JobId,
) -> JobStatus {
    loop {
        match tokio::time::timeout(Duration::from_secs(10), events.recv()).await {
            Ok(Ok(ProgressEvent::JobFinished { job_id, status })) if job_id == id => {
                return status;
            }
            Ok(Ok(_)) => {}
            other => panic!("no JobFinished event: {other:?}"),
        }
    }
}

/// Starts job `id` on `engine` and waits for its run to end.
pub(super) async fn run_to_end(engine: &Arc<Engine>, id: JobId) -> JobStatus {
    let mut events = engine.subscribe();
    engine.start(id).unwrap_or_else(|e| panic!("start: {e}"));
    finished(&mut events, id).await
}

/// An engine for a test on `store`, with the prompts shipped, a key for every provider and the
/// researcher's consent to each.
pub(super) fn test_engine(
    store: Arc<dyn JobStore>,
    providers: Vec<Arc<dyn Provider>>,
    catalog: kalamu_catalog::Catalog,
    config: EngineConfig,
) -> Arc<Engine> {
    asking_engine(store, providers, catalog, config).0
}

/// [`test_engine`], with what the researcher agreed to, to be changed.
pub(super) fn asking_engine(
    store: Arc<dyn JobStore>,
    providers: Vec<Arc<dyn Provider>>,
    catalog: kalamu_catalog::Catalog,
    config: EngineConfig,
) -> (Arc<Engine>, Arc<crate::consent::testing::Told>) {
    let engine = Engine::new(
        store,
        providers,
        catalog,
        PromptLibrary::in_memory(),
        Arc::new(Keys),
        config,
    );
    // The researcher agreed to every provider: `tests/consent.rs` holds the refusals.
    let consents = crate::consent::testing::Told::everything(&engine);
    (engine, consents)
}

/// The settings a test's engine starts from: short waits between retries, and its folders in
/// `dir`.
pub(super) fn test_config(dir: &std::path::Path) -> EngineConfig {
    EngineConfig {
        base_delay: Duration::from_millis(5),
        app_version: "test".into(),
        listening_cache: dir.join("listening"),
        snapshots: dir.join("snapshots"),
        ..EngineConfig::default()
    }
}
