//! A full disk, for a job (#288): a write the disk has no room for pauses the job with a hold
//! that says so, rather than failing it, and Start goes on once space is freed; a disk too full
//! to start on pauses it before anything is sent. A stand-in job database fills after a number
//! of answers, as SQLite says it (`SQLITE_FULL`, which the store calls [`StoreError::Full`]).

use std::sync::atomic::AtomicU64;

use kalamu_core::test_support::WatchedStore;
use kalamu_core::{JobHold, JobId, JobSummary};

use super::*;

/// The job database, whose disk fills once `room` answers are kept, as SQLite would say it.
fn filling(inner: Arc<SqliteStore>, room: Arc<AtomicUsize>) -> Arc<WatchedStore> {
    let kept = AtomicUsize::new(0);
    Arc::new(WatchedStore::new(inner, move |call| {
        if call != "put_result" {
            return Ok(());
        }
        if kept.fetch_add(1, Ordering::SeqCst) >= room.load(Ordering::SeqCst) {
            kept.fetch_sub(1, Ordering::SeqCst);
            return Err(StoreError::Full);
        }
        Ok(())
    }))
}

/// What the disk has free, for the check before a job starts.
static FREE: AtomicU64 = AtomicU64::new(0);

fn free_space(_: &std::path::Path) -> std::io::Result<u64> {
    Ok(FREE.load(Ordering::SeqCst))
}

/// An engine over `store`, asking `free` about the disk when given.
fn engine_over(
    store: Arc<dyn JobStore>,
    inner: Arc<SqliteStore>,
    free: Option<crate::FreeSpace>,
) -> Fixture {
    let fake = Fake::new();
    let dir = tempfile::tempdir().unwrap_or_else(|_| panic!("tempdir"));
    let engine = test_engine(
        store,
        vec![fake.clone()],
        kalamu_catalog::Catalog::bundled(),
        EngineConfig {
            concurrency: 2,
            max_attempts: 2,
            base_delay: Duration::from_millis(5),
            app_version: "test".into(),
            listening_cache: dir.path().join("listening"),
            snapshots: dir.path().join("snapshots"),
            free_space: free,
            ..EngineConfig::default()
        },
    );
    Fixture {
        engine,
        fake,
        store: inner,
        dir,
    }
}

/// The job as the engine lists it, with its hold.
fn listed(f: &Fixture, id: JobId) -> JobSummary {
    f.engine
        .jobs()
        .unwrap_or_default()
        .into_iter()
        .find(|j| j.id == id)
        .unwrap_or_else(|| panic!("listed"))
}

#[tokio::test]
async fn a_write_to_a_full_disk_pauses_the_job_with_the_message() {
    let inner = Arc::new(SqliteStore::in_memory().unwrap_or_else(|_| panic!("store")));
    let room = Arc::new(AtomicUsize::new(2));
    let f = engine_over(filling(inner.clone(), room.clone()), inner, None);
    let job = f.new_job(vec![f.pdf("register.pdf", 6)], &["m"]);

    assert_eq!(f.run(job.id).await, JobStatus::Paused, "paused, not failed");
    let summary = listed(&f, job.id);
    assert_eq!(summary.status, JobStatus::Paused);
    assert_eq!(
        summary.hold,
        Some(JobHold::DiskFull {
            folder: None,
            free_bytes: None
        }),
        "the job says why it was paused"
    );
    let pieces = f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(count(&pieces, PieceStatus::Failed), 0, "nothing failed");
    assert_eq!(count(&pieces, PieceStatus::Done), 2, "what was kept stays");

    // Space freed: Start goes on, and every page is read and written.
    room.store(usize::MAX, Ordering::SeqCst);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    let pieces = f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(count(&pieces, PieceStatus::Done), 6);
    assert!(listed(&f, job.id).hold.is_none(), "no longer held");
    assert!(f.dir.path().join("register.txt").exists());
}

#[tokio::test]
async fn a_disk_too_full_to_start_on_pauses_the_job_before_anything_is_sent() {
    let store = Arc::new(SqliteStore::in_memory().unwrap_or_else(|_| panic!("store")));
    let f = engine_over(store.clone(), store, Some(free_space));
    let job = f.new_job(vec![f.pdf("letters.pdf", 2)], &["m"]);

    FREE.store(300 << 20, Ordering::SeqCst);
    assert_eq!(f.run(job.id).await, JobStatus::Paused);
    assert_eq!(f.fake.calls(), 0, "nothing sent");
    assert_eq!(
        listed(&f, job.id).hold,
        Some(JobHold::DiskFull {
            folder: None,
            free_bytes: Some(300 << 20)
        }),
        "the data folder's disk, with what it has free"
    );

    FREE.store(8 << 30, Ordering::SeqCst);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    assert_eq!(f.fake.calls(), 2);
}

#[test]
fn a_result_file_the_disk_has_no_room_for_names_its_folder() {
    let path = std::path::Path::new("results").join("register.txt");
    let full = EngineError::written(&path, std::io::Error::from(std::io::ErrorKind::StorageFull));
    assert!(full.is_disk_full());
    assert_eq!(full.code(), "disk.full");
    assert_eq!(full.full_folder(), Some("results".to_string()));
    let other = EngineError::written(&path, std::io::Error::from(std::io::ErrorKind::NotFound));
    assert!(!other.is_disk_full());
    assert_eq!(other.code(), "output.write");
    assert_eq!(EngineError::Store(StoreError::Full).code(), "disk.full");
}
