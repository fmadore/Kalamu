//! Why a piece failed, kept beside the English sentence: stored and read back, cleared with
//! it, and absent for a piece that failed before ids were kept, or whose id this version
//! cannot read.

use std::collections::BTreeMap;

use kalamu_core::{CutReason, FailureReason, ProviderError, Usage};

use super::*;

#[test]
fn a_failed_piece_s_id_is_stored_and_read_back() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let job = job();
    store.create_job(&job)?;
    let mut memory = piece(&job, 0, PieceStatus::Running);
    memory.fail(&ProviderError::OutOfMemory("ggml: out of memory".into()));
    let mut repeated = piece(&job, 1, PieceStatus::Running);
    repeated.fail(&ProviderError::CutOff {
        usage: Usage::default(),
        reason: CutReason::Repetition,
    });
    let mut gone = piece(&job, 2, PieceStatus::Running);
    gone.fail(&ProviderError::Retired("gemini-1.0-pro".into()));
    store.upsert_pieces(&[memory, repeated, gone])?;

    let read = store.pieces(job.id)?;
    assert!(read.iter().all(|p| p.status == PieceStatus::Failed));
    let reason = |i: usize| read[i].reason.clone().map(|r| (r.id, r.detail, r.params));
    // The offline engine's own line is for the log, never the researcher's sentence.
    assert_eq!(
        reason(0),
        Some(("provider.out_of_memory".into(), None, None))
    );
    assert_eq!(
        reason(1),
        Some(("provider.cut_off_repetition".into(), None, None))
    );
    assert_eq!(
        reason(2),
        Some((
            "provider.retired_unkept".into(),
            None,
            Some(BTreeMap::from([("model".into(), "gemini-1.0-pro".into())]))
        ))
    );
    // The English sentence stays as it was, for the log, the exports and provenance.
    assert!(
        read[0]
            .error
            .as_deref()
            .is_some_and(|e| e.starts_with("The computer ran short of memory"))
    );

    // Read again, the reason goes with the sentence.
    let mut again = read[0].clone();
    again.status = PieceStatus::Pending;
    again.clear_error();
    store.upsert_piece(&again)?;
    let read = store.pieces(job.id)?;
    assert_eq!(
        (read[0].error.clone(), read[0].reason.clone()),
        (None, None)
    );
    Ok(())
}

#[test]
fn a_piece_that_failed_before_ids_were_kept_has_its_sentence_alone() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let job = job();
    store.create_job(&job)?;
    let mut old = piece(&job, 0, PieceStatus::Failed);
    old.error = Some("Unexpected response from the provider: HTTP 500".into());
    store.upsert_piece(&old)?;
    let mut newer = piece(&job, 1, PieceStatus::Failed);
    newer.error = Some("A reason a newer Kalamu wrote".into());
    store.upsert_piece(&newer)?;
    // A reason this version cannot read, as a newer one might write it.
    store
        .conn()
        .execute(
            "UPDATE pieces SET error_reason = '{\"code\": 7}' WHERE idx = 1",
            [],
        )
        .map_err(db)?;
    let read = store.pieces(job.id)?;
    assert_eq!(read[0].reason, None);
    assert_eq!(
        read[0].error.as_deref(),
        Some("Unexpected response from the provider: HTTP 500")
    );
    assert_eq!(read[1].reason, None);
    assert_eq!(
        read[1].error.as_deref(),
        Some("A reason a newer Kalamu wrote")
    );
    Ok(())
}

/// A reason a newer Kalamu adds a field to is still read.
#[test]
fn a_reason_with_a_field_this_version_does_not_know_is_read() {
    let stored = r#"{"id":"provider.auth","detail":"401","hint":"later"}"#;
    assert_eq!(
        crate::jobs::reason(Some(stored)),
        Some(FailureReason {
            id: "provider.auth".into(),
            detail: Some("401".into()),
            params: None,
        })
    );
}
