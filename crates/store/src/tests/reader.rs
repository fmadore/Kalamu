//! The connection that only reads: lists and counts run on it beside the one that writes, so
//! a long read never holds a write back, a read that follows a write sees it, and the database
//! closes, and opens again, as it did with one connection.

use std::sync::Arc;
use std::sync::mpsc;
use std::time::Duration;

use kalamu_core::{Project, ProjectId};

use super::*;

fn file_store(dir: &tempfile::TempDir) -> Result<SqliteStore, StoreError> {
    SqliteStore::open(&dir.path().join("jobs.sqlite"))
}

fn temp() -> Result<tempfile::TempDir, StoreError> {
    tempfile::tempdir().map_err(|e| StoreError::Database(e.to_string()))
}

#[test]
fn a_file_has_a_reader_and_a_database_in_memory_has_one_connection() -> Result<(), StoreError> {
    let dir = temp()?;
    assert!(file_store(&dir)?.reader.is_some());
    let memory = SqliteStore::in_memory()?;
    assert!(memory.reader.is_none());
    // Its lists are read on its one connection.
    memory.create_job(&job())?;
    assert_eq!(memory.list_jobs()?.len(), 1);
    assert_eq!(memory.job_heads()?.len(), 1);
    Ok(())
}

/// A list half read holds the reading connection and its view of the database; a write goes
/// through meanwhile, on the other connection, and the list goes on as it began.
#[test]
fn a_long_read_does_not_hold_a_write_back() -> Result<(), StoreError> {
    let dir = temp()?;
    let store = Arc::new(file_store(&dir)?);
    for _ in 0..3 {
        store.create_job(&job())?;
    }

    let reading = store.read();
    let mut stmt = reading.prepare("SELECT id FROM jobs").map_err(db)?;
    let mut rows = stmt.query([]).map_err(db)?;
    assert!(rows.next().map_err(db)?.is_some(), "the read has begun");

    // On a thread of its own, so a write that waited would fail the test, not hang it.
    let (done, wait) = mpsc::channel();
    let writer = Arc::clone(&store);
    let added = job();
    let added_id = added.id;
    let writing = std::thread::spawn(move || {
        let written = writer
            .create_job(&added)
            .and_then(|()| writer.upsert_piece(&piece(&added, 0, PieceStatus::Done)))
            .and_then(|()| writer.set_job_status(added.id, JobStatus::Running))
            // Compacting the file too, which rewrites all of it.
            .and_then(|()| writer.prune_results().map(|_| ()));
        let _ = done.send(written);
    });
    let written = wait
        .recv_timeout(Duration::from_secs(20))
        .map_err(|_| StoreError::Database("the write waited for the read".into()))?;
    written?;
    writing
        .join()
        .map_err(|_| StoreError::Database("the writing thread panicked".into()))?;

    // The read goes on over what it saw when it began: three jobs, not four.
    let mut seen = 1;
    while rows.next().map_err(db)?.is_some() {
        seen += 1;
    }
    assert_eq!(seen, 3);
    drop(rows);
    drop(stmt);
    drop(reading);

    // And the next one sees the write.
    let listed = store.list_jobs()?;
    assert_eq!(listed.len(), 4);
    let line = store.job_summary(added_id)?;
    assert_eq!((line.status, line.pieces_finished), (JobStatus::Running, 1));
    Ok(())
}

/// Every read moved to the reading connection sees a write as soon as it has returned.
#[test]
fn a_read_sees_the_write_before_it() -> Result<(), StoreError> {
    let dir = temp()?;
    let store = file_store(&dir)?;
    let job = job();
    store.create_job(&job)?;
    assert_eq!(store.job_heads()?.len(), 1);
    assert_eq!(store.job_sources()?.len(), 1);

    for index in 0..40 {
        store.upsert_piece(&piece(&job, index, PieceStatus::Done))?;
        let progress = store.job_progress(job.id, &[job.sources[0].id])?;
        assert_eq!(progress.files[0].done, index + 1);
        let counted = store.result_counts(job.id, None)?;
        assert_eq!(
            counted[&(job.setups[0].id, job.sources[0].id)].finished,
            index + 1
        );
        assert_eq!(store.job_summary(job.id)?.pieces_finished, index + 1);
    }
    store.rename_job(job.id, "Renamed")?;
    assert_eq!(store.list_jobs()?[0].name, "Renamed");
    assert_eq!(store.job_heads()?[0].name, "Renamed");

    let project = Project {
        id: ProjectId::new(),
        name: "Market".into(),
        description: String::new(),
        archived: false,
        source_defaults: Default::default(),
        kept_here: None,
        created_at: Timestamp(1),
        updated_at: Timestamp(1),
    };
    store.put_project(&project)?;
    assert_eq!(store.projects()?.len(), 1);
    store.delete_project(project.id)?;
    assert!(store.projects()?.is_empty());

    store.delete_job(job.id)?;
    assert!(store.list_jobs()?.is_empty());
    assert!(store.result_counts(job.id, None)?.is_empty());
    Ok(())
}

/// The reading connection changes nothing, whatever it is asked.
#[test]
fn the_reader_cannot_write() -> Result<(), StoreError> {
    let dir = temp()?;
    let store = file_store(&dir)?;
    store.create_job(&job())?;
    let refused = store.read().execute("DELETE FROM jobs", []);
    assert!(refused.is_err(), "{refused:?}");
    assert_eq!(store.list_jobs()?.len(), 1);
    Ok(())
}

/// Closed, the database leaves no log beside it, as with one connection (the writer closes
/// last and folds it in), and the file can be moved and opened again with what it held.
#[test]
fn the_database_closes_whole_and_opens_again() -> Result<(), StoreError> {
    let dir = temp()?;
    let path = dir.path().join("jobs.sqlite");
    let store = SqliteStore::open(&path)?;
    let job = job();
    store.create_job(&job)?;
    assert_eq!(store.list_jobs()?.len(), 1);
    drop(store);
    let log = dir.path().join("jobs.sqlite-wal");
    assert!(
        std::fs::metadata(&log).map_or(true, |m| m.len() == 0),
        "the log is folded in at closing"
    );
    // Both connections are closed: the file moves, as a data folder moved or a database set
    // aside needs it to.
    let moved = dir.path().join("moved.sqlite");
    std::fs::rename(&path, &moved).map_err(|e| StoreError::Database(e.to_string()))?;
    let reopened = SqliteStore::open(&moved)?;
    assert!(reopened.reader.is_some());
    assert_eq!(reopened.list_jobs()?[0].id, job.id);
    assert_eq!(reopened.job(job.id)?, job);
    Ok(())
}

/// Clearing results gives the space back to the system: the log the rewrite went through does
/// not stay behind, as large as the database.
#[test]
fn clearing_results_leaves_no_log_the_size_of_the_database() -> Result<(), StoreError> {
    let dir = temp()?;
    let path = dir.path().join("jobs.sqlite");
    let store = SqliteStore::open(&path)?;
    for _ in 0..200 {
        store.create_job(&job())?;
    }
    store.prune_results()?;
    let size = |name: &str| std::fs::metadata(dir.path().join(name)).map_or(0, |m| m.len());
    assert!(size("jobs.sqlite") > 100_000);
    assert_eq!(size("jobs.sqlite-wal"), 0);
    assert_eq!(store.list_jobs()?.len(), 200);
    Ok(())
}

/// A whole copy made while both connections are open (the daily copy, a data folder moved)
/// holds what was written, and the store goes on reading and writing.
#[test]
fn a_copy_is_made_beside_both_connections() -> Result<(), StoreError> {
    let dir = temp()?;
    let path = dir.path().join("jobs.sqlite");
    let store = SqliteStore::open(&path)?;
    store.create_job(&job())?;
    assert_eq!(store.list_jobs()?.len(), 1);
    let copy = dir.path().join("copy.sqlite");
    crate::protect::copy_database(&path, &copy)?;
    crate::protect::check_database(&path)?;
    store.create_job(&job())?;
    assert_eq!(store.list_jobs()?.len(), 2);
    assert_eq!(store.prune_results()?.results, 0, "compacting still works");
    assert_eq!(store.list_jobs()?.len(), 2);
    assert_eq!(SqliteStore::open(&copy)?.list_jobs()?.len(), 1);
    Ok(())
}
