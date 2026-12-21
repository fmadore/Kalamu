//! A comparison's reference (#361): each snapshot of the earlier job's corrected and reviewed
//! pages, linked to the comparison and the document it scores, with its text. The snapshot
//! itself is kept with the others (`snapshots`), apart from the job it was taken from, so
//! deleting that job loses nothing; deleting the comparison deletes the link, the text, and
//! the snapshot when no other comparison carries it.

use kalamu_core::{FrozenReference, JobId, StoreError};
use rusqlite::params;

use super::{Cached, SqliteStore, corrupt, db, to_json};

pub(crate) const MIGRATION: &str = r#"
CREATE TABLE frozen_references (
    job_id TEXT NOT NULL REFERENCES jobs(id) ON DELETE CASCADE,
    source_id TEXT NOT NULL,
    snapshot_id TEXT NOT NULL,
    text TEXT NOT NULL,
    seq INTEGER NOT NULL,
    PRIMARY KEY (job_id, snapshot_id)
);
"#;

pub(crate) fn put(store: &SqliteStore, reference: &FrozenReference) -> Result<(), StoreError> {
    let mut conn = store.conn();
    let tx = conn.transaction().map_err(db)?;
    let snapshot = &reference.snapshot;
    tx.execute(
        "INSERT OR IGNORE INTO snapshots (id, job_id, data, created_at) VALUES (?1, ?2, ?3, ?4)",
        params![
            snapshot.id,
            snapshot.job_id.to_string(),
            to_json(snapshot)?,
            snapshot.created_at.0,
        ],
    )
    .map_err(db)?;
    tx.execute(
        "INSERT OR REPLACE INTO frozen_references (job_id, source_id, snapshot_id, text, seq)
         VALUES (?1, ?2, ?3, ?4,
             (SELECT COUNT(*) FROM frozen_references WHERE job_id = ?1))",
        params![
            reference.job_id.to_string(),
            reference.source_id.to_string(),
            snapshot.id,
            reference.text,
        ],
    )
    .map_err(db)?;
    tx.commit().map_err(db)
}

pub(crate) fn of_job(store: &SqliteStore, job: JobId) -> Result<Vec<FrozenReference>, StoreError> {
    let conn = store.conn();
    let mut stmt = conn
        .prepare(
            "SELECT r.source_id, r.text, s.data FROM frozen_references r
             JOIN snapshots s ON s.id = r.snapshot_id
             WHERE r.job_id = ?1 ORDER BY r.seq",
        )
        .map_err(db)?;
    let rows = stmt
        .query_map([job.to_string()], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })
        .map_err(db)?;
    let mut out = Vec::new();
    for row in rows {
        let (source, text, data) = row.map_err(db)?;
        out.push(FrozenReference {
            job_id: job,
            source_id: source.parse().map_err(corrupt)?,
            snapshot: serde_json::from_str(&data).map_err(corrupt)?,
            text,
        });
    }
    Ok(out)
}

/// Deletes the snapshots of the comparison `job`'s reference that no other comparison carries;
/// its links and texts go with the job itself.
pub(crate) fn forget(tx: &rusqlite::Transaction<'_>, job: JobId) -> Result<(), StoreError> {
    tx.execute_cached(
        "DELETE FROM snapshots WHERE id IN
             (SELECT snapshot_id FROM frozen_references WHERE job_id = ?1)
         AND id NOT IN (SELECT snapshot_id FROM frozen_references WHERE job_id != ?1)",
        [job.to_string()],
    )
    .map_err(db)?;
    Ok(())
}
