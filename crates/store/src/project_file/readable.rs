//! A project file made ready to read, for opening and checking alike: opened for reading only,
//! its database one Kalamu made ([`super::schema`]) and whole, an older one brought up to date on
//! a copy in the app's working folder (#274), and every record in it read as the store reads its
//! own. A file made by hand, or changed since it was saved, may hold anything; one that gets past
//! here holds nothing the store could not read back, and names no row of another project.

use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::{Mutex, PoisonError};

use kalamu_core::project_file::{self as pf, ArchivePlaces, Manifest};
use kalamu_core::{
    CacheKey, DictionaryStore, JobId, JobStore, ProjectFileError, ProjectId, ProjectStore,
    StoreError, Version,
};
use rusqlite::types::ValueRef;
use rusqlite::{Connection, ErrorCode, OpenFlags};

use super::foreign::guard;
use super::{IDENTIFIED, PREPARATIONS, RESULTS, TABLES, read_err, schema};
use crate::{SqliteStore, corrupt, db};

/// The start of a working copy's name: what the sweep at launch removes from the working folder.
pub(super) const WORKING_PREFIX: &str = "kalamu-open-";

/// A copy of the file in the app's working folder, brought up to this schema, deleted when done;
/// one a crash left is removed at the next launch (`copied::tidy`).
struct Upgraded(PathBuf);

impl Drop for Upgraded {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// A project file every check of which has passed.
pub(super) struct Readable {
    pub file: Connection,
    pub manifest: Manifest,
    /// The project it holds, by its identifier in the file.
    pub project: ProjectId,
    /// The copy an older file is read from. After the connection, so that it is closed before the
    /// copy is deleted: Windows deletes no file that is still open.
    _copy: Option<Upgraded>,
}

/// What SQLite's refusal says of the file: a value that is not of the kind its column holds is a
/// file changed since it was saved, as a page that cannot be read is.
pub(super) fn refused(e: rusqlite::Error) -> ProjectFileError {
    match e.sqlite_error_code() {
        Some(ErrorCode::NotADatabase) => ProjectFileError::NotProjectFile,
        Some(ErrorCode::DatabaseCorrupt) => ProjectFileError::Damaged(e.to_string()),
        Some(_) => read_err(e),
        None => ProjectFileError::Damaged(e.to_string()),
    }
}

/// Refused when it is not a project file, holds what no project file does, is damaged, or is
/// newer than this Kalamu.
pub(super) fn readable(path: &Path, places: &ArchivePlaces) -> Result<Readable, ProjectFileError> {
    if !path.is_file() {
        return Err(read_err(format!("{} is not a file", path.display())));
    }
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let file = Connection::open_with_flags(path, flags).map_err(refused)?;
    guard(&file).map_err(refused)?;
    one_reading(&file)?;
    schema::is_project_file(&file)?;
    let manifest = manifest(&file)?;
    let known = super::schema_number() as usize;
    let applied = applied(&file, known)?;
    // The copy first: what is bound first is dropped last, after the connection that holds it.
    let (copy, file) = if applied == known {
        whole(&file, applied)?;
        (None, file)
    } else {
        // Saved by an older Kalamu: its rows are brought up to date on a copy, never in the
        // file, and it is the copy that is asked everything.
        drop(file);
        std::fs::create_dir_all(&places.working).map_err(read_err)?;
        let copy = places
            .working
            .join(format!("{WORKING_PREFIX}{}.kalamu", JobId::new()));
        let copy = Upgraded(copy);
        std::fs::copy(path, &copy.0).map_err(read_err)?;
        let file = Connection::open(&copy.0).map_err(read_err)?;
        guard(&file).map_err(read_err)?;
        // This reading's alone: nothing waits for it to reach the disk.
        file.pragma_update(None, "synchronous", "OFF")
            .map_err(read_err)?;
        whole(&file, applied)?;
        crate::migrate(&file).map_err(damaged)?;
        one_reading(&file)?;
        (Some(copy), file)
    };
    cells(&file)?;
    let (file, project) = read_back(file).map_err(|e| match e {
        // Whole and made as Kalamu makes them, but not to be read: a later version may write a
        // record this one does not know.
        StoreError::Corrupt(_) | StoreError::Database(_) if later(&manifest, places) => {
            ProjectFileError::Newer(format!(
                "saved by Kalamu {}; this is Kalamu {}",
                manifest.app_version, places.app_version
            ))
        }
        e => damaged(e),
    })?;
    Ok(Readable {
        file,
        manifest,
        project,
        _copy: copy,
    })
}

/// Holds the file as it is now until it is closed: what the checks saw is what is opened, and a
/// file on a network's folder is asked for once, not at each question.
fn one_reading(file: &Connection) -> Result<(), ProjectFileError> {
    file.execute_batch("BEGIN").map_err(refused)
}

fn damaged(e: StoreError) -> ProjectFileError {
    match e {
        StoreError::Full => ProjectFileError::Store(StoreError::Full),
        e => ProjectFileError::Damaged(e.to_string()),
    }
}

/// Whether a later version than this one saved the file.
fn later(manifest: &Manifest, places: &ArchivePlaces) -> bool {
    let (theirs, ours) = (
        Version::running(&manifest.app_version),
        Version::running(&places.app_version),
    );
    theirs.is_some_and(|theirs| ours.is_some_and(|ours| theirs > ours))
}

/// What the file says of itself: refused when it is not one, or is of a later format.
fn manifest(file: &Connection) -> Result<Manifest, ProjectFileError> {
    let (format, version, manifest): (String, i64, String) = file
        .query_row(
            "SELECT format, version, manifest FROM kalamu_project_file",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .map_err(refused)?;
    if format != pf::FORMAT {
        return Err(ProjectFileError::NotProjectFile);
    }
    if version > i64::from(pf::VERSION) {
        return Err(ProjectFileError::Newer(format!(
            "file format {version}; this version reads {}",
            pf::VERSION
        )));
    }
    serde_json::from_str(&manifest).map_err(|e| ProjectFileError::Damaged(e.to_string()))
}

/// How many migrations its tables had: refused when this version knows fewer.
fn applied(file: &Connection, known: usize) -> Result<usize, ProjectFileError> {
    let applied: i64 = file
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(refused)?;
    match usize::try_from(applied) {
        Ok(applied) if applied > known => Err(ProjectFileError::Newer(format!(
            "schema {applied}; this version knows {known}"
        ))),
        Ok(applied) => Ok(applied),
        Err(_) => Err(ProjectFileError::Damaged(format!("schema {applied}"))),
    }
}

/// The database as SQLite and its own references say it is: its tables those of the version that
/// saved it, its pages and indexes sound, and no row naming one the file does not hold, which
/// could be a row of another project here.
fn whole(file: &Connection, applied: usize) -> Result<(), ProjectFileError> {
    schema::is_ours(file, applied)?;
    let said: String = file
        .query_row("PRAGMA integrity_check(1)", [], |row| row.get(0))
        .map_err(refused)?;
    if said != "ok" {
        return Err(ProjectFileError::Damaged(said));
    }
    let mut stmt = file.prepare("PRAGMA foreign_key_check").map_err(refused)?;
    let mut astray = stmt.query([]).map_err(refused)?;
    if let Some(row) = astray.next().map_err(refused)? {
        let table: String = row.get(0).map_err(refused)?;
        return Err(ProjectFileError::Damaged(format!(
            "a row of {table} names one the file does not hold"
        )));
    }
    Ok(())
}

/// More dollars than any answer costs, and few enough for a sum of them to be a number.
const MOST_COST: f64 = 1e12;

/// Every cell of what is put in the store, of the kind its column holds: a text that reads as
/// one, a whole number, a cost that is one. SQLite's own check reads each page's structure, never
/// what a value says, and lets a column hold a value of any kind.
fn cells(file: &Connection) -> Result<(), ProjectFileError> {
    for table in TABLES.iter().chain(&["kalamu_files"]) {
        let kinds: Vec<String> = file
            .prepare(&format!("PRAGMA table_info(\"{table}\")"))
            .map_err(refused)?
            .query_map([], |row| row.get(2))
            .map_err(refused)?
            .collect::<Result<_, _>>()
            .map_err(refused)?;
        let mut stmt = file
            .prepare(&format!("SELECT * FROM \"{table}\""))
            .map_err(refused)?;
        let mut rows = stmt.query([]).map_err(refused)?;
        while let Some(row) = rows.next().map_err(refused)? {
            for (i, kind) in kinds.iter().enumerate() {
                let sound = match (kind.as_str(), row.get_ref(i).map_err(refused)?) {
                    // Where a column takes none, SQLite's own check has said so.
                    (_, ValueRef::Null) => true,
                    ("TEXT", ValueRef::Text(bytes)) => std::str::from_utf8(bytes).is_ok(),
                    ("INTEGER", ValueRef::Integer(_)) => true,
                    // The only numbers with decimals are costs, summed for a job and a month.
                    ("REAL", ValueRef::Real(cost)) => (0.0..=MOST_COST).contains(&cost),
                    _ => false,
                };
                if !sound {
                    return Err(ProjectFileError::Damaged(format!(
                        "a value in {table} is not readable"
                    )));
                }
            }
        }
    }
    Ok(())
}

/// Where a record kept whole as JSON says again what its row's columns say. The columns are what
/// the references are checked on and the record what is read, so the two must agree.
const SAID_TWICE: &[(&str, &str, &str)] = &[
    ("jobs", "id", "$.id"),
    ("handoffs", "id", "$.id"),
    ("handoffs", "project_id", "$.project_id"),
    ("handoffs", "job_id", "$.job_id"),
    ("reuse_decisions", "id", "$.id"),
    ("reuse_decisions", "project_id", "$.project_id"),
    ("reuse_decisions", "own_id", "$.own.document_id"),
    ("reuse_decisions", "other_id", "$.other.document_id"),
    ("snapshots", "id", "$.id"),
    ("snapshots", "job_id", "$.job_id"),
    ("units", "id", "$.id"),
    ("units", "job_id", "$.job_id"),
    ("drawn_regions", "id", "$.id"),
    ("drawn_regions", "job_id", "$.job_id"),
    ("drawn_regions", "source_id", "$.source_id"),
    ("passages", "id", "$.ask.id"),
    ("passages", "job_id", "$.ask.job_id"),
    ("passages", "source_id", "$.ask.source_id"),
    ("region_readings", "id", "$.ask.id"),
    ("region_readings", "job_id", "$.ask.job_id"),
    ("region_readings", "source_id", "$.ask.source_id"),
    ("dictionary_requests", "id", "$.id"),
    ("dictionary_requests", "project_id", "$.project_id"),
];

/// Reads every record as the store reads its own, and hands the file back with the project it
/// holds. One record the store could not read would fail the lists it is in, which are those of
/// every project here.
fn read_back(file: Connection) -> Result<(Connection, ProjectId), StoreError> {
    let store = SqliteStore {
        reader: None,
        conn: Mutex::new(file),
    };
    identifiers(&store)?;
    let project = project(&store)?;
    jobs(&store)?;
    beside(&store)?;
    let file = store
        .conn
        .into_inner()
        .unwrap_or_else(PoisonError::into_inner);
    Ok((file, project))
}

/// The `N` texts of every row a query finds.
fn texts<const N: usize>(store: &SqliteStore, query: &str) -> Result<Vec<[String; N]>, StoreError> {
    let conn = store.conn();
    let mut stmt = conn.prepare(query).map_err(db)?;
    stmt.query_map([], |row| {
        let mut texts = std::array::from_fn(|_| String::new());
        for (at, text) in texts.iter_mut().enumerate() {
            *text = row.get(at)?;
        }
        Ok(texts)
    })
    .map_err(db)?
    .collect::<rusqlite::Result<_>>()
    .map_err(db)
}

/// Every identifier written as Kalamu writes them, so that opening finds it wherever it stands
/// and gives it a new one; and every record saying it is the row it is in.
fn identifiers(store: &SqliteStore) -> Result<(), StoreError> {
    for table in IDENTIFIED {
        for [id] in texts(store, &format!("SELECT id FROM \"{table}\""))? {
            if !id.parse::<JobId>().is_ok_and(|read| read.to_string() == id) {
                return Err(corrupt(format!("{id} identifies nothing in {table}")));
            }
        }
    }
    for (table, own, said) in SAID_TWICE {
        let astray = format!(
            "SELECT \"{own}\" FROM \"{table}\"
             WHERE json_extract(data, '{said}') IS NOT \"{own}\" LIMIT 1"
        );
        if !texts::<1>(store, &astray)?.is_empty() {
            return Err(corrupt(format!("a record of {table} is another's")));
        }
    }
    Ok(())
}

/// The one project the file holds, with its documents, its dictionary and what the researcher
/// decided of it.
fn project(store: &SqliteStore) -> Result<ProjectId, StoreError> {
    let projects = store.projects()?;
    let [project] = projects.as_slice() else {
        return Err(corrupt(format!("it holds {} projects", projects.len())));
    };
    let id = project.id;
    store.collections(id)?;
    store.documents(id)?;
    store.members(id)?;
    store.links(id)?;
    store.preferred(id)?;
    store.memos(id)?;
    store.reuse_decisions(id)?;
    for listed in store.handoffs(id)? {
        if store.handoff(listed.id)?.summary() != listed {
            return Err(corrupt("a selection handed on is listed as another"));
        }
    }
    store.kept_aside(id)?;
    for [scope] in texts(store, "SELECT DISTINCT scope FROM review_samples")? {
        store.review_sample(id, &scope)?;
    }
    for [scope] in texts(store, "SELECT DISTINCT scope FROM review_set_aside")? {
        store.results_set_aside(id, &scope)?;
    }
    store.entries(id)?;
    store.apart(id)?;
    store.requests(id)?;
    store.dismissed(id)?;
    Ok(id)
}

/// Its jobs, with all that is kept of each.
fn jobs(store: &SqliteStore) -> Result<(), StoreError> {
    if let Some(job) = store.unreadable_jobs()?.first() {
        return Err(corrupt(format!("the job {}: {}", job.name, job.reason)));
    }
    store.list_jobs()?;
    store.job_sources()?;
    store.job_contents()?;
    for head in store.job_heads()? {
        let id = head.id;
        store.pieces(id)?;
        store.charges(id)?;
        store.corrections(id)?;
        store.speaker_names(id)?;
        store.accepted_doubts(id)?;
        store.units(id)?;
        store.references(id)?;
        store.spent(id)?;
    }
    for [job, source] in texts(
        store,
        "SELECT DISTINCT job_id, source_id FROM drawn_regions",
    )? {
        for region in store.source_regions(read(&job)?, read(&source)?)? {
            boxed([region.x, region.y, region.width, region.height])?;
        }
    }
    for [job, source] in texts(
        store,
        "SELECT DISTINCT job_id, source_id FROM region_readings",
    )? {
        for reading in store.source_region_readings(read(&job)?, read(&source)?)? {
            let ask = &reading.ask;
            boxed([ask.x, ask.y, ask.width, ask.height])?;
        }
    }
    let passages = "SELECT DISTINCT job_id, setup_id, source_id FROM passages";
    for [job, setup, source] in texts(store, passages)? {
        store.source_passages(read(&job)?, read(&setup)?, read(&source)?)?;
    }
    Ok(())
}

/// A region's box is four numbers. One too large for them is read as infinite, which no record
/// can hold: the region would be lost the next time it is changed.
fn boxed(measures: [f32; 4]) -> Result<(), StoreError> {
    if measures.iter().all(|m| m.is_finite()) {
        Ok(())
    } else {
        Err(corrupt("a region has no box"))
    }
}

/// An identifier, as its kind is read.
fn read<T: FromStr<Err: std::fmt::Display>>(id: &str) -> Result<T, StoreError> {
    id.parse().map_err(corrupt)
}

/// What is kept beside the project and its jobs: the models' answers, the frozen texts' records
/// and the photographs' preparations.
fn beside(store: &SqliteStore) -> Result<(), StoreError> {
    for [key] in texts(store, &format!("SELECT cache_key FROM {RESULTS}"))? {
        store.cached_result(&CacheKey(key))?;
    }
    for [id] in texts(store, "SELECT id FROM snapshots")? {
        store.snapshot(&id)?;
    }
    let pages: Vec<(String, u32)> = {
        let conn = store.conn();
        let mut stmt = conn
            .prepare(&format!("SELECT sha256, frame FROM {PREPARATIONS}"))
            .map_err(db)?;
        stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .map_err(db)?
            .collect::<rusqlite::Result<_>>()
            .map_err(db)?
    };
    for page in store.page_preparations(&pages)? {
        page.preparation.checked().map_err(corrupt)?;
    }
    Ok(())
}
