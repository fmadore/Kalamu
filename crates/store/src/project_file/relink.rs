//! A project's originals found again (#213): the paths its documents keep of files no longer
//! there pointed at the files found on this computer with the same fingerprint, in its
//! documents and in every row of its jobs, as opening a file points them at the originals it
//! carried. Only a cell that is wholly such a path, or a JSON string that is, changes; the
//! models' answers, the corrections and the photographs' preparations are never read.

use std::collections::BTreeSet;
use std::path::Path;

use kalamu_core::project_file as pf;
use kalamu_core::{FoundOriginal, ProjectFileError, ProjectId};
use rusqlite::types::Value;
use rusqlite::{ToSql, params_from_iter};

use super::remap::Remap;
use super::save::{arguments, filter};
use super::selection::{self, files_of};
use super::{PREPARATIONS, RESULTS, TABLES};
use crate::{SqliteStore, db};

/// Tables whose text is the models', the researcher's own, or keyed by a photograph's content.
const UNTOUCHED: [&str; 3] = [RESULTS, "corrections", PREPARATIONS];

fn store_err(e: rusqlite::Error) -> ProjectFileError {
    ProjectFileError::Store(db(e))
}

pub(super) fn relink(
    store: &SqliteStore,
    project: ProjectId,
    found: &[FoundOriginal],
) -> Result<u32, ProjectFileError> {
    let mut conn = store.conn();
    let selection = selection::select(&conn, project)?;
    // The paths the project's documents name, each with its fingerprint.
    let named: BTreeSet<(String, String)> = selection
        .documents
        .iter()
        .flat_map(|d| files_of(&d.source))
        .map(|f| (f.path, f.sha256.to_lowercase()))
        .collect();
    let mut remap = Remap::default();
    for f in found {
        let stands = named.contains(&(f.path.clone(), f.sha256.to_lowercase()))
            && !Path::new(&f.path).exists()
            && Path::new(&f.found).is_file();
        if stands {
            remap.paths.insert(f.path.clone(), f.found.clone());
        }
    }
    if remap.paths.is_empty() {
        return Ok(0);
    }
    // A document of images names itself in its first page's folder: it follows that page, so its
    // results are written beside its pages.
    let named: Vec<(String, String)> = selection
        .documents
        .iter()
        .filter_map(|document| {
            let source = &document.source;
            let first = remap.paths.get(&source.pages.first()?.path)?;
            let name = pf::portable_name(pf::last_part(&source.path), "Document");
            let here = Path::new(first).with_file_name(name);
            Some((source.path.clone(), here.display().to_string()))
        })
        .collect();
    for (path, here) in named {
        remap.paths.entry(path).or_insert(here);
    }
    let relinked = selection
        .documents
        .iter()
        .filter(|d| {
            files_of(&d.source)
                .iter()
                .any(|f| remap.paths.contains_key(&f.path))
        })
        .count() as u32;

    let args = arguments(project, &selection);
    let args: Vec<(&str, &dyn ToSql)> = args.iter().map(|(n, v)| (*n, v as &dyn ToSql)).collect();
    let tx = conn.transaction().map_err(store_err)?;
    for table in TABLES.iter().filter(|t| !UNTOUCHED.contains(t)) {
        let filter = filter(table);
        let bound: Vec<(&str, &dyn ToSql)> = args
            .iter()
            .filter(|(n, _)| filter.contains(n))
            .copied()
            .collect();
        let changes: Vec<(i64, String, String)> = {
            let mut stmt = tx
                .prepare(&format!("SELECT rowid, * FROM \"{table}\" {filter}"))
                .map_err(store_err)?;
            let columns: Vec<String> = stmt.column_names().map(str::to_string).collect();
            let mut rows = stmt.query(bound.as_slice()).map_err(store_err)?;
            let mut changes = Vec::new();
            while let Some(row) = rows.next().map_err(store_err)? {
                let rowid: i64 = row.get(0).map_err(store_err)?;
                for (at, column) in columns.iter().enumerate().skip(1) {
                    let Value::Text(text) = row.get::<_, Value>(at).map_err(store_err)? else {
                        continue;
                    };
                    let new = remap
                        .paths
                        .get(&text)
                        .cloned()
                        .or_else(|| remap.text(&text));
                    if let Some(new) = new {
                        changes.push((rowid, column.clone(), new));
                    }
                }
            }
            changes
        };
        for (rowid, column, new) in changes {
            tx.execute(
                &format!("UPDATE \"{table}\" SET \"{column}\" = ?1 WHERE rowid = ?2"),
                params_from_iter([Value::Text(new), Value::Integer(rowid)]),
            )
            .map_err(store_err)?;
        }
    }
    tx.commit().map_err(store_err)?;
    Ok(relinked)
}
