//! A full disk, for a job (#288): a write the disk has no room for pauses the job with a hold
//! that says so, rather than failing it, and Start goes on once space is freed; a disk too full
//! to start on pauses it before anything is sent. A stand-in job database fills after a number
//! of answers, as SQLite says it (`SQLITE_FULL`, which the store calls [`StoreError::Full`]).

use std::sync::atomic::AtomicU64;

use kalamu_core::{
    BatchRecord, Charge, Correction, Job, JobHold, JobId, JobProgress, JobSources, JobSummary,
    OutdatedFiles, PieceState, SetupId, SourceId, SpeakerNames, StoredResult,
};

use super::*;

/// The job database, whose disk fills once `room` answers are kept.
struct Filling {
    inner: Arc<SqliteStore>,
    room: AtomicUsize,
    kept: AtomicUsize,
}

impl JobStore for Filling {
    fn create_job(&self, job: &Job) -> Result<(), StoreError> {
        self.inner.create_job(job)
    }
    fn job(&self, id: JobId) -> Result<Job, StoreError> {
        self.inner.job(id)
    }
    fn list_jobs(&self) -> Result<Vec<JobSummary>, StoreError> {
        self.inner.list_jobs()
    }
    fn job_sources(&self) -> Result<Vec<JobSources>, StoreError> {
        self.inner.job_sources()
    }
    fn set_job_status(&self, id: JobId, status: JobStatus) -> Result<(), StoreError> {
        self.inner.set_job_status(id, status)
    }
    fn rename_job(&self, id: JobId, name: &str) -> Result<(), StoreError> {
        self.inner.rename_job(id, name)
    }
    fn delete_job(&self, id: JobId) -> Result<(), StoreError> {
        self.inner.delete_job(id)
    }
    fn delete_jobs(&self, ids: &[JobId]) -> Result<(), StoreError> {
        self.inner.delete_jobs(ids)
    }
    fn mark_running_as_interrupted(&self) -> Result<Vec<JobId>, StoreError> {
        self.inner.mark_running_as_interrupted()
    }
    fn upsert_piece(&self, piece: &PieceState) -> Result<(), StoreError> {
        self.inner.upsert_piece(piece)
    }
    fn upsert_pieces(&self, pieces: &[PieceState]) -> Result<(), StoreError> {
        self.inner.upsert_pieces(pieces)
    }
    fn pieces(&self, job: JobId) -> Result<Vec<PieceState>, StoreError> {
        self.inner.pieces(job)
    }
    fn job_progress(&self, job: JobId, sources: &[SourceId]) -> Result<JobProgress, StoreError> {
        self.inner.job_progress(job, sources)
    }
    fn source_pieces(
        &self,
        job: JobId,
        setup: SetupId,
        source: SourceId,
    ) -> Result<Vec<PieceState>, StoreError> {
        self.inner.source_pieces(job, setup, source)
    }
    fn cached_result(&self, key: &CacheKey) -> Result<Option<StoredResult>, StoreError> {
        self.inner.cached_result(key)
    }
    fn spent(&self, job: JobId) -> Result<f64, StoreError> {
        self.inner.spent(job)
    }
    fn add_charge(&self, charge: &Charge) -> Result<(), StoreError> {
        self.inner.add_charge(charge)
    }
    fn charges(&self, job: JobId) -> Result<Vec<Charge>, StoreError> {
        self.inner.charges(job)
    }
    fn source_charges(
        &self,
        job: JobId,
        setup: SetupId,
        source: SourceId,
    ) -> Result<Vec<Charge>, StoreError> {
        self.inner.source_charges(job, setup, source)
    }
    fn prune_results(&self) -> Result<kalamu_core::PrunedResults, StoreError> {
        self.inner.prune_results()
    }
    fn put_result(&self, result: &StoredResult) -> Result<(), StoreError> {
        // The disk fills once `room` answers are kept, as SQLite would say it.
        let kept = self.kept.fetch_add(1, Ordering::SeqCst);
        if kept >= self.room.load(Ordering::SeqCst) {
            self.kept.fetch_sub(1, Ordering::SeqCst);
            return Err(StoreError::Full);
        }
        self.inner.put_result(result)
    }
    fn put_correction(&self, correction: &Correction) -> Result<(), StoreError> {
        self.inner.put_correction(correction)
    }
    fn put_corrections(&self, corrections: &[Correction]) -> Result<(), StoreError> {
        self.inner.put_corrections(corrections)
    }
    fn corrections(&self, job: JobId) -> Result<Vec<Correction>, StoreError> {
        self.inner.corrections(job)
    }
    fn source_corrections(
        &self,
        job: JobId,
        setup: SetupId,
        source: SourceId,
    ) -> Result<Vec<Correction>, StoreError> {
        self.inner.source_corrections(job, setup, source)
    }
    fn put_speaker_names(&self, job: JobId, names: &SpeakerNames) -> Result<(), StoreError> {
        self.inner.put_speaker_names(job, names)
    }
    fn speaker_names(&self, job: JobId) -> Result<Vec<SpeakerNames>, StoreError> {
        self.inner.speaker_names(job)
    }
    fn source_speaker_names(
        &self,
        job: JobId,
        setup: SetupId,
        source: SourceId,
    ) -> Result<Vec<SpeakerNames>, StoreError> {
        self.inner.source_speaker_names(job, setup, source)
    }
    fn outdated_files(&self, job: Option<JobId>) -> Result<Vec<OutdatedFiles>, StoreError> {
        self.inner.outdated_files(job)
    }
    fn clear_outdated(&self, files: &OutdatedFiles) -> Result<(), StoreError> {
        self.inner.clear_outdated(files)
    }
    fn source_passages(
        &self,
        job: JobId,
        setup: SetupId,
        source: SourceId,
    ) -> Result<Vec<kalamu_core::PassageProposal>, StoreError> {
        self.inner.source_passages(job, setup, source)
    }
    fn source_region_readings(
        &self,
        job: JobId,
        source: SourceId,
    ) -> Result<Vec<kalamu_core::RegionReading>, StoreError> {
        self.inner.source_region_readings(job, source)
    }
    fn source_regions(
        &self,
        job: JobId,
        source: SourceId,
    ) -> Result<Vec<kalamu_core::DrawnRegion>, StoreError> {
        self.inner.source_regions(job, source)
    }
    fn put_batch(&self, batch: &BatchRecord) -> Result<(), StoreError> {
        self.inner.put_batch(batch)
    }
    fn batches(&self, job: JobId) -> Result<Vec<BatchRecord>, StoreError> {
        self.inner.batches(job)
    }
    fn batch_leftovers(&self) -> Result<Vec<BatchRecord>, StoreError> {
        self.inner.batch_leftovers()
    }
    fn put_batch_leftover(&self, batch: &BatchRecord) -> Result<(), StoreError> {
        self.inner.put_batch_leftover(batch)
    }
    fn put_snapshot(&self, snapshot: &kalamu_core::Snapshot) -> Result<(), StoreError> {
        self.inner.put_snapshot(snapshot)
    }
    fn snapshot(&self, id: &str) -> Result<kalamu_core::Snapshot, StoreError> {
        self.inner.snapshot(id)
    }
    fn put_reference(&self, reference: &kalamu_core::FrozenReference) -> Result<(), StoreError> {
        self.inner.put_reference(reference)
    }
    fn references(
        &self,
        job: kalamu_core::JobId,
    ) -> Result<Vec<kalamu_core::FrozenReference>, StoreError> {
        self.inner.references(job)
    }
    fn put_unit(&self, unit: &kalamu_core::DocumentUnit) -> Result<(), StoreError> {
        self.inner.put_unit(unit)
    }
    fn unit(&self, id: kalamu_core::UnitId) -> Result<kalamu_core::DocumentUnit, StoreError> {
        self.inner.unit(id)
    }
    fn units(&self, job: JobId) -> Result<Vec<kalamu_core::DocumentUnit>, StoreError> {
        self.inner.units(job)
    }
    fn delete_unit(&self, id: kalamu_core::UnitId) -> Result<(), StoreError> {
        self.inner.delete_unit(id)
    }
    fn replace_units(
        &self,
        put: &[kalamu_core::DocumentUnit],
        delete: &[kalamu_core::UnitId],
    ) -> Result<(), StoreError> {
        self.inner.replace_units(put, delete)
    }
    fn create_run(&self, run: &kalamu_core::WorkflowRun) -> Result<(), StoreError> {
        self.inner.create_run(run)
    }
    fn run(&self, id: kalamu_core::RunId) -> Result<kalamu_core::WorkflowRun, StoreError> {
        self.inner.run(id)
    }
    fn runs(&self) -> Result<Vec<kalamu_core::WorkflowRun>, StoreError> {
        self.inner.runs()
    }
    fn set_step_progress(
        &self,
        run: kalamu_core::RunId,
        index: u32,
        progress: &kalamu_core::StepProgress,
    ) -> Result<(), StoreError> {
        self.inner.set_step_progress(run, index, progress)
    }
    fn create_step_job(
        &self,
        job: &Job,
        run: kalamu_core::RunId,
        index: u32,
        progress: &kalamu_core::StepProgress,
    ) -> Result<(), StoreError> {
        self.inner.create_step_job(job, run, index, progress)
    }
    fn cancel_run(&self, id: kalamu_core::RunId) -> Result<(), StoreError> {
        self.inner.cancel_run(id)
    }
    fn delete_run(&self, id: kalamu_core::RunId) -> Result<(), StoreError> {
        self.inner.delete_run(id)
    }
    fn run_of_job(&self, job: JobId) -> Result<Option<(kalamu_core::RunId, u32)>, StoreError> {
        self.inner.run_of_job(job)
    }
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
    let engine = Engine::new(
        store,
        vec![fake.clone()],
        kalamu_catalog::Catalog::bundled(),
        PromptLibrary::in_memory(),
        Arc::new(Keys),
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
    let store = Arc::new(Filling {
        inner: inner.clone(),
        room: AtomicUsize::new(2),
        kept: AtomicUsize::new(0),
    });
    let f = engine_over(store.clone(), inner, None);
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
    store.room.store(usize::MAX, Ordering::SeqCst);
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
