//! A data folder moved: the paths the job database keeps of files inside Kalamu's own data
//! folder (originals written when a project file was opened, texts frozen for a workflow's next
//! step, a library's pages) pointed at the same files in the new folder, so nothing still
//! names the old folder once the researcher removes it. A path elsewhere (a researcher's own
//! file, linked where it lies) is never changed.
//!
//! Every text cell is read: a cell that is wholly a path, and every string of a JSON document
//! that is wholly a path, is changed when it lies inside the old folder, keeping the rest of it.
//! The models' answers (`results`) and the researcher's corrections are never touched
//! ([decision](../../../docs/decisions/2026-12-04-reliability-before-release.md)).

use std::path::Path;

use kalamu_core::StoreError;
use rusqlite::{Connection, params_from_iter, types::Value};

use crate::db;

/// Tables whose text is the models' or the researcher's own, never Kalamu's paths.
const UNTOUCHED: [&str; 2] = ["results", "corrections"];

/// Points every path inside `from` that the database at `database` keeps at the same file
/// inside `to`; how many cells changed. One transaction: all of them change, or none.
pub fn relocate_paths(database: &Path, from: &Path, to: &Path) -> Result<u64, StoreError> {
    if !from.is_absolute() || from == to {
        return Ok(0);
    }
    let mut conn = Connection::open(database).map_err(db)?;
    let tx = conn.transaction().map_err(db)?;
    let tables = tables(&tx)?;
    let mut changed = 0;
    for table in tables {
        let columns = text_columns(&tx, &table)?;
        if columns.is_empty() {
            continue;
        }
        let list = columns
            .iter()
            .map(|c| quoted(c))
            .collect::<Vec<_>>()
            .join(", ");
        let rows: Vec<(i64, Vec<Value>)> = {
            let mut stmt = tx
                .prepare(&format!("SELECT rowid, {list} FROM {}", quoted(&table)))
                .map_err(db)?;
            let found = stmt
                .query_map([], |row| {
                    let mut values = Vec::with_capacity(columns.len());
                    for i in 0..columns.len() {
                        values.push(row.get::<_, Value>(i + 1)?);
                    }
                    Ok((row.get::<_, i64>(0)?, values))
                })
                .map_err(db)?;
            found.collect::<Result<_, _>>().map_err(db)?
        };
        for (rowid, values) in rows {
            for (column, value) in columns.iter().zip(values) {
                let Value::Text(text) = value else {
                    continue;
                };
                if let Some(new) = moved_text(&text, from, to) {
                    tx.execute(
                        &format!(
                            "UPDATE {} SET {} = ?1 WHERE rowid = ?2",
                            quoted(&table),
                            quoted(column)
                        ),
                        params_from_iter([Value::Text(new), Value::Integer(rowid)]),
                    )
                    .map_err(db)?;
                    changed += 1;
                }
            }
        }
    }
    tx.commit().map_err(db)?;
    Ok(changed)
}

/// The ordinary tables, leaving out SQLite's own, virtual tables and their shadow tables,
/// tables without a row id, and those never touched.
fn tables(conn: &Connection) -> Result<Vec<String>, StoreError> {
    let mut stmt = conn
        .prepare("SELECT name, sql FROM sqlite_master WHERE type = 'table' ORDER BY name")
        .map_err(db)?;
    let all: Vec<(String, String)> = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, Option<String>>(1)?.unwrap_or_default(),
            ))
        })
        .map_err(db)?
        .collect::<Result<_, _>>()
        .map_err(db)?;
    let virtual_tables: Vec<&str> = all
        .iter()
        .filter(|(_, sql)| sql.to_ascii_uppercase().contains("VIRTUAL TABLE"))
        .map(|(name, _)| name.as_str())
        .collect();
    Ok(all
        .iter()
        .filter(|(name, sql)| {
            !name.starts_with("sqlite_")
                && !UNTOUCHED.contains(&name.as_str())
                && !sql.to_ascii_uppercase().contains("VIRTUAL TABLE")
                && !sql.to_ascii_uppercase().contains("WITHOUT ROWID")
                && !virtual_tables
                    .iter()
                    .any(|v| name.starts_with(&format!("{v}_")))
        })
        .map(|(name, _)| name.clone())
        .collect())
}

/// The columns of `table` that may hold text: every column but those declared as numbers or
/// blobs.
fn text_columns(conn: &Connection, table: &str) -> Result<Vec<String>, StoreError> {
    let mut stmt = conn
        .prepare(&format!("PRAGMA table_info({})", quoted(table)))
        .map_err(db)?;
    let columns = stmt
        .query_map([], |row| {
            Ok((row.get::<_, String>(1)?, row.get::<_, String>(2)?))
        })
        .map_err(db)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(db)?;
    Ok(columns
        .into_iter()
        .filter(|(_, kind)| {
            let kind = kind.to_ascii_uppercase();
            !(kind.contains("INT") || kind.contains("REAL") || kind.contains("BLOB"))
        })
        .map(|(name, _)| name)
        .collect())
}

fn quoted(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

/// The text with its paths inside `from` pointed inside `to`: the whole text when it is one
/// such path, or each string of a JSON document that is; `None` when nothing changed.
pub(crate) fn moved_text(text: &str, from: &Path, to: &Path) -> Option<String> {
    if text.starts_with('{') || text.starts_with('[') {
        let mut value: serde_json::Value = serde_json::from_str(text).ok()?;
        if !walk(&mut value, from, to) {
            return None;
        }
        return serde_json::to_string(&value).ok();
    }
    moved_path(text, from, to)
}

fn walk(value: &mut serde_json::Value, from: &Path, to: &Path) -> bool {
    match value {
        serde_json::Value::String(s) => match moved_path(s, from, to) {
            Some(new) => {
                *s = new;
                true
            }
            None => false,
        },
        serde_json::Value::Array(items) => items
            .iter_mut()
            .fold(false, |changed, item| walk(item, from, to) | changed),
        serde_json::Value::Object(map) => map
            .values_mut()
            .fold(false, |changed, item| walk(item, from, to) | changed),
        _ => false,
    }
}

/// `text` as a path inside `from` (or `from` itself), pointed at the same place inside `to`.
fn moved_path(text: &str, from: &Path, to: &Path) -> Option<String> {
    if text.is_empty() || text.contains('\n') {
        return None;
    }
    let path = Path::new(text);
    if !path.is_absolute() {
        return None;
    }
    let rest = path.strip_prefix(from).ok()?;
    let moved = if rest.as_os_str().is_empty() {
        to.to_path_buf()
    } else {
        to.join(rest)
    };
    Some(moved.display().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn roots() -> (PathBuf, PathBuf) {
        let base = std::env::temp_dir();
        (
            base.join("Kalamu old"),
            base.join("Elsewhere").join("Kalamu"),
        )
    }

    #[test]
    fn a_path_inside_the_old_folder_moves_and_nothing_else_does() {
        let (from, to) = roots();
        let inside = from.join("originals").join("p1").join("scan.pdf");
        assert_eq!(
            moved_text(&inside.display().to_string(), &from, &to),
            Some(
                to.join("originals")
                    .join("p1")
                    .join("scan.pdf")
                    .display()
                    .to_string()
            )
        );
        // The folder's own path, a sibling sharing the start of its name, a relative path,
        // and plain text.
        assert_eq!(
            moved_text(&from.display().to_string(), &from, &to),
            Some(to.display().to_string())
        );
        let sibling = PathBuf::from(format!("{} 2", from.display())).join("a.pdf");
        assert_eq!(moved_text(&sibling.display().to_string(), &from, &to), None);
        assert_eq!(moved_text("originals/a.pdf", &from, &to), None);
        assert_eq!(moved_text("a mosque in Bobo-Dioulasso", &from, &to), None);
    }

    #[test]
    fn every_path_string_of_a_json_document_moves() {
        let (from, to) = roots();
        let inside = from.join("snapshots").join("abc.txt").display().to_string();
        let outside = std::env::temp_dir()
            .join("Archives")
            .join("letter.pdf")
            .display()
            .to_string();
        let doc = serde_json::json!({
            "sources": [{"path": inside, "pages": [{"path": inside}]},
                        {"path": outside}],
            "name": "Letters",
        })
        .to_string();
        let moved: serde_json::Value =
            serde_json::from_str(&moved_text(&doc, &from, &to).unwrap_or_default())
                .unwrap_or_default();
        let new = to.join("snapshots").join("abc.txt").display().to_string();
        assert_eq!(moved["sources"][0]["path"], new.as_str());
        assert_eq!(moved["sources"][0]["pages"][0]["path"], new.as_str());
        assert_eq!(moved["sources"][1]["path"], outside.as_str());
        assert_eq!(moved["name"], "Letters");
        // Nothing inside: unchanged.
        let none = serde_json::json!({"path": outside}).to_string();
        assert_eq!(moved_text(&none, &from, &to), None);
    }
}
