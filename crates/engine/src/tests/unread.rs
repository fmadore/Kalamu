//! A job database that fails to read the passages corrected by a model, or the regions read
//! again, as a locked or damaged file would (#243): the export says so and writes no
//! `provenance.json` that leaves them out, rather than take the failure for none asked.

use std::sync::atomic::AtomicBool;

use kalamu_core::test_support::WatchedStore;

use super::*;

/// The `provenance.json` files in `dir`.
fn provenance_files(dir: &std::path::Path) -> Vec<String> {
    std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("{e}"))
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with("provenance.json"))
        .collect()
}

/// A page read and its files written; then their `provenance.json` deleted, the database
/// made to fail the read called `unreadable`, and the source exported again: the error, and what
/// the folder holds after it.
async fn exported_while_unreadable(unreadable: &'static str) -> (EngineError, Vec<String>) {
    let inner = Arc::new(SqliteStore::in_memory().unwrap_or_else(|_| panic!("store")));
    let broken = Arc::new(AtomicBool::new(false));
    let fails = broken.clone();
    let store = Arc::new(WatchedStore::new(inner.clone(), move |call| {
        if call == unreadable && fails.load(Ordering::SeqCst) {
            return Err(StoreError::Database("disk I/O error".into()));
        }
        Ok(())
    }));
    let fake = Fake::new();
    let dir = tempfile::tempdir().unwrap_or_else(|_| panic!("tempdir"));
    let engine = test_engine(
        store,
        vec![fake.clone()],
        kalamu_catalog::Catalog::bundled(),
        EngineConfig {
            max_attempts: 2,
            ..test_config(dir.path())
        },
    );
    let f = Fixture {
        engine: engine.clone(),
        fake,
        store: inner,
        dir,
    };
    let job = f.new_job(vec![f.pdf("bulletin.pdf", 1)], &["m"]);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    let written = f.dir.path().join("bulletin.provenance.json");
    assert_eq!(
        provenance_files(f.dir.path()),
        vec!["bulletin.provenance.json"]
    );
    std::fs::remove_file(&written).unwrap_or_else(|e| panic!("{e}"));

    broken.store(true, Ordering::SeqCst);
    let failed = engine.export(job.id, job.setups[0].id, job.sources[0].id);
    let error = match failed {
        Err(e) => e,
        Ok(files) => panic!("exported as if nothing had been asked: {files:?}"),
    };
    (error, provenance_files(f.dir.path()))
}

#[tokio::test]
async fn passages_that_cannot_be_read_fail_the_export_and_no_provenance_is_written() {
    let (error, provenance) = exported_while_unreadable("source_passages").await;
    assert_eq!(error.code(), "job.database");
    let message = error.to_string();
    assert!(
        message.contains("the passages corrected by a model could not be read"),
        "{message}"
    );
    assert!(message.contains("disk I/O error"), "{message}");
    assert!(provenance.is_empty(), "{provenance:?}");
}

#[tokio::test]
async fn region_readings_that_cannot_be_read_fail_the_export_and_no_provenance_is_written() {
    let (error, provenance) = exported_while_unreadable("source_region_readings").await;
    assert_eq!(error.code(), "job.database");
    let message = error.to_string();
    assert!(
        message.contains("the regions read again by a model could not be read"),
        "{message}"
    );
    assert!(message.contains("disk I/O error"), "{message}");
    assert!(provenance.is_empty(), "{provenance:?}");
}
