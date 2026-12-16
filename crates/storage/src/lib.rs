//! Kalamu's data folder on the disk ([decision](../../../docs/decisions/2026-11-28-storage.md)):
//! what each part of it takes ([`measure`]), and moving it to another folder, copied, checked
//! and switched at the next launch, the old one left until the researcher removes it.
//!
//! A move has three steps, each of which can be cut short without harm:
//!
//! 1. **The copy** ([`copy`]), while Kalamu runs: every file but the SQLite databases is copied
//!    into the new folder, read back and compared with the original, size and SHA-256
//!    fingerprint. Last, a request naming the new folder and what was copied is written into the
//!    folder in use. Stopped or failed, the new folder is removed and nothing else changes.
//! 2. **The switch** ([`at_launch`]), at the next launch, before anything opens a file there:
//!    files changed, added or removed since the copy are brought in line, the databases are
//!    copied whole by SQLite (`VACUUM INTO`, through [`Databases`]) and checked, and only then
//!    is the pointer to the new folder written, atomically. The request is forgotten first, so
//!    a launch that fails part-way is not tried again at every launch.
//! 3. **The pointer** ([`pointer`]), read at every launch. It cannot live in the folder it points
//!    to, nor in the old folder the researcher may remove: it is a small file beside the usual
//!    data folder, in the system's own place for applications' data. Until it is written, the
//!    old folder is the one in use.
//!
//! This crate decides and checks; the shell asks the researcher, gives it the paths and the
//! system's answers (free space, which folders a cloud service syncs), and shows what it reports.
//! It never matches on the system.

mod copy;
mod launch;
pub mod lock;
mod parts;
mod plan;
pub mod pointer;
mod report;
pub mod second_place;
mod walk;

#[cfg(test)]
mod tests;

pub use copy::{Databases, Progress, Request, cancel, copy, waiting};
pub use launch::{Settled, Switch, at_launch, failed, in_use};
pub use parts::{Measured, Part, PartSize, clear_listening, measure, part_of};
pub use plan::{Places, Plan, Refusal, plan};
pub use report::{MoveCheck, MoveProgress, StorageReport};

/// The free space on the disk that holds a path that exists, in bytes.
pub type FreeSpace = fn(&std::path::Path) -> std::io::Result<u64>;

/// The SQLite databases in the data folder: copied whole by SQLite at the switch, never byte by
/// byte while Kalamu may write to them. Their write-ahead logs and shared-memory files go with
/// them.
pub const DATABASES: [&str; 3] = ["jobs.sqlite", "search.sqlite", "vectors.sqlite"];

/// What a move leaves in the folder in use once its copy is done and checked: the new folder
/// and what was copied, read at the next launch.
pub const REQUEST: &str = "move-at-next-launch.json";

/// Written into the new folder when its copy starts, naming the folder it is a copy of: a
/// folder without it is not Kalamu's copy, so the switch refuses it and cancelling never
/// removes it.
pub const MARKER: &str = "kalamu-data-folder.json";

/// Left in the folder in use when the switch failed, saying why, for Settings; removed by the
/// next move.
pub const FAILED: &str = "move-failed.json";

/// Left in the old folder once the switch is done: a few lines for a researcher who opens it.
pub const MOVED_NOTE: &str = "MOVED.txt";

/// Locked by the running Kalamu in the folder it uses, for as long as it runs, so that a second
/// launch never switches a folder in use (the shell takes it with the system's file lock).
pub const LOCK: &str = "kalamu.lock";

/// Why a move could not be made.
#[derive(Debug, thiserror::Error)]
pub enum MoveError {
    /// The researcher stopped the copy.
    #[error("the move was stopped")]
    Stopped,
    /// The new folder's disk filled during the copy.
    #[error("the disk is full")]
    DiskFull,
    /// A file read back from the new folder differs from the original.
    #[error("{0} was not copied whole")]
    Mismatch(String),
    /// The new folder is not the copy this move made.
    #[error("{0} is not the copy of Kalamu's data folder this move made")]
    NotOurs(String),
    /// A database could not be copied or its copy does not read whole, as SQLite says.
    #[error("{name}: {reason}")]
    Database { name: String, reason: String },
    #[error("{path}: {source}")]
    Io {
        path: String,
        source: std::io::Error,
    },
    #[error("the move's request cannot be read: {0}")]
    Request(String),
}

impl MoveError {
    /// A file at `path` that could not be read or written: a full disk told by its kind.
    pub(crate) fn io(path: &std::path::Path, source: std::io::Error) -> Self {
        if kalamu_core::disk::is_full(&source) {
            return Self::DiskFull;
        }
        Self::Io {
            path: path.display().to_string(),
            source,
        }
    }
}

/// Writes `bytes` to `path` whole or not at all: into a file beside it, flushed to the disk,
/// then renamed over it, so a power cut leaves the old file or the new one, never half of one.
pub(crate) fn write_atomic(path: &std::path::Path, bytes: &[u8]) -> Result<(), MoveError> {
    use std::io::Write;
    let mut partial = path.as_os_str().to_owned();
    partial.push(".partial");
    let partial = std::path::PathBuf::from(partial);
    let written = std::fs::File::create(&partial)
        .and_then(|mut f| f.write_all(bytes).and_then(|()| f.sync_all()))
        .and_then(|()| std::fs::rename(&partial, path));
    if let Err(e) = written {
        let _ = std::fs::remove_file(&partial);
        return Err(MoveError::io(path, e));
    }
    Ok(())
}
