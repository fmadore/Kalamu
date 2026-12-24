//! Checking a project file without opening it (#246): whether this Kalamu can read it (a project
//! file, whole, of a format and schema it knows), whether each file it carries matches its
//! fingerprint, and what opening it would not bring back as it was: frozen texts not carried,
//! originals left out, names this system would change. The file is only read; one saved by an
//! older Kalamu is brought up to date on a copy in the app's working folder (#274), deleted when
//! done, as opening does. Nothing is written to the store, no project is created, no provider called.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use kalamu_core::project_file::{self as pf, ArchivePlaces};
use kalamu_core::{
    ProjectFileCheck, ProjectFileError, ProjectFileProgress, ProjectFileVerdict, RenamedOriginal,
};
use rusqlite::Connection;

use super::carried::{self, Carried};
use super::open::{Placement, written};
use super::readable::{readable, refused};
use super::settle::Settled;
use super::{ROLE_ORIGINAL, ROLE_SNAPSHOT};

pub(super) fn check(
    path: &Path,
    places: &ArchivePlaces,
    progress: &dyn Fn(ProjectFileProgress),
) -> Result<ProjectFileCheck, ProjectFileError> {
    let read = readable(path, places)?;
    let (file, manifest) = (&read.file, &read.manifest);
    let documents = documents(file)?;
    let titles = |path: &str| -> Vec<String> {
        documents
            .iter()
            .filter(|(_, paths)| paths.iter().any(|p| p == path))
            .map(|(title, _)| title.clone())
            .collect()
    };

    // Every carried file read through and its fingerprint checked, the originals given the
    // names opening would give them, in the same order; one it would not write is not found.
    let carried = carried::carried(file)?;
    let total = carried::total(&carried);
    let mut done = 0;
    progress(ProjectFileProgress { done, total });
    let (mut texts, mut originals) = (0, 0);
    let mut damaged = Vec::new();
    let mut renamed = Vec::new();
    let mut left: BTreeSet<String> = BTreeSet::new();
    let mut placement = Placement::new();
    let mut placed: Vec<(&Carried, PathBuf)> = Vec::new();
    let root = Path::new("project");
    for c in &carried {
        let whole = carried::read_through(file, c, |_| Ok(()), &mut done, total, progress)?;
        if c.role == ROLE_SNAPSHOT {
            if whole {
                texts += 1;
            } else {
                let read = carried::readers(file, vec![(c.path.clone(), c.file_name.clone())])?;
                damaged.push(
                    read.into_iter()
                        .map(|t| t.documents.join(", "))
                        .find(|d| !d.is_empty())
                        .unwrap_or_else(|| c.file_name.clone()),
                );
            }
            continue;
        }
        let Some(to) = placement.place(root, c) else {
            left.insert(c.path.clone());
            continue;
        };
        placed.push((c, to.clone()));
        let documents = titles(&c.path);
        if whole {
            originals += 1;
        } else {
            damaged.push(if documents.is_empty() {
                c.file_name.clone()
            } else {
                documents.join(", ")
            });
        }
        let to = to
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let from = pf::last_part(&c.path);
        if to != from {
            renamed.push(RenamedOriginal {
                documents,
                from: from.to_string(),
                to,
            });
        }
    }

    // Every record settled as opening would settle it, so that one it would refuse is refused.
    Settled::of(file, path, root, written(&placed))?;

    // The originals listed and not carried: left out by choice, or not found when saving.
    let mut stmt = file
        .prepare("SELECT path FROM kalamu_files WHERE role = ?1 AND carried = 0 ORDER BY id")
        .map_err(refused)?;
    for path in stmt
        .query_map([ROLE_ORIGINAL], |row| row.get(0))
        .map_err(refused)?
    {
        left.insert(path.map_err(refused)?);
    }
    let left_count = left.len() as u32;
    let to_find = documents
        .iter()
        .filter(|(_, paths)| paths.iter().any(|p| left.contains(p)))
        .map(|(title, _)| title.clone())
        .collect();

    let missing_texts = carried::missing(file)?;
    let verdict = if !damaged.is_empty() {
        ProjectFileVerdict::Damaged
    } else if !missing_texts.is_empty() {
        ProjectFileVerdict::Incomplete
    } else {
        ProjectFileVerdict::Whole
    };
    let count = |sql: &str| -> Result<u32, ProjectFileError> {
        file.query_row(sql, [], |row| row.get::<_, i64>(0))
            .map(|n| n.max(0) as u32)
            .map_err(refused)
    };
    Ok(ProjectFileCheck {
        verdict,
        name: manifest.project_name.clone(),
        saved_at: manifest.saved_at,
        app_version: manifest.app_version.clone(),
        documents: count("SELECT COUNT(*) FROM documents")?,
        // The jobs that read its documents, as its card counts them.
        jobs: count("SELECT COUNT(DISTINCT job_id) FROM document_links")?,
        texts,
        missing_texts,
        damaged,
        with_originals: manifest.with_originals,
        originals,
        originals_not_chosen: if manifest.with_originals {
            0
        } else {
            left_count
        },
        originals_left: if manifest.with_originals {
            left_count
        } else {
            0
        },
        to_find,
        renamed,
    })
}

/// Each document's title and the files it names (its own, or its pages'), in the order the
/// project lists them; read loosely, only the paths matter.
fn documents(file: &Connection) -> Result<Vec<(String, Vec<String>)>, ProjectFileError> {
    let mut stmt = file
        .prepare("SELECT title, source FROM documents ORDER BY created_at, rowid")
        .map_err(refused)?;
    let rows: Vec<(String, String)> = stmt
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .map_err(refused)?
        .collect::<Result<_, _>>()
        .map_err(refused)?;
    Ok(rows
        .into_iter()
        .map(|(title, source)| {
            let source: serde_json::Value = serde_json::from_str(&source).unwrap_or_default();
            let pages = source["pages"].as_array().map(Vec::as_slice).unwrap_or(&[]);
            let paths = std::iter::once(&source["path"])
                .chain(pages.iter().map(|p| &p["path"]))
                .filter_map(|p| p.as_str().map(str::to_string))
                .collect();
            (title, paths)
        })
        .collect())
}
