//! A quick decision's saved question sets: listed, edited, saved, renamed, copied, deleted,
//! exported and imported. The editor's rules are `kalamu_prompts`' (`SavedQuestions::edit`),
//! which `kalamu-cli questions` follows too; the disk is reached through `crates/shell/src/questions.rs`,
//! shared with it.

use std::path::Path;

use kalamu_prompts::{EditedQuestions, PromptError, QuestionEdit, SavedQuestions};
use tauri::State;

use super::AppState;
use crate::errors::{AppError, CmdResult, id};
use kalamu_shell::questions::{self as shared, QuestionsError};

#[tauri::command]
pub fn list_question_sets(state: State<'_, AppState>) -> Vec<SavedQuestions> {
    crate::lock(&state.questions).list()
}

#[tauri::command]
pub fn get_question_set(state: State<'_, AppState>, id: String) -> CmdResult<SavedQuestions> {
    Ok(crate::lock(&state.questions).get(&id)?)
}

/// The set with one edit made (none: as it is), the keys saving it would give and what keeps
/// it from being saved, placed on its question. Nothing is saved: the editor's *Save* does.
#[tauri::command]
pub fn edit_question_set(
    saved: SavedQuestions,
    edit: Option<QuestionEdit>,
) -> CmdResult<EditedQuestions> {
    let saved = match edit {
        Some(edit) => saved.edit(edit).map_err(PromptError::from)?,
        None => saved,
    };
    Ok(saved.checked())
}

#[tauri::command]
pub async fn save_question_set(
    state: State<'_, AppState>,
    saved: SavedQuestions,
) -> CmdResult<SavedQuestions> {
    let questions = state.questions.clone();
    super::off_thread(move || Ok(crate::lock(&questions).save(saved)?)).await
}

#[tauri::command]
pub async fn rename_question_set(
    state: State<'_, AppState>,
    id: String,
    name: String,
) -> CmdResult<SavedQuestions> {
    let questions = state.questions.clone();
    super::off_thread(move || Ok(crate::lock(&questions).rename(&id, &name)?)).await
}

#[tauri::command]
pub async fn duplicate_question_set(
    state: State<'_, AppState>,
    id: String,
    name: String,
) -> CmdResult<SavedQuestions> {
    let questions = state.questions.clone();
    super::off_thread(move || Ok(crate::lock(&questions).duplicate(&id, &name)?)).await
}

#[tauri::command]
pub async fn delete_question_set(state: State<'_, AppState>, id: String) -> CmdResult<()> {
    let questions = state.questions.clone();
    super::off_thread(move || Ok(crate::lock(&questions).delete(&id)?)).await
}

/// Writes the sets as a file another Kalamu imports.
#[tauri::command]
pub async fn export_question_sets(
    state: State<'_, AppState>,
    ids: Vec<String>,
    path: String,
) -> CmdResult<()> {
    let questions = state.questions.clone();
    super::off_thread(move || {
        shared::export(&crate::lock(&questions), &ids, Path::new(&path)).map_err(app_error)
    })
    .await
}

/// Adds the sets of a shared file, each under a name not yet taken.
#[tauri::command]
pub async fn import_question_sets(
    state: State<'_, AppState>,
    path: String,
) -> CmdResult<Vec<SavedQuestions>> {
    let questions = state.questions.clone();
    super::off_thread(move || {
        shared::import(&mut crate::lock(&questions), Path::new(&path)).map_err(app_error)
    })
    .await
}

fn app_error(e: QuestionsError) -> AppError {
    match e {
        QuestionsError::Library(e) => e.into(),
        QuestionsError::File(_, e) => AppError::new(id::FILE, e),
        QuestionsError::NotFound(asked) => PromptError::NotFound(asked).into(),
    }
}
