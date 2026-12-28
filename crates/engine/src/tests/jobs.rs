//! A job from its start to its files: every page read and written, nothing sent twice, a
//! failure tried again, a job stopped or interrupted taken up where it was.

use super::*;

#[tokio::test]
async fn a_job_processes_every_page_and_writes_outputs_with_provenance() {
    let f = fixture();
    let source = f.pdf("bulletin.pdf", 3);
    let job = f.new_job(vec![source], &["fake-model"]);
    assert!(f.engine.outputs(job.id).unwrap_or_default().is_empty());
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    assert_eq!(f.fake.calls(), 3);

    // The written files are listed from disk, so the list outlives the run.
    let outputs = f.engine.outputs(job.id).unwrap_or_default();
    let txt_path = f.dir.path().join("bulletin.txt").display().to_string();
    let provenance_path = f
        .dir
        .path()
        .join("bulletin.provenance.json")
        .display()
        .to_string();
    assert!(outputs.contains(&txt_path), "{outputs:?}");
    assert_eq!(outputs.last(), Some(&provenance_path));
    assert!(outputs.iter().all(|p| std::path::Path::new(p).is_file()));

    let txt = std::fs::read_to_string(f.dir.path().join("bulletin.txt")).unwrap_or_default();
    assert!(txt.contains("--- Page 2 ---\n\nfake-model page 2"));
    let provenance: serde_json::Value = serde_json::from_slice(
        &std::fs::read(f.dir.path().join("bulletin.provenance.json")).unwrap_or_default(),
    )
    .unwrap_or_default();
    assert_eq!(provenance["model"], "fake-model");
    assert_eq!(provenance["model_versions"][0], "fake-model-001");
    assert_eq!(provenance["pieces"], 3);
    assert!(
        provenance["prompt"]["text"]
            .as_str()
            .is_some_and(|t| !t.is_empty())
    );
    assert_eq!(
        f.store.job(job.id).map(|j| j.status).ok(),
        Some(JobStatus::Completed)
    );

    // A job tied to no project names no document.
    assert!(provenance.get("documents").is_none());

    // A file deleted since leaves the list.
    std::fs::remove_file(&provenance_path).unwrap_or_else(|e| panic!("{e}"));
    let outputs = f.engine.outputs(job.id).unwrap_or_default();
    assert!(outputs.contains(&txt_path));
    assert!(!outputs.contains(&provenance_path));
}

#[tokio::test]
async fn the_same_files_and_settings_are_never_sent_twice() {
    let f = fixture();
    let source = f.pdf("bulletin.pdf", 2);
    let first = f.new_job(vec![source.clone()], &["fake-model"]);
    f.run(first.id).await;
    let second = f.new_job(vec![source], &["fake-model"]);
    assert_eq!(f.run(second.id).await, JobStatus::Completed);
    assert_eq!(f.fake.calls(), 2, "the second job came from the cache");
    let pieces = f.store.pieces(second.id).unwrap_or_default();
    assert!(pieces.iter().all(|p| p.status == PieceStatus::Cached));
}

#[tokio::test]
async fn transient_errors_are_retried_and_failures_can_be_retried_later() {
    let f = fixture();
    f.fake.fail(1, vec![ProviderError::Transient("503".into())]);
    f.fake
        .fail(2, vec![ProviderError::Transient("busy".into()); 3]);
    let job = f.new_job(vec![f.pdf("letters.pdf", 3)], &["fake-model"]);
    assert_eq!(f.run(job.id).await, JobStatus::CompletedWithErrors);
    let pieces = f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(count(&pieces, PieceStatus::Done), 2);
    assert_eq!(count(&pieces, PieceStatus::Failed), 1);
    let txt = std::fs::read_to_string(f.dir.path().join("letters.txt")).unwrap_or_default();
    assert!(
        txt.contains("[Not read: "),
        "written, the failed page marked: {txt}"
    );

    // Retrying calls only the failed page.
    let before = f.fake.calls();
    let mut events = f.engine.subscribe();
    f.engine
        .retry_failed(job.id)
        .unwrap_or_else(|e| panic!("{e}"));
    while !matches!(events.recv().await, Ok(ProgressEvent::JobFinished { .. })) {}
    assert_eq!(f.fake.calls(), before + 1);
    let txt = std::fs::read_to_string(f.dir.path().join("letters.txt")).unwrap_or_default();
    assert!(!txt.contains("Not read"), "written again, whole: {txt}");
}

#[tokio::test]
async fn a_piece_stopped_part_way_is_done_again_on_resume_not_failed() {
    let f = fixture();
    f.fake.fail(2, vec![ProviderError::Interrupted]);
    let job = f.new_job(vec![f.pdf("long.pdf", 3)], &["fake-model"]);
    assert_eq!(f.run(job.id).await, JobStatus::Paused);
    let pieces = f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(count(&pieces, PieceStatus::Failed), 0);
    assert_eq!(count(&pieces, PieceStatus::Pending), 1);
    let before = f.fake.calls();
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    assert_eq!(
        f.fake.calls(),
        before + 1,
        "only the stopped piece is sent again"
    );
}

#[tokio::test]
async fn a_rejected_key_pauses_the_job_instead_of_failing_every_page() {
    let f = fixture();
    // A rejected key fails every page, so which page fails first does not matter: pages are
    // prepared on blocking threads and may reach the provider in any order.
    for page in 1..=6 {
        f.fake
            .fail(page, vec![ProviderError::Auth("invalid key".into())]);
    }
    let job = f.new_job(vec![f.pdf("a.pdf", 6)], &["fake-model"]);
    let status = f.run(job.id).await;
    assert_eq!(status, JobStatus::Paused);
    let pieces = f.store.pieces(job.id).unwrap_or_default();
    // Of the two pages under way, the second is tried only when it was sent before the refusal
    // of the first came back.
    let tried = f.fake.calls();
    assert!((1..=2).contains(&tried), "{tried} pages tried");
    assert_eq!(count(&pieces, PieceStatus::Failed), tried);
    assert_eq!(
        count(&pieces, PieceStatus::Pending),
        6 - tried,
        "the rest waits for a new key"
    );
}

#[tokio::test]
async fn an_interrupted_job_resumes_without_repeating_finished_pages() {
    let f = fixture();
    let job = f.new_job(vec![f.pdf("long.pdf", 4)], &["fake-model"]);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    // Simulate a crash during a second run: the job was running and one page was in flight.
    let mut piece = f.store.pieces(job.id).unwrap_or_default()[3].clone();
    piece.status = PieceStatus::Running;
    f.store
        .upsert_piece(&piece)
        .unwrap_or_else(|e| panic!("{e}"));
    f.store
        .set_job_status(job.id, JobStatus::Running)
        .unwrap_or_else(|e| panic!("{e}"));

    assert_eq!(f.engine.recover().unwrap_or_default(), vec![job.id]);
    assert_eq!(
        f.store.job(job.id).map(|j| j.status).ok(),
        Some(JobStatus::Interrupted)
    );
    let calls = f.fake.calls();
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    assert_eq!(
        f.fake.calls(),
        calls,
        "the interrupted page's result was already cached"
    );
}

#[tokio::test]
async fn a_page_that_keeps_failing_does_not_keep_the_document_from_disk() {
    let f = fixture();
    let source = f.pdf("bulletin.pdf", 3);
    f.fake.fail(2, vec![ProviderError::blocked("refused")]);
    let job = f.new_job(vec![source], &["fake-model"]);
    assert_eq!(f.run(job.id).await, JobStatus::CompletedWithErrors);
    let read = |name: &str| {
        std::fs::read_to_string(f.dir.path().join(name))
            .unwrap_or_default()
            .trim()
            .to_string()
    };
    let txt = read("bulletin.txt");
    assert!(txt.contains("fake-model page 1") && txt.contains("fake-model page 3"));
    assert!(
        txt.contains(
            "--- Page 2 ---

[Not read: "
        ),
        "{txt}"
    );
    let provenance: serde_json::Value =
        serde_json::from_str(&read("bulletin.provenance.json")).unwrap_or_default();
    assert_eq!(provenance["failed"], serde_json::json!([2]));

    // Read on a retry, the page takes its place and the files are written again.
    f.engine
        .retry_failed(job.id)
        .unwrap_or_else(|e| panic!("{e}"));
    let mut events = f.engine.subscribe();
    loop {
        match tokio::time::timeout(Duration::from_secs(10), events.recv()).await {
            Ok(Ok(ProgressEvent::JobFinished { status, .. })) => {
                assert_eq!(status, JobStatus::Completed);
                break;
            }
            Ok(Ok(_)) => {}
            other => panic!("no JobFinished event: {other:?}"),
        }
    }
    let txt = read("bulletin.txt");
    assert!(
        txt.contains("fake-model page 2") && !txt.contains("Not read"),
        "{txt}"
    );
}

#[tokio::test]
async fn a_pause_during_a_retry_wait_sends_no_further_attempt() {
    let f = fixture();
    let source = f.pdf("lettre.pdf", 1);
    // Refused once, with half a minute to wait before the next, paid, attempt.
    f.fake.fail(
        1,
        vec![ProviderError::RateLimited {
            retry_after: Some(Duration::from_secs(30)),
            message: "slow down".into(),
        }],
    );
    let job = f.new_job(vec![source], &["fake-model"]);
    let mut events = f.engine.subscribe();
    f.engine.start(job.id).unwrap_or_else(|e| panic!("{e}"));
    for _ in 0..250 {
        if f.fake.calls() == 1 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    f.engine.pause(job.id);
    let status = loop {
        match tokio::time::timeout(Duration::from_secs(5), events.recv()).await {
            Ok(Ok(ProgressEvent::JobFinished { status, .. })) => break status,
            Ok(Ok(_)) => {}
            other => panic!("the pause did not end the wait: {other:?}"),
        }
    };
    assert_eq!(status, JobStatus::Paused);
    assert_eq!(f.fake.calls(), 1, "no attempt after the pause");
    let pieces = f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(
        pieces[0].status,
        PieceStatus::Pending,
        "to be read on resuming"
    );
}

#[tokio::test]
async fn a_source_changed_since_it_was_added_is_not_read() {
    let f = fixture();
    let source = f.pdf("lettre.pdf", 2);
    let job = f.new_job(vec![source.clone()], &["fake-model"]);
    // Another scan saved under the same name after the job was set up.
    std::fs::write(
        &source.path,
        kalamu_media::sample_pdf(&[(595.0, 842.0); 3], false),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.run(job.id).await, JobStatus::CompletedWithErrors);
    assert_eq!(
        f.fake.calls(),
        0,
        "nothing is sent or cached under the old fingerprint"
    );
}

#[tokio::test]
async fn sample_runs_only_the_first_pages() {
    let f = fixture();
    let source = f.pdf("thick.pdf", 10);
    let mut new = NewJob {
        name: "Sample".into(),
        task: Task::TextExtraction,
        sources: vec![source],
        setups: vec![SetupRequest {
            question_set: None,
            provider: ProviderId::new("fake"),
            model: "fake-model".into(),
            preset_id: Some("text_extraction.newspaper".into()),
            label: None,
            options: Default::default(),
            merge: None,
        }],
        settings: Default::default(),
        output: OutputSettings {
            formats: vec![ExportFormat::Txt],
            ..Default::default()
        },
    };
    new.settings.sample_pages = Some(2);
    let job = f.engine.create_job(new).unwrap_or_else(|e| panic!("{e}"));
    assert!(job.setups[0].prompt.text.contains("## Reading order"));
    f.run(job.id).await;
    assert_eq!(f.fake.calls(), 2);
}

/// A recording keeps the cuts planned the first time only when they were recorded whole: a plan
/// recorded in part (by a version that wrote it a row at a time, closed part-way) is planned
/// again rather than taken for the whole recording; and a source's plan is now written at once.
#[tokio::test]
async fn a_recording_planned_in_part_is_planned_again_on_resume() {
    let f = fixture();
    let path = f.dir.path().join("interview.wav");
    std::fs::write(&path, tone_wav()).unwrap_or_else(|_| panic!("write recording"));
    let source = kalamu_media::inspect(&path, None).unwrap_or_else(|_| panic!("inspect"));
    let job = f.new_job_for(Task::AudioTranscription, vec![source], &["fake-model"]);
    let mut source = job.sources[0].clone();
    source.duration_ms = Some(1_000);
    let opened =
        Arc::new(kalamu_media::OpenSource::open(&source, None).unwrap_or_else(|e| panic!("{e}")));
    let segment = |index: u32, start_ms: u64, end_ms: u64| kalamu_core::PieceRef::Segment {
        index,
        start_ms,
        end_ms,
    };
    let recorded = |cuts: &[(u64, u64)]| -> crate::plan::Existing {
        cuts.iter()
            .enumerate()
            .map(|(i, (start, end))| {
                let index = i as u32;
                let state = kalamu_core::PieceState {
                    job_id: job.id,
                    setup_id: job.setups[0].id,
                    source_id: source.id,
                    index,
                    piece: segment(index, *start, *end),
                    status: PieceStatus::Pending,
                    cache_key: None,
                    error: None,
                    reason: None,
                    attempts: 0,
                    updated_at: Timestamp(0),
                    alone: false,
                };
                ((state.setup_id, state.source_id, index), state)
            })
            .collect()
    };
    let plan = |existing: crate::plan::Existing| {
        let (engine, job, source, opened) = (&f.engine, &job, &source, &opened);
        async move {
            engine
                .plan(job, source, opened, &existing, None, None)
                .await
                .unwrap_or_else(|e| panic!("{e}"))
                .unwrap_or_else(|e| panic!("{e}"))
                .for_setup(job.setups[0].id)
                .to_vec()
        }
    };

    // Only the first of two pieces was recorded: the recording is planned again, whole.
    assert_eq!(
        plan(recorded(&[(0, 400)])).await,
        vec![segment(0, 0, 1_000)]
    );
    // Recorded to its end: the cuts are kept, not moved under results already stored.
    assert_eq!(
        plan(recorded(&[(0, 400), (400, 1_000)])).await,
        vec![segment(0, 0, 400), segment(1, 400, 1_000)]
    );

    // Read as far as it was recorded, a recording with a cut missing still has something left to
    // read; one read to its end has nothing.
    let read_whole = |segments: &[(u64, u64)]| {
        let mut pieces: Vec<kalamu_core::PieceState> = recorded(segments).into_values().collect();
        pieces.iter_mut().for_each(|p| p.status = PieceStatus::Done);
        crate::plan::read_whole(&job, &pieces).contains(&source.id)
    };
    assert!(!read_whole(&[(0, 400)]));
    assert!(read_whole(&[(0, 400), (400, 1_000)]));

    // Every piece of the source is recorded, in one go.
    let pieces = vec![segment(0, 0, 400), segment(1, 400, 1_000)];
    let work = f
        .engine
        .record_pieces(&job, &source, &pieces, &crate::plan::Existing::new(), None)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(work.len(), 2);
    let stored = f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(
        stored.iter().map(|p| p.piece.clone()).collect::<Vec<_>>(),
        pieces
    );
}

/// A chosen format that cannot be written reaches the researcher, the other files written all
/// the same; one the set-up's model cannot have (ALTO from a model that reports no positions,
/// in a comparison where another does) is skipped without a word.
#[tokio::test]
async fn a_chosen_format_that_cannot_be_written_is_reported() {
    let f = fixture();
    let mut catalog = kalamu_catalog::Catalog::clone(&f.engine.catalog());
    let listed = catalog
        .models
        .iter()
        .find(|m| m.id == "gemini-3.8-flash")
        .cloned()
        .unwrap_or_else(|| panic!("a listed model"));
    for (id, layout) in [("positional-model", true), ("plain-model", false)] {
        let mut model = listed.clone();
        model.provider = ProviderId::new("fake");
        model.id = id.into();
        model.layout = layout;
        catalog.models.push(model);
    }
    f.engine.set_catalog(catalog);
    let job = f
        .engine
        .create_job(NewJob {
            name: "Alto".into(),
            task: Task::TextExtraction,
            sources: vec![f.pdf("bulletin.pdf", 1)],
            setups: ["positional-model", "plain-model"]
                .map(|model| SetupRequest {
                    question_set: None,
                    provider: ProviderId::new("fake"),
                    model: model.into(),
                    preset_id: None,
                    label: None,
                    options: Default::default(),
                    merge: None,
                })
                .into(),
            settings: Default::default(),
            output: OutputSettings {
                formats: vec![ExportFormat::Txt, ExportFormat::Alto],
                ..Default::default()
            },
        })
        .unwrap_or_else(|e| panic!("create job: {e}"));
    assert!(job.output.formats.contains(&ExportFormat::Alto));

    // The fake model reports no positions though listed as one that does: ALTO fails, once,
    // for that set-up alone, and says why.
    let mut events = f.engine.subscribe();
    assert_eq!(f.run(job.id).await, JobStatus::CompletedWithErrors);
    let (mut reported, mut written) = (Vec::new(), Vec::new());
    while let Ok(event) = events.try_recv() {
        match event {
            ProgressEvent::SourceFailed { error, .. } => reported.push(error),
            ProgressEvent::SourceExported { files, .. } => written.extend(files),
            _ => {}
        }
    }
    assert_eq!(reported.len(), 1, "{reported:?}");
    assert!(reported[0].contains("text positions"), "{reported:?}");
    assert_eq!(
        written.iter().filter(|f| f.ends_with(".txt")).count(),
        2,
        "the text of both set-ups is written: {written:?}"
    );
    assert!(!written.iter().any(|f| f.ends_with(".xml")), "{written:?}");

    // Written again on request, the failure is the call's.
    let again = f.engine.export(job.id, job.setups[0].id, job.sources[0].id);
    assert!(
        matches!(&again, Err(EngineError::Output(e)) if e.contains("text positions")),
        "{again:?}"
    );
    assert!(
        f.engine
            .export(job.id, job.setups[1].id, job.sources[0].id)
            .is_ok()
    );
}
