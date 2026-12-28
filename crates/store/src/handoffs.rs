//! Reviewed selections handed on to a job (#671): each record whole, with what a list of them
//! shows kept beside it, so that listing never reads the documents of every run. A record
//! outlives its job, whose deletion does not change what was decided, and goes with its project.

use kalamu_core::{DocumentLink, Handoff, HandoffId, HandoffSummary, JobId, ProjectId, StoreError};
use rusqlite::{OptionalExtension, params};

use super::{SqliteStore, corrupt, db, projects, to_json};

pub(crate) const MIGRATION: &str = r#"
CREATE TABLE handoffs (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    job_id TEXT NOT NULL,
    approved_at INTEGER NOT NULL,
    summary TEXT NOT NULL,
    data TEXT NOT NULL
);
CREATE INDEX handoffs_by_project ON handoffs(project_id, approved_at DESC);
CREATE INDEX handoffs_by_job ON handoffs(job_id);
"#;

/// Writes a record with the links of its job's sources, all or none.
pub(crate) fn put(
    store: &SqliteStore,
    handoff: &Handoff,
    links: &[DocumentLink],
) -> Result<(), StoreError> {
    let mut conn = store.conn();
    let tx = conn.transaction().map_err(db)?;
    tx.execute(
        "INSERT INTO handoffs (id, project_id, job_id, approved_at, summary, data)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            handoff.id.to_string(),
            handoff.project_id.to_string(),
            handoff.job_id.to_string(),
            handoff.approved_at.0,
            to_json(&handoff.summary())?,
            to_json(handoff)?,
        ],
    )
    .map_err(db)?;
    for link in links {
        projects::put_link_on(&tx, link)?;
    }
    tx.commit().map_err(db)
}

/// A project's records, newest first.
pub(crate) fn list(
    store: &SqliteStore,
    project: ProjectId,
) -> Result<Vec<HandoffSummary>, StoreError> {
    let conn = store.read();
    let mut stmt = conn
        .prepare(
            "SELECT summary FROM handoffs WHERE project_id = ?1
             ORDER BY approved_at DESC, rowid DESC",
        )
        .map_err(db)?;
    let rows = stmt
        .query_map([project.to_string()], |row| row.get::<_, String>(0))
        .map_err(db)?;
    rows.map(|row| serde_json::from_str(&row.map_err(db)?).map_err(corrupt))
        .collect()
}

pub(crate) fn get(store: &SqliteStore, id: HandoffId) -> Result<Handoff, StoreError> {
    let data: Option<String> = store
        .read()
        .query_row(
            "SELECT data FROM handoffs WHERE id = ?1",
            [id.to_string()],
            |row| row.get(0),
        )
        .optional()
        .map_err(db)?;
    serde_json::from_str(&data.ok_or(StoreError::NotFound)?).map_err(corrupt)
}

pub(crate) fn of_job(
    store: &SqliteStore,
    job: JobId,
) -> Result<Option<HandoffSummary>, StoreError> {
    let summary: Option<String> = store
        .read()
        .query_row(
            "SELECT summary FROM handoffs WHERE job_id = ?1",
            [job.to_string()],
            |row| row.get(0),
        )
        .optional()
        .map_err(db)?;
    summary
        .map(|s| serde_json::from_str(&s).map_err(corrupt))
        .transpose()
}
