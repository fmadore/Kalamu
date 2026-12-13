//! Researcher analytic memos and fieldnotes attached to a project's documents, themes, or
//! quotations.

use kalamu_core::{Memo, MemoId, MemoTarget, ProjectId, StoreError, Timestamp};
use rusqlite::{OptionalExtension, params};

use super::{SqliteStore, corrupt, db, to_json};

pub(crate) const MIGRATION: &str = r#"
CREATE TABLE memos (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    target TEXT NOT NULL,
    title TEXT NOT NULL,
    body TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);
CREATE INDEX memos_by_project ON memos(project_id, updated_at DESC);
"#;

pub(crate) fn list(store: &SqliteStore, project: ProjectId) -> Result<Vec<Memo>, StoreError> {
    let conn = store.conn();
    let mut stmt = conn
        .prepare(
            "SELECT id, project_id, target, title, body, created_at, updated_at
             FROM memos WHERE project_id = ?1 ORDER BY updated_at DESC, rowid DESC",
        )
        .map_err(db)?;
    let rows = stmt
        .query_map([project.to_string()], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, i64>(5)?,
                row.get::<_, i64>(6)?,
            ))
        })
        .map_err(db)?;
    let mut out = Vec::new();
    for row in rows {
        let (id_str, proj_str, target_json, title, body, created_at, updated_at) =
            row.map_err(db)?;
        let id: MemoId = id_str.parse().map_err(corrupt)?;
        let project_id: ProjectId = proj_str.parse().map_err(corrupt)?;
        let target: MemoTarget = serde_json::from_str(&target_json).map_err(corrupt)?;
        out.push(Memo {
            id,
            project_id,
            target,
            title,
            body,
            created_at: Timestamp(created_at),
            updated_at: Timestamp(updated_at),
        });
    }
    Ok(out)
}

pub(crate) fn put(store: &SqliteStore, memo: &Memo) -> Result<(), StoreError> {
    let target = to_json(&memo.target)?;
    store
        .conn()
        .execute(
            "INSERT INTO memos (id, project_id, target, title, body, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(id) DO UPDATE SET target = ?3, title = ?4, body = ?5, updated_at = ?7",
            params![
                memo.id.to_string(),
                memo.project_id.to_string(),
                target,
                memo.title,
                memo.body,
                memo.created_at.0,
                memo.updated_at.0,
            ],
        )
        .map_err(db)?;
    Ok(())
}

pub(crate) fn delete(store: &SqliteStore, id: MemoId) -> Result<(), StoreError> {
    let existing: Option<String> = store
        .conn()
        .query_row(
            "SELECT id FROM memos WHERE id = ?1",
            [id.to_string()],
            |row| row.get(0),
        )
        .optional()
        .map_err(db)?;
    if existing.is_none() {
        return Err(StoreError::NotFound);
    }
    store
        .conn()
        .execute("DELETE FROM memos WHERE id = ?1", [id.to_string()])
        .map_err(db)?;
    Ok(())
}
