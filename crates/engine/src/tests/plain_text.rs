//! The plain text the review copies is the `.txt` file's: a page alone with the researcher's
//! correction and speakers' names, or the whole document with its pages marked as in the file,
//! under the set-up asked for.

use kalamu_core::{Correction, SpeakerNames, Timestamp};

use super::*;

fn correct(f: &Fixture, job: &Job, setup: usize, index: u32, text: &str) {
    f.engine
        .save_correction(Correction {
            job_id: job.id,
            setup_id: job.setups[setup].id,
            source_id: job.sources[0].id,
            index,
            text: Some(text.into()),
            fields: None,
            reviewed: false,
            updated_at: Timestamp::now(),
        })
        .unwrap_or_else(|e| panic!("{e}"));
}

fn plain(f: &Fixture, job: &Job, setup: usize, index: Option<u32>) -> String {
    f.engine
        .plain_text(job.id, job.setups[setup].id, job.sources[0].id, index)
        .unwrap_or_else(|e| panic!("{e}"))
}

#[tokio::test]
async fn a_page_and_the_whole_document_are_copied_as_the_text_file_writes_them() {
    let f = fixture();
    let job = f.new_job(vec![f.pdf("bulletin.pdf", 3)], &["fake-model"]);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    correct(&f, &job, 0, 1, "  la page corrigée\n");

    assert_eq!(plain(&f, &job, 0, Some(0)), "fake-model page 1");
    assert_eq!(
        plain(&f, &job, 0, Some(1)),
        "la page corrigée",
        "the researcher's correction, not the model's text, with no page marker"
    );

    let whole = plain(&f, &job, 0, None);
    assert!(
        whole.contains("--- Page 2 ---\n\nla page corrigée\n\n--- Page 3 ---"),
        "{whole}"
    );
    // The file itself, written once the correction is saved, is the same text.
    f.engine.outputs(job.id).unwrap_or_else(|e| panic!("{e}"));
    let file = std::fs::read_to_string(f.dir.path().join("bulletin.txt")).unwrap_or_default();
    assert_eq!(format!("{whole}\n"), file);

    assert!(
        f.engine
            .plain_text(job.id, job.setups[0].id, job.sources[0].id, Some(9))
            .is_err(),
        "a piece the document does not have"
    );
}

#[tokio::test]
async fn each_set_up_of_a_comparison_copies_its_own_text() {
    let f = fixture();
    let job = f.new_job(vec![f.pdf("lettre.pdf", 2)], &["flash", "pro"]);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    correct(&f, &job, 1, 0, "pro, corrigé");
    assert_eq!(plain(&f, &job, 0, Some(0)), "flash page 1");
    assert_eq!(plain(&f, &job, 1, Some(0)), "pro, corrigé");
    assert!(plain(&f, &job, 1, None).starts_with("--- Page 1 ---\n\npro, corrigé"));
}

#[tokio::test]
async fn speakers_are_copied_under_the_names_the_researcher_gave_them() {
    let f = fixture();
    let job = f.new_job(vec![f.pdf("entretien.pdf", 1)], &["Speaker 1:"]);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    f.engine
        .save_speaker_names(
            job.id,
            SpeakerNames {
                setup_id: job.setups[0].id,
                source_id: job.sources[0].id,
                names: [("Speaker 1".to_string(), "Imam Traoré".to_string())]
                    .into_iter()
                    .collect(),
                roles: Default::default(),
            },
        )
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(plain(&f, &job, 0, Some(0)), "Imam Traoré: page 1");
    // A document of one page carries no marker either.
    assert_eq!(plain(&f, &job, 0, None), "Imam Traoré: page 1");
}

#[tokio::test]
async fn a_text_source_is_read_again_from_its_file_and_a_scan_has_none() {
    let f = fixture();
    let path = f.dir.path().join("notes.txt");
    std::fs::write(&path, "Nous partions tôt.\n").unwrap_or_else(|e| panic!("{e}"));
    let notes = kalamu_media::inspect(&path, None).unwrap_or_else(|e| panic!("{e}"));
    let job = f.new_job_for(Task::Analysis, vec![notes], &["fake-model"]);
    let text = f
        .engine
        .source_text(job.id, job.sources[0].id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(text.trim_end(), "Nous partions tôt.");
    assert!(matches!(
        f.engine.source_text(job.id, kalamu_core::SourceId::new()),
        Err(EngineError::Store(kalamu_core::StoreError::NotFound))
    ));

    let scan = f.new_job(vec![f.pdf("bulletin.pdf", 1)], &["fake-model"]);
    assert!(matches!(
        f.engine.source_text(scan.id, scan.sources[0].id),
        Err(EngineError::Media(
            kalamu_media::MediaError::UnsupportedKind
        ))
    ));
}
