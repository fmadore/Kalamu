//! [`DictionaryStore`] for the same database: a project's dictionary entries and the pairs the
//! researcher kept apart, the proposal jobs asked of a model and the proposals turned down.
//! Deleting the project removes them; nothing here reaches a result.

use kalamu_core::pseudonym::LeftAsWritten;
use kalamu_core::{
    DictionaryStore, DocumentId, Entry, EntryId, KeptApart, ProjectId, ProposalRequest, StoreError,
    Timestamp,
};
use rusqlite::params;

use super::{Cached, SqliteStore, corrupt, db, json_rows, to_json};

pub(crate) const MIGRATION: &str = r#"
CREATE TABLE dictionary_entries (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    namespace TEXT NOT NULL,
    label TEXT NOT NULL,
    forms TEXT NOT NULL,
    reviewed INTEGER NOT NULL DEFAULT 0,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);
CREATE INDEX dictionary_entries_by_project ON dictionary_entries(project_id);
CREATE TABLE dictionary_apart (
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    a TEXT NOT NULL REFERENCES dictionary_entries(id) ON DELETE CASCADE,
    b TEXT NOT NULL REFERENCES dictionary_entries(id) ON DELETE CASCADE,
    PRIMARY KEY (a, b)
);
"#;

/// Proposal requests and the proposals turned down, added after the first dictionary tables.
/// A request outlives its job, which is deleted apart; its answers are then simply gone.
/// The translation the researcher wants for an entry in each language (#167), as JSON by
/// language code. A project file carries the column.
pub(crate) const TRANSLATIONS: &str = r#"
ALTER TABLE dictionary_entries ADD COLUMN translations TEXT NOT NULL DEFAULT '{}';
"#;

pub(crate) const PROPOSALS: &str = r#"
CREATE TABLE dictionary_requests (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    created_at INTEGER NOT NULL,
    data TEXT NOT NULL
);
CREATE INDEX dictionary_requests_by_project ON dictionary_requests(project_id);
CREATE TABLE dictionary_dismissed (
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    namespace TEXT NOT NULL,
    key TEXT NOT NULL,
    PRIMARY KEY (project_id, namespace, key)
);
"#;

/// The replacements of a pseudonymised copy (#214), one per entry at most, gone with the entry.
/// A table of its own so that a project saved to a file, which carries the dictionary's tables by
/// name, leaves it out, and no export of the dictionary reads it.
pub(crate) const REPLACEMENTS: &str = r#"
CREATE TABLE dictionary_replacements (
    entry_id TEXT PRIMARY KEY REFERENCES dictionary_entries(id) ON DELETE CASCADE,
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    replacement TEXT NOT NULL,
    updated_at INTEGER NOT NULL
);
CREATE INDEX dictionary_replacements_by_project ON dictionary_replacements(project_id);
"#;

/// The names the researcher left as written in a document's pseudonymised copy (#214), each where
/// it stands in the text it was chosen on. Like the replacements, a table a project file does not
/// carry; gone with the document or the project. Not tied to the entry, so a choice whose entry
/// was merged away still counts as set aside when the copy is shown again.
pub(crate) const LEFT_AS_WRITTEN: &str = r#"
CREATE TABLE dictionary_left_as_written (
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    document_id TEXT NOT NULL REFERENCES documents(id) ON DELETE CASCADE,
    sha256 TEXT NOT NULL,
    at INTEGER NOT NULL,
    entry_id TEXT NOT NULL,
    written TEXT NOT NULL,
    left_at INTEGER NOT NULL,
    PRIMARY KEY (document_id, sha256, at, entry_id)
);
CREATE INDEX dictionary_left_as_written_by_project ON dictionary_left_as_written(project_id);
"#;

fn parse<T: std::str::FromStr>(s: &str) -> Result<T, StoreError>
where
    T::Err: std::fmt::Display,
{
    s.parse::<T>().map_err(corrupt)
}

/// The texts each request sent, by the SHA-256 of each, with the project they were written of.
pub(crate) fn texts(store: &SqliteStore) -> Result<Vec<(ProjectId, String)>, StoreError> {
    let conn = store.conn();
    let mut stmt = conn
        .prepare(
            "SELECT r.project_id, json_extract(g.value, '$.sha256')
             FROM dictionary_requests r, json_each(r.data, '$.groups') g
             WHERE json_extract(g.value, '$.sha256') IS NOT NULL
             ORDER BY r.created_at, r.rowid",
        )
        .map_err(db)?;
    let rows = stmt
        .query_map([], |row| Ok((row.get::<_, String>(0)?, row.get(1)?)))
        .map_err(db)?;
    rows.map(|row| {
        let (project, sha256) = row.map_err(db)?;
        Ok((parse(&project)?, sha256))
    })
    .collect()
}

impl DictionaryStore for SqliteStore {
    fn put_entries(&self, entries: &[Entry]) -> Result<(), StoreError> {
        let mut conn = self.conn();
        let tx = conn.transaction().map_err(db)?;
        for entry in entries {
            tx.execute_cached(
                "INSERT INTO dictionary_entries
                    (id, project_id, namespace, label, forms, reviewed, created_at, updated_at,
                     translations)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
                 ON CONFLICT(id) DO UPDATE SET label = ?4, forms = ?5, reviewed = ?6,
                    updated_at = ?8, translations = ?9",
                params![
                    entry.id.to_string(),
                    entry.project_id.to_string(),
                    entry.namespace,
                    entry.label,
                    to_json(&entry.forms)?,
                    entry.reviewed,
                    entry.created_at.0,
                    entry.updated_at.0,
                    to_json(&entry.translations)?,
                ],
            )
            .map_err(db)?;
        }
        tx.commit().map_err(db)
    }

    fn entries(&self, project: ProjectId) -> Result<Vec<Entry>, StoreError> {
        let conn = self.conn();
        let mut stmt = conn
            .prepare(
                "SELECT id, project_id, namespace, label, forms, reviewed, created_at, updated_at,
                        translations
                 FROM dictionary_entries WHERE project_id = ?1 ORDER BY created_at, rowid",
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
                    row.get::<_, bool>(5)?,
                    row.get::<_, i64>(6)?,
                    row.get::<_, i64>(7)?,
                    row.get::<_, String>(8)?,
                ))
            })
            .map_err(db)?;
        let mut entries = Vec::new();
        for row in rows {
            let (id, project_id, namespace, label, forms, reviewed, created, updated, translations) =
                row.map_err(db)?;
            entries.push(Entry {
                id: parse(&id)?,
                project_id: parse(&project_id)?,
                namespace,
                label,
                forms: serde_json::from_str(&forms).map_err(corrupt)?,
                reviewed,
                translations: serde_json::from_str(&translations).map_err(corrupt)?,
                created_at: Timestamp(created),
                updated_at: Timestamp(updated),
            });
        }
        Ok(entries)
    }

    fn delete_entry(&self, id: EntryId) -> Result<(), StoreError> {
        self.conn()
            .execute(
                "DELETE FROM dictionary_entries WHERE id = ?1",
                [id.to_string()],
            )
            .map_err(db)?;
        Ok(())
    }

    fn put_apart(&self, project: ProjectId, pair: &KeptApart) -> Result<(), StoreError> {
        self.conn()
            .execute(
                "INSERT OR IGNORE INTO dictionary_apart (project_id, a, b) VALUES (?1, ?2, ?3)",
                params![project.to_string(), pair.a.to_string(), pair.b.to_string()],
            )
            .map_err(db)?;
        Ok(())
    }

    fn remove_apart(&self, pair: &KeptApart) -> Result<(), StoreError> {
        self.conn()
            .execute(
                "DELETE FROM dictionary_apart WHERE a = ?1 AND b = ?2",
                params![pair.a.to_string(), pair.b.to_string()],
            )
            .map_err(db)?;
        Ok(())
    }

    fn apart(&self, project: ProjectId) -> Result<Vec<KeptApart>, StoreError> {
        let conn = self.conn();
        let mut stmt = conn
            .prepare("SELECT a, b FROM dictionary_apart WHERE project_id = ?1 ORDER BY rowid")
            .map_err(db)?;
        let rows = stmt
            .query_map([project.to_string()], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(db)?;
        let mut pairs = Vec::new();
        for row in rows {
            let (a, b) = row.map_err(db)?;
            pairs.push(KeptApart {
                a: parse(&a)?,
                b: parse(&b)?,
            });
        }
        Ok(pairs)
    }

    fn put_request(&self, request: &ProposalRequest) -> Result<(), StoreError> {
        self.conn()
            .execute(
                "INSERT INTO dictionary_requests (id, project_id, created_at, data)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(id) DO UPDATE SET data = ?4",
                params![
                    request.id,
                    request.project_id.to_string(),
                    request.created_at.0,
                    to_json(request)?,
                ],
            )
            .map_err(db)?;
        Ok(())
    }

    fn requests(&self, project: ProjectId) -> Result<Vec<ProposalRequest>, StoreError> {
        json_rows(
            &self.conn(),
            "SELECT data FROM dictionary_requests WHERE project_id = ?1
             ORDER BY created_at, rowid",
            [project.to_string()],
        )
    }

    fn delete_request(&self, id: &str) -> Result<(), StoreError> {
        self.conn()
            .execute("DELETE FROM dictionary_requests WHERE id = ?1", [id])
            .map_err(db)?;
        Ok(())
    }

    fn put_dismissed(
        &self,
        project: ProjectId,
        namespace: &str,
        key: &str,
    ) -> Result<(), StoreError> {
        self.conn()
            .execute(
                "INSERT OR IGNORE INTO dictionary_dismissed (project_id, namespace, key)
                 VALUES (?1, ?2, ?3)",
                params![project.to_string(), namespace, key],
            )
            .map_err(db)?;
        Ok(())
    }

    fn remove_dismissed(
        &self,
        project: ProjectId,
        namespace: &str,
        key: &str,
    ) -> Result<(), StoreError> {
        self.conn()
            .execute(
                "DELETE FROM dictionary_dismissed
                 WHERE project_id = ?1 AND namespace = ?2 AND key = ?3",
                params![project.to_string(), namespace, key],
            )
            .map_err(db)?;
        Ok(())
    }

    fn dismissed(&self, project: ProjectId) -> Result<Vec<(String, String)>, StoreError> {
        let conn = self.conn();
        let mut stmt = conn
            .prepare(
                "SELECT namespace, key FROM dictionary_dismissed WHERE project_id = ?1
                 ORDER BY rowid",
            )
            .map_err(db)?;
        let rows = stmt
            .query_map([project.to_string()], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(db)?;
        rows.map(|r| r.map_err(db)).collect()
    }

    fn replacements(&self, project: ProjectId) -> Result<Vec<(EntryId, String)>, StoreError> {
        let conn = self.conn();
        let mut stmt = conn
            .prepare(
                "SELECT entry_id, replacement FROM dictionary_replacements WHERE project_id = ?1
                 ORDER BY rowid",
            )
            .map_err(db)?;
        let rows = stmt
            .query_map([project.to_string()], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(db)?;
        let mut out = Vec::new();
        for row in rows {
            let (entry, replacement) = row.map_err(db)?;
            out.push((parse(&entry)?, replacement));
        }
        Ok(out)
    }

    fn set_replacement(
        &self,
        project: ProjectId,
        entry: EntryId,
        replacement: Option<&str>,
    ) -> Result<(), StoreError> {
        let conn = self.conn();
        match replacement {
            Some(text) => conn.execute(
                "INSERT INTO dictionary_replacements (entry_id, project_id, replacement, updated_at)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(entry_id) DO UPDATE SET replacement = ?3, updated_at = ?4",
                params![
                    entry.to_string(),
                    project.to_string(),
                    text,
                    Timestamp::now().0
                ],
            ),
            None => conn.execute(
                "DELETE FROM dictionary_replacements WHERE entry_id = ?1 AND project_id = ?2",
                params![entry.to_string(), project.to_string()],
            ),
        }
        .map_err(db)?;
        Ok(())
    }

    fn left_as_written(
        &self,
        project: ProjectId,
        document: DocumentId,
    ) -> Result<Vec<LeftAsWritten>, StoreError> {
        let conn = self.conn();
        let mut stmt = conn
            .prepare(
                "SELECT sha256, at, entry_id, written FROM dictionary_left_as_written
                 WHERE project_id = ?1 AND document_id = ?2 ORDER BY rowid",
            )
            .map_err(db)?;
        let rows = stmt
            .query_map(params![project.to_string(), document.to_string()], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                ))
            })
            .map_err(db)?;
        let mut out = Vec::new();
        for row in rows {
            let (sha256, at, entry, written) = row.map_err(db)?;
            out.push(LeftAsWritten {
                sha256,
                at: u32::try_from(at).map_err(corrupt)?,
                entry: parse(&entry)?,
                written,
            });
        }
        Ok(out)
    }

    fn put_left_as_written(
        &self,
        project: ProjectId,
        document: DocumentId,
        left: &LeftAsWritten,
    ) -> Result<(), StoreError> {
        self.conn()
            .execute(
                "INSERT INTO dictionary_left_as_written
                    (project_id, document_id, sha256, at, entry_id, written, left_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT DO UPDATE SET written = ?6",
                params![
                    project.to_string(),
                    document.to_string(),
                    left.sha256,
                    i64::from(left.at),
                    left.entry.to_string(),
                    left.written,
                    Timestamp::now().0
                ],
            )
            .map_err(db)?;
        Ok(())
    }

    fn remove_left_as_written(
        &self,
        project: ProjectId,
        document: DocumentId,
        left: &LeftAsWritten,
    ) -> Result<(), StoreError> {
        self.conn()
            .execute(
                "DELETE FROM dictionary_left_as_written WHERE project_id = ?1 AND document_id = ?2
                    AND sha256 = ?3 AND at = ?4 AND entry_id = ?5",
                params![
                    project.to_string(),
                    document.to_string(),
                    left.sha256,
                    i64::from(left.at),
                    left.entry.to_string()
                ],
            )
            .map_err(db)?;
        Ok(())
    }
}
