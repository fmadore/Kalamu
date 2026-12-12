//! A failed page's reason kept as an id beside its English sentence, for the interface to word
//! in its own language; the files written and `provenance.json` keep the English sentence,
//! whatever language the interface speaks.

use super::*;

#[tokio::test]
async fn a_failed_page_keeps_its_id_and_the_files_keep_the_english_sentence() {
    let f = fixture();
    let source = f.pdf("bulletin.pdf", 2);
    // Twice: a page short of memory is read once more by itself before it fails (#380).
    let short = || {
        ProviderError::OutOfMemory("ggml_metal: kIOGPUCommandBufferCallbackErrorOutOfMemory".into())
    };
    f.fake.fail(2, vec![short(), short()]);
    let job = f.new_job(vec![source.clone()], &["fake-model"]);
    assert_eq!(f.run(job.id).await, JobStatus::CompletedWithErrors);

    let pieces = f.store.pieces(job.id).unwrap_or_default();
    let failed = pieces
        .iter()
        .find(|p| p.status == PieceStatus::Failed)
        .unwrap_or_else(|| panic!("a failed page: {pieces:?}"));
    let reason = failed.reason.clone().unwrap_or_else(|| panic!("an id"));
    assert_eq!(reason.id, "provider.out_of_memory");
    assert_eq!(reason.detail, None, "the engine's line is for the log");
    let sentence = ProviderError::OutOfMemory(String::new()).to_string();
    assert_eq!(failed.error.as_deref(), Some(sentence.as_str()));

    // The review reads both, for the interface to choose.
    let views = f
        .engine
        .source_pieces(job.id, source.id)
        .unwrap_or_else(|e| panic!("{e}"));
    let view = views
        .iter()
        .find(|v| v.status == PieceStatus::Failed)
        .unwrap_or_else(|| panic!("the failed page in the review"));
    assert_eq!(
        view.reason.as_ref().map(|r| r.id.as_str()),
        Some(reason.id.as_str())
    );
    assert_eq!(view.error.as_deref(), Some(sentence.as_str()));

    // The text written says why in English, never an id.
    let txt = std::fs::read_to_string(f.dir.path().join("bulletin.txt")).unwrap_or_default();
    assert!(
        txt.contains(&format!("[Not read: {sentence}]")),
        "the English sentence in the file: {txt}"
    );
    assert!(!txt.contains("provider.out_of_memory"), "{txt}");
    let provenance =
        std::fs::read_to_string(f.dir.path().join("bulletin.provenance.json")).unwrap_or_default();
    assert!(
        !provenance.contains("provider.out_of_memory"),
        "{provenance}"
    );
    assert!(!provenance.contains("error_reason"), "{provenance}");
}

#[tokio::test]
async fn a_page_read_on_a_retry_forgets_why_it_failed() {
    let f = fixture();
    f.fake.fail(1, vec![ProviderError::blocked("refused")]);
    let job = f.new_job(vec![f.pdf("letters.pdf", 1)], &["fake-model"]);
    assert_eq!(f.run(job.id).await, JobStatus::CompletedWithErrors);
    let failed = f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(
        failed[0]
            .reason
            .as_ref()
            .map(|r| (r.id.as_str(), r.detail.as_deref())),
        Some(("provider.blocked", Some("refused")))
    );

    let mut events = f.engine.subscribe();
    f.engine
        .retry_failed(job.id)
        .unwrap_or_else(|e| panic!("{e}"));
    while !matches!(events.recv().await, Ok(ProgressEvent::JobFinished { .. })) {}
    let read = f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(read[0].status, PieceStatus::Done);
    assert_eq!(
        (read[0].error.clone(), read[0].reason.clone()),
        (None, None)
    );
}
