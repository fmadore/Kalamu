//! Prompt presets: the defaults shipped with the app, the user's own presets and edited
//! defaults, variables, and import/export for sharing across a team.
//!
//! Defaults are never changed on disk. Editing one saves an override under the same id;
//! resetting deletes the override. User presets are one JSON file each in the presets folder.

mod beside;
mod citation;
mod consolidation;
mod defaults;
mod dictionary;
mod file_kind;
mod folder;
mod pipelines;
mod profiles;
mod question_edit;
mod questions;
mod record;
mod register_checks;
mod render;
mod snapshot;
mod workflow_file;
mod workflow_steps;
mod workflows;

pub use beside::{beside, markdown_beside};
pub use consolidation::CONSOLIDATION_REQUEST;
pub use dictionary::DICTIONARY_MERGES;
pub use pipelines::{Pipeline, PipelineLibrary};
pub use profiles::{ProfileFile, ProfileLibrary};
pub use question_edit::{
    EditedQuestions, Held, KindName, ProblemReason, QuestionEdit, QuestionEditError,
    QuestionProblem,
};
pub use questions::{
    QuestionLibrary, SavedQuestions, questions_in, read_file as read_questions_file,
};
pub use record::{PipelineFile, SetupRecord};
pub use register_checks::{RegisterCheckLibrary, check_set_in, read_file as read_check_sets_file};
pub use render::{RenderContext, describe, render};
pub use snapshot::MERGE_REQUEST;
pub use workflow_file::WorkflowFile;
pub use workflow_steps::{
    EditedWorkflow, StepEdit, StepEditError, StepOffer, describe_inputs, input_choices, is_read,
    move_step, offers, remove_step, step_from, text_inputs, with_preset,
};
pub use workflows::{Workflow, WorkflowLibrary, WorkflowStep};

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use kalamu_core::{AnalysisSchema, DecisionError, InputKind, SchemaError, Task};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Preset {
    pub id: String,
    pub task: Task,
    pub name: String,
    #[serde(default)]
    pub description: String,
    /// Sent as the system prompt. May use `{languages}` and `{speakers}`.
    pub instructions: String,
    /// Sent with each page or segment.
    pub user_prompt: String,
    /// Shipped with the app (possibly edited, see `modified`).
    #[serde(default)]
    pub builtin: bool,
    /// A default the user has edited; resetting restores the shipped text.
    #[serde(default)]
    pub modified: bool,
    /// For an analysis, the fields to fill in for each document; for a table of contents, the
    /// fields of each entry, beside its title and pages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub schema: Option<AnalysisSchema>,
    /// For a table of contents, the instructions of the second step, which combines the pages'
    /// readings into entries. May use `{languages}`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub merge_instructions: Option<String>,
    /// For a text extraction, its pages carry much text (a newspaper's columns), so fewer of
    /// them go together in one call when several are asked for. Read it with
    /// [`Preset::is_dense`]: `None`, in a file written before the hint existed, means a
    /// default's own (the newspaper's is dense) and no for the researcher's own prompts, as
    /// those files were read then. The library always holds it settled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub dense: Option<bool>,
    /// The kind of source a ready-made prompt is made for, which New job suggests it for when
    /// every file is of that kind: images for the image description. Always the shipped
    /// default's, edited or not, and empty for the researcher's own prompts and their copies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub made_for: Option<InputKind>,
    /// For an analysis, what the researcher's work is about, in their words ("What is your
    /// research about?"), kept with the prompt so that it is typed once for many documents:
    /// sent as a set-up's own question would be (`SetupOptions::question`), which replaces it
    /// when the set-up has one. Left out when empty, so files written before it read unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub question: Option<String>,
    /// For an analysis, the researcher's own themes or interview guide, one per line, kept with
    /// the prompt beside the question and sent as a set-up's own themes would be
    /// (`SetupOptions::themes`), which replace them when the set-up has some. Left out when
    /// empty, so files written before it read unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub themes: Option<String>,
}

#[derive(Debug, Error)]
pub enum PromptError {
    #[error("Preset not found: {0}")]
    NotFound(String),
    #[error("The preset needs a name and instructions")]
    Incomplete,
    #[error("Could not read or save presets: {0}")]
    Io(String),
    #[error("This is not a Kalamu presets file: {0}")]
    InvalidImport(String),
    #[error(transparent)]
    Schema(#[from] SchemaError),
    #[error("A pipeline needs a name and at least one model")]
    IncompletePipeline,
    /// The name the pipeline saved under it has.
    #[error("A pipeline “{0}” is already saved")]
    PipelineTaken(String),
    #[error("A workflow needs a name and a model for every step")]
    IncompleteWorkflow,
    #[error(transparent)]
    Workflow(#[from] kalamu_core::WorkflowError),
    #[error(transparent)]
    Profile(#[from] kalamu_core::ProfileError),
    /// An edit of a workflow's steps the editor would not offer.
    #[error(transparent)]
    Step(#[from] StepEditError),
    /// A question set that cannot be asked.
    #[error(transparent)]
    Decision(#[from] DecisionError),
    #[error("A question set needs a name")]
    IncompleteQuestions,
    #[error("This is not a Kalamu question sets file: {0}")]
    NotQuestions(String),
    /// An edit of a question set the editor would not offer.
    #[error(transparent)]
    QuestionEdit(#[from] QuestionEditError),
    /// A register check set that fails validation.
    #[error(transparent)]
    CheckSet(#[from] kalamu_core::CheckSetError),
    #[error("This is not a Kalamu register checks file: {0}")]
    NotCheckSets(String),
}

impl PromptError {
    /// A stable id the interface translates.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Schema(SchemaError::Empty) => "prompt.no_fields",
            Self::Schema(SchemaError::Unnamed) => "prompt.unnamed_field",
            Self::Schema(SchemaError::Duplicate(_)) => "prompt.duplicate_field",
            Self::Schema(SchemaError::TooFewValues(_)) => "prompt.few_values",
            Self::Schema(SchemaError::EmptyGroup(_)) => "prompt.empty_group",
            Self::Schema(SchemaError::NestedGroup(_)) => "prompt.nested_group",
            Self::Schema(SchemaError::TwoGroups) => "prompt.two_groups",
            Self::Schema(SchemaError::TwoParts(_)) => "prompt.two_parts",
            Self::Schema(SchemaError::GroupNotAlone(_)) => "prompt.group_alone",
            Self::Schema(SchemaError::ReservedName(_)) => "prompt.reserved_field",
            Self::Schema(SchemaError::NoAnswer(_)) => "prompt.no_answer_field",
            Self::IncompletePipeline => "prompt.unnamed_pipeline",
            Self::PipelineTaken(_) => "prompt.pipeline_taken",
            Self::IncompleteWorkflow => "workflow.incomplete",
            Self::Workflow(e) => e.code(),
            Self::Profile(e) => e.code(),
            Self::InvalidImport(_) => "prompt.invalid_file",
            Self::Decision(_) | Self::QuestionEdit(_) => "questions.invalid",
            Self::IncompleteQuestions => "questions.unnamed",
            Self::NotQuestions(_) => "questions.invalid_file",
            Self::CheckSet(e) => e.code(),
            Self::NotCheckSets(_) => "register_checks.invalid_file",
            _ => "prompt.invalid",
        }
    }
}

/// The file format used to share presets.
#[derive(Debug, Serialize, Deserialize)]
struct PresetFile {
    format: String,
    version: u32,
    presets: Vec<Preset>,
}

pub(crate) const FILE_FORMAT: &str = "kalamu-prompts";
/// Files shared before the app was renamed from Scriptorium.
pub(crate) const LEGACY_FILE_FORMAT: &str = "scriptorium-prompts";

pub struct PromptLibrary {
    dir: Option<PathBuf>,
    /// User presets and edited defaults, by id.
    saved: BTreeMap<String, Preset>,
}

impl PromptLibrary {
    /// Loads saved presets from `dir`, creating it if needed. Unreadable files are skipped so one
    /// broken preset never hides the others.
    pub fn open(dir: &Path) -> Result<Self, PromptError> {
        fs::create_dir_all(dir).map_err(io)?;
        let mut saved = BTreeMap::new();
        for entry in fs::read_dir(dir).map_err(io)? {
            let path = entry.map_err(io)?.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            if let Ok(mut preset) = fs::read_to_string(&path)
                .map_err(io)
                .and_then(|s| serde_json::from_str::<Preset>(&s).map_err(io))
                && plain_id(&preset.id)
            {
                // An edited default the app no longer ships stays, as the researcher's own.
                if is_retired_id(&preset.id) {
                    preset.builtin = false;
                    preset.modified = false;
                }
                preset.settle_density();
                preset.made_for = shipped_made_for(&preset.id);
                saved.insert(preset.id.clone(), preset);
            }
        }
        Ok(Self {
            dir: Some(dir.to_path_buf()),
            saved,
        })
    }

    /// Defaults only, nothing saved; for tests.
    pub fn in_memory() -> Self {
        Self {
            dir: None,
            saved: BTreeMap::new(),
        }
    }

    /// Defaults first, in their shipped order, then the user's presets by name.
    pub fn list(&self, task: Option<Task>) -> Vec<Preset> {
        let mut out: Vec<Preset> = defaults::DEFAULTS
            .iter()
            .chain(std::iter::once(&dictionary::DICTIONARY))
            .map(|d| self.saved.get(d.id).cloned().unwrap_or_else(|| builtin(d)))
            .collect();
        let mut own: Vec<Preset> = self
            .saved
            .values()
            .filter(|p| !is_builtin_id(&p.id))
            .cloned()
            .collect();
        own.sort_by_key(|p| p.name.to_lowercase());
        out.extend(own);
        // The dictionary's prompt is listed with every preset, to be read and edited, but never
        // offered for a task's documents.
        out.retain(|p| task.is_none_or(|t| p.task == t && p.id != DICTIONARY_MERGES));
        out
    }

    /// A preset by id; a default the app no longer ships gives the one that replaced it, unless
    /// the researcher keeps an edited copy of it.
    pub fn get(&self, id: &str) -> Result<Preset, PromptError> {
        if let Some(preset) = self.saved.get(id) {
            return Ok(preset.clone());
        }
        let id = defaults::current(id);
        if let Some(preset) = self.saved.get(id) {
            return Ok(preset.clone());
        }
        defaults::DEFAULTS
            .iter()
            .chain(std::iter::once(&dictionary::DICTIONARY))
            .find(|d| d.id == id)
            .map(builtin)
            .ok_or_else(|| PromptError::NotFound(id.to_string()))
    }

    /// The default to use for a task when the user has not chosen one.
    pub fn default_for(&self, task: Task) -> Preset {
        self.list(Some(task))
            .into_iter()
            .next()
            .unwrap_or_else(|| builtin(&defaults::DEFAULTS[0]))
    }

    /// Saves a preset. A new preset (empty id) gets a fresh id; saving a default stores an edited
    /// copy under the default's id.
    pub fn save(&mut self, preset: Preset) -> Result<Preset, PromptError> {
        let mut preset = checked(preset)?;
        if preset.id.is_empty() {
            preset.id = new_user_id();
        }
        let is_default = is_builtin_id(&preset.id);
        // An edited copy of a retired default keeps its id, and so its file.
        let kept = is_user_id(&preset.id) || is_retired_id(&preset.id);
        if !is_default && !kept {
            preset.id = new_user_id();
        }
        preset.builtin = is_default;
        preset.modified = is_default;
        preset.made_for = shipped_made_for(&preset.id);
        if let Some(dir) = &self.dir {
            write_atomic(&dir.join(format!("{}.json", preset.id)), &preset)?;
        }
        self.saved.insert(preset.id.clone(), preset.clone());
        Ok(preset)
    }

    /// Deletes a user preset, or resets an edited default to its shipped text.
    pub fn delete(&mut self, id: &str) -> Result<(), PromptError> {
        if !plain_id(id) || (self.saved.remove(id).is_none() && !is_builtin_id(id)) {
            return Err(PromptError::NotFound(id.to_string()));
        }
        if let Some(dir) = &self.dir {
            let path = dir.join(format!("{id}.json"));
            if path.exists() {
                fs::remove_file(path).map_err(io)?;
            }
        }
        Ok(())
    }

    /// A user copy of any preset, as a starting point.
    pub fn duplicate(&mut self, id: &str, name: &str) -> Result<Preset, PromptError> {
        let mut copy = self.get(id)?;
        copy.id = String::new();
        copy.name = name.to_string();
        self.save(copy)
    }

    /// A JSON file with the given presets, for sharing.
    pub fn export(&self, ids: &[String]) -> Result<String, PromptError> {
        let presets = ids
            .iter()
            .map(|id| self.get(id))
            .collect::<Result<Vec<_>, _>>()?;
        serde_json::to_string_pretty(&PresetFile {
            format: FILE_FORMAT.into(),
            version: 1,
            presets,
        })
        .map_err(io)
    }

    /// Adds the presets in a shared file as new user presets, so they never overwrite the
    /// user's own.
    pub fn import(&mut self, json: &str) -> Result<Vec<Preset>, PromptError> {
        // What the file says it is, before it is read as presets: a file of question sets is
        // refused saying so, rather than for a list it lacks.
        let format =
            file_kind::file_format(json).map_err(|e| PromptError::InvalidImport(e.to_string()))?;
        if format != FILE_FORMAT && format != LEGACY_FILE_FORMAT {
            return Err(PromptError::InvalidImport(file_kind::what_file(&format)));
        }
        let file: PresetFile =
            serde_json::from_str(json).map_err(|e| PromptError::InvalidImport(e.to_string()))?;
        self.add_all(file.presets)
    }

    /// Adds `presets` as new user presets, all or none: each is checked before the first is
    /// written, and those written are taken back when the disk refuses a later one.
    pub(crate) fn add_all(&mut self, presets: Vec<Preset>) -> Result<Vec<Preset>, PromptError> {
        let new = presets
            .into_iter()
            .map(as_new)
            .collect::<Result<Vec<_>, _>>()?;
        let mut added: Vec<Preset> = Vec::new();
        for preset in new {
            match self.save(preset) {
                Ok(saved) => added.push(saved),
                Err(e) => {
                    self.take_back(added.iter().map(|p| p.id.as_str()));
                    return Err(e);
                }
            }
        }
        Ok(added)
    }

    /// Removes presets just added for something that was refused after all.
    pub fn take_back<'a>(&mut self, ids: impl IntoIterator<Item = &'a str>) {
        for id in ids {
            // What refused the rest may refuse this too: that first refusal is the one to say.
            let _ = self.delete(id);
        }
    }

    /// The id of a preset of the user's own with the words and the fields of `preset`, one of
    /// the same name first; none when there is none. A default is never the answer: a later
    /// version of Kalamu may change its words.
    pub(crate) fn own_like(&self, preset: &Preset) -> Option<String> {
        let mut alike: Vec<&Preset> = self
            .saved
            .values()
            .filter(|p| is_user_id(&p.id) && p.asks_as(preset) && p.is_dense() == preset.is_dense())
            .collect();
        alike.sort_by_key(|p| p.name != preset.name);
        alike.first().map(|p| p.id.clone())
    }
}

/// `preset`, checked, as a new user preset would be saved: without the id it came with, by which
/// its density is settled first (a file shared before the hint existed).
pub(crate) fn as_new(mut preset: Preset) -> Result<Preset, PromptError> {
    preset.settle_density();
    preset.id = String::new();
    checked(preset)
}

/// `preset` as it is saved: refused when it is incomplete, and without what its task does not
/// use. Its id is not touched, and checking it again changes nothing.
fn checked(mut preset: Preset) -> Result<Preset, PromptError> {
    if preset.name.trim().is_empty() || preset.instructions.trim().is_empty() {
        return Err(PromptError::Incomplete);
    }
    // Settled by the id it comes with, before a new id is given; only pages read for their
    // text are ever sent together, so only those can be dense.
    preset.settle_density();
    if !preset.task.groups_pages() {
        preset.dense = Some(false);
    }
    // The dictionary reads its prompt's answer by these fields: only the words can change.
    if preset.id == DICTIONARY_MERGES {
        preset.task = Task::Analysis;
        preset.schema = Some(kalamu_core::dictionary::proposal::schema());
    }
    // An analysis is its fields, a table of contents its entries' fields and the
    // instructions that combine its pages; other presets have neither.
    match preset.task {
        Task::Analysis => {
            let schema = preset.schema.as_mut().ok_or(SchemaError::Empty)?;
            schema.assign_keys();
            schema.validate_analysis()?;
            preset.merge_instructions = None;
        }
        Task::Contents => {
            let schema = preset.schema.as_mut().ok_or(SchemaError::Empty)?;
            schema.assign_keys();
            kalamu_core::contents::validate(schema)?;
            if preset
                .merge_instructions
                .as_deref()
                .is_none_or(|m| m.trim().is_empty())
            {
                return Err(PromptError::Incomplete);
            }
        }
        // A quick decision is asked its question set; a prompt saved for it has neither.
        Task::TextExtraction
        | Task::AudioTranscription
        | Task::TextCorrection
        | Task::Translation
        | Task::QuickDecision => {
            preset.schema = None;
            preset.merge_instructions = None;
        }
    }
    // Only an analysis carries the researcher's question, trimmed, and none when empty.
    preset.question = preset
        .question
        .take()
        .map(|q| q.trim().to_string())
        .filter(|q| !q.is_empty() && preset.task == Task::Analysis);
    preset.themes = preset
        .themes
        .take()
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty() && preset.task == Task::Analysis);
    Ok(preset)
}

impl Preset {
    /// Whether its pages carry much text, so that fewer go together in one call. A preset
    /// whose file does not say is read as the default of its id is, the researcher's own as
    /// not dense; the density is a hint about the material, never matched on the name.
    pub fn is_dense(&self) -> bool {
        self.dense.unwrap_or_else(|| shipped_density(&self.id))
    }

    /// Whether it asks the same as `other`: the same words and fields, the question and the
    /// themes guide included, all sent with the request. Its name is not sent, nor is the
    /// density, a hint about the material.
    pub(crate) fn asks_as(&self, other: &Self) -> bool {
        self.task == other.task
            && self.instructions == other.instructions
            && self.user_prompt == other.user_prompt
            && self.schema == other.schema
            && self.merge_instructions == other.merge_instructions
            && self.question == other.question
            && self.themes == other.themes
    }

    /// Writes down the density it is read with, so that a new id keeps it.
    pub(crate) fn settle_density(&mut self) {
        self.dense = Some(self.is_dense());
    }
}

fn builtin(d: &defaults::Default) -> Preset {
    Preset {
        id: d.id.to_string(),
        task: d.task,
        name: d.name.to_string(),
        description: d.description.to_string(),
        instructions: d.instructions.to_string(),
        user_prompt: d.user_prompt.to_string(),
        builtin: true,
        modified: false,
        schema: d.schema.map(|make| {
            let mut schema = make();
            schema.assign_keys();
            schema
        }),
        merge_instructions: d.merge.map(str::to_string),
        dense: Some(d.dense),
        made_for: d.made_for,
        question: None,
        themes: None,
    }
}

/// The kind of source the default of this id is made for; none for any other preset.
fn shipped_made_for(id: &str) -> Option<InputKind> {
    defaults::DEFAULTS
        .iter()
        .find(|d| d.id == id)
        .and_then(|d| d.made_for)
}

/// The density a default ships with, under its id or a retired id it replaced; no for any
/// other preset.
fn shipped_density(id: &str) -> bool {
    let id = defaults::current(id);
    defaults::DEFAULTS
        .iter()
        .chain(std::iter::once(&dictionary::DICTIONARY))
        .any(|d| d.id == id && d.dense)
}

fn is_builtin_id(id: &str) -> bool {
    id == DICTIONARY_MERGES || defaults::DEFAULTS.iter().any(|d| d.id == id)
}

/// An id that names a file in its own folder and nothing else: letters, digits, `-`, `_` and
/// `.`, not starting with a dot. An id read from a file edited by hand (`../settings`) is
/// skipped, so deleting it can never remove a file elsewhere.
pub(crate) fn plain_id(id: &str) -> bool {
    !id.is_empty()
        && !id.starts_with('.')
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

fn is_retired_id(id: &str) -> bool {
    defaults::current(id) != id
}

fn is_user_id(id: &str) -> bool {
    id.strip_prefix("user-")
        .is_some_and(|rest| uuid::Uuid::parse_str(rest).is_ok())
}

fn new_user_id() -> String {
    format!("user-{}", uuid::Uuid::new_v4())
}

pub(crate) fn io(err: impl std::fmt::Display) -> PromptError {
    PromptError::Io(err.to_string())
}

pub(crate) fn write_atomic(path: &Path, value: &impl Serialize) -> Result<(), PromptError> {
    let json = serde_json::to_string_pretty(value).map_err(io)?;
    let tmp = path.with_extension("json.pending");
    fs::write(&tmp, json).map_err(io)?;
    fs::rename(&tmp, path).map_err(io)
}

#[cfg(test)]
mod tests;
