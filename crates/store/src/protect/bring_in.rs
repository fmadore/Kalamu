//! A copy brought in from another folder (#304): the copy a second place keeps, opened on a new
//! computer after a loss, or any copy the researcher picks. It is copied into the copies folder
//! and checked there before it is named, so a file that is not a job database, one a newer
//! Kalamu made, or one half synced or damaged changes nothing; once named, it is opened as any
//! copy is ([`Protection::open_at_next_launch`]).

use std::path::Path;

use kalamu_core::Timestamp;
use rusqlite::{Connection, ErrorCode, OpenFlags};

use super::{Copy, CopyKind, Protection, SPARE_BYTES, copies, io, quick_check, sidecar, sync};
use crate::migrations;
use kalamu_core::StoreError;

/// What became of a copy brought in.
#[derive(Debug, Clone, PartialEq)]
pub enum Brought {
    /// Checked and in the copies folder, ready to be opened.
    Ready(Copy),
    /// Not a job database of Kalamu's: SQLite cannot read it, or it has no table of jobs.
    NotKalamu(String),
    /// Made by a newer version of Kalamu, whose changes this one does not know.
    Newer { found: u64, known: u64 },
    /// SQLite's check found it damaged (a file half synced, say), as it says it.
    Damaged(String),
    /// Not copied: the disk of the copies folder would have kept less than [`SPARE_BYTES`] free.
    Skipped { needed: u64, free: u64 },
}

impl Protection {
    /// Copies the file at `from` into the copies folder, checks it, and names it as a copy
    /// brought in, with the date its own name gives when it is one of the copies' names. A copy
    /// refused is removed and changes nothing. Reading a file a cloud service keeps online only
    /// waits for it to arrive; one that cannot fails with the system's error.
    pub fn bring_in(&self, from: &Path) -> Result<Brought, StoreError> {
        self.bring_in_at(from, Timestamp::now())
    }

    pub(crate) fn bring_in_at(&self, from: &Path, now: Timestamp) -> Result<Brought, StoreError> {
        let needed = std::fs::metadata(from).map_err(io)?.len();
        std::fs::create_dir_all(&self.folder).map_err(io)?;
        let free = (self.free_space)(&self.folder).map_err(io)?;
        if free < needed.saturating_add(SPARE_BYTES) {
            return Ok(Brought::Skipped { needed, free });
        }
        let made = from
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(copies::parse)
            .map_or(now, |(_, made)| made);
        let name = copies::free_name(&self.folder, CopyKind::BroughtIn, made);
        let partial = self.folder.join(format!("{name}.partial"));
        let remove = || {
            for suffix in ["", "-wal", "-shm", "-journal"] {
                let _ = std::fs::remove_file(sidecar(&partial, suffix));
            }
        };
        if let Err(e) = std::fs::copy(from, &partial)
            .map_err(io)
            .and_then(|_| sync(&partial))
        {
            remove();
            return Err(e);
        }
        // A database last closed without its log folded in (a crash, a copy of a live folder)
        // keeps its latest changes in the log beside it: it comes too, and is folded into the
        // copy here, never into the file picked, which is only read.
        let log = sidecar(from, "-wal");
        if std::fs::metadata(&log).is_ok_and(|m| m.len() > 0) {
            if let Err(e) = std::fs::copy(&log, sidecar(&partial, "-wal")).map_err(io) {
                remove();
                return Err(e);
            }
            fold_log(&partial);
        }
        let refusal = examine(&partial);
        // Whatever SQLite left beside it while reading goes.
        for suffix in ["-wal", "-shm", "-journal"] {
            let _ = std::fs::remove_file(sidecar(&partial, suffix));
        }
        if let Some(refusal) = refusal {
            remove();
            return Ok(refusal);
        }
        let path = self.folder.join(&name);
        if let Err(e) = std::fs::rename(&partial, &path) {
            remove();
            return Err(io(e));
        }
        Ok(Brought::Ready(
            copies::read(&path).ok_or(StoreError::NotFound)?,
        ))
    }
}

/// Folds the log copied beside the database at `path` into it. What cannot be folded (a log of
/// another database, a file that is not one) is left for [`examine`] to judge.
fn fold_log(path: &Path) {
    let _ = Connection::open(path).and_then(|conn| {
        conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))?;
        conn.pragma_update(None, "journal_mode", "DELETE")
    });
}

/// Why the database at `path` cannot stand in for the job database, read on a read-only
/// connection of its own; `None` when it can.
fn examine(path: &Path) -> Option<Brought> {
    let conn = match Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    ) {
        Ok(conn) => conn,
        Err(e) => return Some(Brought::NotKalamu(e.to_string())),
    };
    let jobs = conn.query_row(
        "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = 'jobs'",
        [],
        |row| row.get::<_, i64>(0),
    );
    match jobs {
        Ok(0) => return Some(Brought::NotKalamu("it has no table of jobs".into())),
        Ok(_) => {}
        Err(e) => {
            let corrupt = matches!(
                &e,
                rusqlite::Error::SqliteFailure(f, _) if f.code == ErrorCode::DatabaseCorrupt
            );
            return Some(if corrupt {
                Brought::Damaged(e.to_string())
            } else {
                Brought::NotKalamu(e.to_string())
            });
        }
    }
    let applied = conn
        .pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))
        .unwrap_or(0);
    let known = migrations::MIGRATIONS.len() as u64;
    let found = u64::try_from(applied).unwrap_or(0);
    if found > known {
        return Some(Brought::Newer { found, known });
    }
    quick_check(&conn).err().map(Brought::Damaged)
}
