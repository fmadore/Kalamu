//! What `provenance.json` and the review say of a reading: the project document a source is,
//! the fixes made, an answer cut off or stopped by a filter.

use super::*;

/// One document for every source, its shelfmark as the researcher last typed it.
struct Described(Mutex<String>);

impl SourceDocuments for Described {
    fn documents(
        &self,
        _job: JobId,
        _source: SourceId,
    ) -> Result<Vec<kalamu_core::provenance::ProvenanceDocument>, StoreError> {
        use kalamu_core::provenance::{ProvenanceDescribed, ProvenanceDocument};
        let shelfmark = self.0.lock().unwrap_or_else(|p| p.into_inner()).clone();
        Ok(vec![ProvenanceDocument {
            project_id: kalamu_core::ProjectId::new(),
            project_name: Some("Archives".into()),
            document_id: kalamu_core::DocumentId::new(),
            title: Some("Bulletin".into()),
            kept_here: None,
            citation_key: None,
            description: [(
                kalamu_core::DescriptionField::Shelfmark,
                ProvenanceDescribed {
                    value: shelfmark,
                    from: kalamu_core::DescribedBy::Document,
                },
            )]
            .into(),
        }])
    }
}

#[tokio::test]
async fn provenance_names_the_project_document_as_it_stands_when_written() {
    let f = fixture();
    let described = Arc::new(Described(Mutex::new("19G 1".into())));
    f.engine.set_source_documents(described.clone());
    let source = f.pdf("bulletin.pdf", 1);
    let job = f.new_job(vec![source.clone()], &["fake-model"]);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    let read = || -> serde_json::Value {
        serde_json::from_slice(
            &std::fs::read(f.dir.path().join("bulletin.provenance.json")).unwrap_or_default(),
        )
        .unwrap_or_default()
    };
    let document = &read()["documents"][0];
    assert_eq!(document["project_name"], "Archives");
    assert_eq!(document["title"], "Bulletin");
    assert_eq!(document["description"]["shelfmark"]["value"], "19G 1");
    assert_eq!(document["description"]["shelfmark"]["from"], "document");
    let files = |record: serde_json::Value| -> Vec<kalamu_core::provenance::ProvenanceFile> {
        serde_json::from_value(record["files"].clone()).unwrap_or_default()
    };
    let before = files(read());
    assert_eq!(before.len(), 2, "the text and the .json");

    // The description changed since: its provenance and the `.json` that holds it are
    // written again, saying what it says now; the text is left as it is, and the provider is
    // not asked again.
    *described.0.lock().unwrap_or_else(|p| p.into_inner()) = "19G 2".into();
    let calls = f.fake.calls();
    let txt = f.dir.path().join("bulletin.txt");
    std::fs::write(&txt, "kept as the researcher left it").unwrap_or_else(|e| panic!("{e}"));
    let written = f
        .engine
        .rewrite_provenance(job.id, job.sources[0].id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(written.len(), 2, "{written:?}");
    assert_eq!(
        read()["documents"][0]["description"]["shelfmark"]["value"],
        "19G 2"
    );
    let json: serde_json::Value = serde_json::from_slice(
        &std::fs::read(f.dir.path().join("bulletin.json")).unwrap_or_default(),
    )
    .unwrap_or_default();
    assert_eq!(
        json["provenance"]["documents"][0]["description"]["shelfmark"]["value"],
        "19G 2"
    );
    assert_eq!(
        std::fs::read_to_string(&txt).unwrap_or_default(),
        "kept as the researcher left it"
    );
    // The record still lists the text as the job wrote it, and the `.json` as it now is.
    let after = files(read());
    assert_eq!(after[0], before[0]);
    let json = std::fs::read(f.dir.path().join("bulletin.json")).unwrap_or_default();
    let now = kalamu_core::provenance::ProvenanceFile::of("bulletin.json", &json);
    assert_ne!(before[1], now);
    assert_eq!(after[1], now);

    // A source with nothing written yet is left alone.
    let unread = f.new_job(vec![f.pdf("vide.pdf", 1)], &["fake-model"]);
    let none = f
        .engine
        .rewrite_provenance(unread.id, unread.sources[0].id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(none.is_empty());
    assert!(!f.dir.path().join("vide.provenance.json").exists());
    assert_eq!(f.fake.calls(), calls);
}

/// A description changed while the job reads another document: its files are written already, and
/// the run leaves them as they are, so their record is written again at once. The document still
/// being read is left to the run.
#[tokio::test]
async fn a_document_described_while_its_job_runs_is_told_at_once_or_by_the_run() {
    let f = fixture();
    let described = Arc::new(Described(Mutex::new("19G 1".into())));
    f.engine.set_source_documents(described.clone());
    f.fake.fail(2, vec![ProviderError::blocked("refused")]);
    let sources = vec![f.pdf("letter.pdf", 1), f.pdf("report.pdf", 2)];
    let job = f.new_job(sources, &["fake-model"]);
    assert_eq!(f.run(job.id).await, JobStatus::CompletedWithErrors);
    let shelfmark = |name: &str| {
        let record = std::fs::read(f.dir.path().join(format!("{name}.provenance.json")));
        let record: serde_json::Value =
            serde_json::from_slice(&record.unwrap_or_default()).unwrap_or_default();
        record["documents"][0]["description"]["shelfmark"]["value"].clone()
    };
    assert_eq!(shelfmark("letter"), "19G 1");

    f.fake.slow_ms.store(200, Ordering::SeqCst);
    let calls = f.fake.calls();
    let mut events = f.engine.subscribe();
    f.engine
        .retry_failed(job.id)
        .unwrap_or_else(|e| panic!("{e}"));
    while f.fake.calls() == calls {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    *described.0.lock().unwrap_or_else(|p| p.into_inner()) = "19G 2".into();
    let told = |n: usize| {
        let files = f.engine.rewrite_provenance(job.id, job.sources[n].id);
        files.unwrap_or_else(|e| panic!("{e}")).len()
    };
    assert_eq!((told(0), told(1)), (2, 0));
    assert!(f.engine.is_running(job.id));
    assert_eq!(shelfmark("letter"), "19G 2");
    assert_eq!(finished(&mut events, job.id).await, JobStatus::Completed);
    assert_eq!(shelfmark("letter"), "19G 2");
    assert_eq!(shelfmark("report"), "19G 2");
}

/// Provenance lists what was done to a source, not every fix its settings allowed: a spread
/// split where one was found, no sample of a document shorter than it.
#[tokio::test]
async fn provenance_lists_only_the_fixes_that_were_made() {
    let f = fixture();
    let write = |name: &str, pages: &[(f32, f32)]| {
        let path = f.dir.path().join(name);
        std::fs::write(&path, kalamu_media::sample_pdf(pages, false))
            .unwrap_or_else(|e| panic!("{e}"));
        let mut source = kalamu_media::inspect(&path, None).unwrap_or_else(|e| panic!("{e}"));
        source.split_spreads = true;
        source
    };
    let flat = write("flat.pdf", &[(595.0, 842.0); 2]);
    let open = write("open.pdf", &[(595.0, 842.0), (1190.0, 842.0)]);
    let job = f
        .engine
        .create_job(NewJob {
            name: "Spreads".into(),
            task: Task::TextExtraction,
            sources: vec![flat, open],
            setups: vec![SetupRequest {
                question_set: None,
                provider: ProviderId::new("fake"),
                model: "fake-model".into(),
                preset_id: None,
                label: None,
                options: Default::default(),
                merge: None,
            }],
            settings: kalamu_core::JobSettings {
                sample_pages: Some(5),
                ..Default::default()
            },
            output: OutputSettings {
                formats: vec![ExportFormat::Txt],
                ..Default::default()
            },
        })
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    let read = |name: &str| -> serde_json::Value {
        serde_json::from_slice(&std::fs::read(f.dir.path().join(name)).unwrap_or_default())
            .unwrap_or_default()
    };
    assert!(
        read("flat.provenance.json").get("preprocessing").is_none(),
        "no spread to split, no page left out of the sample"
    );
    assert_eq!(
        read("open.provenance.json")["preprocessing"],
        serde_json::json!(["split_spreads"])
    );
}

#[tokio::test]
async fn an_answer_cut_off_at_the_output_limit_is_marked_everywhere() {
    let f = fixture();
    f.fake.cut_off.store(2, Ordering::SeqCst);
    let source = f.pdf("registre.pdf", 3);
    let job = f.new_job(vec![source.clone()], &["fake-model"]);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);

    let summary = f
        .engine
        .jobs()
        .unwrap_or_default()
        .into_iter()
        .find(|j| j.id == job.id);
    assert_eq!(summary.map(|j| j.pieces_truncated), Some(1));
    let views = f
        .engine
        .source_pieces(job.id, source.id)
        .unwrap_or_default();
    let cut: Vec<u32> = views
        .iter()
        .filter(|v| v.truncated)
        .map(|v| v.index)
        .collect();
    assert_eq!(cut, vec![1], "page 2, kept as read");
    let provenance: serde_json::Value = serde_json::from_slice(
        &std::fs::read(f.dir.path().join("registre.provenance.json")).unwrap_or_default(),
    )
    .unwrap_or_default();
    assert_eq!(provenance["truncated"], serde_json::json!([2]));
    assert!(provenance.get("cut_by_filter").is_none(), "{provenance}");
    assert!(views.iter().all(|v| v.cut_reason.is_limit()));
}

#[tokio::test]
async fn an_answer_stopped_by_a_filter_says_so_in_the_review_and_provenance() {
    let f = fixture();
    f.fake.cut_off.store(2, Ordering::SeqCst);
    f.fake.cut_by_filter.store(true, Ordering::SeqCst);
    let source = f.pdf("registre.pdf", 3);
    let job = f.new_job(vec![source.clone()], &["fake-model"]);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);

    let views = f
        .engine
        .source_pieces(job.id, source.id)
        .unwrap_or_default();
    let cut: Vec<(u32, kalamu_core::CutReason)> = views
        .iter()
        .filter(|v| v.truncated)
        .map(|v| (v.index, v.cut_reason))
        .collect();
    assert_eq!(cut, vec![(1, kalamu_core::CutReason::Filter)]);
    let provenance: serde_json::Value = serde_json::from_slice(
        &std::fs::read(f.dir.path().join("registre.provenance.json")).unwrap_or_default(),
    )
    .unwrap_or_default();
    assert_eq!(provenance["truncated"], serde_json::json!([2]));
    assert_eq!(provenance["cut_by_filter"], serde_json::json!([2]));
}
