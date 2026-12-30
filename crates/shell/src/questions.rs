//! A quick decision's saved question sets, as both shells keep and share them: the library in
//! the data folder, a set found by its name or id (which a run of `kalamu-cli` asks too), sets
//! written to a shared file and imported from one. What a set may hold and how it is edited are
//! `kalamu_prompts`' ([`kalamu_prompts::QuestionEdit`]); this only reaches the disk.

use std::fmt;
use std::path::{Path, PathBuf};

use kalamu_core::QuestionSet;
use kalamu_prompts::{PromptError, QuestionLibrary, SavedQuestions};

/// The library's folder in the data folder.
pub const FOLDER: &str = "questions";

/// The saved question sets of the data folder `data`.
pub fn open(data: &Path) -> Result<QuestionLibrary, PromptError> {
    QuestionLibrary::open(&data.join(FOLDER))
}

/// Why a question set was not found, shared or imported.
#[derive(Debug)]
pub enum QuestionsError {
    /// The library refused: a set that cannot be asked, one with no name, a file that holds
    /// none.
    Library(PromptError),
    /// No saved set has this id or name.
    NotFound(String),
    /// The file could not be read or written.
    File(PathBuf, std::io::Error),
}

impl fmt::Display for QuestionsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Library(e) => write!(f, "{e}"),
            Self::NotFound(asked) => write!(f, "no saved question set is called “{asked}”"),
            Self::File(path, e) => write!(f, "{} cannot be read or written: {e}", path.display()),
        }
    }
}

impl std::error::Error for QuestionsError {}

impl From<PromptError> for QuestionsError {
    fn from(e: PromptError) -> Self {
        Self::Library(e)
    }
}

/// The saved set with the id `asked`, or else named so (any case).
pub fn find(library: &QuestionLibrary, asked: &str) -> Result<SavedQuestions, QuestionsError> {
    library
        .find(asked)
        .ok_or_else(|| QuestionsError::NotFound(asked.trim().to_string()))
}

/// The questions of the set saved in the data folder `data` under the id or name `asked`,
/// checked as saving checked them: what a quick decision's run asks, by the set's name or id.
pub fn saved_set(data: &Path, asked: &str) -> Result<QuestionSet, QuestionsError> {
    let saved = find(&open(data)?, asked)?;
    saved.set.validate().map_err(PromptError::from)?;
    Ok(saved.set)
}

/// Writes the sets `ids` at `path` as a file another Kalamu imports, replacing what was there.
pub fn export(
    library: &QuestionLibrary,
    ids: &[String],
    path: &Path,
) -> Result<(), QuestionsError> {
    let json = library.export(ids)?;
    super::exports::write_whole(path, json.as_bytes())
        .map_err(|e| QuestionsError::File(path.to_path_buf(), e))
}

/// Adds the sets a shared file at `path` holds, each under a name not yet taken.
pub fn import(
    library: &mut QuestionLibrary,
    path: &Path,
) -> Result<Vec<SavedQuestions>, QuestionsError> {
    let json = super::exports::read_whole(path)
        .map_err(|e| QuestionsError::File(path.to_path_buf(), e))?;
    Ok(library.import(&json)?)
}

/// The questions a file at `path` holds, to make a set from: a shared file of one set, or the
/// questions alone ([`kalamu_prompts::questions_in`]).
pub fn questions_in(path: &Path) -> Result<QuestionSet, QuestionsError> {
    let json = super::exports::read_whole(path)
        .map_err(|e| QuestionsError::File(path.to_path_buf(), e))?;
    Ok(kalamu_prompts::questions_in(&json)?)
}
