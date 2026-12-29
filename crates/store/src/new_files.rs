//! The folders a project looks in for what is new (#589), and the files met there that it does
//! not hold: those left out, so that none is said new twice, and those read to their
//! fingerprint, so that none is read twice. Paths of this computer: a project file does not
//! carry them. Deleting the project deletes them.

use kalamu_core::new_files::{FolderFile, ProjectFolder};
use kalamu_core::{ProjectId, StoreError, Timestamp};
use rusqlite::params;

use super::{SqliteStore, corrupt, db};

pub(crate) const MIGRATION: &str = r#"
CREATE TABLE project_folders (
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    folder TEXT NOT NULL,
    deep INTEGER NOT NULL,
    followed INTEGER NOT NULL,
    looked_at INTEGER,
    PRIMARY KEY (project_id, folder)
) WITHOUT ROWID;
CREATE TABLE folder_files (
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    path TEXT NOT NULL,
    size_bytes INTEGER NOT NULL,
    modified_ms INTEGER,
    sha256 TEXT,
    left_out INTEGER NOT NULL,
    PRIMARY KEY (project_id, path)
) WITHOUT ROWID;
"#;

pub(crate) fn folders(
    store: &SqliteStore,
    project: ProjectId,
) -> Result<Vec<ProjectFolder>, StoreError> {
    let conn = store.read();
    let mut stmt = conn
        .prepare_cached(
            "SELECT folder, deep, followed, looked_at FROM project_folders
             WHERE project_id = ?1 ORDER BY folder",
        )
        .map_err(db)?;
    let rows = stmt
        .query_map([project.to_string()], |row| {
            Ok(ProjectFolder {
                folder: row.get(0)?,
                deep: row.get(1)?,
                followed: row.get(2)?,
                looked_at: row.get::<_, Option<i64>>(3)?.map(Timestamp),
            })
        })
        .map_err(db)?;
    rows.collect::<Result<_, _>>().map_err(db)
}

pub(crate) fn files(
    store: &SqliteStore,
    project: ProjectId,
) -> Result<Vec<FolderFile>, StoreError> {
    let conn = store.read();
    let mut stmt = conn
        .prepare_cached(
            "SELECT path, size_bytes, modified_ms, sha256, left_out FROM folder_files
             WHERE project_id = ?1 ORDER BY path",
        )
        .map_err(db)?;
    let rows = stmt
        .query_map([project.to_string()], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, Option<i64>>(2)?,
                row.get::<_, Option<String>>(3)?,
                row.get::<_, bool>(4)?,
            ))
        })
        .map_err(db)?;
    rows.map(|row| {
        let (path, size, modified_ms, sha256, left_out) = row.map_err(db)?;
        Ok(FolderFile {
            path,
            size_bytes: u64::try_from(size).map_err(corrupt)?,
            modified_ms,
            sha256,
            left_out,
        })
    })
    .collect()
}

const PUT_FOLDER: &str = "INSERT INTO project_folders
         (project_id, folder, deep, followed, looked_at)
     VALUES (?1, ?2, ?3, ?4, ?5)
     ON CONFLICT (project_id, folder) DO UPDATE
     SET deep = ?3, followed = ?4, looked_at = ?5";

/// Writes what the researcher asked of a folder, over what was.
pub(crate) fn put_folder(
    store: &SqliteStore,
    project: ProjectId,
    folder: &ProjectFolder,
) -> Result<(), StoreError> {
    let project = project.to_string();
    let row = folder_row(&project, folder);
    store.conn().execute(PUT_FOLDER, row).map_err(db)?;
    Ok(())
}

type FolderRow<'a> = (&'a str, &'a str, bool, bool, Option<i64>);

fn folder_row<'a>(project: &'a str, folder: &'a ProjectFolder) -> FolderRow<'a> {
    let looked_at = folder.looked_at.map(|t| t.0);
    (
        project,
        &folder.folder,
        folder.deep,
        folder.followed,
        looked_at,
    )
}

/// Writes what a look found, all or none: the folders it looked through for the first time and
/// the files it met, a folder never kept as looked through without the files it held. What the
/// researcher asked while it looked stands: a folder stopped or added since stays so, and a
/// file left out is never taken back.
pub(crate) fn note(
    store: &SqliteStore,
    project: ProjectId,
    folders: &[ProjectFolder],
    files: &[FolderFile],
) -> Result<(), StoreError> {
    if folders.is_empty() && files.is_empty() {
        return Ok(());
    }
    let project = project.to_string();
    let mut conn = store.conn();
    let tx = conn.transaction().map_err(db)?;
    {
        let looked = format!(
            "{PUT_FOLDER}
             WHERE deep = ?3 AND followed = ?4 AND looked_at IS NULL"
        );
        let mut folder = tx.prepare_cached(&looked).map_err(db)?;
        for f in folders {
            folder.execute(folder_row(&project, f)).map_err(db)?;
        }
        let mut file = tx
            .prepare_cached(
                "INSERT INTO folder_files
                     (project_id, path, size_bytes, modified_ms, sha256, left_out)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT (project_id, path) DO UPDATE
                 SET size_bytes = ?3, modified_ms = ?4, sha256 = ?5,
                     left_out = max(left_out, ?6)",
            )
            .map_err(db)?;
        for f in files {
            let size = i64::try_from(f.size_bytes).unwrap_or(i64::MAX);
            file.execute(params![
                project,
                f.path,
                size,
                f.modified_ms,
                f.sha256,
                f.left_out
            ])
            .map_err(db)?;
        }
    }
    tx.commit().map_err(db)
}
