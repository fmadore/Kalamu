//! Pseudonyms (#214): the replacements set in a project's dictionary, and a document's
//! pseudonymised copy made from them each time it is opened, the names left as written kept with
//! the text they were left on, then exported as plain text.
//!
//! The project chooses the text a document is read in, the engine reads it (corrections and
//! speakers' names applied, nothing frozen), the dictionary replaces, as `crates/shell/src/pseudonyms.rs`
//! does it for both shells; this file only wires them.
//! Nothing is sent, nothing is stored but the replacements and the names left as written, and
//! the copy's file holds its text alone: no `provenance.json`, which would name the original file.

use std::path::Path;

use kalamu_core::{DocumentId, EntryId, ProjectId};
use kalamu_dictionary::Item;
use tauri::State;

use super::AppState;
use crate::errors::{AppError, CmdResult};
use kalamu_shell::projects::NotRead;
use kalamu_shell::pseudonyms::{self as shared, PseudonymisedDocument};

fn not_read(e: NotRead) -> AppError {
    match e {
        NotRead::Project(e) => e.into(),
        NotRead::Engine(e) => e.into(),
        NotRead::Dictionary(e) => e.into(),
    }
}

/// Gives a row of the dictionary a replacement, or takes it away (`None`).
#[tauri::command]
pub async fn dictionary_set_replacement(
    app: tauri::AppHandle,
    project: ProjectId,
    namespace: String,
    item: Item,
    replacement: Option<String>,
) -> CmdResult<()> {
    super::with_state(app, move |state| {
        Ok(state
            .dictionary
            .set_replacement(project, &namespace, &item, replacement.as_deref())?)
    })
    .await
}

/// A replacement proposed by rule, `kind` and the next free number; the researcher edits it.
#[tauri::command]
pub async fn dictionary_suggest_replacement(
    app: tauri::AppHandle,
    project: ProjectId,
    kind: String,
) -> CmdResult<String> {
    super::with_state(app, move |state| {
        Ok(state.dictionary.suggest_replacement(project, &kind)?)
    })
    .await
}

/// How many of the project's entries have a replacement: a document's page offers its copy only
/// when there is one.
#[tauri::command]
pub async fn dictionary_replacement_count(
    app: tauri::AppHandle,
    project: ProjectId,
) -> CmdResult<u32> {
    super::with_state(app, move |state| {
        Ok(state.dictionary.replacement_count(project)?)
    })
    .await
}

/// The replacement table, on request, as a workbook and its CSV beside it, off the window's
/// thread like every table export.
#[tauri::command]
pub async fn export_replacement_table(
    state: State<'_, AppState>,
    project: ProjectId,
    path: String,
) -> CmdResult<Vec<String>> {
    let (dictionary, ledger) = (state.dictionary.clone(), state.exports.clone());
    super::off_thread(move || {
        super::write_table(
            Path::new(&path),
            super::Asked::Workbook,
            &dictionary.replacement_table(project)?,
            |m| kalamu_core::DictionaryError::Export(m).into(),
            &ledger,
        )
    })
    .await
}

/// A document's pseudonymised copy, the names the researcher left as written on its text kept
/// as written.
#[tauri::command]
pub async fn pseudonymised_document(
    state: State<'_, AppState>,
    project: ProjectId,
    document: DocumentId,
) -> CmdResult<PseudonymisedDocument> {
    let (projects, engine, dictionary) = (
        state.projects.clone(),
        state.engine.clone(),
        state.dictionary.clone(),
    );
    super::off_thread(move || {
        shared::document(&projects, &engine, &dictionary, project, document).map_err(not_read)
    })
    .await
}

/// Leaves a name of a document's copy as written (`leave`), or replaces it again, and keeps
/// the choice: the name starting at the byte `at` of the text whose fingerprint is `sha256`,
/// found as `entry` and written `written`, as the copy shown placed it. Refused when the text
/// or the dictionary no longer place that name there.
#[tauri::command]
#[allow(clippy::too_many_arguments)] // the shell's state and the name's place, each its own argument
pub async fn pseudonym_leave_as_written(
    state: State<'_, AppState>,
    project: ProjectId,
    document: DocumentId,
    sha256: String,
    at: u32,
    entry: EntryId,
    written: String,
    leave: bool,
) -> CmdResult<()> {
    let (projects, engine, dictionary) = (
        state.projects.clone(),
        state.engine.clone(),
        state.dictionary.clone(),
    );
    super::off_thread(move || {
        shared::leave_as_written(
            &projects,
            &engine,
            &dictionary,
            project,
            document,
            &sha256,
            (at, entry, &written),
            leave,
        )
        .map_err(not_read)
    })
    .await
}

/// Replaces a word still in a document's copy with what replaces the name it is part of (a
/// surname on its own): it becomes a spelling of that entry, for every text of the project.
#[tauri::command]
pub async fn pseudonym_replace_too(
    app: tauri::AppHandle,
    project: ProjectId,
    entry: EntryId,
    word: String,
) -> CmdResult<()> {
    super::with_state(app, move |state| {
        Ok(state.dictionary.replace_too(project, entry, &word)?)
    })
    .await
}

/// Writes the copy as it was shown to `path`, a UTF-8 text file holding the copy's text alone.
/// `sha256` is the fingerprint of the text it was made from, `made_with` that of the dictionary's
/// replacements and the names left as written that made it. Refused when the text changed since,
/// when there is no text any more, or when the dictionary no longer makes the copy shown: the
/// file written is always the copy the researcher read.
#[tauri::command]
pub async fn export_pseudonymised(
    state: State<'_, AppState>,
    project: ProjectId,
    document: DocumentId,
    sha256: String,
    made_with: String,
    path: String,
) -> CmdResult<()> {
    let (projects, engine, dictionary) = (
        state.projects.clone(),
        state.engine.clone(),
        state.dictionary.clone(),
    );
    super::off_thread(move || {
        let copy = shared::exported_text(
            &projects,
            &engine,
            &dictionary,
            project,
            document,
            &sha256,
            &made_with,
        )
        .map_err(not_read)?;
        super::write_whole(Path::new(&path), copy.as_bytes())
    })
    .await
}

/// Freezes the pseudonymised copy shown for a document as a text snapshot so it can be sent to
/// an analysis preset or indirect-identifier check without mutating the document or exposing the
/// original file path in provenance, as `crates/shell/src/pseudonyms.rs` does it for both shells.
#[tauri::command]
pub async fn create_pseudonymised_snapshot(
    state: State<'_, AppState>,
    project: ProjectId,
    document: DocumentId,
    sha256: String,
    made_with: String,
) -> CmdResult<kalamu_core::SourceFile> {
    let (projects, engine, dictionary) = (
        state.projects.clone(),
        state.engine.clone(),
        state.dictionary.clone(),
    );
    super::off_thread(move || {
        shared::snapshot(
            &projects,
            &engine,
            &dictionary,
            project,
            document,
            &sha256,
            &made_with,
        )
        .map_err(not_read)
    })
    .await
}
