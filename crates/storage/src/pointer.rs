//! The pointer to a moved data folder: a small file beside the usual data folder, in the
//! system's place for applications' data (`%LOCALAPPDATA%\Kalamu Data location.json`,
//! `~/Library/Application Support/Kalamu location.json`). Not in the folder it points to, which
//! could not be found without it, nor in the old folder, which the researcher may remove. It is
//! written last in a move, atomically; without it, or when it cannot be read, the usual folder
//! is used.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::{MoveError, write_atomic};

/// Where the data folder is kept, when it was moved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pointer {
    /// The data folder in use.
    pub folder: PathBuf,
    /// The folder it was moved from, left for the researcher to remove.
    pub previous: Option<PathBuf>,
}

/// The pointer's file for the usual data folder `default`: beside it, named after it.
pub fn beside(default: &Path) -> PathBuf {
    let name = default
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "Kalamu".into());
    default.with_file_name(format!("{name} location.json"))
}

/// The pointer at `path`; `None` when there is none, or when it cannot be read (the usual
/// folder is then used, as before any move).
pub fn read(path: &Path) -> Option<Pointer> {
    let bytes = std::fs::read(path).ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// Writes the pointer at `path`, whole or not at all.
pub(crate) fn write(path: &Path, pointer: &Pointer) -> Result<(), MoveError> {
    let bytes =
        serde_json::to_vec_pretty(pointer).map_err(|e| MoveError::Request(e.to_string()))?;
    write_atomic(path, &bytes)
}

/// Removes the pointer: the data folder is back in its usual place.
pub(crate) fn remove(path: &Path) -> Result<(), MoveError> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(MoveError::io(path, e)),
    }
}
