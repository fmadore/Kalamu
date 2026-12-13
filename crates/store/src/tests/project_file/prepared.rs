//! A project's photographs keep their preparations on another computer (#53, #213): the pages
//! turned, cropped and split go with the file and come back, where that computer has none for
//! the same page; one it has is kept, never overwritten. A file saved before preparations
//! travelled opens as before.

use kalamu_core::{JobStore, Preparation, PreparedPage};

use super::*;

fn prepared(sha256: &str, frame: u32, turns: u8, fold: Option<u16>) -> PreparedPage {
    PreparedPage {
        sha256: sha256.into(),
        frame,
        preparation: Preparation {
            turns,
            crop: Some([200, 300, 9_800, 9_700]),
            fold,
            ..Preparation::default()
        },
    }
}

/// The fixture with its letter's two pages prepared, and the other project's file prepared too.
fn with_preparations(f: &Fixture) -> Result<(PreparedPage, PreparedPage), StoreError> {
    let mine = &f.job.sources[0].sha256;
    let first = prepared(mine, 1, 1, Some(5_200));
    let second = prepared(mine, 2, 3, None);
    f.store.put_page_preparation(&first)?;
    f.store.put_page_preparation(&second)?;
    let theirs = &f.job.sources[1].sha256;
    f.store
        .put_page_preparation(&prepared(theirs, 1, 2, None))?;
    Ok((first, second))
}

fn pages(sha256: &str) -> Vec<(String, u32)> {
    vec![(sha256.to_string(), 1), (sha256.to_string(), 2)]
}

#[test]
fn a_project_s_preparations_come_back_on_another_computer() -> Result<(), ProjectFileError> {
    let f = fixture()?;
    let (first, second) = with_preparations(&f)?;
    let path = f.saved(false)?;

    // Only the project's photographs: the other project's preparation stays here.
    let file = rusqlite::Connection::open(&path).map_err(db)?;
    let carried: i64 = file
        .query_row("SELECT COUNT(*) FROM page_preparations", [], |row| {
            row.get(0)
        })
        .map_err(db)?;
    assert_eq!(carried, 2);
    drop(file);

    let there = SqliteStore::in_memory()?;
    let opened = opened(&f, &there, &path, "there")?;
    assert_eq!((opened.preparations, opened.preparations_kept_here), (2, 0));
    let sha = &f.job.sources[0].sha256;
    assert_eq!(there.page_preparations(&pages(sha))?, vec![first, second]);
    let theirs = &f.job.sources[1].sha256;
    assert!(there.page_preparations(&pages(theirs))?.is_empty());
    Ok(())
}

#[test]
fn a_preparation_this_computer_has_is_kept() -> Result<(), ProjectFileError> {
    let f = fixture()?;
    let (_, second) = with_preparations(&f)?;
    let path = f.saved(false)?;

    // The other computer turned the first page its own way since.
    let there = SqliteStore::in_memory()?;
    let sha = f.job.sources[0].sha256.clone();
    let own = prepared(&sha, 1, 2, None);
    there.put_page_preparation(&own)?;
    let opened = opened(&f, &there, &path, "there")?;
    assert_eq!((opened.preparations, opened.preparations_kept_here), (2, 1));
    assert_eq!(there.page_preparations(&pages(&sha))?, vec![own, second]);

    // Opened again: everything is here already, nothing changes.
    let again = self::opened(&f, &there, &path, "there")?;
    assert_eq!((again.preparations, again.preparations_kept_here), (2, 2));
    Ok(())
}

#[test]
fn a_file_saved_before_preparations_travelled_opens_as_before() -> Result<(), ProjectFileError> {
    let f = fixture()?;
    with_preparations(&f)?;
    let path = f.saved(true)?;
    // As a Kalamu from before photographs were prepared saved it: no table for them, and the
    // migrations after it wound back too.
    let file = rusqlite::Connection::open(&path).map_err(db)?;
    file.execute_batch(&format!(
        "DROP TABLE page_preparations; ALTER TABLE pieces DROP COLUMN alone;
         DROP TABLE unwritten_files; ALTER TABLE meaning_runs DROP COLUMN detail;
         DROP TABLE frozen_references; DROP INDEX IF EXISTS results_by_model;
         ALTER TABLE results DROP COLUMN read_on; ALTER TABLE pieces DROP COLUMN error_reason;
         DROP TABLE dictionary_left_as_written;
         ALTER TABLE speaker_names DROP COLUMN role; DROP TABLE memos;
         PRAGMA user_version = {};",
        crate::migrations::before(crate::preparations::MIGRATION)
    ))
    .map_err(db)?;
    drop(file);

    let there = SqliteStore::in_memory()?;
    let opened = opened(&f, &there, &path, "there")?;
    assert_eq!((opened.preparations, opened.preparations_kept_here), (0, 0));
    assert_eq!((opened.documents, opened.jobs, opened.originals), (1, 2, 1));
    assert!(
        there
            .page_preparations(&pages(&f.job.sources[0].sha256))?
            .is_empty()
    );
    Ok(())
}
