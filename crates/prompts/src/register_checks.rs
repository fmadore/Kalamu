//! Named register check sets (#678) saved for reuse, one JSON file each in `register-checks/`,
//! and the shared JSON file format to exchange check sets across machines or colleagues.
//!
//! Saving a modified definition (changed `source_view` or `rules`) bumps `version` automatically
//! while leaving `version` unchanged when only the name or description is edited.

use std::path::Path;

use kalamu_core::RegisterCheckSet;
use serde::{Deserialize, Serialize};

use crate::PromptError;
use crate::file_kind::{file_format, what_file};
use crate::folder::{Folder, Saved};

/// What a shared file of register check sets says it is.
pub(crate) const FILE_FORMAT: &str = "kalamu-register-checks";

impl Saved for RegisterCheckSet {
    const PREFIX: &'static str = "checks-";
    fn id(&self) -> &str {
        &self.id
    }
    fn name(&self) -> &str {
        &self.name
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct CheckSetsFile {
    format: String,
    version: u32,
    check_sets: Vec<RegisterCheckSet>,
}

pub struct RegisterCheckLibrary(Folder<RegisterCheckSet>);

impl RegisterCheckLibrary {
    /// Loads saved register check sets from `dir`, creating it if needed; unreadable files are
    /// skipped so one broken file never hides the others.
    pub fn open(dir: &Path) -> Result<Self, PromptError> {
        Folder::open(dir).map(Self)
    }

    /// Empty in-memory library for tests.
    pub fn in_memory() -> Self {
        Self(Folder::in_memory())
    }

    /// Lists saved check sets sorted by name (case-insensitive).
    pub fn list(&self) -> Vec<RegisterCheckSet> {
        self.0.list()
    }

    pub fn get(&self, id: &str) -> Result<RegisterCheckSet, PromptError> {
        self.0.get(id)
    }

    /// Finds a saved check set by id or case-insensitive name.
    pub fn find(&self, asked: &str) -> Option<RegisterCheckSet> {
        let asked = asked.trim();
        let all = self.list();
        let named = |s: &&RegisterCheckSet| s.name.eq_ignore_ascii_case(asked);
        all.iter()
            .find(|s| s.id == asked)
            .or_else(|| all.iter().find(named))
            .cloned()
    }

    /// Validates and saves a check set under its id (or a fresh id when empty). Automatically
    /// bumps `version` whenever `source_view` or `rules` change compared to the previously saved
    /// version under the same id.
    pub fn save(&mut self, mut set: RegisterCheckSet) -> Result<RegisterCheckSet, PromptError> {
        set.tidy();
        set.assign_ids();
        set.validate()?;
        if !set.id.is_empty()
            && let Some(existing) = self.0.saved(&set.id)
        {
            set.version = if existing.same_definition(&set) {
                existing.version.max(1)
            } else {
                existing.version.max(set.version).saturating_add(1)
            };
        } else if set.version == 0 {
            set.version = 1;
        }
        set.name = self.0.free_name_for(&set.id, &set.name);
        set.id = self.0.id_for(&set)?;
        self.0.put(set)
    }

    pub fn rename(&mut self, id: &str, name: &str) -> Result<RegisterCheckSet, PromptError> {
        let mut set = self.get(id)?;
        let name = name.trim();
        if name.is_empty() {
            return Err(PromptError::CheckSet(kalamu_core::CheckSetError::Unnamed));
        }
        set.name = self.0.free_name_for(id, name);
        self.0.put(set)
    }

    pub fn duplicate(&mut self, id: &str, name: &str) -> Result<RegisterCheckSet, PromptError> {
        let mut copy = self.get(id)?;
        copy.id = String::new();
        copy.name = name.to_string();
        copy.version = 1;
        self.save(copy)
    }

    pub fn delete(&mut self, id: &str) -> Result<(), PromptError> {
        self.0.delete(id)
    }

    /// Serialises the given check sets as a shared JSON file; local ids are cleared.
    pub fn export(&self, ids: &[String]) -> Result<String, PromptError> {
        let check_sets = ids
            .iter()
            .map(|id| {
                self.get(id).map(|mut s| {
                    s.id = String::new();
                    s
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        serde_json::to_string_pretty(&CheckSetsFile {
            format: FILE_FORMAT.into(),
            version: 1,
            check_sets,
        })
        .map_err(crate::io)
    }

    /// Imports every check set from a shared file, each under a free name so existing sets are
    /// never overwritten.
    pub fn import(&mut self, json: &str) -> Result<Vec<RegisterCheckSet>, PromptError> {
        let checked = read_file(json)?;
        checked.into_iter().map(|s| self.save(s)).collect()
    }
}

/// Reads and validates a shared `kalamu-register-checks` JSON file without saving.
pub fn read_file(json: &str) -> Result<Vec<RegisterCheckSet>, PromptError> {
    let format = file_format(json).map_err(|e| PromptError::NotCheckSets(e.to_string()))?;
    if format != FILE_FORMAT {
        return Err(PromptError::NotCheckSets(what_file(&format)));
    }
    let file: CheckSetsFile =
        serde_json::from_str(json).map_err(|e| PromptError::NotCheckSets(e.to_string()))?;
    if file.version > 1 {
        return Err(PromptError::NotCheckSets(format!(
            "version {} comes from a newer version of Kalamu",
            file.version
        )));
    }
    let mut checked = Vec::new();
    for mut set in file.check_sets {
        set.tidy();
        set.assign_ids();
        set.validate()?;
        set.id = String::new();
        checked.push(set);
    }
    Ok(checked)
}

/// Reads a single check set from JSON: either a shared `kalamu-register-checks` file holding one
/// check set, or a standalone `RegisterCheckSet` JSON object.
pub fn check_set_in(json: &str) -> Result<RegisterCheckSet, PromptError> {
    match file_format(json) {
        Ok(format) if format == FILE_FORMAT => {
            let file: CheckSetsFile =
                serde_json::from_str(json).map_err(|e| PromptError::NotCheckSets(e.to_string()))?;
            let count = file.check_sets.len();
            match <[RegisterCheckSet; 1]>::try_from(file.check_sets) {
                Ok([set]) => Ok(set),
                Err(_) => Err(PromptError::NotCheckSets(format!(
                    "it holds {count} check sets, which are imported rather than saved as one"
                ))),
            }
        }
        Ok(format) => Err(PromptError::NotCheckSets(what_file(&format))),
        Err(_) => serde_json::from_str(json).map_err(|e| PromptError::NotCheckSets(e.to_string())),
    }
}
