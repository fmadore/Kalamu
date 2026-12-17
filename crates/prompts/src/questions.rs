//! Question sets saved for reuse, one JSON file each like pipelines, and the file that shares
//! them: a quick decision's closed questions ([`kalamu_core::decision`]), kept, listed, renamed,
//! deleted, exported and imported as prompts are. No question set ships with the app. Whether a
//! set can be asked is `core`'s to say ([`QuestionSet::validate`]); this module only keeps them.

use std::path::Path;

use kalamu_core::QuestionSet;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::PromptError;
use crate::file_kind::{file_format, what_file};
use crate::folder::{Folder, Saved};

/// What a file of shared question sets says it is.
pub(crate) const FILE_FORMAT: &str = "kalamu-questions";

/// A question set kept under a name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SavedQuestions {
    /// Given when it is first saved (`questions-…`); empty for one not yet saved.
    #[serde(default)]
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(flatten)]
    #[ts(flatten)]
    pub set: QuestionSet,
}

impl Saved for SavedQuestions {
    const PREFIX: &'static str = "questions-";
    fn id(&self) -> &str {
        &self.id
    }
    fn name(&self) -> &str {
        &self.name
    }
}

/// Question sets as a file to share.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct QuestionsFile {
    format: String,
    version: u32,
    question_sets: Vec<SavedQuestions>,
}

pub struct QuestionLibrary(Folder<SavedQuestions>);

impl QuestionLibrary {
    /// Loads saved question sets from `dir`, creating it if needed; an unreadable file is
    /// skipped so one broken set never hides the others.
    pub fn open(dir: &Path) -> Result<Self, PromptError> {
        Folder::open(dir).map(Self)
    }

    /// Nothing saved; for tests.
    pub fn in_memory() -> Self {
        Self(Folder::in_memory())
    }

    /// By name, ignoring case.
    pub fn list(&self) -> Vec<SavedQuestions> {
        self.0.list()
    }

    pub fn get(&self, id: &str) -> Result<SavedQuestions, PromptError> {
        self.0.get(id)
    }

    /// Saves a set under its id, or a new one, once it has a name and passes `core`'s checks;
    /// a question without a key is given one from its text. Saving under a name already used
    /// replaces that set, as a pipeline's name does.
    pub fn save(&mut self, mut saved: SavedQuestions) -> Result<SavedQuestions, PromptError> {
        saved.name = saved.name.trim().to_string();
        saved.description = saved.description.trim().to_string();
        if saved.name.is_empty() {
            return Err(PromptError::IncompleteQuestions);
        }
        saved.set.assign_keys();
        saved.set.validate()?;
        saved.id = self.0.id_for(&saved)?;
        self.0.put(saved)
    }

    /// Gives a set another name, one no other set has (`name (2)` when it is taken).
    pub fn rename(&mut self, id: &str, name: &str) -> Result<SavedQuestions, PromptError> {
        let mut saved = self.get(id)?;
        let name = name.trim();
        if name.is_empty() {
            return Err(PromptError::IncompleteQuestions);
        }
        if saved.name.to_lowercase() != name.to_lowercase() {
            saved.name = self.0.free_name(name);
        } else {
            saved.name = name.to_string();
        }
        self.0.put(saved)
    }

    /// A copy under a name not yet taken.
    pub fn duplicate(&mut self, id: &str, name: &str) -> Result<SavedQuestions, PromptError> {
        let mut copy = self.get(id)?;
        copy.id = String::new();
        copy.name = self.0.free_name(name);
        self.save(copy)
    }

    pub fn delete(&mut self, id: &str) -> Result<(), PromptError> {
        self.0.delete(id)
    }

    /// A file with the given sets, for sharing; their ids stay on this computer.
    pub fn export(&self, ids: &[String]) -> Result<String, PromptError> {
        let question_sets = ids
            .iter()
            .map(|id| {
                self.get(id).map(|mut s| {
                    s.id = String::new();
                    s
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        serde_json::to_string_pretty(&QuestionsFile {
            format: FILE_FORMAT.into(),
            version: 1,
            question_sets,
        })
        .map_err(crate::io)
    }

    /// Adds the sets of a shared file, each under a name not yet taken, so they never replace
    /// the researcher's own; nothing is added when one of them fails its checks. A file of
    /// prompts, or of anything else, is refused saying what it is.
    pub fn import(&mut self, json: &str) -> Result<Vec<SavedQuestions>, PromptError> {
        let checked = read_file(json)?;
        checked
            .into_iter()
            .map(|mut saved| {
                saved.name = self.0.free_name(&saved.name);
                self.save(saved)
            })
            .collect()
    }
}

/// The sets of a shared file of question sets, each checked and given its keys, in the file's
/// order and with the ids it carries cleared; nothing when one of them fails its checks. A file
/// of prompts, or of anything else, is refused saying what it is. Read without saving, as the
/// command line's `run --questions-file` asks the questions of a file directly.
pub fn read_file(json: &str) -> Result<Vec<SavedQuestions>, PromptError> {
    let format = file_format(json).map_err(|e| PromptError::NotQuestions(e.to_string()))?;
    if format != FILE_FORMAT {
        return Err(PromptError::NotQuestions(what_file(&format)));
    }
    let file: QuestionsFile =
        serde_json::from_str(json).map_err(|e| PromptError::NotQuestions(e.to_string()))?;
    if file.version > 1 {
        return Err(PromptError::NotQuestions(format!(
            "version {} comes from a newer version of Kalamu",
            file.version
        )));
    }
    let mut checked = Vec::new();
    for mut saved in file.question_sets {
        saved.set.assign_keys();
        saved.set.validate()?;
        if saved.name.trim().is_empty() {
            return Err(PromptError::IncompleteQuestions);
        }
        saved.id = String::new();
        checked.push(saved);
    }
    Ok(checked)
}
