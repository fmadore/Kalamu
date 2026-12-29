//! What the researcher looked at in a translation and found right (#679): beside the job, never
//! in its answers nor its corrections, each known by what it was told of
//! ([`kalamu_core::TranslationDoubt::key`]), so that nothing here is about a passage that has
//! changed since.

use kalamu_core::{AcceptedDoubt, JobId, StoreError, Timestamp};
use rusqlite::params;

use super::{SqliteStore, corrupt, db};

pub(crate) const MIGRATION: &str = r#"
CREATE TABLE accepted_doubts (
    job_id TEXT NOT NULL REFERENCES jobs(id) ON DELETE CASCADE,
    setup_id TEXT NOT NULL,
    source_id TEXT NOT NULL,
    idx INTEGER NOT NULL,
    doubt TEXT NOT NULL,
    accepted_at INTEGER NOT NULL,
    PRIMARY KEY (job_id, setup_id, source_id, idx, doubt)
);
"#;

pub(crate) fn set(
    store: &SqliteStore,
    doubt: &AcceptedDoubt,
    accepted: bool,
) -> Result<(), StoreError> {
    let sql = if accepted {
        "INSERT INTO accepted_doubts (job_id, setup_id, source_id, idx, doubt, accepted_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6) ON CONFLICT DO NOTHING"
    } else {
        "DELETE FROM accepted_doubts WHERE job_id = ?1 AND setup_id = ?2 AND source_id = ?3
         AND idx = ?4 AND doubt = ?5 AND ?6 IS NOT NULL"
    };
    store
        .conn()
        .execute(
            sql,
            params![
                doubt.job_id.to_string(),
                doubt.setup_id.to_string(),
                doubt.source_id.to_string(),
                doubt.index,
                doubt.key,
                doubt.accepted_at.0,
            ],
        )
        .map(|_| ())
        .map_err(db)
}

pub(crate) fn of_job(store: &SqliteStore, job: JobId) -> Result<Vec<AcceptedDoubt>, StoreError> {
    let conn = store.read();
    let mut stmt = conn
        .prepare_cached(
            "SELECT setup_id, source_id, idx, doubt, accepted_at FROM accepted_doubts
             WHERE job_id = ?1",
        )
        .map_err(db)?;
    let rows = stmt
        .query_map([job.to_string()], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
            ))
        })
        .map_err(db)?;
    rows.map(|row| {
        let (setup, source, index, key, accepted_at) = row.map_err(db)?;
        Ok(AcceptedDoubt {
            job_id: job,
            setup_id: setup.parse().map_err(corrupt)?,
            source_id: source.parse().map_err(corrupt)?,
            index,
            key,
            accepted_at: Timestamp(accepted_at),
        })
    })
    .collect()
}
