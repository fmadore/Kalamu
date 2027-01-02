//! Jobs, their pieces and the result cache: what the engine records before and after each
//! call.

use std::collections::HashSet;

use kalamu_core::{
    CacheKey, FailureReason, Job, JobContent, JobHead, JobId, JobSources, JobStatus, JobSummary,
    OutputSettings, PieceRef, PieceState, PieceStatus, ProviderId, PrunedResults, SetupId,
    SourceFile, SourceId, StoreError, StoredResult, Timestamp, UnusedResults,
};
use rusqlite::{Connection, OptionalExtension, params, params_from_iter};

use super::{Cached, SqliteStore, corrupt, db, scoped, to_json};

pub(crate) fn parse_status(s: &str) -> Result<JobStatus, StoreError> {
    JobStatus::parse(s).ok_or_else(|| corrupt(format!("unknown job status {s}")))
}

/// Records a new job on `conn`, which may be a transaction's.
pub(crate) fn insert_job(conn: &Connection, job: &Job) -> Result<(), StoreError> {
    let now = Timestamp::now().0;
    conn.execute(
        "INSERT INTO jobs (id, name, task, status, created_at, updated_at, data)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            job.id.to_string(),
            job.name,
            job.task.as_str(),
            job.status.as_str(),
            job.created_at.0,
            now,
            to_json(job)?,
        ],
    )
    .map_err(db)?;
    Ok(())
}

pub(crate) fn create_job(store: &SqliteStore, job: &Job) -> Result<(), StoreError> {
    insert_job(&store.conn(), job)
}

pub(crate) fn job(store: &SqliteStore, id: JobId) -> Result<Job, StoreError> {
    let row: Option<(String, String)> = store
        .conn()
        .query_row(
            "SELECT data, status FROM jobs WHERE id = ?1",
            [id.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .map_err(db)?;
    let (data, status) = row.ok_or(StoreError::NotFound)?;
    let mut job: Job = serde_json::from_str(&data).map_err(corrupt)?;
    job.status = parse_status(&status)?;
    Ok(job)
}

/// A job's row as the list reads it, with its pieces' progress and cost and the sources whose
/// pieces are recorded, up to the jobs it is read for. A result's cost and cut-off mark are read
/// from `results_costs`, named because SQLite otherwise takes the table's key and walks through
/// each stored answer, which comes before them in the row, to reach them. A macro, so the list
/// and one job's line hold the same words.
macro_rules! job_rows {
    () => {
        "SELECT j.data, j.status, j.updated_at,
        COUNT(p.idx),
        COALESCE(SUM(p.status IN ('done', 'cached')), 0),
        COALESCE(SUM(p.status = 'failed'), 0),
        COALESCE(SUM(p.status IN ('done', 'cached') AND r.truncated), 0),
        SUM(CASE WHEN p.status = 'done' THEN r.cost_usd END),
        (SELECT SUM(x.cost_usd) FROM (
            SELECT cost_usd FROM charges WHERE job_id = j.id
            UNION ALL SELECT cost_usd FROM passages WHERE job_id = j.id
            UNION ALL SELECT cost_usd FROM region_readings WHERE job_id = j.id) x),
        (SELECT json_extract(w.data, '$.workflow_name')
         FROM run_steps s JOIN runs w ON w.id = s.run_id
         WHERE s.job_id = j.id LIMIT 1),
        GROUP_CONCAT(DISTINCT p.source_id),
        (SELECT l.ceiling_usd FROM job_limits l WHERE l.job_id = j.id)
    FROM jobs j LEFT JOIN pieces p ON p.job_id = j.id
    LEFT JOIN results r INDEXED BY results_costs ON r.cache_key = p.cache_key"
    };
}

/// Every job with its pieces' progress and cost, newest first.
pub(crate) const LIST_JOBS: &str = concat!(
    job_rows!(),
    "
    GROUP BY j.id
    ORDER BY j.created_at DESC"
);

/// One job's line of [`LIST_JOBS`]: the same columns, counted over that job's pieces alone.
pub(crate) const JOB_SUMMARY: &str = concat!(
    job_rows!(),
    "
    WHERE j.id = ?1
    GROUP BY j.id"
);

/// The jobs' own rows, newest first as [`LIST_JOBS`] lists them: no piece and no result read.
pub(crate) const JOB_HEADS: &str =
    "SELECT data, status, updated_at FROM jobs ORDER BY created_at DESC";

/// What a job's own calls cost: a piece done by this job paid for its result; a cached one
/// reused another's. Answers refused after being billed were paid for too, and so were the
/// passages corrected and the regions read again from its review (none when their answer came
/// from the cache). Costs are read from `results_costs`, as in [`LIST_JOBS`].
pub(crate) const SPENT: &str = "SELECT (SELECT COALESCE(SUM(r.cost_usd), 0) FROM pieces p
             JOIN results r INDEXED BY results_costs ON r.cache_key = p.cache_key
             WHERE p.job_id = ?1 AND p.status = 'done')
          + (SELECT COALESCE(SUM(cost_usd), 0) FROM charges WHERE job_id = ?1)
          + (SELECT COALESCE(SUM(cost_usd), 0) FROM passages WHERE job_id = ?1)
          + (SELECT COALESCE(SUM(cost_usd), 0) FROM region_readings WHERE job_id = ?1)";

/// A row of [`LIST_JOBS`] as SQLite gives it.
type JobRow = (
    (String, String, i64),
    (u32, u32, u32, u32),
    (Option<f64>, Option<f64>),
    Option<String>,
    Option<String>,
    Option<f64>,
);

fn job_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<JobRow> {
    Ok((
        (row.get(0)?, row.get(1)?, row.get(2)?),
        (row.get(3)?, row.get(4)?, row.get(5)?, row.get(6)?),
        (row.get(7)?, row.get(8)?),
        row.get(9)?,
        row.get(10)?,
        row.get(11)?,
    ))
}

/// A job's record and status as this version reads them; none for a record it cannot read,
/// which costs its own row and not the list ([`unreadable_jobs`] names it).
fn readable(data: &str, status: &str) -> Option<(Job, JobStatus)> {
    match (serde_json::from_str::<Job>(data), parse_status(status)) {
        (Ok(job), Ok(status)) => Some((job, status)),
        _ => None,
    }
}

/// A row of [`LIST_JOBS`] as the list shows it; none for a record this version cannot read.
fn summary_of(row: JobRow) -> Option<JobSummary> {
    let (
        (data, status, updated_at),
        (recorded, finished, failed, truncated),
        (kept, refused),
        workflow,
        opened,
        ceiling,
    ) = row;
    // What its results cost, and the answers billed but refused.
    let cost = match (kept, refused) {
        (None, None) => None,
        (kept, refused) => Some(kept.unwrap_or(0.0) + refused.unwrap_or(0.0)),
    };
    let (job, status) = readable(&data, &status)?;
    // Counted from the start: a source not opened yet counts the pieces it is sure to give,
    // not none.
    let opened: HashSet<SourceId> = opened
        .as_deref()
        .unwrap_or_default()
        .split(',')
        .filter_map(|id| id.parse().ok())
        .collect();
    let total = job.pieces_total(recorded, &opened);
    Some(JobSummary {
        models: job.models(),
        youtube: job.reads_youtube(),
        references: job.reads_references(),
        imported: job.is_imported(),
        workflow,
        id: job.id,
        name: job.name,
        task: job.task,
        status,
        created_at: job.created_at,
        updated_at: Timestamp(updated_at),
        source_count: job.sources.len() as u32,
        setup_count: job.setups.len() as u32,
        pieces_total: total,
        pieces_finished: finished,
        pieces_failed: failed,
        pieces_truncated: truncated,
        cost_usd: cost,
        ceiling_usd: ceiling,
        hold: None,
    })
}

pub(crate) fn list_jobs(store: &SqliteStore) -> Result<Vec<JobSummary>, StoreError> {
    let conn = store.read();
    let mut stmt = conn.prepare(LIST_JOBS).map_err(db)?;
    let rows = stmt.query_map([], job_row).map_err(db)?;
    let mut jobs = Vec::new();
    for row in rows {
        jobs.extend(summary_of(row.map_err(db)?));
    }
    Ok(jobs)
}

/// One job's line of the list; not found for a job that is not there, and for one whose record
/// this version cannot read, which the list leaves out.
pub(crate) fn job_summary(store: &SqliteStore, id: JobId) -> Result<JobSummary, StoreError> {
    let row = store
        .read()
        .prepare_cached(JOB_SUMMARY)
        .map_err(db)?
        .query_row([id.to_string()], job_row)
        .optional()
        .map_err(db)?;
    row.and_then(summary_of).ok_or(StoreError::NotFound)
}

/// The jobs the list holds, in its order, without their pieces: a record this version cannot
/// read is left out as the list leaves it out.
pub(crate) fn job_heads(store: &SqliteStore) -> Result<Vec<JobHead>, StoreError> {
    let conn = store.read();
    let mut stmt = conn.prepare(JOB_HEADS).map_err(db)?;
    let rows = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)?,
            ))
        })
        .map_err(db)?;
    let mut heads = Vec::new();
    for row in rows {
        let (data, status, updated_at) = row.map_err(db)?;
        let Some((job, status)) = readable(&data, &status) else {
            continue;
        };
        heads.push(JobHead {
            id: job.id,
            name: job.name,
            task: job.task,
            status,
            created_at: job.created_at,
            updated_at: Timestamp(updated_at),
        });
    }
    Ok(heads)
}

/// The jobs [`list_jobs`] leaves out: their record, or their status, cannot be read by this
/// version. Newest first, each with its name and what could not be read.
pub(crate) fn unreadable_jobs(
    store: &SqliteStore,
) -> Result<Vec<kalamu_core::UnreadableJob>, StoreError> {
    let conn = store.read();
    let mut stmt = conn
        .prepare("SELECT id, name, status, data FROM jobs ORDER BY created_at DESC, id")
        .map_err(db)?;
    let rows = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
            ))
        })
        .map_err(db)?;
    let mut out = Vec::new();
    for row in rows {
        let (id, name, status, data) = row.map_err(db)?;
        let reason = match (serde_json::from_str::<Job>(&data), parse_status(&status)) {
            (Ok(_), Ok(_)) => continue,
            (Err(e), _) => e.to_string(),
            (_, Err(e)) => e.to_string(),
        };
        out.push(kalamu_core::UnreadableJob { id, name, reason });
    }
    Ok(out)
}

pub(crate) fn job_sources(store: &SqliteStore) -> Result<Vec<JobSources>, StoreError> {
    let conn = store.read();
    let mut stmt = conn
        .prepare(
            "SELECT j.id, json_extract(s.value, '$.file_name'), json_extract(s.value, '$.title')
             FROM jobs j, json_each(j.data, '$.sources') s
             ORDER BY j.created_at DESC, j.id, s.key",
        )
        .map_err(db)?;
    let rows = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, Option<String>>(2)?,
            ))
        })
        .map_err(db)?;
    let mut out: Vec<JobSources> = Vec::new();
    for row in rows {
        let (id, file_name, title) = row.map_err(db)?;
        let job_id: JobId = id.parse().map_err(corrupt)?;
        if out.last().is_none_or(|j| j.job_id != job_id) {
            out.push(JobSources {
                job_id,
                names: Vec::new(),
            });
        }
        if let Some(job) = out.last_mut() {
            job.names.extend(file_name.into_iter().chain(title));
        }
    }
    Ok(out)
}

pub(crate) fn job_contents(store: &SqliteStore) -> Result<Vec<JobContent>, StoreError> {
    let conn = store.read();
    let mut stmt = conn
        .prepare(
            "WITH held(id, file) AS (
                 SELECT j.id, s.value FROM jobs j, json_each(j.data, '$.sources') s
                 UNION ALL
                 SELECT j.id, p.value FROM jobs j, json_each(j.data, '$.sources') s,
                     json_each(s.value, '$.pages') p
             )
             SELECT id, json_extract(file, '$.path'), json_extract(file, '$.size_bytes'),
                 json_extract(file, '$.modified_ms'), json_extract(file, '$.sha256')
             FROM held WHERE json_extract(file, '$.sha256') IS NOT NULL",
        )
        .map_err(db)?;
    let rows = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, Option<i64>>(2)?,
                row.get::<_, Option<i64>>(3)?,
                row.get::<_, String>(4)?,
            ))
        })
        .map_err(db)?;
    let mut out = Vec::new();
    for row in rows {
        let (id, path, size, modified_ms, sha256) = row.map_err(db)?;
        out.push(JobContent {
            job_id: id.parse().map_err(corrupt)?,
            path: path.unwrap_or_default(),
            size_bytes: size.and_then(|n| n.try_into().ok()).unwrap_or_default(),
            modified_ms,
            sha256,
        });
    }
    Ok(out)
}

pub(crate) fn set_job_status(
    store: &SqliteStore,
    id: JobId,
    status: JobStatus,
) -> Result<(), StoreError> {
    let changed = store
        .conn()
        .execute(
            "UPDATE jobs SET status = ?1, updated_at = ?2 WHERE id = ?3",
            params![status.as_str(), Timestamp::now().0, id.to_string()],
        )
        .map_err(db)?;
    if changed == 0 {
        return Err(StoreError::NotFound);
    }
    Ok(())
}

pub(crate) fn rename_job(store: &SqliteStore, id: JobId, name: &str) -> Result<(), StoreError> {
    change_job(store, id, |job| job.name = name.to_string())
}

pub(crate) fn set_job_output(
    store: &SqliteStore,
    id: JobId,
    output: &OutputSettings,
) -> Result<(), StoreError> {
    change_job(store, id, |job| job.output = output.clone())
}

pub(crate) fn create_finished_job(
    store: &SqliteStore,
    job: &Job,
    pieces: &[PieceState],
    results: &[StoredResult],
) -> Result<(), StoreError> {
    let mut conn = store.conn();
    let tx = conn.transaction().map_err(db)?;
    insert_job(&tx, job)?;
    for result in results {
        put_result_on(&tx, result)?;
    }
    for piece in pieces {
        upsert_piece_on(&tx, piece)?;
    }
    tx.commit().map_err(db)
}

pub(crate) fn set_recording(
    store: &SqliteStore,
    id: JobId,
    source: SourceId,
    recording: Option<&SourceFile>,
) -> Result<(), StoreError> {
    update_paired(store, id, source, |s| {
        let imported = s.imported.as_mut()?;
        imported.recording = recording.cloned().map(Box::new);
        Some(())
    })
}

pub(crate) fn set_scan(
    store: &SqliteStore,
    id: JobId,
    source: SourceId,
    scan: Option<&SourceFile>,
) -> Result<(), StoreError> {
    update_paired(store, id, source, |s| {
        let imported = s.imported_ocr.as_mut()?;
        imported.scan = scan.cloned().map(Box::new);
        Some(())
    })
}

fn update_paired(
    store: &SqliteStore,
    id: JobId,
    source: SourceId,
    pair: impl Fn(&mut SourceFile) -> Option<()>,
) -> Result<(), StoreError> {
    let mut conn = store.conn();
    let tx = conn.transaction().map_err(db)?;
    let mut paired = None;
    change_job_on(&tx, id, |job| {
        paired = job
            .sources
            .iter_mut()
            .find(|s| s.id == source)
            .and_then(&pair);
    })?;
    paired.ok_or(StoreError::NotFound)?;
    // The documents tied to that file hold it too: what a project file carries, and what is
    // looked for once files have moved, is read from them.
    let documents: Vec<(String, String)> = {
        let mut stmt = tx
            .prepare(
                "SELECT DISTINCT d.id, d.source FROM documents d
                 JOIN document_links l ON l.document_id = d.id
                 WHERE l.job_id = ?1 AND l.source_id = ?2",
            )
            .map_err(db)?;
        stmt.query_map(params![id.to_string(), source.to_string()], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })
        .map_err(db)?
        .collect::<Result<_, _>>()
        .map_err(db)?
    };
    for (document, data) in documents {
        let mut held: SourceFile = serde_json::from_str(&data).map_err(corrupt)?;
        if pair(&mut held).is_some() {
            tx.execute(
                "UPDATE documents SET source = ?1 WHERE id = ?2",
                params![to_json(&held)?, document],
            )
            .map_err(db)?;
        }
    }
    tx.commit().map_err(db)
}

/// Changes what a job's record says and nothing kept beside it.
fn change_job(
    store: &SqliteStore,
    id: JobId,
    change: impl FnOnce(&mut Job),
) -> Result<(), StoreError> {
    let mut conn = store.conn();
    let tx = conn.transaction().map_err(db)?;
    change_job_on(&tx, id, change)?;
    tx.commit().map_err(db)
}

/// [`change_job`] within a transaction. A job's name is kept twice, as a column and inside the
/// record; both change together.
fn change_job_on(
    tx: &Connection,
    id: JobId,
    change: impl FnOnce(&mut Job),
) -> Result<(), StoreError> {
    let data: Option<String> = tx
        .query_row(
            "SELECT data FROM jobs WHERE id = ?1",
            [id.to_string()],
            |row| row.get(0),
        )
        .optional()
        .map_err(db)?;
    let mut job: Job = serde_json::from_str(&data.ok_or(StoreError::NotFound)?).map_err(corrupt)?;
    change(&mut job);
    tx.execute(
        "UPDATE jobs SET name = ?1, data = ?2 WHERE id = ?3",
        params![job.name, to_json(&job)?, id.to_string()],
    )
    .map_err(db)?;
    Ok(())
}

/// Deletes jobs, with everything that cascades from them, in one transaction: all of them, or
/// none if one fails.
pub(crate) fn delete_jobs(store: &SqliteStore, ids: &[JobId]) -> Result<(), StoreError> {
    let mut conn = store.conn();
    let tx = conn.transaction().map_err(db)?;
    for id in ids {
        // What its batches left at the provider is still deleted afterwards.
        super::batches::keep_leftovers(&tx, *id)?;
        // A comparison's reference goes with it; the earlier job's own snapshots stay.
        super::frozen_references::forget(&tx, *id)?;
        tx.execute_cached("DELETE FROM jobs WHERE id = ?1", [id.to_string()])
            .map_err(db)?;
    }
    tx.commit().map_err(db)
}

pub(crate) fn mark_running_as_interrupted(store: &SqliteStore) -> Result<Vec<JobId>, StoreError> {
    let conn = store.conn();
    let mut stmt = conn
        .prepare("SELECT id FROM jobs WHERE status = 'running'")
        .map_err(db)?;
    let ids = stmt
        .query_map([], |row| row.get::<_, String>(0))
        .map_err(db)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(db)?;
    drop(stmt);
    conn.execute(
        "UPDATE jobs SET status = 'interrupted' WHERE status = 'running'",
        [],
    )
    .map_err(db)?;
    // A piece caught mid-call was never finished: it goes back to the queue.
    conn.execute(
        "UPDATE pieces SET status = 'pending' WHERE status = 'running'",
        [],
    )
    .map_err(db)?;
    // A passage asked about, or a region asked to be read again, from the review was waiting
    // for its model: no longer.
    super::proposals::cancel_waiting(&conn)?;
    ids.iter().map(|id| id.parse().map_err(corrupt)).collect()
}

pub(crate) fn upsert_piece(store: &SqliteStore, piece: &PieceState) -> Result<(), StoreError> {
    upsert_piece_on(&store.conn(), piece)
}

/// Records several pieces in one transaction: all of them, or none if one fails.
pub(crate) fn upsert_pieces(store: &SqliteStore, pieces: &[PieceState]) -> Result<(), StoreError> {
    let mut conn = store.conn();
    let tx = conn.transaction().map_err(db)?;
    for piece in pieces {
        upsert_piece_on(&tx, piece)?;
    }
    tx.commit().map_err(db)
}

/// Records a piece on `conn`, which may be a transaction's.
fn upsert_piece_on(conn: &Connection, piece: &PieceState) -> Result<(), StoreError> {
    conn.execute_cached(
        "INSERT INTO pieces
                (job_id, setup_id, source_id, idx, piece, status, cache_key, error, attempts,
                 updated_at, alone, error_reason)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
             ON CONFLICT (job_id, setup_id, source_id, idx) DO UPDATE SET
                piece = excluded.piece, status = excluded.status,
                cache_key = excluded.cache_key, error = excluded.error,
                attempts = excluded.attempts, updated_at = excluded.updated_at,
                alone = excluded.alone, error_reason = excluded.error_reason",
        params![
            piece.job_id.to_string(),
            piece.setup_id.to_string(),
            piece.source_id.to_string(),
            piece.index,
            to_json(&piece.piece)?,
            piece.status.as_str(),
            piece.cache_key,
            piece.error,
            piece.attempts,
            piece.updated_at.0,
            i64::from(piece.alone),
            piece.reason.as_ref().map(to_json).transpose()?,
        ],
    )
    .map_err(db)?;
    Ok(())
}

/// Why a piece failed, for the interface to word (#380's follow-up): a JSON column beside the
/// English sentence, NULL for a piece that failed before it was kept, or that has no id.
pub(crate) const ERROR_REASON: &str = "ALTER TABLE pieces ADD COLUMN error_reason TEXT;";

/// A stored reason read back: one this version cannot read is left out, and the interface
/// shows the English sentence kept beside it, as for a piece that failed before reasons were.
pub(crate) fn reason(stored: Option<&str>) -> Option<FailureReason> {
    stored.and_then(|s| serde_json::from_str(s).ok())
}

/// A job's pieces, or with `scope` one source's under one set-up, in their order.
pub(crate) fn pieces(
    store: &SqliteStore,
    job: JobId,
    scope: Option<(SetupId, SourceId)>,
) -> Result<Vec<PieceState>, StoreError> {
    let (sql, args) = scoped(
        "SELECT setup_id, source_id, idx, piece, status, cache_key, error, attempts,
                updated_at, alone, error_reason
         FROM pieces WHERE job_id = ?1",
        "ORDER BY source_id, setup_id, idx",
        "ORDER BY idx",
        job,
        scope,
    );
    let conn = store.conn();
    let mut stmt = conn.prepare(&sql).map_err(db)?;
    let rows = stmt
        .query_map(params_from_iter(&args), |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, u32>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, Option<String>>(5)?,
                row.get::<_, Option<String>>(6)?,
                row.get::<_, u32>(7)?,
                row.get::<_, i64>(8)?,
                row.get::<_, i64>(9)? != 0,
                row.get::<_, Option<String>>(10)?,
            ))
        })
        .map_err(db)?;
    let mut pieces = Vec::new();
    for row in rows {
        let (setup, source, index, piece, status, cache_key, error, attempts, updated, alone, why) =
            row.map_err(db)?;
        pieces.push(PieceState {
            job_id: job,
            setup_id: setup.parse::<SetupId>().map_err(corrupt)?,
            source_id: source.parse::<SourceId>().map_err(corrupt)?,
            index,
            piece: serde_json::from_str::<PieceRef>(&piece).map_err(corrupt)?,
            status: PieceStatus::parse(&status)
                .ok_or_else(|| corrupt(format!("unknown piece status {status}")))?,
            cache_key,
            error,
            reason: reason(why.as_deref()),
            attempts,
            updated_at: Timestamp(updated),
            alone,
        });
    }
    Ok(pieces)
}

pub(crate) fn cached_result(
    store: &SqliteStore,
    key: &CacheKey,
) -> Result<Option<StoredResult>, StoreError> {
    // Asked for each page of a document in turn: the statement is prepared once.
    let row = store
        .conn()
        .prepare_cached(
            "SELECT provider, model, output, cost_usd, duration_ms, created_at, request, read_on
             FROM results WHERE cache_key = ?1",
        )
        .map_err(db)?
        .query_row([key.as_str()], |row| {
            Ok((
                (
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, Option<f64>>(3)?,
                ),
                row.get::<_, i64>(4)?,
                row.get::<_, i64>(5)?,
                row.get::<_, Option<String>>(6)?,
                row.get::<_, Option<String>>(7)?,
            ))
        })
        .optional()
        .map_err(db)?;
    row.map(
        |((provider, model, output, cost_usd), duration_ms, created_at, request, read_on)| {
            Ok(StoredResult {
                cache_key: key.0.clone(),
                provider: ProviderId(provider),
                model,
                output: serde_json::from_str(&output).map_err(corrupt)?,
                // Results stored before the column existed have none.
                request: match request {
                    Some(json) => serde_json::from_str(&json).map_err(corrupt)?,
                    None => Vec::new(),
                },
                cost_usd,
                duration_ms: u64::try_from(duration_ms).unwrap_or_default(),
                created_at: Timestamp(created_at),
                // Results read before it was kept, and a company's, have none.
                read_on: read_on
                    .map(|json| serde_json::from_str(&json))
                    .transpose()
                    .map_err(corrupt)?,
            })
        },
    )
    .transpose()
}

pub(crate) fn spent(store: &SqliteStore, job: JobId) -> Result<f64, StoreError> {
    store
        .conn()
        .query_row(SPENT, [job.to_string()], |row| row.get(0))
        .map_err(db)
}

/// The stored answers no piece and no request made from the review names, as a condition on
/// `results`. `pieces.cache_key` and the `cache_key` of each of [`crate::proposals::TABLES`]
/// name results; a piece without a key yet keeps nothing, and its NULL must not empty the list
/// (`NOT IN` a list holding NULL matches nothing). A macro, so both statements below hold the
/// same words.
macro_rules! unused_results {
    () => {
        "cache_key NOT IN
        (SELECT cache_key FROM pieces WHERE cache_key IS NOT NULL)
        AND cache_key NOT IN (SELECT cache_key FROM passages)
        AND cache_key NOT IN (SELECT cache_key FROM region_readings)"
    };
}

/// Deletes the unused answers. One statement, so no piece takes up a key between the keys
/// being read and the results being deleted.
pub(crate) const PRUNE_RESULTS: &str = concat!("DELETE FROM results WHERE ", unused_results!());

/// Counts the unused answers, and what their rows hold in bytes: about what deleting them gives
/// back once the database is compacted.
pub(crate) const COUNT_UNUSED_RESULTS: &str = concat!(
    "SELECT COUNT(*), COALESCE(SUM(LENGTH(CAST(cache_key AS BLOB))
        + LENGTH(CAST(provider AS BLOB)) + LENGTH(CAST(model AS BLOB))
        + LENGTH(CAST(output AS BLOB)) + COALESCE(LENGTH(CAST(request AS BLOB)), 0)
        + COALESCE(LENGTH(CAST(read_on AS BLOB)), 0)), 0)
     FROM results WHERE ",
    unused_results!()
);

/// What clearing the unused answers would remove, without removing anything.
pub(crate) fn unused_results(store: &SqliteStore) -> Result<UnusedResults, StoreError> {
    let (results, bytes): (i64, i64) = store
        .read()
        .query_row(COUNT_UNUSED_RESULTS, [], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })
        .map_err(db)?;
    Ok(UnusedResults {
        results: u64::try_from(results).unwrap_or_default(),
        bytes: u64::try_from(bytes).unwrap_or_default(),
    })
}

pub(crate) fn prune_results(store: &SqliteStore) -> Result<PrunedResults, StoreError> {
    let conn = store.conn();
    let size = |conn: &Connection| -> Result<u64, StoreError> {
        let pages: i64 = conn
            .query_row("PRAGMA page_count", [], |row| row.get(0))
            .map_err(db)?;
        let page_size: i64 = conn
            .query_row("PRAGMA page_size", [], |row| row.get(0))
            .map_err(db)?;
        Ok(u64::try_from(pages.saturating_mul(page_size)).unwrap_or_default())
    };
    let before = size(&conn)?;
    let results = conn.execute(PRUNE_RESULTS, []).map_err(db)?;
    // Gives the space back to the system, as clearing the search index does.
    conn.execute_batch("VACUUM;").map_err(db)?;
    let after = size(&conn)?;
    // The rewrite went through the write-ahead log, which keeps the size of the whole database
    // until it is cut. The results are cleared either way, so a reader still on it only leaves
    // the log to be cut the next time.
    let _ = conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()));
    Ok(PrunedResults {
        results: results as u64,
        bytes: before.saturating_sub(after),
    })
}

pub(crate) fn put_result(store: &SqliteStore, result: &StoredResult) -> Result<(), StoreError> {
    put_result_on(&store.conn(), result)
}

/// Stores a result on `conn`, which may be a transaction's.
fn put_result_on(conn: &Connection, result: &StoredResult) -> Result<(), StoreError> {
    conn.execute(
        "INSERT OR IGNORE INTO results
            (cache_key, provider, model, output, cost_usd, duration_ms, created_at,
             request, truncated, read_on)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            result.cache_key,
            result.provider.as_str(),
            result.model,
            to_json(&result.output)?,
            result.cost_usd,
            i64::try_from(result.duration_ms).unwrap_or(i64::MAX),
            result.created_at.0,
            to_json(&result.request)?,
            result.output.truncated,
            result.read_on.as_ref().map(to_json).transpose()?,
        ],
    )
    .map_err(db)?;
    Ok(())
}
