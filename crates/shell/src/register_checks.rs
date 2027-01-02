//! Named register check sets (#678) kept in the data folder (`register-checks/`), shared by the
//! desktop app and `kalamu-cli`.

use std::fmt;
use std::path::{Path, PathBuf};

use kalamu_core::RegisterCheckSet;
use kalamu_prompts::{PromptError, RegisterCheckLibrary};

/// Subfolder inside the Kalamu data folder holding saved register check sets.
pub const FOLDER: &str = "register-checks";

/// Opens the register check set library in `data`.
pub fn open(data: &Path) -> Result<RegisterCheckLibrary, PromptError> {
    RegisterCheckLibrary::open(&data.join(FOLDER))
}

#[derive(Debug)]
pub enum RegisterChecksError {
    Library(PromptError),
    NotFound(String),
    File(PathBuf, std::io::Error),
}

impl fmt::Display for RegisterChecksError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Library(e) => write!(f, "{e}"),
            Self::NotFound(asked) => write!(f, "no saved check set is called “{asked}”"),
            Self::File(path, e) => write!(f, "{} cannot be read or written: {e}", path.display()),
        }
    }
}

impl std::error::Error for RegisterChecksError {}

impl From<PromptError> for RegisterChecksError {
    fn from(e: PromptError) -> Self {
        Self::Library(e)
    }
}

/// Finds a saved check set by id or case-insensitive name.
pub fn find(
    library: &RegisterCheckLibrary,
    asked: &str,
) -> Result<RegisterCheckSet, RegisterChecksError> {
    library
        .find(asked)
        .ok_or_else(|| RegisterChecksError::NotFound(asked.trim().to_string()))
}

/// Exports the given check set ids to a shared JSON file at `path`.
pub fn export(
    library: &RegisterCheckLibrary,
    ids: &[String],
    path: &Path,
) -> Result<(), RegisterChecksError> {
    let json = library.export(ids)?;
    super::exports::write_whole(path, json.as_bytes())
        .map_err(|e| RegisterChecksError::File(path.to_path_buf(), e))
}

/// Imports every check set from a shared JSON file at `path`.
pub fn import(
    library: &mut RegisterCheckLibrary,
    path: &Path,
) -> Result<Vec<RegisterCheckSet>, RegisterChecksError> {
    let json = super::exports::read_whole(path)
        .map_err(|e| RegisterChecksError::File(path.to_path_buf(), e))?;
    Ok(library.import(&json)?)
}

/// Reads a single check set definition from `path` (shared 1-set file or standalone JSON object).
pub fn check_set_in(path: &Path) -> Result<RegisterCheckSet, RegisterChecksError> {
    let json = super::exports::read_whole(path)
        .map_err(|e| RegisterChecksError::File(path.to_path_buf(), e))?;
    Ok(kalamu_prompts::check_set_in(&json)?)
}
