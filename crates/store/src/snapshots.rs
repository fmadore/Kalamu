//! Snapshots of corrected text, kept apart from the jobs they were taken from: a later analysis
//! still knows what it read after the earlier job is deleted.

use std::collections::HashMap;

use kalamu_core::{Snapshot, StoreError};
use rusqlite::{OptionalExtension, params};

use super::{SqliteStore, corrupt, db, to_json};

pub(crate) const MIGRATION: &str = r#"
CREATE TABLE snapshots (
    id TEXT PRIMARY KEY,
    job_id TEXT NOT NULL,
    data TEXT NOT NULL,
    created_at INTEGER NOT NULL
);
"#;

pub(crate) fn put(store: &SqliteStore, snapshot: &Snapshot) -> Result<(), StoreError> {
    store
        .conn()
        .execute(
            "INSERT OR IGNORE INTO snapshots (id, job_id, data, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![
                snapshot.id,
                snapshot.job_id.to_string(),
                to_json(snapshot)?,
                snapshot.created_at.0,
            ],
        )
        .map_err(db)?;
    Ok(())
}

pub(crate) fn get(store: &SqliteStore, id: &str) -> Result<Snapshot, StoreError> {
    let data: Option<String> = store
        .conn()
        .query_row("SELECT data FROM snapshots WHERE id = ?1", [id], |row| {
            row.get(0)
        })
        .optional()
        .map_err(db)?;
    serde_json::from_str(&data.ok_or(StoreError::NotFound)?).map_err(corrupt)
}

/// What the texts under a JSON list of ids lack, those that lack nothing left out.
pub(crate) const MISSING: &str = "SELECT id, json_extract(data, '$.missing')
    FROM snapshots
    WHERE id IN (SELECT value FROM json_each(?1))
      AND json_array_length(data, '$.missing') > 0";

pub(crate) fn missing(
    store: &SqliteStore,
    ids: &[&str],
) -> Result<HashMap<String, Vec<u32>>, StoreError> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let conn = store.read();
    let mut stmt = conn.prepare_cached(MISSING).map_err(db)?;
    let rows = stmt
        .query_map([to_json(&ids)?], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })
        .map_err(db)?;
    let mut out = HashMap::new();
    for row in rows {
        let (id, missing) = row.map_err(db)?;
        out.insert(id, serde_json::from_str(&missing).map_err(corrupt)?);
    }
    Ok(out)
}
