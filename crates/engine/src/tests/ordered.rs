//! A document of image files read as its pages (#52): read in its order, written as one
//! document, and never read again because a page moved.

use std::io::Cursor;

use image::{DynamicImage, ImageFormat, RgbImage};
use kalamu_core::PieceRef;
use kalamu_core::fingerprint::sha256_hex;

use super::*;

/// Reads page images only, and answers with which image it was sent: the first characters of
/// its bytes' hash, so a test can tell which file each page of the document was.
pub(super) struct Eye {
    pub(super) calls: AtomicUsize,
    /// Pages stopped part-way the first time they are sent, as a pause would.
    stop_once: Mutex<Vec<u32>>,
}

#[async_trait]
impl Provider for Eye {
    fn id(&self) -> ProviderId {
        ProviderId::new("eye")
    }

    fn accepted_inputs(&self, _task: Task) -> &'static [&'static str] {
        &["image/png"]
    }

    async fn process(
        &self,
        _key: &ApiKey,
        request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let input = request.input;
        assert_eq!(input.mime, "image/png", "a page arrives as its image");
        let PieceRef::Page { number, .. } = input.piece else {
            return Err(ProviderError::Other("not a page".into()));
        };
        {
            let mut stop = self.stop_once.lock().unwrap_or_else(|p| p.into_inner());
            if let Some(at) = stop.iter().position(|n| *n == number) {
                stop.remove(at);
                return Err(ProviderError::Interrupted);
            }
        }
        Ok(ProcessOutput {
            text: format!("read {}", &sha256_hex(&input.bytes)[..8]),
            ..ProcessOutput::default()
        })
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        Ok(Vec::new())
    }
}

pub(super) struct Pages {
    pub(super) engine: Arc<Engine>,
    pub(super) eye: Arc<Eye>,
    pub(super) store: Arc<SqliteStore>,
    pub(super) dir: tempfile::TempDir,
}

pub(super) fn pages() -> Pages {
    let store = Arc::new(SqliteStore::in_memory().unwrap_or_else(|_| panic!("store")));
    let eye = Arc::new(Eye {
        calls: AtomicUsize::new(0),
        stop_once: Mutex::new(Vec::new()),
    });
    let dir = tempfile::tempdir().unwrap_or_else(|_| panic!("tempdir"));
    let engine = Engine::new(
        store.clone(),
        vec![eye.clone()],
        kalamu_catalog::Catalog::bundled(),
        PromptLibrary::in_memory(),
        Arc::new(Keys),
        EngineConfig {
            max_attempts: 2,
            base_delay: Duration::from_millis(5),
            app_version: "test".into(),
            listening_cache: dir.path().join("listening"),
            snapshots: dir.path().join("snapshots"),
            ..EngineConfig::default()
        },
    );
    Pages {
        engine,
        eye,
        store,
        dir,
    }
}

fn png(width: u32) -> Vec<u8> {
    let mut out = Vec::new();
    let _ = DynamicImage::ImageRgb8(RgbImage::new(width, 1000))
        .write_to(&mut Cursor::new(&mut out), ImageFormat::Png);
    out
}

impl Pages {
    /// Image files in the folder, inspected as New job does, in the order given.
    pub(super) fn images(&self, names: &[&str]) -> Vec<SourceFile> {
        names
            .iter()
            .enumerate()
            .map(|(i, name)| {
                let path = self.dir.path().join(name);
                std::fs::write(&path, png(700 + i as u32)).unwrap_or_else(|e| panic!("{e}"));
                kalamu_media::inspect(&path, None).unwrap_or_else(|e| panic!("inspect: {e}"))
            })
            .collect()
    }

    pub(super) fn job(&self, document: SourceFile) -> Job {
        self.engine
            .create_job(NewJob {
                name: "Letters".into(),
                task: Task::TextExtraction,
                sources: vec![document],
                setups: vec![SetupRequest {
                    question_set: None,
                    provider: ProviderId::new("eye"),
                    model: "eye-1".into(),
                    preset_id: None,
                    label: None,
                    options: Default::default(),
                    merge: None,
                }],
                settings: Default::default(),
                output: OutputSettings {
                    formats: vec![ExportFormat::Txt, ExportFormat::Markdown],
                    ..Default::default()
                },
            })
            .unwrap_or_else(|e| panic!("create job: {e}"))
    }

    pub(super) async fn run(&self, id: JobId) -> JobStatus {
        let mut events = self.engine.subscribe();
        self.engine
            .start(id)
            .unwrap_or_else(|e| panic!("start: {e}"));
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

    pub(super) fn read(&self, name: &str) -> String {
        std::fs::read_to_string(self.dir.path().join(name)).unwrap_or_default()
    }
}

/// What the model answers for a file.
fn answer(file: &SourceFile) -> String {
    format!("read {}", &file.sha256[..8])
}

#[tokio::test]
async fn a_document_of_images_is_read_in_order_and_a_page_moved_is_not_read_again() {
    let p = pages();
    let files = p.images(&["page 10.png", "page 2.png", "page 1.png"]);
    let (ten, two, one) = (&files[0], &files[1], &files[2]);
    let made = p
        .engine
        .image_document("Letters 1923", &files)
        .unwrap_or_else(|e| panic!("{e}"));
    let order: Vec<&str> = made
        .source
        .pages
        .iter()
        .map(|p| p.file_name.as_str())
        .collect();
    assert_eq!(order, ["page 1.png", "page 2.png", "page 10.png"]);
    // 3 to 9 are missing before page 10.
    assert_eq!(made.notes[2].missing_from, Some(3));

    let job = p.job(made.source.clone());
    assert_eq!(p.run(job.id).await, JobStatus::Completed);
    assert_eq!(p.eye.calls.load(Ordering::SeqCst), 3, "one call per page");
    let txt = p.read("Letters 1923.txt");
    let at = |file: &SourceFile| txt.find(&answer(file)).unwrap_or(usize::MAX);
    assert!(at(one) < at(two) && at(two) < at(ten), "{txt}");
    let md = p.read("Letters 1923.md");
    assert!(md.contains(&answer(ten)), "{md}");

    // Page 10 moved to the front: a new order, the same pages.
    let mut moved = made.source.clone();
    let last = moved.pages.remove(2);
    moved.pages.insert(0, last);
    moved.id = kalamu_core::SourceId::new();
    let again = p.job(moved);
    assert_ne!(
        again.sources[0].sha256, job.sources[0].sha256,
        "another order"
    );
    assert_eq!(p.run(again.id).await, JobStatus::Completed);
    assert_eq!(
        p.eye.calls.load(Ordering::SeqCst),
        3,
        "no page is read again because it moved"
    );
    let pieces = p.store.pieces(again.id).unwrap_or_default();
    assert!(pieces.iter().all(|s| s.status == PieceStatus::Cached));
    // A second job on the same document: its files carry its set-up's label, the first job's
    // are kept.
    assert!(again.output.labelled);
    let base = format!("Letters 1923.{}", again.setups[0].label);
    let txt = p.read(&format!("{base}.txt"));
    let at = |file: &SourceFile| txt.find(&answer(file)).unwrap_or(usize::MAX);
    assert!(at(ten) < at(one) && at(one) < at(two), "{txt}");

    // provenance.json records the pages in the order read, each with its file and hash.
    let provenance: serde_json::Value =
        serde_json::from_str(&p.read(&format!("{base}.provenance.json")))
            .unwrap_or_else(|e| panic!("{e}"));
    let recorded = &provenance["source"]["pages"];
    assert_eq!(recorded[0]["page"], 1);
    assert_eq!(recorded[0]["file_name"], "page 10.png");
    assert_eq!(recorded[0]["sha256"], ten.sha256.as_str());
    assert_eq!(recorded[2]["file_name"], "page 2.png");
    assert_eq!(recorded[2]["path"], two.path.as_str());
    assert_eq!(provenance["source"]["file_name"], "Letters 1923");

    // The review links each page to its original file.
    let views = p
        .engine
        .source_pieces(again.id, again.sources[0].id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(views[0].original_file.as_deref(), Some(ten.path.as_str()));
}

/// Labels typed in New job (#52) are kept with the job, settled as the engine keeps them; they
/// name the pages in the review and the files written, and read nothing again.
#[tokio::test]
async fn labels_typed_for_pages_are_kept_shown_and_written_without_reading_again() {
    let p = pages();
    let files = p.images(&["p1.png", "p2.png", "p3.png"]);
    let made = p
        .engine
        .image_document("Register", &files)
        .unwrap_or_else(|e| panic!("{e}"));
    let plain = p.job(made.source.clone());
    assert_eq!(p.run(plain.id).await, JobStatus::Completed);
    assert_eq!(p.eye.calls.load(Ordering::SeqCst), 3);

    let mut labelled = made.source.clone();
    labelled.id = kalamu_core::SourceId::new();
    labelled.pages[0].label = Some("  f. 12v\n".into());
    labelled.pages[1].label = Some("f. 13r".into());
    labelled.pages[2].label = Some("   ".into());
    let job = p.job(labelled);
    let kept: Vec<Option<&str>> = job.sources[0]
        .pages
        .iter()
        .map(|p| p.label.as_deref())
        .collect();
    assert_eq!(kept, [Some("f. 12v"), Some("f. 13r"), None]);
    assert_eq!(
        job.sources[0].sha256, plain.sources[0].sha256,
        "a label is not part of what the document is"
    );
    assert_eq!(p.run(job.id).await, JobStatus::Completed);
    assert_eq!(
        p.eye.calls.load(Ordering::SeqCst),
        3,
        "labelling pages reads nothing again"
    );

    let views = p
        .engine
        .source_pieces(job.id, job.sources[0].id)
        .unwrap_or_else(|e| panic!("{e}"));
    let shown: Vec<Option<&str>> = views.iter().map(|v| v.page_label.as_deref()).collect();
    assert_eq!(shown, [Some("f. 12v"), Some("f. 13r"), None]);

    let txt = p.read(&format!("Register.{}.txt", job.setups[0].label));
    assert!(txt.contains("--- f. 12v ---"), "{txt}");
    assert!(txt.contains("--- Page 3 ---"), "{txt}");
}

#[tokio::test]
async fn a_page_read_alone_before_is_not_read_again_in_a_document() {
    let p = pages();
    let files = p.images(&["f1.png", "f2.png"]);
    // The first file read on its own, as a separate document.
    let alone = p.job(files[0].clone());
    assert_eq!(p.run(alone.id).await, JobStatus::Completed);
    let made = p
        .engine
        .image_document("Folder", &files)
        .unwrap_or_else(|e| panic!("{e}"));
    let job = p.job(made.source);
    assert_eq!(p.run(job.id).await, JobStatus::Completed);
    assert_eq!(
        p.eye.calls.load(Ordering::SeqCst),
        2,
        "only the second file is new"
    );
    // Unnamed, a document takes its folder's name.
    let unnamed = p
        .engine
        .image_document("  ", &files)
        .unwrap_or_else(|e| panic!("{e}"));
    let folder = p
        .dir
        .path()
        .file_name()
        .map(|n| n.to_string_lossy().into_owned());
    assert_eq!(Some(unnamed.source.file_name), folder);
}

#[tokio::test]
async fn a_document_stopped_part_way_resumes_with_the_pages_not_yet_read() {
    let p = pages();
    p.eye
        .stop_once
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .push(2);
    let files = p.images(&["a1.png", "a2.png", "a3.png"]);
    let made = p
        .engine
        .image_document("Diary", &files)
        .unwrap_or_else(|e| panic!("{e}"));
    let job = p.job(made.source);
    assert_eq!(p.run(job.id).await, JobStatus::Paused);
    let pieces = p.store.pieces(job.id).unwrap_or_default();
    assert_eq!(count(&pieces, PieceStatus::Pending), 1);
    // The manifest is the job's: read back from the store as it was made.
    let stored = p.store.job(job.id).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(stored.sources, job.sources);
    let before = p.eye.calls.load(Ordering::SeqCst);
    assert_eq!(p.run(job.id).await, JobStatus::Completed);
    assert_eq!(
        p.eye.calls.load(Ordering::SeqCst),
        before + 1,
        "only the page stopped is sent again"
    );
    let txt = p.read("Diary.txt");
    assert!(files.iter().all(|f| txt.contains(&answer(f))), "{txt}");
}

#[tokio::test]
async fn a_missing_or_replaced_page_fails_alone_and_is_named() {
    let p = pages();
    let files = p.images(&["s1.png", "s2.png", "s3.png"]);
    let made = p
        .engine
        .image_document("Box", &files)
        .unwrap_or_else(|e| panic!("{e}"));
    std::fs::write(p.dir.path().join("s2.png"), png(1200)).unwrap_or_else(|e| panic!("{e}"));
    std::fs::remove_file(p.dir.path().join("s3.png")).unwrap_or_else(|e| panic!("{e}"));
    let job = p.job(made.source);
    assert_eq!(p.run(job.id).await, JobStatus::CompletedWithErrors);
    let pieces = p.store.pieces(job.id).unwrap_or_default();
    assert_eq!(count(&pieces, PieceStatus::Done), 1);
    let error = |i: usize| pieces[i].error.clone().unwrap_or_default();
    assert!(
        error(1).contains("s2.png") && error(1).contains("changed"),
        "{}",
        error(1)
    );
    assert!(error(2).contains("s3.png"), "{}", error(2));
    // A page that could not be cut is worded by the interface from media's id, named.
    let named = |i: usize| {
        let reason = pieces[i].reason.clone().unwrap_or_else(|| panic!("an id"));
        let file = reason.params.and_then(|p| p.get("file").cloned());
        (reason.id, file)
    };
    assert_eq!(
        named(1),
        ("media.page_changed".to_string(), Some("s2.png".to_string()))
    );
    assert_eq!(
        named(2),
        ("media.read".to_string(), Some("s3.png".to_string()))
    );
    assert_eq!(
        p.eye.calls.load(Ordering::SeqCst),
        1,
        "nothing sent for them"
    );
    // The document is still written, the pages not read marked in it.
    let txt = p.read("Box.txt");
    assert!(
        txt.contains(&answer(&files[0])) && txt.contains("[Not read"),
        "{txt}"
    );
    // The originals are left as they are.
    assert!(p.dir.path().join("s1.png").is_file());
}

#[test]
fn an_analysis_of_a_document_of_images_is_refused() {
    let p = pages();
    let files = p.images(&["x1.png", "x2.png"]);
    let made = p
        .engine
        .image_document("X", &files)
        .unwrap_or_else(|e| panic!("{e}"));
    let refused = p.engine.create_job(NewJob {
        name: "X".into(),
        task: Task::Analysis,
        sources: vec![made.source],
        setups: vec![SetupRequest {
            question_set: None,
            provider: ProviderId::new("eye"),
            model: "eye-1".into(),
            preset_id: None,
            label: None,
            options: Default::default(),
            merge: None,
        }],
        settings: Default::default(),
        output: Default::default(),
    });
    assert!(matches!(refused, Err(EngineError::UnsupportedSource(_))));
}

/// Records (#171) read a document of images page by page, as an extraction does: one call per
/// page, each keyed by its own file.
#[tokio::test]
async fn records_read_a_document_of_images_page_by_page() {
    let p = pages();
    let files = p.images(&["r1.png", "r2.png"]);
    let made = p
        .engine
        .image_document("Register", &files)
        .unwrap_or_else(|e| panic!("{e}"));
    let job = p
        .engine
        .create_job(NewJob {
            name: "Register".into(),
            task: Task::Analysis,
            sources: vec![made.source],
            setups: vec![SetupRequest {
                question_set: None,
                provider: ProviderId::new("eye"),
                model: "eye-1".into(),
                preset_id: Some("analysis.register".into()),
                label: None,
                options: Default::default(),
                merge: None,
            }],
            settings: Default::default(),
            output: Default::default(),
        })
        .unwrap_or_else(|e| panic!("{e}"));
    let mut events = p.engine.subscribe();
    p.engine.start(job.id).unwrap_or_else(|e| panic!("{e}"));
    loop {
        match tokio::time::timeout(Duration::from_secs(10), events.recv()).await {
            Ok(Ok(ProgressEvent::JobFinished { job_id, .. })) if job_id == job.id => break,
            Ok(Ok(_)) => {}
            other => panic!("no JobFinished event: {other:?}"),
        }
    }
    assert_eq!(p.eye.calls.load(Ordering::SeqCst), 2, "one call per page");
    let pieces = p.store.pieces(job.id).unwrap_or_default();
    assert!(
        pieces
            .iter()
            .all(|s| matches!(s.piece, PieceRef::Page { .. }))
    );
}

/// A volume fetched from a library (#286): its pages in the manifest's order whatever their
/// names, each with the canvas's label, read once, and provenance naming the manifest and
/// each canvas. Its files lie in the data folder, so its results need a folder of their own.
#[tokio::test]
async fn a_volume_from_a_library_keeps_the_manifests_order_and_names_each_canvas() {
    let p = pages();
    let files = p.images(&["p0003.png", "p0001.png", "p0010.png"]);
    let manifest = "https://iiif.example.org/iiif/register/manifest.json";
    let made = p
        .engine
        .library_document(
            "Register, 1904",
            files
                .iter()
                .zip(["f. 2r", "", "f. 9v"])
                .enumerate()
                .map(|(i, (source, label))| crate::LibraryPage {
                    source: source.clone(),
                    label: Some(label.to_string()),
                    origin: kalamu_core::PageOrigin {
                        manifest: manifest.into(),
                        canvas: format!("{manifest}/canvas/{i}"),
                        index: i as u32 + 1,
                        image: format!(
                            "https://iiif.example.org/iiif/p{i}/full/3000,/0/default.jpg"
                        ),
                        fetched_at: kalamu_core::Timestamp(1),
                        label: None,
                    },
                })
                .collect(),
        )
        .unwrap_or_else(|e| panic!("{e}"));
    let order: Vec<&str> = made
        .source
        .pages
        .iter()
        .map(|p| p.file_name.as_str())
        .collect();
    assert_eq!(
        order,
        ["p0003.png", "p0001.png", "p0010.png"],
        "the manifest's order"
    );
    // The canvas's label is kept where the page came from, offered in New job, and names the
    // page only once the researcher takes it (#52).
    let labels: Vec<Option<&str>> = made
        .source
        .pages
        .iter()
        .map(|p| p.origin.as_ref().and_then(|o| o.label.as_deref()))
        .collect();
    assert_eq!(labels, [Some("f. 2r"), None, Some("f. 9v")]);
    assert!(made.source.pages.iter().all(|p| p.own_label().is_none()));
    assert_eq!(made.source.library_manifest(), Some(manifest));

    // Beside its sources would be the data folder: refused.
    let beside = p.engine.create_job(NewJob {
        name: "Register".into(),
        task: Task::TextExtraction,
        sources: vec![made.source.clone()],
        setups: vec![SetupRequest {
            question_set: None,
            provider: ProviderId::new("eye"),
            model: "eye-1".into(),
            preset_id: None,
            label: None,
            options: Default::default(),
            merge: None,
        }],
        settings: Default::default(),
        output: OutputSettings::default(),
    });
    assert!(
        matches!(beside, Err(EngineError::LinkNeedsFolder)),
        "{beside:?}"
    );

    let out = p.dir.path().join("results");
    let job = p
        .engine
        .create_job(NewJob {
            name: "Register".into(),
            task: Task::TextExtraction,
            sources: vec![made.source.clone()],
            setups: vec![SetupRequest {
                question_set: None,
                provider: ProviderId::new("eye"),
                model: "eye-1".into(),
                preset_id: None,
                label: None,
                options: Default::default(),
                merge: None,
            }],
            settings: Default::default(),
            output: OutputSettings {
                formats: vec![ExportFormat::Txt],
                destination: kalamu_core::OutputDestination::Folder(out.display().to_string()),
                ..Default::default()
            },
        })
        .unwrap_or_else(|e| panic!("create job: {e}"));
    assert_eq!(
        job.sources[0].pages[0].origin, made.source.pages[0].origin,
        "kept with the job"
    );
    assert_eq!(p.run(job.id).await, JobStatus::Completed);
    assert_eq!(p.eye.calls.load(Ordering::SeqCst), 3);
    let read = |name: &str| std::fs::read_to_string(out.join(name)).unwrap_or_default();
    let txt = read("Register, 1904.txt");
    let at = |file: &SourceFile| txt.find(&answer(file)).unwrap_or(usize::MAX);
    assert!(
        at(&files[0]) < at(&files[1]) && at(&files[1]) < at(&files[2]),
        "{txt}"
    );
    let provenance: serde_json::Value =
        serde_json::from_str(&read("Register, 1904.provenance.json"))
            .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(provenance["source"]["url"], manifest);
    let recorded = &provenance["source"]["pages"];
    // The canvas's label recorded where the page came from; the page has none of its own.
    assert_eq!(recorded[0]["origin"]["label"], "f. 2r");
    assert!(recorded[0].get("label").is_none());
    assert!(!txt.contains("f. 2r"), "named by its number: {txt}");
    assert_eq!(
        recorded[2]["origin"]["canvas"],
        format!("{manifest}/canvas/2")
    );
    assert_eq!(recorded[2]["origin"]["index"], 3);
    assert_eq!(
        recorded[1]["origin"]["image"],
        "https://iiif.example.org/iiif/p1/full/3000,/0/default.jpg"
    );
}
