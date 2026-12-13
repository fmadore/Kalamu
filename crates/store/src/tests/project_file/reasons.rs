//! Why a failed piece failed travels with the project: the English sentence, and the id the
//! interface words it from. A file saved before ids were kept opens with the sentence alone.

use kalamu_core::{FailureReason, ProviderError};

use super::*;

/// The fixture's first job with a page that failed for want of memory.
fn with_a_failed_page(f: &Fixture) -> Result<(), StoreError> {
    let mut failed = piece_of(&f.job, 0, 2, "unused");
    failed.cache_key = None;
    failed.fail(&ProviderError::OutOfMemory(
        "ggml_metal: out of memory".into(),
    ));
    f.store.upsert_piece(&failed)
}

/// The failed page of the letter's job, as the store that opened the file reads it.
fn failed_page(there: &SqliteStore, p: ProjectId) -> Result<PieceState, StoreError> {
    for link in there.links(p)? {
        if let Some(piece) = there
            .pieces(link.job_id)?
            .into_iter()
            .find(|piece| piece.status == PieceStatus::Failed)
        {
            return Ok(piece);
        }
    }
    Err(StoreError::NotFound)
}

#[test]
fn a_failed_page_keeps_its_reason_in_the_file() -> Result<(), ProjectFileError> {
    let f = fixture()?;
    with_a_failed_page(&f)?;
    let path = f.saved(false)?;
    let there = SqliteStore::in_memory()?;
    let opened = opened(&f, &there, &path, "there")?;
    let piece = failed_page(&there, opened.project_id)?;
    assert_eq!(
        piece.reason,
        Some(FailureReason {
            id: "provider.out_of_memory".into(),
            detail: None,
            params: None,
        })
    );
    assert!(
        piece
            .error
            .as_deref()
            .is_some_and(|e| e.contains("Retry failed pages")),
        "the English sentence kept beside it: {:?}",
        piece.error
    );
    Ok(())
}

#[test]
fn a_file_from_before_reasons_opens_with_the_sentence_alone() -> Result<(), ProjectFileError> {
    let f = fixture()?;
    with_a_failed_page(&f)?;
    let path = f.saved(false)?;
    // As a Kalamu from before reasons were kept would have saved it: no column for them.
    let file = rusqlite::Connection::open(&path).map_err(db)?;
    file.execute_batch(&format!(
        "ALTER TABLE pieces DROP COLUMN error_reason; DROP TABLE dictionary_left_as_written;
         ALTER TABLE speaker_names DROP COLUMN role; DROP TABLE memos; PRAGMA user_version = {};",
        crate::migrations::before(crate::jobs::ERROR_REASON)
    ))
    .map_err(db)?;
    drop(file);

    let there = SqliteStore::in_memory()?;
    let opened = opened(&f, &there, &path, "there")?;
    let piece = failed_page(&there, opened.project_id)?;
    assert_eq!(piece.reason, None);
    assert!(
        piece
            .error
            .is_some_and(|e| e.contains("Retry failed pages"))
    );
    Ok(())
}
