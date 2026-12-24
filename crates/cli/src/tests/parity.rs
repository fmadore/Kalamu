//! Final command-line parity gaps (#345): `run --pipeline-file`, `run --units`,
//! `run --as-one-document [--document-name] [--first-label]`, and the remaining New job set-up
//! options (`--label`, `--vocabulary`, `--vocabulary-file`, `--translate`, `--diarize`,
//! `--no-diarize`, `--no-timestamps`, `--speakers`, `--page-before`, `--with-page`).

use kalamu_core::JobStore;

use super::*;
use crate::commands::UnitsOf;

struct ParityProvider;

#[async_trait::async_trait]
impl Provider for ParityProvider {
    fn id(&self) -> ProviderId {
        ProviderId::new("gemini")
    }

    fn accepted_inputs(&self, _task: Task) -> &'static [&'static str] {
        &[
            "application/pdf",
            "image/png",
            "image/jpeg",
            "text/plain",
            "audio/mpeg",
        ]
    }

    async fn process(
        &self,
        _key: &ApiKey,
        request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        Ok(ProcessOutput {
            text: format!(
                "Read {} ({:?})",
                request.input.file_name, request.input.piece
            ),
            usage: Usage {
                input_tokens: 100,
                output_tokens: 20,
                ..Usage::default()
            },
            ..ProcessOutput::default()
        })
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        Ok(vec![MODEL.into(), "gemini-transcribe-1".into()])
    }
}

fn make_shell(f: &Folder) -> Shell {
    f.agree_in_settings();
    Shell::assemble(
        f.data(),
        None,
        Wiring {
            providers: Some(vec![Arc::new(ParityProvider)]),
            keys: Arc::new(CliKeys::given(&[("gemini", "test-key")])),
        },
    )
    .unwrap()
}

fn write_png(path: &Path) {
    let mut bytes = Vec::new();
    image::DynamicImage::ImageRgb8(image::RgbImage::new(600, 800))
        .write_to(
            &mut std::io::Cursor::new(&mut bytes),
            image::ImageFormat::Png,
        )
        .unwrap();
    std::fs::write(path, bytes).unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn run_from_exported_pipeline_file_without_importing() {
    let source_folder = Folder::new();
    let mut source_shell = make_shell(&source_folder);
    // Export the saved "Letters" pipeline to a JSON file.
    let export_base = source_folder.dir.path().join("shared-letters");
    let code = pipelines::export(&source_shell, "letters", &export_base, true, OUT).unwrap();
    assert_eq!(code, Code::Done);
    let json_path = export_base.with_extension("json");
    assert!(json_path.is_file());
    let _ = &mut source_shell;

    // Run directly from that JSON file in a fresh folder that has no saved "shared-letters" copy.
    let target_folder = Folder::new();
    let target_shell = make_shell(&target_folder);
    let before = target_shell.pipelines.list().len();
    let pdf_path = target_folder.dir.path().join("doc.pdf");
    std::fs::write(
        &pdf_path,
        kalamu_media::sample_pdf(&[(595.0, 842.0)], false),
    )
    .unwrap();

    let asked = RunAsked {
        pipeline_file: Some(json_path),
        files: vec![pdf_path],
        out: Some(target_folder.results()),
        ..RunAsked::default()
    };
    let code = commands::run(&target_shell, asked, OUT).await.unwrap();
    assert_eq!(code, Code::Done);
    // Running from a file must not add a pipeline entry to the user's saved library.
    assert_eq!(target_shell.pipelines.list().len(), before);
    let jobs = target_shell.engine.jobs().unwrap();
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0].status, JobStatus::Completed);
}

/// The prompt a pipeline's file brings is added once, with the first job made from it: a dry run
/// before or after leaves *Prompts* as it was, as a run refused does (#583).
#[tokio::test(flavor = "multi_thread")]
async fn a_pipeline_file_run_again_adds_its_prompt_once() {
    let from = Folder::new();
    let source = make_shell(&from);
    let base = from.dir.path().join("shared-letters");
    pipelines::export(&source, "letters", &base, true, OUT).unwrap();
    let file = base.with_extension("json");
    let mut json: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    json["presets"][0]["instructions"] = "Transcribe every line, and its number.".into();
    std::fs::write(&file, json.to_string()).unwrap();

    let to = Folder::new();
    let shell = make_shell(&to);
    let pdf = to.dir.path().join("doc.pdf");
    std::fs::write(&pdf, kalamu_media::sample_pdf(&[(595.0, 842.0)], false)).unwrap();
    let own = || {
        shell
            .engine
            .with_prompts(|p| p.list(None))
            .into_iter()
            .filter(|p| !p.builtin)
            .count()
    };
    let before = own();
    let asked = |dry_run| RunAsked {
        pipeline_file: Some(file.clone()),
        files: vec![pdf.clone()],
        out: Some(to.results()),
        dry_run,
        ..RunAsked::default()
    };
    commands::run(&shell, asked(true), OUT).await.unwrap();
    assert_eq!(own(), before);
    let gone = RunAsked {
        files: vec![to.dir.path().join("gone.pdf")],
        ..asked(false)
    };
    assert!(commands::run(&shell, gone, OUT).await.is_err());
    assert_eq!(own(), before);
    for _ in 0..2 {
        let code = commands::run(&shell, asked(false), OUT).await.unwrap();
        assert_eq!(code, Code::Done);
        assert_eq!(own(), before + 1);
    }
    commands::run(&shell, asked(true), OUT).await.unwrap();
    assert_eq!(own(), before + 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn run_as_one_document_orders_images_naturally_and_counts_labels() {
    let f = Folder::new();
    let shell = make_shell(&f);
    let dir = f.dir.path().join("folio");
    std::fs::create_dir_all(&dir).unwrap();
    let p10 = dir.join("scan_10.png");
    let p2 = dir.join("scan_2.png");
    let p1 = dir.join("scan_1.png");
    let extra_pdf = dir.join("note.pdf");
    write_png(&p10);
    write_png(&p2);
    write_png(&p1);
    std::fs::write(
        &extra_pdf,
        kalamu_media::sample_pdf(&[(595.0, 842.0)], false),
    )
    .unwrap();

    let asked = RunAsked {
        pipeline: "letters".into(),
        files: vec![p10, extra_pdf.clone(), p2, p1],
        as_one_document: true,
        document_name: Some("Register 1904".into()),
        first_label: Some("f. 1r".into()),
        out: Some(f.results()),
        ..RunAsked::default()
    };
    let code = commands::run(&shell, asked, OUT).await.unwrap();
    assert_eq!(code, Code::Done);

    let jobs = shell.engine.jobs().unwrap();
    let job = shell.engine.job(jobs[0].id).unwrap();
    // Grouped document stands where the first image was, with the PDF untouched beside it.
    assert_eq!(job.sources.len(), 2);
    assert_eq!(job.sources[0].file_name, "Register 1904");
    assert_eq!(job.sources[1].file_name, "note.pdf");
    let names: Vec<&str> = job.sources[0]
        .pages
        .iter()
        .map(|p| p.file_name.as_str())
        .collect();
    assert_eq!(names, ["scan_1.png", "scan_2.png", "scan_10.png"]);
    let labels: Vec<Option<&str>> = job.sources[0]
        .pages
        .iter()
        .map(|p| p.label.as_deref())
        .collect();
    assert_eq!(labels, [Some("f. 1r"), Some("f. 1v"), Some("f. 2r")]);

    // A single image cannot be grouped as one multi-page document.
    let err = commands::run(
        &shell,
        RunAsked {
            pipeline: "letters".into(),
            files: vec![dir.join("scan_1.png")],
            as_one_document: true,
            dry_run: true,
            ..RunAsked::default()
        },
        OUT,
    )
    .await
    .unwrap_err();
    assert!(err.to_string().contains("two images"), "{err}");
}

#[tokio::test(flavor = "multi_thread")]
async fn run_from_table_of_contents_units_freezes_selected_items() {
    let f = Folder::new();
    let shell = make_shell(&f);
    let pdf_path = f.dir.path().join("issue.pdf");
    std::fs::write(
        &pdf_path,
        kalamu_media::sample_pdf(&[(595.0, 842.0); 3], false),
    )
    .unwrap();
    let (source, _) = shell.engine.inspect(&[&pdf_path]).pop().unwrap().unwrap();
    let setup_id = kalamu_core::SetupId::new();
    let toc_job = kalamu_core::Job {
        id: kalamu_core::JobId::new(),
        name: "Issue TOC".into(),
        task: Task::Contents,
        sources: vec![source.clone()],
        setups: vec![kalamu_core::Setup {
            id: setup_id,
            label: "gemini".into(),
            provider: ProviderId::new("gemini"),
            model: MODEL.into(),
            prompt: kalamu_core::PromptSnapshot {
                preset_id: None,
                preset_name: "Contents".into(),
                template: String::new(),
                text: String::new(),
                user_prompt: String::new(),
                schema: None,
            },
            options: kalamu_core::SetupOptions::default(),
            merge: None,
            pages_cap: None,
            windows: None,
        }],
        settings: kalamu_core::JobSettings::default(),
        output: kalamu_core::OutputSettings {
            formats: vec![ExportFormat::Markdown],
            destination: OutputDestination::Folder(f.results().display().to_string()),
            ..kalamu_core::OutputSettings::default()
        },
        status: JobStatus::Completed,
        created_at: Timestamp::now(),
    };
    shell.store.create_job(&toc_job).unwrap();
    for (idx, number) in (1u32..=3).enumerate() {
        shell
            .store
            .upsert_piece(&kalamu_core::PieceState {
                job_id: toc_job.id,
                setup_id,
                source_id: source.id,
                index: idx as u32,
                piece: kalamu_core::PieceRef::page(number),
                status: kalamu_core::PieceStatus::Done,
                cache_key: None,
                alone: false,
                error: None,
                reason: None,
                attempts: 1,
                updated_at: Timestamp::now(),
            })
            .unwrap();
    }
    shell
        .engine
        .save_unit(kalamu_engine::UnitEdit {
            id: None,
            job_id: toc_job.id,
            setup_id,
            source_id: source.id,
            title: "Editorial".into(),
            pages: "1".into(),
            fields: None,
        })
        .unwrap();
    shell
        .engine
        .save_unit(kalamu_engine::UnitEdit {
            id: None,
            job_id: toc_job.id,
            setup_id,
            source_id: source.id,
            title: "Chronicle".into(),
            pages: "2-3".into(),
            fields: None,
        })
        .unwrap();

    // Run on item 2 alone ("Chronicle", pages 2-3).
    let asked = RunAsked {
        pipeline: "letters".into(),
        units_of: Some(UnitsOf {
            job: toc_job.id.to_string()[..8].into(),
            setup: None,
            source: None,
            units: vec!["2".into()],
        }),
        out: Some(f.results()),
        ..RunAsked::default()
    };
    let code = commands::run(&shell, asked, OUT).await.unwrap();
    assert_eq!(code, Code::Done);
    let jobs = shell.engine.jobs().unwrap();
    let derived = jobs
        .iter()
        .find(|j| j.id != toc_job.id)
        .expect("derived job created");
    let full = shell.engine.job(derived.id).unwrap();
    assert_eq!(full.sources.len(), 1);
    assert!(
        full.sources[0].file_name.contains("Chronicle"),
        "{:?}",
        full.sources[0].file_name
    );
    assert_eq!(full.sources[0].page_count, Some(2));
}

#[test]
fn new_job_setup_options_populate_pipeline_and_validate_task_rules() {
    let f = Folder::new();
    let shell = make_shell(&f);
    let vocab_file = f.dir.path().join("names.txt");
    std::fs::write(&vocab_file, "Ouagadougou\nBobo-Dioulasso\n").unwrap();

    // Audio transcription options: label, vocabulary + file, no-diarize, no-timestamps, speakers.
    let audio_pipe = pipelines::made(
        &shell,
        &Choices {
            task: Some("audio_transcription".into()),
            models: vec!["gemini-transcribe-1".into()],
            labels: vec!["Field French".into()],
            vocabulary: vec!["ZMO".into(), "Ouagadougou".into()],
            vocabulary_file: Some(vocab_file),
            no_diarize: true,
            no_timestamps: true,
            speakers: Some(3),
            ..Choices::default()
        },
        &[],
    )
    .unwrap();
    let s = &audio_pipe.setups[0];
    assert_eq!(s.label.as_deref(), Some("Field French"));
    assert_eq!(
        s.options.vocabulary.as_deref(),
        Some("ZMO\nOuagadougou\nBobo-Dioulasso")
    );
    assert!(!s.options.diarize);
    assert!(!s.options.timestamps);
    assert_eq!(s.options.speakers, Some(3));

    // Records `--page-before` on analysis and `--with-page` on text correction.
    let records_pipe = pipelines::made(
        &shell,
        &Choices {
            task: Some("analysis".into()),
            models: vec![MODEL.into()],
            page_before: true,
            ..Choices::default()
        },
        &[],
    )
    .unwrap();
    assert!(records_pipe.setups[0].options.page_before);

    let corr_pipe = pipelines::made(
        &shell,
        &Choices {
            task: Some("text_correction".into()),
            models: vec![MODEL.into()],
            with_page: true,
            ..Choices::default()
        },
        &[],
    )
    .unwrap();
    assert!(corr_pipe.setups[0].options.with_page);

    // Mismatched task flags are refused clearly.
    let err = pipelines::made(
        &shell,
        &Choices {
            task: Some("text_extraction".into()),
            models: vec![MODEL.into()],
            vocabulary: vec!["Kalamu".into()],
            ..Choices::default()
        },
        &[],
    )
    .unwrap_err();
    assert_eq!(err.code(), Code::Usage);

    let err = pipelines::made(
        &shell,
        &Choices {
            task: Some("text_extraction".into()),
            models: vec![MODEL.into()],
            with_page: true,
            ..Choices::default()
        },
        &[],
    )
    .unwrap_err();
    assert_eq!(err.code(), Code::Usage);
}
