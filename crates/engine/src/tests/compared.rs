//! A comparison's files, one set per set-up, and its scores.

use super::*;

#[tokio::test]
async fn comparison_jobs_write_one_set_of_files_per_setup_and_score_them() {
    let f = fixture();
    let source = f.pdf("lettre.pdf", 2);
    let job = f.new_job(vec![source.clone()], &["flash", "pro"]);
    assert!(job.is_comparison());
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    assert!(f.dir.path().join("lettre.flash.txt").exists());
    assert!(f.dir.path().join("lettre.pro.txt").exists());

    // The user corrects page 1 to what "pro" read.
    f.engine
        .save_correction(Correction {
            job_id: job.id,
            setup_id: job.setups[0].id,
            source_id: source.id,
            index: 0,
            text: Some("pro page 1".into()),
            fields: None,
            reviewed: true,
            updated_at: Timestamp::now(),
        })
        .unwrap_or_else(|e| panic!("{e}"));
    // The files are written later, and before they are listed.
    f.engine.outputs(job.id).unwrap_or_else(|e| panic!("{e}"));
    let flash = std::fs::read_to_string(f.dir.path().join("lettre.flash.txt")).unwrap_or_default();
    assert!(
        flash.contains("pro page 1"),
        "outputs follow the correction"
    );

    let report = f
        .engine
        .compare(job.id, source.id)
        .unwrap_or_else(|e| panic!("{e}"));
    let score = |label: &str| {
        report
            .scores
            .iter()
            .find(|s| s.label == label)
            .and_then(|s| s.cer)
    };
    assert_eq!(score("pro"), Some(0.0));
    assert!(score("flash").is_some_and(|c| c > 0.0));
    assert_eq!(report.pages.len(), 2);

    let views = f
        .engine
        .source_pieces(job.id, source.id)
        .unwrap_or_default();
    let corrected = views
        .iter()
        .find(|v| v.setup_id == job.setups[0].id && v.index == 0);
    assert_eq!(
        corrected.and_then(|v| v.ai_text.clone()).as_deref(),
        Some("flash page 1"),
        "the AI output is kept under the correction"
    );
}

#[tokio::test]
async fn a_job_is_scored_against_every_page_reviewed_or_corrected() {
    let f = fixture();
    let (letter, register) = (f.pdf("lettre.pdf", 3), f.pdf("registre.pdf", 1));
    let job = f.new_job(vec![letter.clone(), register.clone()], &["fake-model"]);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    let review = |source: &SourceFile, index: u32, text: Option<&str>| {
        f.engine
            .save_correction(Correction {
                job_id: job.id,
                setup_id: job.setups[0].id,
                source_id: source.id,
                index,
                text: text.map(Into::into),
                fields: None,
                reviewed: true,
                updated_at: Timestamp::now(),
            })
            .unwrap_or_else(|e| panic!("{e}"));
    };
    let scores = || {
        f.engine
            .job_scores(job.id)
            .unwrap_or_else(|e| panic!("{e}"))
    };
    assert_eq!(scores().total[0].cer, None, "nothing reviewed yet");
    assert!(scores().sources.is_empty());

    // Page 1 checked and found right; page 2 corrected; page 3 left alone.
    review(&letter, 0, None);
    review(&letter, 1, Some("fake-model page two"));
    let s = scores();
    assert_eq!(s.sources.len(), 1, "only the letter has a reference");
    let total = &s.total[0];
    assert_eq!(total.scored_pages, 2);
    // "2" for "two": three edits, over the 17 and 19 characters of both references, not the
    // mean of each page's rate.
    assert!(total.cer.is_some_and(|c| (c - 3.0 / 36.0).abs() < 1e-9));
    assert!(total.wer.is_some_and(|w| (w - 1.0 / 6.0).abs() < 1e-9));

    // The register's page is reviewed too: the job's rate covers both documents.
    review(&register, 0, None);
    let s = scores();
    assert_eq!(s.sources.len(), 2);
    assert_eq!(s.total[0].scored_pages, 3);
    assert!(
        s.total[0]
            .cer
            .is_some_and(|c| (c - 3.0 / 53.0).abs() < 1e-9)
    );
    let report = f
        .engine
        .compare(job.id, letter.id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        report.scores[0].scored_pages, 2,
        "the review scores it the same"
    );
}

/// ALTO, PAGE XML and a searchable PDF are chosen for the set-ups whose model reports where its
/// text sits, and written for those alone: the job says which of its set-ups has none, and so
/// does an export of one of them (#607).
#[tokio::test]
async fn formats_that_need_positions_are_said_to_be_left_out_for_the_models_without() {
    let f = fixture();
    let mut catalog = kalamu_catalog::Catalog::clone(&f.engine.catalog());
    let mut placing = catalog
        .models
        .iter()
        .find(|m| m.id == "gemini-3.8-flash")
        .cloned()
        .unwrap_or_else(|| panic!("gemini-3.8-flash in the catalogue"));
    placing.provider = ProviderId::new("fake");
    let mut plain = placing.clone();
    (placing.id, placing.layout) = ("placing".into(), true);
    (plain.id, plain.layout) = ("plain".into(), false);
    catalog.models.extend([placing, plain]);
    f.engine.set_catalog(catalog);
    let make = |source: &SourceFile, models: &[&str], formats: &[ExportFormat]| {
        let setup = |model: &&str| SetupRequest {
            question_set: None,
            provider: ProviderId::new("fake"),
            model: (*model).into(),
            preset_id: None,
            label: None,
            options: Default::default(),
            merge: None,
        };
        f.engine
            .create_job(NewJob {
                name: "Positions".into(),
                task: Task::TextExtraction,
                sources: vec![source.clone()],
                setups: models.iter().map(setup).collect(),
                settings: Default::default(),
                output: OutputSettings {
                    formats: formats.to_vec(),
                    ..Default::default()
                },
            })
            .unwrap_or_else(|e| panic!("create job: {e}"))
    };
    let all = [
        ExportFormat::Txt,
        ExportFormat::SearchablePdf,
        ExportFormat::Alto,
    ];
    let pdf = f.pdf("lettre.pdf", 1);
    let both = make(&pdf, &["placing", "plain"], &all);
    let left = f.engine.unplaced(&both).unwrap_or_else(|| panic!("said"));
    assert_eq!(left.setups, [both.setups[1].id]);
    assert_eq!(
        left.formats,
        [ExportFormat::SearchablePdf, ExportFormat::Alto]
    );
    assert!(left.files.is_empty());

    // An image has no searchable PDF whatever reads it: only the other format is for want of
    // positions.
    let mut image = pdf.clone();
    (image.kind, image.path) = (InputKind::Image, "/scans/page.jpg".into());
    let mut of_image = both.clone();
    of_image.sources = vec![image];
    let left = f.engine.unplaced(&of_image).map(|l| l.formats);
    assert_eq!(left, Some(vec![ExportFormat::Alto]));

    // Every model reports it, or no format needs it: nothing is left out.
    let placed = make(&pdf, &["placing"], &all);
    assert_eq!(f.engine.unplaced(&placed), None);
    let text = make(&pdf, &["placing", "plain"], &all[..1]);
    assert_eq!(f.engine.unplaced(&text), None);

    // An export says it of the format asked for.
    f.run(both.id).await;
    let folder = f.dir.path().join("chosen");
    let exported = |format: ExportFormat| {
        f.engine
            .export_to(both.id, format, &folder, None, true)
            .unwrap_or_else(|e| panic!("{e}"))
            .unplaced
            .map(|l| (l.formats, l.setups))
    };
    assert_eq!(
        exported(ExportFormat::Alto),
        Some((vec![ExportFormat::Alto], vec![both.setups[1].id]))
    );
    assert_eq!(exported(ExportFormat::Txt), None);
}
