//! Whether a project file's database is one Kalamu made: the tables and indexes the version that
//! saved it had, written as that version wrote them, and nothing else. Every release made them
//! by the same migrations, so the two are compared word for word, and a file whose database
//! holds a view, a trigger, a column or a table more is refused before any of it is read.

use std::sync::{Arc, OnceLock};

use kalamu_core::ProjectFileError;
use rusqlite::{Connection, OptionalExtension};

use super::readable::refused;
use super::{FILE_TABLES, read_err};
use crate::OpenFailure;

/// The table that says a database is a project file, the same in every version of the format:
/// what a later version is recognised by.
const HEADER: &str = "kalamu_project_file";

/// What SQLite keeps of each table, index, view and trigger: its type, its name, its table's and
/// the statement that made it.
type Made = Vec<(String, String, String, Option<String>)>;

fn made(conn: &Connection) -> rusqlite::Result<Made> {
    let mut stmt = conn.prepare("SELECT type, name, tbl_name, sql FROM sqlite_schema")?;
    let mut made = stmt
        .query_map([], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })?
        .collect::<rusqlite::Result<Made>>()?;
    made.sort();
    Ok(made)
}

/// Asked before anything else of the file: whether it has the table that says what it is, made
/// as Kalamu makes it, so that reading what it says runs nothing.
pub(super) fn is_project_file(file: &Connection) -> Result<(), ProjectFileError> {
    let header: Option<Option<String>> = file
        .query_row(
            "SELECT sql FROM sqlite_schema WHERE name = ?1",
            [HEADER],
            |row| row.get(0),
        )
        .optional()
        .map_err(refused)?;
    match header {
        None => Err(ProjectFileError::NotProjectFile),
        Some(Some(sql)) if FILE_TABLES.contains(&sql) => Ok(()),
        Some(_) => Err(other()),
    }
}

/// Refuses a file whose database is not the one a Kalamu that knew `applied` migrations makes.
pub(super) fn is_ours(file: &Connection, applied: usize) -> Result<(), ProjectFileError> {
    if made(file).map_err(refused)? == *ours(applied)? {
        Ok(())
    } else {
        Err(other())
    }
}

/// What a Kalamu that knew `applied` migrations makes: this version's own worked out once, as
/// most files are its own and saving one reads back what was written.
fn ours(applied: usize) -> Result<Arc<Made>, ProjectFileError> {
    static TODAY: OnceLock<Arc<Made>> = OnceLock::new();
    let today = applied == super::schema_number() as usize;
    if today && let Some(made) = TODAY.get() {
        return Ok(made.clone());
    }
    let ours = Connection::open_in_memory().map_err(read_err)?;
    crate::migrate_to(&ours, applied)
        .map_err(OpenFailure::into_store)
        .map_err(ProjectFileError::Store)?;
    ours.execute_batch(FILE_TABLES).map_err(read_err)?;
    let ours = Arc::new(made(&ours).map_err(read_err)?);
    if today {
        let _ = TODAY.set(ours.clone());
    }
    Ok(ours)
}

fn other() -> ProjectFileError {
    ProjectFileError::Damaged("its tables are not those Kalamu saves".into())
}
