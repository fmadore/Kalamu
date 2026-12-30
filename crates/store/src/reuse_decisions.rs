//! What the researcher said of the passages a project's documents share (#672): each decision
//! whole, with both wordings as they stood. One goes with either of its documents, and with its
//! project; the jobs the texts were read in may be deleted, and what was decided stands.

use kalamu_core::{ProjectId, ReuseDecision, ReuseDecisionId, StoreError};
use rusqlite::params;

use super::{SqliteStore, corrupt, db, to_json};

pub(crate) const MIGRATION: &str = r#"
CREATE TABLE reuse_decisions (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    own_id TEXT NOT NULL REFERENCES documents(id) ON DELETE CASCADE,
    other_id TEXT NOT NULL REFERENCES documents(id) ON DELETE CASCADE,
    decided_at INTEGER NOT NULL,
    data TEXT NOT NULL
);
CREATE INDEX reuse_decisions_by_project ON reuse_decisions(project_id, decided_at);
CREATE INDEX reuse_decisions_by_own ON reuse_decisions(own_id);
CREATE INDEX reuse_decisions_by_other ON reuse_decisions(other_id);
"#;

pub(crate) fn list(
    store: &SqliteStore,
    project: ProjectId,
) -> Result<Vec<ReuseDecision>, StoreError> {
    let conn = store.read();
    let mut stmt = conn
        .prepare(
            "SELECT data FROM reuse_decisions WHERE project_id = ?1 ORDER BY decided_at, rowid",
        )
        .map_err(db)?;
    let rows = stmt
        .query_map([project.to_string()], |row| row.get::<_, String>(0))
        .map_err(db)?;
    rows.map(|row| serde_json::from_str(&row.map_err(db)?).map_err(corrupt))
        .collect()
}

pub(crate) fn put(store: &SqliteStore, decision: &ReuseDecision) -> Result<(), StoreError> {
    store
        .conn()
        .execute(
            "INSERT INTO reuse_decisions (id, project_id, own_id, other_id, decided_at, data)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(id) DO UPDATE SET own_id = ?3, other_id = ?4, decided_at = ?5, data = ?6",
            params![
                decision.id.to_string(),
                decision.project_id.to_string(),
                decision.own.document_id.to_string(),
                decision.other.document_id.to_string(),
                decision.decided_at.0,
                to_json(decision)?,
            ],
        )
        .map(|_| ())
        .map_err(db)
}

pub(crate) fn delete(store: &SqliteStore, id: ReuseDecisionId) -> Result<(), StoreError> {
    let deleted = store
        .conn()
        .execute(
            "DELETE FROM reuse_decisions WHERE id = ?1",
            [id.to_string()],
        )
        .map_err(db)?;
    if deleted == 0 {
        return Err(StoreError::NotFound);
    }
    Ok(())
}
