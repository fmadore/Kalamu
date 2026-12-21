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
