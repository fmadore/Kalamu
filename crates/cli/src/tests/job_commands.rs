//! The jobs' own commands beside `run` and `resume`: a folder walked as New job walks it, an
//! estimate that makes and sends nothing, failed pieces retried with the refusals of `resume`,
//! a job renamed, deleted, its text read and one of its files exported, and a new job reading a
//! finished one's corrected text, frozen. A provider of their own stands in, which fails while
//! asked to.

use super::*;

/// Gemini, standing in: answers each page, or refuses it while `failing`, as a filter would.
struct Flaky {
    calls: AtomicU32,
    failing: AtomicBool,
}

#[async_trait::async_trait]
impl Provider for Flaky {
    fn id(&self) -> ProviderId {
        ProviderId::new("gemini")
    }

    fn accepted_inputs(&self, _task: Task) -> &'static [&'static str] {
        &["application/pdf", "text/plain", "image/png", "image/jpeg"]
    }

    async fn process(
        &self,
        _key: &ApiKey,
        request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if self.failing.load(Ordering::SeqCst) {
            return Err(ProviderError::Blocked {
                reason: "refused".into(),
                usage: None,
            });
        }
        Ok(ProcessOutput {
            text: format!("{} read a page", request.model),
            usage: Usage {
                input_tokens: 1_000,
                output_tokens: 100,
                ..Usage::default()
            },
            ..ProcessOutput::default()
        })
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        Ok(vec![MODEL.into()])
    }
}

/// The data folder of [`Folder`], with a scans folder of two letters and a stray archive, and
/// the provider that fails when asked.
pub(super) struct Desk {
    pub(super) f: Folder,
    flaky: Arc<Flaky>,
}

impl Desk {
    pub(super) fn new() -> Self {
        let f = Folder::new();
        f.agree_in_settings();
        let scans = f.dir.path().join("scans");
        std::fs::create_dir_all(scans.join("inner")).unwrap();
        // Of different lengths, so that neither is read from the other's answers.
        let pdf = |pages: usize| kalamu_media::sample_pdf(&vec![(595.0, 842.0); pages], false);
        std::fs::write(scans.join("b.pdf"), pdf(2)).unwrap();
        std::fs::write(scans.join("inner").join("a.pdf"), pdf(3)).unwrap();
        std::fs::write(scans.join("letters.zip"), b"zip").unwrap();
        Self {
            f,
            flaky: Arc::new(Flaky {
                calls: AtomicU32::new(0),
                failing: AtomicBool::new(false),
            }),
        }
    }

    pub(super) fn scans(&self) -> PathBuf {
        self.f.dir.path().join("scans")
    }

    pub(super) fn shell(&self) -> Shell {
        Shell::assemble(
            self.f.data(),
            None,
            Wiring {
                providers: Some(vec![self.flaky.clone()]),
                keys: Arc::new(CliKeys::given(&[("gemini", "test-key")])),
            },
        )
        .unwrap()
    }

    pub(super) fn calls(&self) -> u32 {
        self.flaky.calls.load(Ordering::SeqCst)
    }

    /// *Letters* on `files`, results in the folder of results.
    pub(super) fn run(&self, files: Vec<PathBuf>) -> RunAsked {
        RunAsked {
            pipeline: "letters".into(),
            files,
            out: Some(self.f.results()),
            ..RunAsked::default()
        }
    }

    /// The one job there is.
    pub(super) fn job(&self, shell: &Shell) -> kalamu_core::Job {
        let jobs = shell.engine.jobs().unwrap();
        assert_eq!(jobs.len(), 1, "{jobs:?}");
        shell.engine.job(jobs[0].id).unwrap()
    }

    /// `source` made a document of a project kept on this computer, as the app keeps one.
    pub(super) fn kept_here(
        &self,
        shell: &Shell,
        source: kalamu_core::SourceFile,
    ) -> kalamu_projects::Projects {
        let projects = kalamu_projects::Projects::new(shell.store.clone(), shell.store.clone());
        let project = projects.create("Entretiens", "").unwrap().id;
        projects.add_documents(project, vec![source], None).unwrap();
        projects.set_kept_here(project, true).unwrap();
        projects
    }
}

fn resume_of(job: &kalamu_core::Job) -> ResumeAsked {
    ResumeAsked {
        job: job.id.to_string()[..8].into(),
        ..ResumeAsked::default()
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_folder_is_walked_as_new_job_walks_it_and_what_it_cannot_read_is_set_aside() {
    let d = Desk::new();
    let shell = d.shell();
    let code = commands::run(&shell, d.run(vec![d.scans()]), OUT)
        .await
        .unwrap();
    assert_eq!(code, Code::Done);
    let job = d.job(&shell);
    // Each folder's entries in order, the archive left out.
    let names: Vec<&str> = job.sources.iter().map(|s| s.file_name.as_str()).collect();
    assert_eq!(names, ["b.pdf", "a.pdf"]);
    assert_eq!(d.calls(), 5);

    // A folder with nothing the task reads, or a path that is not there, makes nothing.
    let empty = d.f.dir.path().join("empty");
    std::fs::create_dir_all(&empty).unwrap();
    let refused = commands::run(&shell, d.run(vec![empty]), OUT).await;
    assert!(matches!(refused, Err(CliError::Usage(_))), "{refused:?}");
    let missing = d.f.dir.path().join("nowhere.pdf");
    let refused = commands::run(&shell, d.run(vec![missing]), OUT).await;
    assert!(
        matches!(refused, Err(ref e) if e.code() == Code::NotFound),
        "{refused:?}"
    );
    assert_eq!(shell.engine.jobs().unwrap().len(), 1);
    assert_eq!(d.calls(), 5);
}

/// On macOS every file's name is UTF-8.
#[cfg(target_os = "linux")]
#[tokio::test(flavor = "multi_thread")]
async fn a_name_that_is_not_utf8_is_refused_by_itself_and_in_a_folder() {
    use std::os::unix::ffi::OsStrExt;
    let d = Desk::new();
    let shell = d.shell();
    let named = d.scans().join(std::ffi::OsStr::from_bytes(b"caf\xe9.pdf"));
    std::fs::copy(d.f.letter(), &named).unwrap();
    for asked in [named, d.scans()] {
        let refused = commands::run(&shell, d.run(vec![asked]), OUT).await;
        assert!(
            matches!(&refused, Err(CliError::Usage(why)) if why.contains("not written in UTF-8")),
            "{refused:?}"
        );
    }
    assert!(shell.engine.jobs().unwrap().is_empty());
    assert_eq!(d.calls(), 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_dry_run_makes_nothing_and_sends_nothing_but_is_refused_a_kept_project() {
    let d = Desk::new();
    // Without the consent saved in Settings: an estimate needs none.
    std::fs::remove_file(d.f.data().join("settings.json")).unwrap();
    let shell = d.shell();
    let asked = || RunAsked {
        dry_run: true,
        ..d.run(vec![d.scans()])
    };
    assert_eq!(
        commands::run(&shell, asked(), OUT).await.unwrap(),
        Code::Done
    );
    assert!(shell.engine.jobs().unwrap().is_empty());
    assert_eq!(d.calls(), 0);

    let (source, _) = shell
        .engine
        .inspect(&[d.scans().join("b.pdf")])
        .pop()
        .unwrap()
        .unwrap();
    d.kept_here(&shell, source);
    let refused = commands::run(&shell, asked(), OUT).await;
    assert!(
        matches!(refused, Err(ref e) if e.code() == Code::KeptHere),
        "{refused:?}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn failed_pieces_are_retried_with_the_refusals_of_resume() {
    let d = Desk::new();
    let shell = d.shell();
    d.flaky.failing.store(true, Ordering::SeqCst);
    let code = commands::run(&shell, d.run(vec![d.f.letter()]), OUT)
        .await
        .unwrap();
    assert_eq!(code, Code::Unfinished);
    let job = d.job(&shell);
    assert_eq!(
        jobs::summary(&shell.engine, job.id).unwrap().pieces_failed,
        3
    );
    let tried = d.calls();

    // Its letter now a document of a project kept on this computer: refused, nothing put back.
    let projects = d.kept_here(&shell, job.sources[0].clone());
    let refused = commands::retry(&shell, resume_of(&job), OUT).await;
    assert!(
        matches!(refused, Err(ref e) if e.code() == Code::KeptHere),
        "{refused:?}"
    );
    assert_eq!(d.calls(), tried);
    assert_eq!(
        jobs::summary(&shell.engine, job.id).unwrap().pieces_failed,
        3
    );
    let kept = projects.list().unwrap().remove(0).project.id;
    projects.set_kept_here(kept, false).unwrap();

    d.flaky.failing.store(false, Ordering::SeqCst);
    let code = commands::retry(&shell, resume_of(&job), OUT).await.unwrap();
    assert_eq!(code, Code::Done);
    assert_eq!(d.calls(), tried + 3);
    let done = jobs::summary(&shell.engine, job.id).unwrap();
    assert_eq!((done.status, done.pieces_failed), (JobStatus::Completed, 0));

    // Nothing left to retry.
    let refused = commands::retry(&shell, resume_of(&job), OUT).await;
    assert!(matches!(refused, Err(CliError::Usage(_))), "{refused:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_job_is_renamed_its_text_read_one_file_exported_and_deleted_when_asked() {
    let d = Desk::new();
    let shell = d.shell();
    commands::run(&shell, d.run(vec![d.scans()]), OUT)
        .await
        .unwrap();
    let job = d.job(&shell);
    let id = &job.id.to_string()[..8];

    let refused = jobs::rename(&shell, id, "  ", OUT);
    assert!(matches!(refused, Err(CliError::Usage(_))), "{refused:?}");
    jobs::rename(&shell, id, "Lettres de 1907", OUT).unwrap();
    assert_eq!(d.job(&shell).name, "Lettres de 1907");

    // The text of the review's *Copy text*; a scan has no text of its own.
    let text = |source: Option<&str>, original: bool| {
        jobs::text(
            &shell,
            jobs::TextArgs {
                job: id.into(),
                source: source.map(Into::into),
                setup: None,
                original,
            },
            OUT,
        )
    };
    assert_eq!(text(None, false).unwrap(), Code::Done);
    assert_eq!(text(Some("A.PDF"), false).unwrap(), Code::Done);
    let refused = text(Some("c.pdf"), false);
    assert!(
        matches!(refused, Err(ref e) if e.code() == Code::NotFound),
        "{refused:?}"
    );
    let refused = text(Some("a.pdf"), true);
    assert!(matches!(refused, Err(CliError::Usage(_))), "{refused:?}");
    let a = job.sources.iter().find(|s| s.file_name == "a.pdf").unwrap();
    assert_eq!(
        shell
            .engine
            .plain_text(job.id, job.setups[0].id, a.id, None)
            .unwrap(),
        "--- Page 1 ---\n\ngemini-helium read a page\n\n--- Page 2 ---\n\ngemini-helium read a page\n\n--- Page 3 ---\n\ngemini-helium read a page"
    );

    // One file of the job exported alone.
    let exported = d.f.dir.path().join("exported");
    let one = |replace: bool| {
        let to = jobs::ExportTo {
            folder: exported.clone(),
            replace,
        };
        jobs::export(&shell, id, "txt", &to, Some("a.pdf"), OUT)
    };
    one(false).unwrap();
    let names: Vec<String> = std::fs::read_dir(&exported)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["a.txt"]);
    // Again, over what stands there under its name: only when told to.
    let copy = exported.join("a.txt");
    std::fs::write(&copy, "with my notes").unwrap();
    let refused = one(false);
    assert!(
        matches!(&refused, Err(CliError::Usage(why)) if why.contains("a.txt") && why.contains("--replace")),
        "{refused:?}"
    );
    assert_eq!(std::fs::read_to_string(&copy).unwrap(), "with my notes");
    one(true).unwrap();
    assert!(
        std::fs::read_to_string(&copy)
            .unwrap()
            .contains("read a page")
    );

    // Not deleted without --yes when no one can be asked; deleted with it.
    let delete = |yes: bool| jobs::DeleteArgs {
        jobs: vec![id.to_string()],
        yes,
    };
    let refused = jobs::delete(&shell, delete(false), OUT).await;
    assert!(matches!(refused, Err(CliError::Usage(_))), "{refused:?}");
    assert_eq!(shell.engine.jobs().unwrap().len(), 1);
    jobs::delete(&shell, delete(true), OUT).await.unwrap();
    assert!(shell.engine.jobs().unwrap().is_empty());
    // What it wrote stays.
    assert!(read_all(&d.f.results()).contains("read a page"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_new_job_reads_a_finished_ones_corrected_text_frozen() {
    let d = Desk::new();
    let shell = d.shell();
    commands::run(&shell, d.run(vec![d.f.letter()]), OUT)
        .await
        .unwrap();
    let first = d.job(&shell);
    shell
        .engine
        .save_correction(kalamu_core::Correction {
            job_id: first.id,
            setup_id: first.setups[0].id,
            source_id: first.sources[0].id,
            index: 0,
            text: Some("Mon cher ami, corrigé".into()),
            fields: None,
            reviewed: false,
            updated_at: Timestamp::now(),
        })
        .unwrap();
    let mut pipelines = PipelineLibrary::open(&d.f.data().join("pipelines")).unwrap();
    pipelines
        .save(Pipeline {
            id: String::new(),
            name: "Corrections".into(),
            task: Task::TextCorrection,
            setups: vec![SetupRequest {
                question_set: None,
                provider: ProviderId::new("gemini"),
                model: MODEL.into(),
                preset_id: None,
                label: None,
                options: Default::default(),
                merge: None,
            }],
            settings: Default::default(),
            formats: vec![ExportFormat::Txt],
            destination: OutputDestination::BesideSources,
            updated_at: Timestamp::now(),
        })
        .unwrap();
    // The shell reads the pipelines when it is made.
    let shell = d.shell();
    let asked = || RunAsked {
        pipeline: "corrections".into(),
        text_of: Some(commands::TextOf {
            job: first.id.to_string()[..8].into(),
            setup: None,
            source: None,
        }),
        out: Some(d.f.dir.path().join("corrected")),
        ..RunAsked::default()
    };
    let code = commands::run(&shell, asked(), OUT).await.unwrap();
    assert_eq!(code, Code::Done);
    let second = shell
        .engine
        .jobs()
        .unwrap()
        .into_iter()
        .find(|j| j.id != first.id)
        .unwrap();
    let second = shell.engine.job(second.id).unwrap();
    let source = &second.sources[0];
    assert_eq!(
        source.derived_from.as_ref().map(|d| d.job_id),
        Some(first.id),
        "read from the first job's text"
    );
    let frozen = std::fs::read_to_string(&source.path).unwrap();
    assert!(frozen.contains("Mon cher ami, corrigé"), "{frozen}");

    // The letter kept on this computer: its frozen text may not leave it either.
    d.kept_here(&shell, first.sources[0].clone());
    let calls = d.calls();
    let refused = commands::run(&shell, asked(), OUT).await;
    assert!(
        matches!(refused, Err(ref e) if e.code() == Code::KeptHere),
        "{refused:?}"
    );
    assert_eq!(d.calls(), calls);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_photographs_saved_preparation_is_read_into_the_job() {
    let d = Desk::new();
    let shell = d.shell();
    let photo = d.f.dir.path().join("page.png");
    let mut png = Vec::new();
    image::DynamicImage::ImageRgb8(image::RgbImage::new(1200, 1600))
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();
    std::fs::write(&photo, png).unwrap();
    // Turned once in the app's *Turn or crop…*, kept for the next job.
    let (source, _) = shell.engine.inspect(&[&photo]).pop().unwrap().unwrap();
    let turned = kalamu_core::Preparation {
        turns: 1,
        ..Default::default()
    };
    shell.engine.save_preparation(&source, 1, turned).unwrap();
    let asked = RunAsked {
        dry_run: true,
        ..d.run(vec![photo.clone()])
    };
    commands::run(&shell, asked, OUT).await.unwrap();
    let code = commands::run(&shell, d.run(vec![photo]), OUT)
        .await
        .unwrap();
    assert_eq!(code, Code::Done);
    let job = d.job(&shell);
    assert_eq!(
        job.sources[0].preparation(1).copied(),
        Some(turned),
        "frozen into the job as kept"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn quality_warnings_are_collected_by_the_engine_and_status() {
    struct WarningProvider;

    #[async_trait::async_trait]
    impl Provider for WarningProvider {
        fn id(&self) -> ProviderId {
            ProviderId::new("gemini")
        }

        fn accepted_inputs(&self, _task: Task) -> &'static [&'static str] {
            &["application/pdf", "text/plain"]
        }

        async fn process(
            &self,
            _key: &ApiKey,
            _request: ProcessRequest<'_>,
        ) -> Result<ProcessOutput, ProviderError> {
            Ok(ProcessOutput {
                text: "Transcript without speaker labels. dáлары, ۲".into(),
                warnings: vec![kalamu_core::ResultWarning::NoSpeakers],
                ..ProcessOutput::default()
            })
        }

        async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
            Ok(vec![MODEL.into()])
        }
    }

    let d = Desk::new();
    let shell = Shell::assemble(
        d.f.data(),
        None,
        Wiring {
            providers: Some(vec![Arc::new(WarningProvider)]),
            keys: Arc::new(CliKeys::given(&[("gemini", "test-key")])),
        },
    )
    .unwrap();
    let asked = RunAsked {
        pipeline: String::new(),
        choices: Choices {
            task: Some("text_extraction".into()),
            models: vec![MODEL.into()],
            languages: vec!["yo".into(), "en".into()],
            ..Choices::default()
        },
        ..d.run(vec![d.scans().join("b.pdf")])
    };
    let (_, said) = printed(commands::run(&shell, asked, OUT)).await;
    // Two for each of the PDF's two pages: what the answer lacks, and the words in letters of
    // another alphabet (#607).
    let warned: Vec<_> = said.iter().filter(|e| e["event"] == "warning").collect();
    let kinds: Vec<_> = warned.iter().map(|e| e["warning"].clone()).collect();
    assert_eq!(kinds, ["no_speakers", "other_letters"].repeat(2));
    assert_eq!(warned[1]["file"], "b.pdf");
    assert_eq!(
        warned[1]["letters"],
        serde_json::json!([
            { "alphabet": "cyrillic", "words": ["dáлары"], "more": 0 },
            { "alphabet": "arabic", "words": ["۲"], "more": 0 },
        ])
    );
    assert_eq!(
        warned[1]["message"],
        "letters from another alphabet, to check against the source: Cyrillic in “dáлары”; \
         Arabic in “۲”"
    );
    // The same with the job, when it is looked at.
    let short = &d.job(&shell).id.to_string()[..8];
    let (_, said) = printed(async { jobs::status(&shell, short, OUT) }).await;
    let shown = said[0]["warnings"].as_array().unwrap();
    assert_eq!(shown.len(), 4);
    assert_eq!(shown[1]["letters"], warned[1]["letters"]);
}

/// A page whose answer stopped before its end counts as read: the line that ends the run says that
/// something is missing, `status` too, and each such page is named (#688).
#[tokio::test(flavor = "multi_thread")]
async fn what_was_cut_off_is_counted_and_named() {
    struct Stops;

    #[async_trait::async_trait]
    impl Provider for Stops {
        fn id(&self) -> ProviderId {
            ProviderId::new("gemini")
        }

        fn accepted_inputs(&self, _task: Task) -> &'static [&'static str] {
            &["application/pdf"]
        }

        async fn process(
            &self,
            _key: &ApiKey,
            request: ProcessRequest<'_>,
        ) -> Result<ProcessOutput, ProviderError> {
            Ok(ProcessOutput {
                text: "Kankan, le 3 mai".into(),
                truncated: request.input.piece == kalamu_core::PieceRef::page(2),
                ..ProcessOutput::default()
            })
        }

        async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
            Ok(vec![MODEL.into()])
        }
    }

    let d = Desk::new();
    let shell = Shell::assemble(
        d.f.data(),
        None,
        Wiring {
            providers: Some(vec![Arc::new(Stops)]),
            keys: Arc::new(CliKeys::given(&[("gemini", "test-key")])),
        },
    )
    .unwrap();
    let asked = d.run(vec![d.scans().join("b.pdf")]);
    let (code, said) = printed(commands::run(&shell, asked, OUT)).await;
    assert_eq!(code.unwrap(), Code::Done);
    let warned: Vec<_> = said.iter().filter(|e| e["event"] == "warning").collect();
    assert_eq!(warned.len(), 1, "{warned:?}");
    assert_eq!(
        [
            &warned[0]["warning"],
            &warned[0]["reason"],
            &warned[0]["piece"]
        ],
        ["truncated", "limit", "2"]
    );
    let summary = jobs::summary(&shell.engine, d.job(&shell).id).unwrap();
    assert_eq!(jobs::not_whole(&summary), "0 failed, 1 cut off");
    let whole = kalamu_core::JobSummary {
        pieces_failed: 2,
        pieces_truncated: 0,
        ..summary
    };
    assert_eq!(jobs::not_whole(&whole), "2 failed");
}

/// ALTO asked for and written for one of two models, or for none of the files: the command line
/// says for whom it is not, as the job's page does (#607).
#[tokio::test(flavor = "multi_thread")]
async fn a_format_left_out_for_want_of_positions_is_said() {
    use serde_json::json;
    const OTHER: &str = "gemini-4-carbon";
    let d = Desk::new();
    let shell = d.shell();
    // The first model reports where its text sits on the page, the other does not.
    let mut catalog = kalamu_catalog::Catalog::clone(&shell.engine.catalog());
    for model in catalog.models.iter_mut().filter(|m| m.id == MODEL) {
        model.layout = true;
    }
    shell.engine.set_catalog(catalog);
    let asked = |task: &str, models: &[&str], file: PathBuf| RunAsked {
        pipeline: String::new(),
        choices: Choices {
            task: Some(task.into()),
            models: models.iter().map(|m| (*m).into()).collect(),
            formats: vec!["txt".into(), "alto".into()],
            ..Choices::default()
        },
        ..d.run(vec![file])
    };
    let not_written = |said: &[serde_json::Value]| -> Vec<serde_json::Value> {
        let named = |line: &&serde_json::Value| line["event"] == "not_written";
        said.iter().filter(named).cloned().collect()
    };

    let compared = asked("text_extraction", &[MODEL, OTHER], d.scans().join("b.pdf"));
    let (_, said) = printed(commands::run(&shell, compared, OUT)).await;
    let job = d.job(&shell);
    let other = &job.setups[1].label;
    let left = json!({ "formats": ["alto"], "setups": [other], "files": [] });
    let mut line = left.clone();
    line["event"] = json!("not_written");
    assert_eq!(not_written(&said), [line]);
    let id = job.id.to_string();
    let (_, said) = printed(async { jobs::status(&shell, &id, OUT) }).await;
    assert_eq!(said[0]["not_written"], left);
    let left = shell.engine.unplaced(&job).unwrap();
    assert_eq!(
        jobs::unplaced_words(&job, &left),
        format!("No alto from {other}: this model does not report where its text sits on the page")
    );

    // A text that came without its place gives a correction none to write at all.
    let letter = d.f.dir.path().join("letter.txt");
    std::fs::write(&letter, "Kankan, le 3 mai.").unwrap();
    let corrected = asked("text_correction", &[OTHER], letter);
    let (_, said) = printed(commands::run(&shell, corrected, OUT)).await;
    assert_eq!(
        not_written(&said),
        [json!({ "event": "not_written", "formats": ["alto"], "setups": [], "files": [] })]
    );
}
