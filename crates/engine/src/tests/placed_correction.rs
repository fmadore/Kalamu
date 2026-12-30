//! Corrected OCR keeping ALTO XML, PAGE XML and searchable PDF (#262):
//! - Frozen extraction snapshots keep word-placed and block-placed regions + original source;
//! - Line-for-line correction (`text_correction.keep_layout`) validates numbered lines and
//!   retries missing lines;
//! - Optional *with the page* (`with_page: true`) sends rendered page images beside OCR text,
//!   prices image tokens in `estimate()`, records `with_page` in provenance, and resumes
//!   skipping cached pages;
//! - Realignment keeps word boxes (Tesseract), keeps block boxes (Mistral OCR / LightOnOCR-3),
//!   and falls back to a whole-page estimated block when heavily rewritten.

#![allow(clippy::unwrap_used)]

use std::sync::Mutex;
use std::time::Duration;

use kalamu_core::{JobSettings, PieceRef, SetupOptions, TextLine, TextRegion, TextWord};

use super::*;

fn word(x: f32, y: f32, width: f32, text: &str) -> TextWord {
    TextWord {
        x,
        y,
        width,
        height: 0.02,
        text: text.into(),
        confidence: Some(0.92),
    }
}

fn tesseract_page(line1: &str, line2: &str) -> Vec<TextRegion> {
    let make_line = |y: f32, text: &str| {
        let words: Vec<TextWord> = text
            .split_whitespace()
            .enumerate()
            .map(|(i, w)| word(0.1 + i as f32 * 0.18, y, 0.14, w))
            .collect();
        TextLine {
            x: 0.1,
            y,
            width: 0.72,
            height: 0.02,
            words,
        }
    };
    let l1 = make_line(0.1, line1);
    let l2 = make_line(0.16, line2);
    vec![TextRegion {
        x: 0.1,
        y: 0.1,
        width: 0.72,
        height: 0.08,
        text: format!("{line1}\n{line2}"),
        lines: vec![l1, l2],
    }]
}

type Respond =
    Box<dyn Fn(&ProcessRequest<'_>, usize) -> Result<ProcessOutput, ProviderError> + Send + Sync>;

/// A fake provider that records each request's MIME & `user_prompt`, can return placed regions
/// for `TextExtraction`, and can reply with numbered lines or plain correction fields.
struct PlacedProvider {
    id: ProviderId,
    seen: Arc<Mutex<Vec<(String, String)>>>,
    respond: Respond,
    calls: AtomicUsize,
}

#[async_trait]
impl Provider for PlacedProvider {
    fn id(&self) -> ProviderId {
        self.id.clone()
    }

    fn accepted_inputs(&self, _task: Task) -> &'static [&'static str] {
        &["application/pdf", "image/png", "image/jpeg", "text/plain"]
    }

    async fn process(
        &self,
        _key: &ApiKey,
        request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        let n = self.calls.fetch_add(1, Ordering::SeqCst);
        self.seen
            .lock()
            .unwrap()
            .push((request.input.mime.clone(), request.user_prompt.to_string()));
        (self.respond)(&request, n)
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        Ok(Vec::new())
    }
}

fn numbered_answer(lines: &[(&str, &str)]) -> ProcessOutput {
    let entries = lines
        .iter()
        .map(|(id, text)| {
            vec![
                FieldAnswer {
                    key: kalamu_core::numbered::ID.into(),
                    value: FieldValue::Text((*id).into()),
                    reason: None,
                    inferred: None,
                    context: None,
                },
                FieldAnswer {
                    key: kalamu_core::numbered::TEXT.into(),
                    value: FieldValue::Text((*text).into()),
                    reason: None,
                    inferred: None,
                    context: None,
                },
            ]
        })
        .collect();
    ProcessOutput {
        text: String::new(),
        fields: vec![FieldAnswer {
            key: kalamu_core::numbered::LINES.into(),
            value: FieldValue::Entries(entries),
            reason: None,
            inferred: None,
            context: None,
        }],
        usage: Usage {
            input_tokens: 120,
            output_tokens: 40,
            ..Usage::default()
        },
        ..ProcessOutput::default()
    }
}

fn text_answer(text: &str) -> ProcessOutput {
    ProcessOutput {
        text: text.into(),
        fields: vec![FieldAnswer {
            key: kalamu_core::correction::TEXT.into(),
            value: FieldValue::Text(text.into()),
            reason: None,
            inferred: None,
            context: None,
        }],
        usage: Usage {
            input_tokens: 100,
            output_tokens: 30,
            ..Usage::default()
        },
        ..ProcessOutput::default()
    }
}

fn engine_with(dir: &std::path::Path, providers: Vec<Arc<dyn Provider>>) -> Arc<Engine> {
    test_engine(
        Arc::new(SqliteStore::in_memory().unwrap()),
        providers,
        kalamu_catalog::Catalog::bundled(),
        EngineConfig {
            concurrency: 1,
            max_attempts: 2,
            base_delay: Duration::from_millis(1),
            app_version: "test".into(),
            listening_cache: dir.join("listening"),
            snapshots: dir.join("snapshots"),
            ..EngineConfig::default()
        },
    )
}

async fn run_job(engine: &Arc<Engine>, id: JobId) -> JobStatus {
    let mut events = engine.subscribe();
    engine.start(id).unwrap();
    finished(&mut events, id).await
}

fn two_page_pdf(dir: &std::path::Path, name: &str) -> SourceFile {
    let pdf_path = dir.join(name);
    std::fs::write(
        &pdf_path,
        kalamu_media::sample_pdf(&[(612.0, 792.0), (612.0, 792.0)], false),
    )
    .unwrap();
    kalamu_media::inspect(&pdf_path, None).unwrap()
}

#[tokio::test]
async fn a_corrected_tesseract_page_keeps_word_boxes_in_alto_page_xml_and_searchable_pdf() {
    let dir = tempfile::tempdir().unwrap();
    let pdf_source = two_page_pdf(dir.path(), "letter.pdf");

    let ocr = Arc::new(PlacedProvider {
        id: ProviderId::new("tesseract"),
        seen: Arc::new(Mutex::new(Vec::new())),
        calls: AtomicUsize::new(0),
        respond: Box::new(|req, _| {
            let page = match req.input.piece {
                PieceRef::Page { number, .. } => number,
                _ => 1,
            };
            let (l1, l2) = if page == 1 {
                ("Dakar, le 3 rnai", "Le gouverneur ecrit")
            } else {
                ("Page deux rnots", "Fin du rapport")
            };
            Ok(ProcessOutput {
                text: format!("{l1}\n{l2}"),
                regions: tesseract_page(l1, l2),
                ..ProcessOutput::default()
            })
        }),
    });

    let seen_corr = Arc::new(Mutex::new(Vec::new()));
    let corr = Arc::new(PlacedProvider {
        id: ProviderId::new("gemini"),
        seen: seen_corr.clone(),
        calls: AtomicUsize::new(0),
        respond: Box::new(|req, call| {
            // First call intentionally drops line 2 to verify numbered-line retry.
            if call == 0 {
                return Ok(numbered_answer(&[("1", "Dakar, le 3 mai")]));
            }
            if req.user_prompt.contains("rnai") {
                Ok(numbered_answer(&[
                    ("1", "Dakar, le 3 mai"),
                    ("2", "Le gouverneur écrit"),
                ]))
            } else {
                Ok(numbered_answer(&[
                    ("1", "Page deux mots"),
                    ("2", "Fin du rapport"),
                ]))
            }
        }),
    });

    let engine = engine_with(dir.path(), vec![ocr, corr]);
    let extract = engine
        .create_job(NewJob {
            name: "OCR".into(),
            task: Task::TextExtraction,
            sources: vec![pdf_source],
            setups: vec![SetupRequest {
                question_set: None,
                provider: ProviderId::new("tesseract"),
                model: "tesseract-5".into(),
                preset_id: None,
                label: None,
                options: SetupOptions::default(),
                merge: None,
            }],
            settings: JobSettings::default(),
            output: OutputSettings {
                formats: vec![ExportFormat::Txt],
                destination: OutputDestination::Folder(
                    dir.path().join("out").display().to_string(),
                ),
                ..Default::default()
            },
        })
        .unwrap();
    assert_eq!(run_job(&engine, extract.id).await, JobStatus::Completed);

    let frozen = engine.snapshot(extract.id, extract.setups[0].id).unwrap();
    assert_eq!(frozen.len(), 1);
    let derived = frozen[0].derived_from.as_ref().unwrap();
    assert!(derived.placed, "frozen Tesseract extraction must be placed");
    assert!(
        derived.has_pages,
        "frozen extraction from PDF must have pages"
    );

    let corr_opts = SetupOptions {
        with_page: true,
        ..SetupOptions::default()
    };
    let out_dir = dir.path().join("corrected");
    let correction = engine
        .create_job(NewJob {
            name: "Correct".into(),
            task: Task::TextCorrection,
            sources: frozen,
            setups: vec![SetupRequest {
                question_set: None,
                provider: ProviderId::new("gemini"),
                model: "gemini-4-hydrogen".into(),
                preset_id: Some(kalamu_core::KEEP_LAYOUT_PRESET.into()),
                label: None,
                options: corr_opts,
                merge: None,
            }],
            settings: JobSettings::default(),
            output: OutputSettings {
                formats: vec![
                    ExportFormat::Txt,
                    ExportFormat::Alto,
                    ExportFormat::PageXml,
                    ExportFormat::SearchablePdf,
                ],
                destination: OutputDestination::Folder(out_dir.display().to_string()),
                ..Default::default()
            },
        })
        .unwrap();
    assert!(
        correction.output.formats.contains(&ExportFormat::Alto)
            && correction.output.formats.contains(&ExportFormat::PageXml)
            && correction
                .output
                .formats
                .contains(&ExportFormat::SearchablePdf),
        "placed TextCorrection must retain layout formats"
    );
    // Beside a text that came without its place on the page, the job names that file (#607).
    assert_eq!(engine.unplaced(&correction), None);
    let mut mixed = correction.clone();
    let mut plain = mixed.sources[0].clone();
    plain.id = SourceId::new();
    if let Some(from) = plain.derived_from.as_mut() {
        from.placed = false;
    }
    mixed.sources.push(plain);
    let left = engine.unplaced(&mixed).unwrap();
    assert_eq!(left.files, [mixed.sources[1].id]);
    assert!(left.setups.is_empty());
    assert_eq!(left.formats, correction.output.formats[1..]);
    assert_eq!(run_job(&engine, correction.id).await, JobStatus::Completed);

    let calls = seen_corr.lock().unwrap().clone();
    assert_eq!(calls.len(), 3, "page 1 retried once + page 2 = 3 calls");
    assert!(calls.iter().all(|(mime, _)| mime.starts_with("image/")));
    assert!(
        calls
            .iter()
            .any(|(_, prompt)| prompt.contains("[1] Dakar, le 3 rnai"))
    );
    assert!(
        calls
            .iter()
            .any(|(_, prompt)| prompt.contains(crate::placed::lines::WITH_PAGE_INTRO))
    );

    let doc = engine
        .export_document(
            &correction,
            correction.setups[0].id,
            correction.sources[0].id,
        )
        .unwrap();
    assert!(doc.provenance.source.derived_from.is_some());
    assert!(doc.provenance.request.iter().any(|s| s.name == "with_page"));
    assert!(
        doc.provenance
            .request
            .iter()
            .any(|s| s.name == "keep_layout")
    );

    let p1_words = &doc.parts[0].regions[0].lines[0].words;
    assert_eq!(p1_words[3].text, "mai");
    assert!((p1_words[3].x - 0.64).abs() < 1e-5);
    assert_eq!(p1_words[3].confidence, None);
    assert_eq!(p1_words[0].text, "Dakar,");
    assert_eq!(p1_words[0].confidence, Some(0.92));

    let alto = std::fs::read_to_string(out_dir.join("letter.corrected.alto.xml")).unwrap();
    assert!(alto.contains("CONTENT=\"mai\""));
    assert!(alto.contains("CONTENT=\"écrit\""));
    assert!(alto.contains("CONTENT=\"mots\""));
    assert!(alto.contains("corrected text laid onto frozen extraction positions"));
    assert!(!alto.contains("CONTENT=\"rnai\""));

    let page1_xml =
        std::fs::read_to_string(out_dir.join("letter.corrected.p0001.page.xml")).unwrap();
    let page2_xml =
        std::fs::read_to_string(out_dir.join("letter.corrected.p0002.page.xml")).unwrap();
    assert!(page1_xml.contains("Dakar, le 3 mai"));
    assert!(page2_xml.contains("Page deux mots"));

    let pdf_bytes = std::fs::read(out_dir.join("letter.corrected.searchable.pdf")).unwrap();
    assert!(pdf_bytes.starts_with(b"%PDF-"));

    // Exported again into another folder (`kalamu-cli export`), the correction keeps ALTO by
    // the same rule, though its model gives no positions of its own, under the same name.
    let chosen = dir.path().join("chosen");
    let exported = engine
        .export_to(correction.id, ExportFormat::Alto, &chosen, None, false)
        .unwrap();
    assert!(exported.problems.is_empty(), "{:?}", exported.problems);
    assert_eq!(exported.files, [chosen.join("letter.corrected.alto.xml")]);
    // The same file but for the second each was written in.
    let undated = |path: &std::path::Path| -> String {
        std::fs::read_to_string(path)
            .unwrap()
            .lines()
            .filter(|line| !line.contains("<processingDateTime>"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    assert_eq!(
        undated(&exported.files[0]),
        undated(&out_dir.join("letter.corrected.alto.xml"))
    );
}

#[tokio::test]
async fn a_corrected_block_placed_extraction_keeps_block_boxes_and_falls_back_when_rewritten() {
    let dir = tempfile::tempdir().unwrap();
    let pdf_source = two_page_pdf(dir.path(), "blocks.pdf");

    let mistral = Arc::new(PlacedProvider {
        id: ProviderId::new("mistral"),
        seen: Arc::new(Mutex::new(Vec::new())),
        calls: AtomicUsize::new(0),
        respond: Box::new(|_, _| {
            let b1 = TextRegion::block(0.1, 0.1, 0.8, 0.2, "Premier paragr@phe");
            let b2 = TextRegion::block(0.1, 0.5, 0.8, 0.2, "Second paragr@phe");
            Ok(ProcessOutput {
                text: "Premier paragr@phe\n\nSecond paragr@phe".into(),
                regions: vec![b1, b2],
                ..ProcessOutput::default()
            })
        }),
    });
    let gemini = Arc::new(PlacedProvider {
        id: ProviderId::new("gemini"),
        seen: Arc::new(Mutex::new(Vec::new())),
        calls: AtomicUsize::new(0),
        respond: Box::new(|req, _| {
            if matches!(req.input.piece, PieceRef::Page { number: 1, .. }) {
                Ok(text_answer("Premier paragraphe\n\nSecond paragraphe"))
            } else {
                Ok(text_answer("Texte entièrement réécrit en un seul bloc."))
            }
        }),
    });

    let engine = engine_with(dir.path(), vec![mistral, gemini]);
    let extract = engine
        .create_job(NewJob {
            name: "OCR".into(),
            task: Task::TextExtraction,
            sources: vec![pdf_source],
            setups: vec![SetupRequest {
                question_set: None,
                provider: ProviderId::new("mistral"),
                model: "mistral-ocr-4-1".into(),
                preset_id: None,
                label: None,
                options: SetupOptions::default(),
                merge: None,
            }],
            settings: JobSettings::default(),
            output: OutputSettings {
                formats: vec![ExportFormat::Txt],
                destination: OutputDestination::Folder(
                    dir.path().join("out").display().to_string(),
                ),
                ..Default::default()
            },
        })
        .unwrap();
    assert_eq!(run_job(&engine, extract.id).await, JobStatus::Completed);
    let frozen = engine.snapshot(extract.id, extract.setups[0].id).unwrap();

    let corr = engine
        .create_job(NewJob {
            name: "Correct blocks".into(),
            task: Task::TextCorrection,
            sources: frozen,
            setups: vec![SetupRequest {
                question_set: None,
                provider: ProviderId::new("gemini"),
                model: "gemini-4-hydrogen".into(),
                preset_id: Some("text_correction.general".into()),
                label: None,
                options: SetupOptions::default(),
                merge: None,
            }],
            settings: JobSettings::default(),
            output: OutputSettings {
                formats: vec![ExportFormat::Alto],
                destination: OutputDestination::Folder(
                    dir.path().join("corr").display().to_string(),
                ),
                ..Default::default()
            },
        })
        .unwrap();
    assert_eq!(run_job(&engine, corr.id).await, JobStatus::Completed);

    let doc = engine
        .export_document(&corr, corr.setups[0].id, corr.sources[0].id)
        .unwrap();
    assert_eq!(doc.parts[0].regions.len(), 2);
    assert_eq!(doc.parts[0].regions[0].text, "Premier paragraphe");
    assert!((doc.parts[0].regions[0].y - 0.1).abs() < 1e-5);
    assert_eq!(doc.parts[0].regions[1].text, "Second paragraphe");
    assert!((doc.parts[0].regions[1].y - 0.5).abs() < 1e-5);

    assert_eq!(doc.parts[1].regions.len(), 1);
    assert!((doc.parts[1].regions[0].x - 0.05).abs() < 1e-5);
    assert!((doc.parts[1].regions[0].width - 0.9).abs() < 1e-5);
    assert_eq!(
        doc.parts[1].regions[0].text,
        "Texte entièrement réécrit en un seul bloc."
    );
}

#[tokio::test]
async fn with_page_correction_prices_images_and_resumes_skipping_cached_pages() {
    let dir = tempfile::tempdir().unwrap();
    let pdf_source = two_page_pdf(dir.path(), "resume.pdf");

    let ocr = Arc::new(PlacedProvider {
        id: ProviderId::new("tesseract"),
        seen: Arc::new(Mutex::new(Vec::new())),
        calls: AtomicUsize::new(0),
        respond: Box::new(|_, _| {
            Ok(ProcessOutput {
                text: "Un rnot\nDeux rnots".into(),
                regions: tesseract_page("Un rnot", "Deux rnots"),
                ..ProcessOutput::default()
            })
        }),
    });

    let fail_page_2 = Arc::new(std::sync::atomic::AtomicBool::new(true));
    let fail_flag = fail_page_2.clone();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let gemini = Arc::new(PlacedProvider {
        id: ProviderId::new("gemini"),
        seen: seen.clone(),
        calls: AtomicUsize::new(0),
        respond: Box::new(move |req, _| {
            if matches!(req.input.piece, PieceRef::Page { number: 2, .. })
                && fail_flag.load(Ordering::SeqCst)
            {
                return Err(ProviderError::Other("transient test failure".into()));
            }
            Ok(text_answer("Un mot\nDeux mots"))
        }),
    });

    let engine = engine_with(dir.path(), vec![ocr, gemini]);
    let extract = engine
        .create_job(NewJob {
            name: "OCR".into(),
            task: Task::TextExtraction,
            sources: vec![pdf_source],
            setups: vec![SetupRequest {
                question_set: None,
                provider: ProviderId::new("tesseract"),
                model: "tesseract-5".into(),
                preset_id: None,
                label: None,
                options: SetupOptions::default(),
                merge: None,
            }],
            settings: JobSettings::default(),
            output: OutputSettings {
                formats: vec![ExportFormat::Txt],
                destination: OutputDestination::Folder(
                    dir.path().join("out").display().to_string(),
                ),
                ..Default::default()
            },
        })
        .unwrap();
    assert_eq!(run_job(&engine, extract.id).await, JobStatus::Completed);
    let frozen = engine.snapshot(extract.id, extract.setups[0].id).unwrap();

    let est_text = engine.estimate(&EstimateRequest {
        task: Task::TextCorrection,
        sources: frozen.clone(),
        setups: vec![SetupRequest {
            question_set: None,
            provider: ProviderId::new("gemini"),
            model: "gemini-4-hydrogen".into(),
            preset_id: Some("text_correction.general".into()),
            label: None,
            options: SetupOptions::default(),
            merge: None,
        }],
        sample_pages: None,
        sample_spread: false,
    });
    let with_page_opts = SetupOptions {
        with_page: true,
        ..SetupOptions::default()
    };
    let est_img = engine.estimate(&EstimateRequest {
        task: Task::TextCorrection,
        sources: frozen.clone(),
        setups: vec![SetupRequest {
            question_set: None,
            provider: ProviderId::new("gemini"),
            model: "gemini-4-hydrogen".into(),
            preset_id: Some("text_correction.general".into()),
            label: None,
            options: with_page_opts.clone(),
            merge: None,
        }],
        sample_pages: None,
        sample_spread: false,
    });
    assert!(
        est_img.total_usd.unwrap() > est_text.total_usd.unwrap(),
        "with_page estimate ({:?}) must exceed text-only ({:?})",
        est_img.total_usd,
        est_text.total_usd
    );

    let job = engine
        .create_job(NewJob {
            name: "Resume with page".into(),
            task: Task::TextCorrection,
            sources: frozen,
            setups: vec![SetupRequest {
                question_set: None,
                provider: ProviderId::new("gemini"),
                model: "gemini-4-hydrogen".into(),
                preset_id: Some("text_correction.general".into()),
                label: None,
                options: with_page_opts,
                merge: None,
            }],
            settings: JobSettings::default(),
            output: OutputSettings {
                formats: vec![ExportFormat::Alto],
                destination: OutputDestination::Folder(
                    dir.path().join("resumed").display().to_string(),
                ),
                ..Default::default()
            },
        })
        .unwrap();
    assert_eq!(
        run_job(&engine, job.id).await,
        JobStatus::CompletedWithErrors
    );

    seen.lock().unwrap().clear();
    fail_page_2.store(false, Ordering::SeqCst);
    assert_eq!(run_job(&engine, job.id).await, JobStatus::Completed);
    let resumed_calls = seen.lock().unwrap().clone();
    assert_eq!(
        resumed_calls.len(),
        1,
        "only page 2 should be sent on resume"
    );
    assert!(resumed_calls[0].0.starts_with("image/"));
}

#[tokio::test]
async fn vision_correction_recovers_empty_page_keeps_page_count_and_chains_original_path() {
    let dir = tempfile::tempdir().unwrap();
    let pdf_source = two_page_pdf(dir.path(), "empty-page.pdf");
    let orig_path = pdf_source.path.clone();

    let ocr = Arc::new(PlacedProvider {
        id: ProviderId::new("tesseract"),
        seen: Arc::new(Mutex::new(Vec::new())),
        calls: AtomicUsize::new(0),
        respond: Box::new(|req, _| {
            if matches!(req.input.piece, PieceRef::Page { number: 1, .. }) {
                Ok(ProcessOutput {
                    text: "Page un rnot".into(),
                    regions: tesseract_page("Page un rnot", "Ligne deux"),
                    ..ProcessOutput::default()
                })
            } else {
                // Page 2 had zero OCR regions (e.g. dark scan missed by Tesseract).
                Ok(ProcessOutput {
                    text: String::new(),
                    regions: Vec::new(),
                    ..ProcessOutput::default()
                })
            }
        }),
    });
    let gemini = Arc::new(PlacedProvider {
        id: ProviderId::new("gemini"),
        seen: Arc::new(Mutex::new(Vec::new())),
        calls: AtomicUsize::new(0),
        respond: Box::new(|req, _| {
            if matches!(req.input.piece, PieceRef::Page { number: 1, .. }) {
                Ok(text_answer("Page un mot\nLigne deux"))
            } else {
                Ok(text_answer("Recovered heading from page image"))
            }
        }),
    });

    let engine = engine_with(dir.path(), vec![ocr, gemini]);
    let extract = engine
        .create_job(NewJob {
            name: "OCR".into(),
            task: Task::TextExtraction,
            sources: vec![pdf_source],
            setups: vec![SetupRequest {
                question_set: None,
                provider: ProviderId::new("tesseract"),
                model: "tesseract-5".into(),
                preset_id: None,
                label: None,
                options: SetupOptions::default(),
                merge: None,
            }],
            settings: JobSettings::default(),
            output: OutputSettings {
                formats: vec![ExportFormat::Txt],
                destination: OutputDestination::Folder(
                    dir.path().join("out").display().to_string(),
                ),
                ..Default::default()
            },
        })
        .unwrap();
    assert_eq!(run_job(&engine, extract.id).await, JobStatus::Completed);

    let frozen = engine.snapshot(extract.id, extract.setups[0].id).unwrap();
    assert_eq!(
        frozen[0].page_count,
        Some(2),
        "paged snapshot must carry exact page_count for estimate()"
    );

    let corr = engine
        .create_job(NewJob {
            name: "Correct with page".into(),
            task: Task::TextCorrection,
            sources: frozen,
            setups: vec![SetupRequest {
                question_set: None,
                provider: ProviderId::new("gemini"),
                model: "gemini-4-hydrogen".into(),
                preset_id: Some("text_correction.general".into()),
                label: None,
                options: SetupOptions {
                    with_page: true,
                    ..SetupOptions::default()
                },
                merge: None,
            }],
            settings: JobSettings::default(),
            output: OutputSettings {
                formats: vec![ExportFormat::Alto],
                destination: OutputDestination::Folder(
                    dir.path().join("corr").display().to_string(),
                ),
                ..Default::default()
            },
        })
        .unwrap();
    assert_eq!(run_job(&engine, corr.id).await, JobStatus::Completed);

    let doc = engine
        .export_document(&corr, corr.setups[0].id, corr.sources[0].id)
        .unwrap();
    assert_eq!(doc.parts.len(), 2);
    assert_eq!(
        doc.parts[1].regions.len(),
        1,
        "recovered text on a previously empty page must become an estimated region"
    );
    assert_eq!(
        doc.parts[1].regions[0].text,
        "Recovered heading from page image"
    );

    // A second snapshot chained from the correction must keep the original PDF path so a
    // second pass can still render the original page images.
    let second = engine.snapshot(corr.id, corr.setups[0].id).unwrap();
    assert_eq!(
        second[0]
            .derived_from
            .as_ref()
            .map(|d| d.original_path.as_str()),
        Some(orig_path.as_str())
    );
}
