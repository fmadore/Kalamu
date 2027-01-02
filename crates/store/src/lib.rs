//! SQLite implementation of [`JobStore`]: the job database and the result cache.
//!
//! Every finished piece is written as soon as it arrives, so closing the app or a crash loses at
//! most the piece in progress. Results are keyed by [`CacheKey`] and outlive the jobs that
//! produced them, so re-running a folder with the same settings costs nothing.

use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use kalamu_core::{
    BatchRecord, CacheKey, Charge, Correction, Job, JobContent, JobId, JobProgress, JobSources,
    JobStatus, JobStore, JobSummary, OutdatedFiles, OutputSettings, PieceState, SetupId, SourceId,
    SpeakerNames, StoreError, StoredResult,
};
use rusqlite::Connection;

pub struct SqliteStore {
    /// A second connection to the same file, which only reads: the lists and counts the screens
    /// ask for ([`Self::read`]) run on it, so they neither wait behind a running job's writes
    /// nor make them wait. In write-ahead mode a reader sees every transaction committed before
    /// it began, so a read that follows a write sees it, whichever connection made it. None for
    /// a database in memory, which two connections cannot share, and for a file SQLite could
    /// not put in write-ahead mode, where a reader and a writer would wait for each other:
    /// everything then runs on the one connection, as it did before there were two.
    ///
    /// Declared first, so it is closed first: the connection that writes is the last to close,
    /// and folds the log into the file as it always did.
    reader: Option<Mutex<Connection>>,
    conn: Mutex<Connection>,
}

impl SqliteStore {
    /// Opens (or creates) the database file and brings its schema up to date.
    pub fn open(path: &Path) -> Result<Self, StoreError> {
        Self::open_telling(path).map_err(OpenFailure::into_store)
    }

    /// [`Self::open`], with SQLite's own error kept, so the job database's protection can tell
    /// a damaged file from a failure that is not the file's (`protect`).
    pub(crate) fn open_telling(path: &Path) -> Result<Self, OpenFailure> {
        Self::open_to(path, migrations::MIGRATIONS.len())
    }

    /// A new database at `path` as the release that had the first `up_to` migrations made it,
    /// its schema version included: the same opening and the same migrations, stopped there.
    /// What a test of an update starts from, with nothing to undo when a migration is added.
    #[cfg(test)]
    pub(crate) fn open_at(path: &Path, up_to: usize) -> Result<Self, StoreError> {
        Self::open_to(path, up_to).map_err(OpenFailure::into_store)
    }

    /// The store on its writing connection alone, the reading one closed: for a test that
    /// changes what a second open connection forbids (the file's journal mode).
    #[cfg(test)]
    pub(crate) fn alone(mut self) -> Self {
        self.reader = None;
        self
    }

    /// [`Self::open_telling`], with no migration past the first `up_to` run.
    fn open_to(path: &Path, up_to: usize) -> Result<Self, OpenFailure> {
        let conn = Connection::open(path)?;
        let mode: String =
            conn.pragma_update_and_check(None, "journal_mode", "WAL", |row| row.get(0))?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        conn.set_prepared_statement_cache_capacity(STATEMENTS_KEPT);
        forget_deleted(&conn)?;
        migrate_to(&conn, up_to)?;
        // Once the schema is this version's, and only beside a log both can read at once. One
        // that cannot be opened is done without: the database works on its one connection.
        let reader = if mode.eq_ignore_ascii_case("wal") {
            open_reader(path).ok().map(Mutex::new)
        } else {
            None
        };
        Ok(Self {
            reader,
            conn: Mutex::new(conn),
        })
    }

    /// What clearing the unused results ([`JobStore::prune_results`]) would remove: how many,
    /// and about how much space, so the researcher is told before being asked. Only reads.
    pub fn unused_results(&self) -> Result<kalamu_core::UnusedResults, StoreError> {
        jobs::unused_results(self)
    }

    /// A private database in memory, for tests.
    pub fn in_memory() -> Result<Self, StoreError> {
        Self::init(Connection::open_in_memory().map_err(db)?)
    }

    fn init(conn: Connection) -> Result<Self, StoreError> {
        conn.pragma_update(None, "foreign_keys", "ON").map_err(db)?;
        conn.set_prepared_statement_cache_capacity(STATEMENTS_KEPT);
        migrate(&conn)?;
        Ok(Self {
            reader: None,
            conn: Mutex::new(conn),
        })
    }

    fn conn(&self) -> MutexGuard<'_, Connection> {
        // A panic while holding the lock leaves SQLite consistent (each statement is atomic), so
        // a poisoned mutex is safe to take over.
        self.conn
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// The connection a list or a count is read on: the one that only reads, where there is
    /// one, else the one connection. For a function that reads and writes nothing, called with
    /// neither connection held: it sees every write that returned before it was called.
    fn read(&self) -> MutexGuard<'_, Connection> {
        match &self.reader {
            Some(reader) => reader
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()),
            None => self.conn(),
        }
    }
}

/// A second connection to the database at `path`, which the first has opened, migrated and
/// put in write-ahead mode: it never creates the file and can change nothing in it
/// (`query_only`). Not opened read-only, as the protection's own connections are not: such a
/// connection cannot always join a database's write-ahead log.
fn open_reader(path: &Path) -> rusqlite::Result<Connection> {
    use rusqlite::OpenFlags;
    let conn = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    conn.pragma_update(None, "query_only", "ON")?;
    conn.set_prepared_statement_cache_capacity(STATEMENTS_KEPT);
    // Asked once, so a file it cannot read is found here and not at the first list.
    conn.query_row("SELECT COUNT(*) FROM sqlite_master", [], |row| {
        row.get::<_, i64>(0)
    })?;
    Ok(conn)
}

/// What is deleted is overwritten with zeros as it is deleted (`secure_delete`), rather than
/// left in the file's free pages until a `VACUUM`: an interview deleted on a promise is gone
/// from the file once the write-ahead log is folded back into it, which SQLite does every
/// thousand pages and at closing. Measured on a database of 300 MB, deleting a job of 200 pages
/// takes about 40 ms instead of 10, and a tenth of the database 150 ms instead of 15
/// ([decision](../../../docs/decisions/2026-11-28-storage.md)). `FAST` was measured too: it
/// leaves a long text's overflow pages, most of it, in the file. The job database, the search
/// index and the vectors, which all hold the documents' text, are opened so.
pub(crate) fn forget_deleted(conn: &Connection) -> rusqlite::Result<()> {
    conn.pragma_update(None, "secure_delete", "ON")
}

/// How many compiled statements the job database's connection keeps: more than the statements
/// it runs row by row, so none of them pushes another out.
const STATEMENTS_KEPT: usize = 64;

/// A statement run through the connection's cache of prepared statements: what is run once per
/// row of a batch (a job's pieces, a search's passages, a preparation's chunks) is compiled
/// once per connection rather than once per row.
pub(crate) trait Cached {
    /// [`Connection::execute`], the statement kept compiled for the next row.
    fn execute_cached<P: rusqlite::Params>(&self, sql: &str, params: P) -> rusqlite::Result<usize>;
}

impl Cached for Connection {
    fn execute_cached<P: rusqlite::Params>(&self, sql: &str, params: P) -> rusqlite::Result<usize> {
        self.prepare_cached(sql)?.execute(params)
    }
}

/// Brings a database's schema up to date, one migration at a time; a project file's too, on
/// a copy, when an older Kalamu saved it.
fn migrate(conn: &Connection) -> Result<(), StoreError> {
    migrate_to(conn, migrations::MIGRATIONS.len()).map_err(OpenFailure::into_store)
}

/// [`migrate`] with SQLite's own error kept, and no migration past the first `up_to` run: only
/// tests stop early ([`SqliteStore::open_at`]).
fn migrate_to(conn: &Connection, up_to: usize) -> Result<(), OpenFailure> {
    let applied: i64 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    let applied = schema_known(applied, migrations::MIGRATIONS.len())?;
    for (i, migration) in migrations::MIGRATIONS
        .iter()
        .enumerate()
        .take(up_to)
        .skip(applied)
    {
        conn.execute_batch(&format!(
            "BEGIN; {migration} PRAGMA user_version = {}; COMMIT;",
            i + 1
        ))?;
    }
    Ok(())
}

/// Why the database could not be opened, SQLite's own error kept until the edge.
pub(crate) enum OpenFailure {
    Sqlite(rusqlite::Error),
    Store(StoreError),
}

impl OpenFailure {
    /// What every caller but the protection sees: the error as [`db`] words it.
    fn into_store(self) -> StoreError {
        match self {
            Self::Sqlite(e) => db(e),
            Self::Store(e) => e,
        }
    }

    /// SQLite's words when it says the file is damaged or not a database; none for a failure
    /// that is not the file's (no permission, a full disk, a newer version's schema).
    pub(crate) fn damage(&self) -> Option<String> {
        match self {
            Self::Sqlite(e) => protect::damage_of(e),
            Self::Store(_) => None,
        }
    }
}

impl From<rusqlite::Error> for OpenFailure {
    fn from(e: rusqlite::Error) -> Self {
        Self::Sqlite(e)
    }
}

impl From<StoreError> for OpenFailure {
    fn from(e: StoreError) -> Self {
        Self::Store(e)
    }
}

/// The migrations a database has had (`PRAGMA user_version`), if this version knows them all.
/// More than it knows means a newer Kalamu wrote it: its tables may hold what this version would
/// lose or misread, so it is refused rather than run on.
fn schema_known(applied: i64, known: usize) -> Result<usize, StoreError> {
    let applied = usize::try_from(applied).unwrap_or_default();
    if applied > known {
        return Err(StoreError::Newer {
            found: applied as u64,
            known: known as u64,
        });
    }
    Ok(applied)
}

/// SQLite's error as the store says it: a full disk told by SQLite's own code (`SQLITE_FULL`),
/// or by the system's when SQLite passes an I/O error on, so the engine pauses the job rather
/// than failing it; anything else in SQLite's words.
fn db(err: rusqlite::Error) -> StoreError {
    if disk_full(&err) {
        return StoreError::Full;
    }
    StoreError::Database(err.to_string())
}

/// Whether SQLite says the disk is full.
fn disk_full(err: &rusqlite::Error) -> bool {
    match err {
        rusqlite::Error::SqliteFailure(e, _) => e.code == rusqlite::ErrorCode::DiskFull,
        other => kalamu_core::disk::caused_by_full(other),
    }
}

/// A file the store writes beside the database, failed: a full disk told by its kind.
fn io_error(e: std::io::Error) -> StoreError {
    if kalamu_core::disk::is_full(&e) {
        return StoreError::Full;
    }
    StoreError::Database(e.to_string())
}

fn corrupt(err: impl std::fmt::Display) -> StoreError {
    StoreError::Corrupt(err.to_string())
}

/// A query over a job's rows (`select` ends with `WHERE job_id = ?1`) sorted by `order`, or,
/// with `scope`, over one source's rows under one set-up sorted by `order_one`, and its
/// arguments. The tables kept per piece have keys that begin with `(job_id, setup_id,
/// source_id)`, so the narrowed query reads only that source's rows, however large the job.
fn scoped(
    select: &str,
    order: &str,
    order_one: &str,
    job: JobId,
    scope: Option<(SetupId, SourceId)>,
) -> (String, Vec<String>) {
    match scope {
        None => (format!("{select} {order}"), vec![job.to_string()]),
        Some((setup, source)) => (
            format!("{select} AND setup_id = ?2 AND source_id = ?3 {order_one}"),
            vec![job.to_string(), setup.to_string(), source.to_string()],
        ),
    }
}

/// The records `sql` selects, each written as JSON in the one column it gives.
fn json_rows<T: serde::de::DeserializeOwned>(
    conn: &Connection,
    sql: &str,
    params: impl rusqlite::Params,
) -> Result<Vec<T>, StoreError> {
    let mut stmt = conn.prepare(sql).map_err(db)?;
    let rows = stmt
        .query_map(params, |row| row.get::<_, String>(0))
        .map_err(db)?;
    rows.map(|row| serde_json::from_str(&row.map_err(db)?).map_err(corrupt))
        .collect()
}

fn to_json<T: serde::Serialize>(value: &T) -> Result<String, StoreError> {
    serde_json::to_string(value).map_err(corrupt)
}

impl JobStore for SqliteStore {
    fn create_job(&self, job: &Job) -> Result<(), StoreError> {
        jobs::create_job(self, job)
    }

    fn job(&self, id: JobId) -> Result<Job, StoreError> {
        jobs::job(self, id)
    }

    fn list_jobs(&self) -> Result<Vec<JobSummary>, StoreError> {
        jobs::list_jobs(self)
    }

    fn job_summary(&self, id: JobId) -> Result<JobSummary, StoreError> {
        jobs::job_summary(self, id)
    }

    fn job_heads(&self) -> Result<Vec<kalamu_core::JobHead>, StoreError> {
        jobs::job_heads(self)
    }

    fn unreadable_jobs(&self) -> Result<Vec<kalamu_core::UnreadableJob>, StoreError> {
        jobs::unreadable_jobs(self)
    }

    fn job_sources(&self) -> Result<Vec<JobSources>, StoreError> {
        jobs::job_sources(self)
    }

    fn job_contents(&self) -> Result<Vec<JobContent>, StoreError> {
        jobs::job_contents(self)
    }

    fn set_job_status(&self, id: JobId, status: JobStatus) -> Result<(), StoreError> {
        jobs::set_job_status(self, id, status)
    }

    fn rename_job(&self, id: JobId, name: &str) -> Result<(), StoreError> {
        jobs::rename_job(self, id, name)
    }

    fn create_finished_job(
        &self,
        job: &Job,
        pieces: &[PieceState],
        results: &[StoredResult],
    ) -> Result<(), StoreError> {
        jobs::create_finished_job(self, job, pieces, results)
    }

    fn set_recording(
        &self,
        job: JobId,
        source: SourceId,
        recording: Option<&kalamu_core::SourceFile>,
    ) -> Result<(), StoreError> {
        jobs::set_recording(self, job, source, recording)
    }

    fn set_scan(
        &self,
        job: JobId,
        source: SourceId,
        scan: Option<&kalamu_core::SourceFile>,
    ) -> Result<(), StoreError> {
        jobs::set_scan(self, job, source, scan)
    }

    fn set_job_output(&self, id: JobId, output: &OutputSettings) -> Result<(), StoreError> {
        jobs::set_job_output(self, id, output)
    }

    fn delete_job(&self, id: JobId) -> Result<(), StoreError> {
        jobs::delete_jobs(self, &[id])
    }

    fn delete_jobs(&self, ids: &[JobId]) -> Result<(), StoreError> {
        jobs::delete_jobs(self, ids)
    }

    fn mark_running_as_interrupted(&self) -> Result<Vec<JobId>, StoreError> {
        jobs::mark_running_as_interrupted(self)
    }

    fn upsert_piece(&self, piece: &PieceState) -> Result<(), StoreError> {
        jobs::upsert_piece(self, piece)
    }

    fn upsert_pieces(&self, pieces: &[PieceState]) -> Result<(), StoreError> {
        jobs::upsert_pieces(self, pieces)
    }

    fn pieces(&self, job: JobId) -> Result<Vec<PieceState>, StoreError> {
        jobs::pieces(self, job, None)
    }

    fn job_progress(&self, job: JobId, sources: &[SourceId]) -> Result<JobProgress, StoreError> {
        progress::job_progress(self, job, sources)
    }

    fn set_unwritten(
        &self,
        job: JobId,
        setup: SetupId,
        source: SourceId,
        error: Option<&str>,
    ) -> Result<(), StoreError> {
        progress::set_unwritten(self, job, setup, source, error)
    }

    fn source_pieces(
        &self,
        job: JobId,
        setup: SetupId,
        source: SourceId,
    ) -> Result<Vec<PieceState>, StoreError> {
        jobs::pieces(self, job, Some((setup, source)))
    }

    fn cached_result(&self, key: &CacheKey) -> Result<Option<StoredResult>, StoreError> {
        jobs::cached_result(self, key)
    }

    fn result_counts(
        &self,
        job: JobId,
        source: Option<SourceId>,
    ) -> Result<std::collections::HashMap<(SetupId, SourceId), kalamu_core::ResultCounts>, StoreError>
    {
        counted::result_counts(self, job, source)
    }

    fn result_cost(
        &self,
        job: JobId,
        setup: SetupId,
        source: SourceId,
    ) -> Result<Option<f64>, StoreError> {
        counted::result_cost(self, job, setup, source)
    }

    fn result_prices(
        &self,
        job: JobId,
    ) -> Result<std::collections::HashMap<(SetupId, SourceId), kalamu_core::Priced>, StoreError>
    {
        counted::result_prices(self, job)
    }

    fn stored_fields(
        &self,
        keys: &[CacheKey],
    ) -> Result<std::collections::HashMap<String, Vec<kalamu_core::FieldAnswer>>, StoreError> {
        counted::stored_fields(self, keys)
    }

    fn answered_at(
        &self,
        keys: &[CacheKey],
    ) -> Result<std::collections::HashMap<String, kalamu_core::Timestamp>, StoreError> {
        counted::answered_at(self, keys)
    }

    fn spent(&self, job: JobId) -> Result<f64, StoreError> {
        jobs::spent(self, job)
    }

    fn add_spending(&self, line: &kalamu_core::SpendingLine) -> Result<(), StoreError> {
        spending::add(self, line)
    }

    fn spent_this_month(&self, apart: &[kalamu_core::ProviderId]) -> Result<f64, StoreError> {
        spending::spent_this_month(self, apart)
    }

    fn job_limits(&self, job: JobId) -> Result<Option<kalamu_core::JobLimits>, StoreError> {
        spending::limits(self, job)
    }

    fn put_job_limits(&self, limits: &kalamu_core::JobLimits) -> Result<(), StoreError> {
        spending::put_limits(self, limits)
    }

    fn kept_holds(&self) -> Result<Vec<(JobId, kalamu_core::JobHold)>, StoreError> {
        spending::kept_holds(self)
    }

    fn add_charge(&self, charge: &Charge) -> Result<(), StoreError> {
        results::add_charge(self, charge)
    }

    fn charges(&self, job: JobId) -> Result<Vec<Charge>, StoreError> {
        results::charges(self, job, None)
    }

    fn source_charges(
        &self,
        job: JobId,
        setup: SetupId,
        source: SourceId,
    ) -> Result<Vec<Charge>, StoreError> {
        results::charges(self, job, Some((setup, source)))
    }

    fn prune_results(&self) -> Result<kalamu_core::PrunedResults, StoreError> {
        jobs::prune_results(self)
    }

    fn put_result(&self, result: &StoredResult) -> Result<(), StoreError> {
        jobs::put_result(self, result)
    }

    fn answer_timings(
        &self,
        provider: &kalamu_core::ProviderId,
        model: &str,
        task: kalamu_core::Task,
        most: usize,
    ) -> Result<Vec<kalamu_core::AnswerTiming>, StoreError> {
        timings::answer_timings(self, provider, model, task, most)
    }

    fn put_correction(&self, correction: &Correction) -> Result<(), StoreError> {
        results::put_corrections(self, std::slice::from_ref(correction))
    }

    fn put_corrections(&self, corrections: &[Correction]) -> Result<(), StoreError> {
        results::put_corrections(self, corrections)
    }

    fn corrections(&self, job: JobId) -> Result<Vec<Correction>, StoreError> {
        results::corrections(self, job, None)
    }

    fn source_corrections(
        &self,
        job: JobId,
        setup: SetupId,
        source: SourceId,
    ) -> Result<Vec<Correction>, StoreError> {
        results::corrections(self, job, Some((setup, source)))
    }

    fn put_speaker_names(&self, job: JobId, names: &SpeakerNames) -> Result<(), StoreError> {
        results::put_speaker_names(self, job, names)
    }

    fn speaker_names(&self, job: JobId) -> Result<Vec<SpeakerNames>, StoreError> {
        results::speaker_names(self, job, None)
    }

    fn source_speaker_names(
        &self,
        job: JobId,
        setup: SetupId,
        source: SourceId,
    ) -> Result<Vec<SpeakerNames>, StoreError> {
        results::speaker_names(self, job, Some((setup, source)))
    }

    fn outdated_files(&self, job: Option<JobId>) -> Result<Vec<OutdatedFiles>, StoreError> {
        outdated::of(self, job)
    }

    fn clear_outdated(&self, files: &OutdatedFiles) -> Result<(), StoreError> {
        outdated::clear(self, files)
    }

    fn put_passage(
        &self,
        proposal: &kalamu_core::PassageProposal,
        correction: Option<&Correction>,
    ) -> Result<(), StoreError> {
        passages::put(self, proposal, correction)
    }

    fn passage(&self, id: &str) -> Result<kalamu_core::PassageProposal, StoreError> {
        passages::get(self, id)
    }

    fn source_passages(
        &self,
        job: JobId,
        setup: SetupId,
        source: SourceId,
    ) -> Result<Vec<kalamu_core::PassageProposal>, StoreError> {
        passages::of_source(self, job, setup, source)
    }

    fn put_region_reading(
        &self,
        reading: &kalamu_core::RegionReading,
        effect: Option<&kalamu_core::ReadingEffect>,
    ) -> Result<(), StoreError> {
        region_readings::put(self, reading, effect)
    }

    fn region_reading(&self, id: &str) -> Result<kalamu_core::RegionReading, StoreError> {
        region_readings::get(self, id)
    }

    fn source_region_readings(
        &self,
        job: JobId,
        source: SourceId,
    ) -> Result<Vec<kalamu_core::RegionReading>, StoreError> {
        region_readings::of_source(self, job, source)
    }

    fn page_preparations(
        &self,
        pages: &[(String, u32)],
    ) -> Result<Vec<kalamu_core::PreparedPage>, StoreError> {
        preparations::of_pages(self, pages)
    }

    fn put_page_preparation(&self, page: &kalamu_core::PreparedPage) -> Result<(), StoreError> {
        preparations::put(self, page)
    }

    fn set_doubt_accepted(
        &self,
        doubt: &kalamu_core::AcceptedDoubt,
        accepted: bool,
    ) -> Result<(), StoreError> {
        accepted_doubts::set(self, doubt, accepted)
    }

    fn accepted_doubts(&self, job: JobId) -> Result<Vec<kalamu_core::AcceptedDoubt>, StoreError> {
        accepted_doubts::of_job(self, job)
    }

    fn attached_check_set(
        &self,
        job: JobId,
        setup: SetupId,
    ) -> Result<Option<kalamu_core::AttachedCheckSet>, StoreError> {
        register_checks::attached(self, job, setup)
    }

    fn attached_check_sets(
        &self,
        job: JobId,
    ) -> Result<Vec<kalamu_core::AttachedCheckSet>, StoreError> {
        register_checks::attached_of_job(self, job)
    }

    fn put_attached_check_set(
        &self,
        attached: &kalamu_core::AttachedCheckSet,
    ) -> Result<(), StoreError> {
        register_checks::put_attached(self, attached)
    }

    fn remove_attached_check_set(&self, job: JobId, setup: SetupId) -> Result<(), StoreError> {
        register_checks::remove_attached(self, job, setup)
    }

    fn put_register_check_decision(
        &self,
        decision: &kalamu_core::FindingDecision,
    ) -> Result<(), StoreError> {
        register_checks::put_decision(self, decision)
    }

    fn delete_register_check_decision(
        &self,
        job: JobId,
        setup: SetupId,
        finding_key: &str,
    ) -> Result<(), StoreError> {
        register_checks::delete_decision(self, job, setup, finding_key)
    }

    fn register_check_decisions(
        &self,
        job: JobId,
        setup: Option<SetupId>,
    ) -> Result<Vec<kalamu_core::FindingDecision>, StoreError> {
        register_checks::decisions(self, job, setup)
    }

    fn put_region(&self, region: &kalamu_core::DrawnRegion) -> Result<(), StoreError> {
        regions::put(self, region)
    }

    fn remove_region(&self, id: &str) -> Result<kalamu_core::DrawnRegion, StoreError> {
        regions::remove(self, id)
    }

    fn region(&self, id: &str) -> Result<kalamu_core::DrawnRegion, StoreError> {
        regions::get(self, id)
    }

    fn source_regions(
        &self,
        job: JobId,
        source: SourceId,
    ) -> Result<Vec<kalamu_core::DrawnRegion>, StoreError> {
        regions::of_source(self, job, source)
    }

    fn put_batch(&self, batch: &BatchRecord) -> Result<(), StoreError> {
        batches::put_batch(self, batch)
    }

    fn batches(&self, job: JobId) -> Result<Vec<BatchRecord>, StoreError> {
        batches::batches(self, job)
    }

    fn batch_leftovers(&self) -> Result<Vec<BatchRecord>, StoreError> {
        batches::batch_leftovers(self)
    }

    fn put_batch_leftover(&self, batch: &BatchRecord) -> Result<(), StoreError> {
        batches::put_batch_leftover(self, batch)
    }

    fn put_snapshot(&self, snapshot: &kalamu_core::Snapshot) -> Result<(), StoreError> {
        snapshots::put(self, snapshot)
    }

    fn snapshot(&self, id: &str) -> Result<kalamu_core::Snapshot, StoreError> {
        snapshots::get(self, id)
    }

    fn snapshots_missing(
        &self,
        ids: &[&str],
    ) -> Result<std::collections::HashMap<String, Vec<u32>>, StoreError> {
        snapshots::missing(self, ids)
    }

    fn put_reference(&self, reference: &kalamu_core::FrozenReference) -> Result<(), StoreError> {
        frozen_references::put(self, reference)
    }

    fn references(&self, job: JobId) -> Result<Vec<kalamu_core::FrozenReference>, StoreError> {
        frozen_references::of_job(self, job)
    }

    fn put_unit(&self, unit: &kalamu_core::DocumentUnit) -> Result<(), StoreError> {
        units::put(self, unit)
    }

    fn unit(&self, id: kalamu_core::UnitId) -> Result<kalamu_core::DocumentUnit, StoreError> {
        units::get(self, id)
    }

    fn units(&self, job: JobId) -> Result<Vec<kalamu_core::DocumentUnit>, StoreError> {
        units::of_job(self, job)
    }

    fn delete_unit(&self, id: kalamu_core::UnitId) -> Result<(), StoreError> {
        units::delete(self, id)
    }

    fn replace_units(
        &self,
        put: &[kalamu_core::DocumentUnit],
        delete: &[kalamu_core::UnitId],
    ) -> Result<(), StoreError> {
        units::replace(self, put, delete)
    }

    fn create_run(&self, run: &kalamu_core::WorkflowRun) -> Result<(), StoreError> {
        runs::create(self, run)
    }

    fn run(&self, id: kalamu_core::RunId) -> Result<kalamu_core::WorkflowRun, StoreError> {
        runs::get(self, id)
    }

    fn runs(&self) -> Result<Vec<kalamu_core::WorkflowRun>, StoreError> {
        runs::list(self)
    }

    fn set_step_progress(
        &self,
        run: kalamu_core::RunId,
        index: u32,
        progress: &kalamu_core::StepProgress,
    ) -> Result<(), StoreError> {
        runs::set_progress(self, run, index, progress)
    }

    fn create_step_job(
        &self,
        job: &Job,
        run: kalamu_core::RunId,
        index: u32,
        progress: &kalamu_core::StepProgress,
    ) -> Result<(), StoreError> {
        let mut conn = self.conn();
        let tx = conn.transaction().map_err(db)?;
        insert_job(&tx, job)?;
        runs::write_known(&tx, run, index, progress)?;
        tx.commit().map_err(db)
    }

    fn cancel_run(&self, id: kalamu_core::RunId) -> Result<(), StoreError> {
        runs::cancel(self, id)
    }

    fn delete_run(&self, id: kalamu_core::RunId) -> Result<(), StoreError> {
        runs::delete(self, id)
    }

    fn run_of_job(&self, job: JobId) -> Result<Option<(kalamu_core::RunId, u32)>, StoreError> {
        runs::of_job(self, job)
    }
}

mod accepted_doubts;
mod batches;
mod checks;
mod counted;
mod dictionary;
mod documents;
mod frozen_references;
mod handoffs;
mod index_file;
mod jobs;
mod meaning;
mod memos;
use jobs::insert_job;
mod migrations;
mod new_files;
mod outdated;
mod passages;
mod preparations;
mod progress;
mod project_file;
mod projects;
mod proposals;
pub mod protect;
mod region_readings;
mod regions;
mod register_checks;
pub mod relocate;
mod results;
mod reuse_decisions;
mod runs;
mod search;
mod snapshots;
mod spending;
mod timings;
mod units;
mod vectors;

pub use search::SqliteIndex;
pub use vectors::SqliteVectors;

#[cfg(test)]
mod tests;
