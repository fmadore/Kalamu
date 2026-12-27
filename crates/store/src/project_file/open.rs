//! Opening a project file: read whole and every record of it as the store reads its own
//! ([`super::readable`]), each path it names settled ([`super::settle`]), its carried files
//! written into this computer's places, then every row put in the store in one transaction,
//! identifiers new. Anything that fails rolls the rows back and deletes the originals written,
//! so the store is as it was.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use kalamu_core::file_names::FolderNames;
use kalamu_core::project_file::{self as pf, ArchivePlaces, Manifest};
use kalamu_core::{
    JobId, JobStatus, ProjectFileError, ProjectFileOpened, ProjectFileProgress, ProjectId,
    Timestamp,
};
use rusqlite::types::Value;
use rusqlite::{Connection, ErrorCode};

use super::answers;
use super::carried::{self, Carried};
use super::foreign;
use super::readable::{readable, refused};
use super::remap::Remap;
use super::settle::{self, Settled};
use super::{IDENTIFIED, PREPARATIONS, RESULTS, ROLE_SNAPSHOT, TABLES, rest_piece, rows};
use crate::SqliteStore;

pub(super) fn open(
    store: &SqliteStore,
    path: &Path,
    places: &ArchivePlaces,
    progress: &dyn Fn(ProjectFileProgress),
) -> Result<ProjectFileOpened, ProjectFileError> {
    let read = readable(path, places)?;
    let (file, manifest) = (&read.file, &read.manifest);
    let mut remap = Remap::default();
    for table in IDENTIFIED {
        let mut stmt = file
            .prepare(&format!("SELECT id FROM \"{table}\""))
            .map_err(refused)?;
        let ids = stmt
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(refused)?;
        for id in ids {
            remap.renew(id.map_err(refused)?);
        }
    }
    let old_project = read.project.to_string();
    let project_id: ProjectId = remap
        .ids
        .get(&old_project)
        .and_then(|id| id.parse().ok())
        .ok_or_else(|| ProjectFileError::Damaged("it holds no project".into()))?;

    // Everything asked of the file and settled before anything is written.
    let root = places.originals.join(project_id.to_string());
    let carried = carried::carried(file)?;
    let placed = placed(&carried, places, &root);
    let settled = Settled::of(file, path, &root, written(&placed))?;
    for stray in settled.strays() {
        remap.renew(stray.clone());
    }

    let mut originals: Vec<PathBuf> = Vec::new();
    let opened = (|| {
        write_carried(file, &placed, &mut originals, progress)?;
        let (name, preparations) = put_rows(
            store,
            file,
            &remap,
            &settled,
            (&old_project, project_id),
            manifest,
        )?;
        let count = |table: &str| -> Result<u32, ProjectFileError> {
            file.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
                row.get::<_, i64>(0)
            })
            .map(|n| n.max(0) as u32)
            .map_err(refused)
        };
        Ok(ProjectFileOpened {
            project_id,
            name,
            documents: count("documents")?,
            // The jobs that read its documents, as its card counts them.
            jobs: count("(SELECT DISTINCT job_id FROM document_links)")?,
            originals: originals.len() as u32,
            with_originals: manifest.with_originals,
            saved_at: manifest.saved_at,
            missing_texts: carried::missing(file)?,
            preparations: preparations.carried,
            preparations_kept_here: preparations.kept_here,
            job_ids: job_ids(file, &remap)?,
        })
    })();
    if opened.is_err() {
        for path in &originals {
            let _ = std::fs::remove_file(path);
        }
        let _ = std::fs::remove_dir_all(&root);
    }
    opened
}

/// The jobs the file holds, under the identifiers they take here, oldest first.
fn job_ids(file: &Connection, remap: &Remap) -> Result<Vec<JobId>, ProjectFileError> {
    let mut stmt = file
        .prepare("SELECT id FROM jobs ORDER BY created_at, id")
        .map_err(refused)?;
    let old = stmt
        .query_map([], |row| row.get::<_, String>(0))
        .map_err(refused)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(refused)?;
    Ok(old
        .iter()
        .filter_map(|id| remap.ids.get(id)?.parse().ok())
        .collect())
}

/// Where each file carried is written here: frozen texts into the snapshots folder, named by
/// their content; originals into the project's folder, `root`, a folder for each folder they
/// shared, each under its own name, numbered when an earlier original of its folder took that
/// name once cleaned (`draft?.pdf` and `draft_.pdf`, or names apart only by case:
/// `draft_ (2).pdf`). An original of a kind Kalamu does not read is left out.
fn placed<'a>(
    carried: &'a [Carried],
    places: &ArchivePlaces,
    root: &Path,
) -> Vec<(&'a Carried, PathBuf)> {
    let mut placement = Placement::new();
    carried
        .iter()
        .filter_map(|c| {
            let to = if c.role == ROLE_SNAPSHOT {
                places.snapshots.join(foreign::frozen_name(c))
            } else {
                placement.place(root, c)?
            };
            Some((c, to))
        })
        .collect()
}

/// The path each file carried had, and the one it takes.
pub(super) fn written(placed: &[(&Carried, PathBuf)]) -> HashMap<String, String> {
    placed
        .iter()
        .map(|(c, to)| (c.path.clone(), to.display().to_string()))
        .collect()
}

/// Writes the files the project file carries, each in its place; a frozen text already here is
/// never rewritten. Records the originals written.
fn write_carried(
    file: &Connection,
    placed: &[(&Carried, PathBuf)],
    originals: &mut Vec<PathBuf>,
    progress: &dyn Fn(ProjectFileProgress),
) -> Result<(), ProjectFileError> {
    let total = carried::total(placed.iter().map(|(c, _)| *c));
    let mut done = 0;
    progress(ProjectFileProgress { done, total });
    for (c, to) in placed {
        if c.role == ROLE_SNAPSHOT && holds(to, &c.sha256) {
            // The same text frozen here already: one file. A file of that name holding anything
            // else is damaged, and is written again.
            done += c.size;
            continue;
        }
        carried::extract(file, c, to, &mut done, total, progress)?;
        if c.role != ROLE_SNAPSHOT {
            originals.push(to.clone());
        }
    }
    Ok(())
}

/// Whether the file at `path` is there and holds exactly the text `sha256` names.
fn holds(path: &Path, sha256: &str) -> bool {
    std::fs::read(path).is_ok_and(|bytes| {
        kalamu_core::fingerprint::sha256_hex(&bytes).eq_ignore_ascii_case(sha256)
    })
}

/// Where the originals a file carries are written under a project's folder, given in the order
/// the file lists them: opening writes them there, and a check names those whose name changes.
pub(super) struct Placement {
    /// The folder given to each folder of the other computer, and the names taken among them.
    folders: HashMap<String, PathBuf>,
    taken: HashSet<String>,
    /// The file names given in each folder.
    names: HashMap<PathBuf, FolderNames>,
}

impl Placement {
    /// No folder given yet, the names of those the project's folder has of its own taken.
    pub fn new() -> Self {
        Self {
            folders: HashMap::new(),
            taken: [settle::ELSEWHERE, settle::RESULTS]
                .map(str::to_string)
                .into(),
            names: HashMap::new(),
        }
    }

    /// The path the original `c` takes under `root`; `None` when it is not of a kind Kalamu
    /// reads.
    pub fn place(&mut self, root: &Path, c: &Carried) -> Option<PathBuf> {
        let name = foreign::original_name(&c.path, &c.file_name, &c.sha256)?;
        let folder = self.folder_for(root, &c.path);
        let name = self
            .names
            .entry(folder.clone())
            .or_default()
            .give_file(&name);
        Some(folder.join(name))
    }

    /// The folder of this computer for the files of one folder of the other: named after it, a
    /// number added when two share a name.
    fn folder_for(&mut self, root: &Path, path: &str) -> PathBuf {
        let old = pf::folder_part(path).to_string();
        if let Some(folder) = self.folders.get(&old) {
            return folder.clone();
        }
        let base = pf::portable_name(pf::last_part(&old), "Files");
        let mut name = base.clone();
        let mut n = 2;
        while !self.taken.insert(name.to_lowercase()) {
            name = format!("{base} {n}");
            n += 1;
        }
        let folder = root.join(name);
        self.folders.insert(old, folder.clone());
        folder
    }
}

/// The photographs' preparations a file carried, and those this computer already had.
#[derive(Debug, Default, Clone, Copy)]
struct Preparations {
    carried: u32,
    kept_here: u32,
}

/// Every row of the file into the store, in one transaction. `project` is the project's
/// identifier in the file, and the one it takes here. It keeps its name unless one of this
/// computer's projects has it; it then takes the date the file was saved, then a number. The
/// models' answers come in as the project's own ([`answers`]). A photograph's preparation comes
/// in only where this computer has none for that page: its own is kept, never overwritten.
/// Nothing comes in running, or held in a batch. Returns the project's name here and what came
/// of the preparations.
fn put_rows(
    store: &SqliteStore,
    file: &Connection,
    remap: &Remap,
    settled: &Settled,
    (old_project, project): (&str, ProjectId),
    manifest: &Manifest,
) -> Result<(String, Preparations), ProjectFileError> {
    let mut conn = store.conn();
    let names: HashSet<String> = {
        let mut stmt = conn
            .prepare("SELECT name FROM projects")
            .map_err(|e| ProjectFileError::Store(crate::db(e)))?;
        stmt.query_map([], |row| row.get::<_, String>(0))
            .map_err(|e| ProjectFileError::Store(crate::db(e)))?
            .collect::<Result<_, _>>()
            .map_err(|e| ProjectFileError::Store(crate::db(e)))?
    };
    let name: String = file
        .query_row(
            "SELECT name FROM projects WHERE id = ?1",
            [old_project],
            |row| row.get(0),
        )
        .map_err(refused)?;
    let name = free_name(&name, manifest.saved_at, &names);
    let statuses = settled_statuses(file, remap)?;
    let now = Timestamp::now().0;
    let tx = conn
        .transaction()
        .map_err(|e| ProjectFileError::Store(crate::db(e)))?;
    let mut preparations = Preparations::default();
    for table in TABLES {
        let results = *table == RESULTS;
        // A page's preparation is its photograph's, not the project's: taken as it is, and one
        // this computer holds kept.
        let prepared = *table == PREPARATIONS;
        if prepared {
            preparations = preparations_here(file, &tx)?;
        }
        let kept = if results { answers::NAMED } else { "" };
        rows::copy(file, &tx, table, kept, &[], prepared, |columns, row| {
            if prepared {
                return Ok(());
            }
            answers::mark(table, columns, row, project)?;
            // An answer's text is never searched for identifiers or paths.
            if results {
                return Ok(());
            }
            let identified = IDENTIFIED.contains(table);
            for (column, value) in columns.iter().zip(row.iter_mut()) {
                let Value::Text(text) = value else { continue };
                if let Some(here) = settled.cell(table, column, text)? {
                    *text = here;
                }
                let new = if identified && column == "id" {
                    remap.cell(text)
                } else {
                    remap.text(text)
                };
                if let Some(new) = new {
                    *text = new;
                }
            }
            match *table {
                "jobs" => {
                    if let (Some(id), Some(at)) =
                        (rows::column(columns, "id"), rows::column(columns, "status"))
                        && let Value::Text(id) = &row[id]
                        && let Some(status) = statuses.get(id)
                    {
                        row[at] = Value::Text((*status).to_string());
                    }
                }
                "pieces" => rest_piece(columns, row),
                "projects" => {
                    for (column, value) in [
                        ("name", Value::Text(name.clone())),
                        ("archived", Value::Integer(0)),
                        ("updated_at", Value::Integer(now)),
                    ] {
                        if let Some(at) = rows::column(columns, column) {
                            row[at] = value;
                        }
                    }
                }
                _ => {}
            }
            Ok::<(), NotPut>(())
        })?;
    }
    tx.commit()
        .map_err(|e| ProjectFileError::Store(crate::db(e)))?;
    Ok((name, preparations))
}

/// How many preparations the file carries, and how many of their pages the store already has
/// one for, read before they are put in.
fn preparations_here(
    file: &Connection,
    store: &Connection,
) -> Result<Preparations, ProjectFileError> {
    let mut stmt = file
        .prepare(&format!("SELECT sha256, frame FROM {PREPARATIONS}"))
        .map_err(refused)?;
    let pages = stmt
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
        })
        .map_err(refused)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(refused)?;
    let mut here = store
        .prepare(&format!(
            "SELECT COUNT(*) FROM {PREPARATIONS} WHERE sha256 = ?1 AND frame = ?2"
        ))
        .map_err(|e| ProjectFileError::Store(crate::db(e)))?;
    let mut kept_here = 0;
    for (sha256, frame) in &pages {
        let n: i64 = here
            .query_row(rusqlite::params![sha256, frame], |row| row.get(0))
            .map_err(|e| ProjectFileError::Store(crate::db(e)))?;
        if n > 0 {
            kept_here += 1;
        }
    }
    Ok(Preparations {
        carried: pages.len() as u32,
        kept_here,
    })
}

/// The status of each job that is not as its row says, keyed by the job's new identity.
///
/// One running goes as interrupted: nothing runs in a file, and one left running here could be
/// neither resumed nor started. One a file saved by 1.10.0-rc1 holds as waiting to start although
/// its pieces were read goes as it had come out: that version saved the status a job was
/// created with rather than the one it reached, so a finished job came back unfinished, with
/// Resume. A job waiting to start has no pieces yet: one that has them was started, and goes as
/// finished when every piece was read or failed, as interrupted otherwise.
fn settled_statuses(
    file: &Connection,
    remap: &Remap,
) -> Result<HashMap<String, &'static str>, ProjectFileError> {
    let mut stmt = file
        .prepare(
            "SELECT j.id, COUNT(p.job_id), COALESCE(SUM(p.status IN ('done', 'cached')), 0),
                    COALESCE(SUM(p.status = 'failed'), 0), j.status = 'running'
             FROM jobs j LEFT JOIN pieces p ON p.job_id = j.id
             WHERE j.status IN ('pending', 'running') GROUP BY j.id",
        )
        .map_err(refused)?;
    let rows = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, i64>(3)?,
                row.get::<_, bool>(4)?,
            ))
        })
        .map_err(refused)?;
    let mut out = HashMap::new();
    for row in rows {
        let (old, pieces, read, failed, running) = row.map_err(refused)?;
        if pieces == 0 && !running {
            continue;
        }
        let status = if running || read + failed < pieces {
            JobStatus::Interrupted
        } else if failed > 0 {
            JobStatus::CompletedWithErrors
        } else {
            JobStatus::Completed
        };
        if let Some(new) = remap.ids.get(&old) {
            out.insert(new.clone(), status.as_str());
        }
    }
    Ok(out)
}

/// Why a row was not put in the store.
enum NotPut {
    Record(ProjectFileError),
    Row(rusqlite::Error),
}

impl From<ProjectFileError> for NotPut {
    fn from(e: ProjectFileError) -> Self {
        Self::Record(e)
    }
}

impl From<rusqlite::Error> for NotPut {
    fn from(e: rusqlite::Error) -> Self {
        Self::Row(e)
    }
}

/// A row the store refuses (one that names what the file does not hold) means a damaged file;
/// anything else is the store's own trouble.
impl From<NotPut> for ProjectFileError {
    fn from(e: NotPut) -> Self {
        match e {
            NotPut::Record(e) => e,
            NotPut::Row(e) => match e.sqlite_error_code() {
                Some(ErrorCode::ConstraintViolation) => Self::Damaged(e.to_string()),
                _ => Self::Store(crate::db(e)),
            },
        }
    }
}

/// The project's name here: its own, else with the day it was saved, else with a number.
fn free_name(name: &str, saved_at: Timestamp, taken: &HashSet<String>) -> String {
    let free = |n: &String| !taken.iter().any(|t| t.to_lowercase() == n.to_lowercase());
    let own = name.to_string();
    if free(&own) {
        return own;
    }
    let dated = format!("{name} ({})", saved_at.utc_date());
    if free(&dated) {
        return dated;
    }
    (2..)
        .map(|n| format!("{dated} {n}"))
        .find(free)
        .unwrap_or(dated)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The folders of the project's own keep their names: an original written into one would be
    /// a file of a path this computer does not have, or one of a job's results.
    #[test]
    fn a_folder_never_takes_the_name_of_one_of_the_project_s_own() {
        let root = Path::new("own");
        let mut placement = Placement::new();
        let mut place = |folder: &str| {
            let original = Carried {
                id: 1,
                role: super::super::ROLE_ORIGINAL.into(),
                path: format!("/scans/{folder}/lettre.pdf"),
                file_name: "lettre.pdf".into(),
                sha256: "ab".repeat(32),
                size: 1,
            };
            placement.place(root, &original)
        };
        for (folder, given) in [
            ("Results", "Results 2"),
            ("elsewhere", "elsewhere 2"),
            ("Archives", "Archives"),
        ] {
            assert_eq!(place(folder), Some(root.join(given).join("lettre.pdf")));
        }
    }

    #[test]
    fn a_name_in_use_takes_the_date_then_a_number() {
        let saved = Timestamp(1_795_219_200_000); // 2026-11-21
        let mut taken = HashSet::new();
        assert_eq!(free_name("Letters", saved, &taken), "Letters");
        taken.insert("letters".to_string());
        assert_eq!(free_name("Letters", saved, &taken), "Letters (2026-11-21)");
        taken.insert("Letters (2026-11-21)".to_string());
        assert_eq!(
            free_name("Letters", saved, &taken),
            "Letters (2026-11-21) 2"
        );
    }
}
