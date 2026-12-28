//! Text frozen from a result and read by a later analysis: corrections included, nothing read
//! again, a later correction flagging the analysis without changing what it read.

use kalamu_core::Correction;

use super::*;

pub(super) fn analysis_of(f: &Fixture, sources: Vec<SourceFile>) -> Job {
    f.engine
        .create_job(NewJob {
            name: "People and places".into(),
            task: Task::Analysis,
            sources,
            setups: vec![SetupRequest {
                question_set: None,
                provider: ProviderId::new("fake"),
                model: "fake-model".into(),
                preset_id: Some("analysis.entities".into()),
                label: None,
                options: Default::default(),
                merge: None,
            }],
            settings: Default::default(),
            output: OutputSettings {
                formats: vec![ExportFormat::Json],
                ..Default::default()
            },
        })
        .unwrap_or_else(|e| panic!("create analysis: {e}"))
}

fn correct(f: &Fixture, job: &Job, index: u32, text: &str) {
    f.engine
        .save_correction(Correction {
            job_id: job.id,
            setup_id: job.setups[0].id,
            source_id: job.sources[0].id,
            index,
            text: Some(text.into()),
            fields: None,
            reviewed: true,
            updated_at: Timestamp::now(),
        })
        .unwrap_or_else(|e| panic!("{e}"));
}

#[tokio::test]
async fn an_analysis_reads_the_corrected_text_without_reading_the_scan_again() {
    let f = fixture();
    let scan = f.pdf("registre.pdf", 3);
    let extraction = f.new_job(vec![scan.clone()], &["fake-model"]);
    assert_eq!(f.run(extraction.id).await, JobStatus::Completed);
    correct(&f, &extraction, 1, "Le Père Éric écrit à l'imam de Bamako.");
    let calls = f.fake.calls();

    let sources = f
        .engine
        .snapshot(extraction.id, extraction.setups[0].id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(sources.len(), 1);
    let frozen = &sources[0];
    assert_eq!(frozen.kind, InputKind::Text);
    assert_eq!(frozen.file_name, "registre.txt");
    let from = frozen
        .derived_from
        .clone()
        .unwrap_or_else(|| panic!("lineage"));
    assert_eq!((from.job_id, from.source_id), (extraction.id, scan.id));

    let analysis = analysis_of(&f, sources.clone());
    assert_eq!(f.run(analysis.id).await, JobStatus::Completed);
    assert_eq!(
        f.fake.calls(),
        calls + 1,
        "one call: the analysis, not the pages again"
    );
    let read = f
        .fake
        .read
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    assert_eq!(read.len(), 1);
    assert!(read[0].contains("--- Page 2 ---\n\nLe Père Éric écrit à l'imam de Bamako."));
    assert!(read[0].contains("fake-model page 3"), "{}", read[0]);

    // Written beside the original, not in the app's data folder, with its lineage.
    let provenance: serde_json::Value = serde_json::from_slice(
        &std::fs::read(f.dir.path().join("registre.analysis.provenance.json")).unwrap_or_default(),
    )
    .unwrap_or_default();
    let derived = &provenance["source"]["derived_from"];
    assert_eq!(derived["job_id"], extraction.id.to_string());
    assert_eq!(derived["task"], "text_extraction");
    assert_eq!(
        (derived["pieces"].as_u64(), derived["corrected"].as_u64()),
        (Some(3), Some(1))
    );
    assert_eq!(provenance["source"]["sha256"], frozen.sha256);
    assert_eq!(
        f.engine.derived_states(analysis.id).unwrap_or_default()[0].freshness,
        Freshness::Current
    );

    // A later correction: the analysis is out of date, what it read is kept, and freezing again
    // gives a new text, analysed again; the same text again is not.
    let first_file = std::fs::read_to_string(&frozen.path).unwrap_or_default();
    correct(&f, &extraction, 2, "Fin du registre.");
    assert_eq!(
        f.engine.derived_states(analysis.id).unwrap_or_default()[0].freshness,
        Freshness::Changed
    );
    assert_eq!(
        std::fs::read_to_string(&frozen.path).unwrap_or_default(),
        first_file
    );
    let again = f
        .engine
        .snapshot(extraction.id, extraction.setups[0].id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_ne!(again[0].sha256, frozen.sha256);
    let rerun = analysis_of(&f, again.clone());
    assert_eq!(f.run(rerun.id).await, JobStatus::Completed);
    assert_eq!(f.fake.calls(), calls + 2);
    let same = analysis_of(&f, again);
    assert_eq!(f.run(same.id).await, JobStatus::Completed);
    assert_eq!(
        f.fake.calls(),
        calls + 2,
        "the same text is not analysed twice"
    );

    // The earlier job deleted: the frozen copy still stands.
    f.engine
        .delete_job(extraction.id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        f.engine.derived_states(analysis.id).unwrap_or_default()[0].freshness,
        Freshness::Gone
    );
    assert!(std::path::Path::new(&frozen.path).is_file());
}

#[tokio::test]
async fn only_text_results_can_be_frozen_and_failed_pages_are_listed() {
    let f = fixture();
    let analysis = analysis_of(&f, vec![f.pdf("a.pdf", 1)]);
    assert_eq!(f.run(analysis.id).await, JobStatus::Completed);
    assert!(matches!(
        f.engine.snapshot(analysis.id, analysis.setups[0].id),
        Err(EngineError::NotText)
    ));

    f.fake
        .fail(2, vec![ProviderError::InvalidRequest("no text".into())]);
    let extraction = f.new_job(vec![f.pdf("b.pdf", 3)], &["fake-model"]);
    assert_eq!(f.run(extraction.id).await, JobStatus::CompletedWithErrors);
    let sources = f
        .engine
        .snapshot(extraction.id, extraction.setups[0].id)
        .unwrap_or_else(|e| panic!("{e}"));
    let text = std::fs::read_to_string(&sources[0].path).unwrap_or_default();
    assert!(!text.contains("Page 2"), "{text}");
    let analysis = analysis_of(&f, sources);
    assert_eq!(f.run(analysis.id).await, JobStatus::Completed);
    let provenance: serde_json::Value = serde_json::from_slice(
        &std::fs::read(f.dir.path().join("b.analysis.provenance.json")).unwrap_or_default(),
    )
    .unwrap_or_default();
    assert_eq!(
        provenance["source"]["derived_from"]["missing"],
        serde_json::json!([2])
    );
}

#[tokio::test]
async fn a_corrected_text_is_read_without_being_frozen() {
    let f = fixture();
    let scan = f.pdf("lettre.pdf", 2);
    let extraction = f.new_job(vec![scan.clone()], &["fake-model"]);
    assert_eq!(f.run(extraction.id).await, JobStatus::Completed);
    correct(&f, &extraction, 0, "Cher Moussa,");
    let setup = extraction.setups[0].id;
    let text = f
        .engine
        .corrected_text(extraction.id, setup, scan.id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(text.contains("Cher Moussa,"), "{text}");
    assert!(text.contains("fake-model page 2"), "{text}");
    assert!(
        f.engine
            .derived_states(extraction.id)
            .unwrap_or_default()
            .is_empty()
    );
    assert!(
        !f.dir.path().join("snapshots").exists()
            || std::fs::read_dir(f.dir.path().join("snapshots"))
                .map(|d| d.count())
                .unwrap_or(0)
                == 0,
        "nothing frozen"
    );
    assert!(matches!(
        f.engine
            .corrected_text(extraction.id, setup, SourceId::new()),
        Err(EngineError::Store(kalamu_core::StoreError::NotFound))
    ));
    // A scan has no words of its own to read.
    assert!(matches!(
        f.engine.own_text(&scan),
        Err(EngineError::NotText)
    ));
    // A text file has, as it was added: one changed since is refused, as a job of it is.
    let notes = f.dir.path().join("notes.txt");
    std::fs::write(&notes, "Cher Moussa").unwrap_or_else(|e| panic!("{e}"));
    let mut added = kalamu_media::inspect(&notes, None).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        f.engine.own_text(&added).ok().as_deref(),
        Some("Cher Moussa")
    );
    std::fs::write(&notes, "Autre texte").unwrap_or_else(|e| panic!("{e}"));
    added.modified_ms = None;
    assert!(matches!(
        f.engine.own_text(&added),
        Err(EngineError::Media(kalamu_media::MediaError::Changed))
    ));
}

#[tokio::test]
async fn one_document_of_a_job_is_frozen_alone() {
    let f = fixture();
    let first = f.pdf("lettre-1.pdf", 1);
    let second = f.pdf("lettre-2.pdf", 2);
    let extraction = f.new_job(vec![first, second.clone()], &["fake-model"]);
    assert_eq!(f.run(extraction.id).await, JobStatus::Completed);
    let setup = extraction.setups[0].id;
    let one = f
        .engine
        .snapshot_sources(extraction.id, setup, Some(second.id))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(one.len(), 1);
    assert_eq!(one[0].file_name, "lettre-2.txt");
    assert_eq!(
        one[0].derived_from.as_ref().map(|d| d.source_id),
        Some(second.id)
    );
    assert!(matches!(
        f.engine
            .snapshot_sources(extraction.id, setup, Some(SourceId::new())),
        Err(EngineError::Store(kalamu_core::StoreError::NotFound))
    ));
}

#[tokio::test]
async fn texts_kalamu_wrote_are_read_as_any_source_under_the_dictionarys_own_prompt() {
    let f = fixture();
    let texts = vec![(
        "people.txt".to_string(),
        "Field: People\n\nRows:\nR1. Moussa Traoré\nR2. Moussa Traore\n".to_string(),
    )];
    let sources = f
        .engine
        .text_sources(&texts)
        .unwrap_or_else(|e| panic!("{e}"));
    // The same text is the same file, so a request made again hits the cache.
    let again = f
        .engine
        .text_sources(&texts)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        (&sources[0].path, &sources[0].sha256),
        (&again[0].path, &again[0].sha256)
    );
    assert_eq!(
        (sources[0].kind, sources[0].file_name.as_str()),
        (InputKind::Text, "people.txt")
    );

    let job = f
        .engine
        .create_job(NewJob {
            name: "Dictionary: merges in People".into(),
            task: Task::Analysis,
            sources,
            setups: vec![SetupRequest {
                question_set: None,
                provider: ProviderId::new("fake"),
                model: "fake-model".into(),
                preset_id: Some(kalamu_prompts::DICTIONARY_MERGES.into()),
                label: None,
                options: Default::default(),
                merge: None,
            }],
            settings: Default::default(),
            output: OutputSettings {
                formats: vec![ExportFormat::Json],
                ..Default::default()
            },
        })
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        job.setups[0].prompt.schema,
        Some(kalamu_core::dictionary::proposal::schema())
    );
    assert!(
        job.setups[0]
            .prompt
            .text
            .contains("Never group rows the researcher kept apart")
    );
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    let read = f
        .fake
        .read
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    assert!(
        read.iter().any(|t| t.contains("R2. Moussa Traore")),
        "{read:?}"
    );
}

/// A frozen text cut short on the disk (a power cut as it was written) is not refused as
/// changed for ever: the store still gives the same text, so it is written again and read.
#[tokio::test]
async fn a_frozen_text_cut_short_is_written_again_from_the_store() {
    let f = fixture();
    let extraction = f.new_job(vec![f.pdf("journal.pdf", 2)], &["fake-model"]);
    assert_eq!(f.run(extraction.id).await, JobStatus::Completed);
    let sources = f
        .engine
        .snapshot(extraction.id, extraction.setups[0].id)
        .unwrap_or_else(|e| panic!("{e}"));
    let path = std::path::PathBuf::from(&sources[0].path);
    let whole = std::fs::read(&path).unwrap_or_default();
    std::fs::write(&path, &whole[..whole.len() / 2]).unwrap_or_else(|e| panic!("{e}"));

    let analysis = analysis_of(&f, sources.clone());
    assert_eq!(f.run(analysis.id).await, JobStatus::Completed);
    assert_eq!(std::fs::read(&path).unwrap_or_default(), whole);

    // Freezing the same text again also mends a file emptied since.
    std::fs::write(&path, b"").unwrap_or_else(|e| panic!("{e}"));
    f.engine
        .snapshot(extraction.id, extraction.setups[0].id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(std::fs::read(&path).unwrap_or_default(), whole);

    // A record that names another frozen text's file never has it written over with its own.
    let others = path.with_file_name(format!("{}.txt", "a".repeat(64)));
    std::fs::write(&others, b"another text").unwrap_or_else(|e| panic!("{e}"));
    let mut elsewhere = sources.clone();
    elsewhere[0].path = others.display().to_string();
    let read = analysis_of(&f, elsewhere);
    assert_ne!(f.run(read.id).await, JobStatus::Completed);
    assert_eq!(std::fs::read(&others).unwrap_or_default(), b"another text");

    // Corrected since: the store no longer gives the text frozen, so nothing is written under
    // its fingerprint and the job that reads it is refused as before.
    correct(&f, &extraction, 0, "Une autre lecture.");
    std::fs::write(&path, b"cut").unwrap_or_else(|e| panic!("{e}"));
    let later = analysis_of(&f, sources);
    assert_ne!(f.run(later.id).await, JobStatus::Completed);
    assert_eq!(std::fs::read(&path).unwrap_or_default(), b"cut");
}

/// A text read from a pseudonymised copy (#214), its translation here, names the original no
/// more than the copy does, in its own name or in the provenance of what is read from it, and
/// its results still go beside the researcher's file.
#[tokio::test]
async fn a_text_read_from_a_pseudonymised_copy_names_the_original_no_more_than_the_copy() {
    let t = super::subtitles::subtitles();
    let original = t.dir.path().join("mtraore_1998.txt");
    std::fs::write(&original, "Moussa Traoré kept the group's book.")
        .unwrap_or_else(|e| panic!("{e}"));
    let original = kalamu_media::inspect(&original, None).unwrap_or_else(|e| panic!("{e}"));
    assert!(!original.pseudonymised());
    let copy = t
        .engine
        .snapshot_pseudonymised_own(
            &original,
            "Person 1-pseudonymised.txt".into(),
            "Person 1 kept the group's book.".into(),
        )
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(copy.original_path(), original.path);
    let mut read = vec![copy];
    for _ in 0..2 {
        let job = t.translation(read);
        assert_eq!(t.run(job.id).await, JobStatus::Completed);
        read = t
            .engine
            .snapshot(job.id, job.setups[0].id)
            .unwrap_or_else(|e| panic!("{e}"));
        assert!(read[0].pseudonymised());
        assert!(read[0].file_name.starts_with("Person 1"), "{read:?}");
        assert_eq!(read[0].original_path(), original.path);
        let written = t
            .engine
            .export(job.id, job.setups[0].id, job.sources[0].id)
            .unwrap_or_else(|e| panic!("{e}"));
        assert!(written.iter().any(|w| w.ends_with(".provenance.json")));
        for file in written {
            let holds = std::fs::read_to_string(&file).unwrap_or_default();
            assert!(!holds.contains("traore"), "{file}: {holds}");
        }
    }
}
