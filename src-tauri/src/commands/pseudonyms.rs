//! Pseudonyms (#214): the replacements set in a project's dictionary, and a document's
//! pseudonymised copy made from them each time it is opened, the names left as written kept with
//! the text they were left on, then exported as plain text.
//!
//! The project chooses the text a document is read in, the engine reads it (corrections and
//! speakers' names applied, nothing frozen), the dictionary replaces; this file only wires them.
//! Nothing is sent, nothing is stored but the replacements and the names left as written, and
//! the copy's file holds its text alone: no `provenance.json`, which would name the original file.

use std::path::Path;

use kalamu_core::{DocumentId, EntryId, ProjectId};
use kalamu_dictionary::{Item, PseudonymisedCopy};
use kalamu_projects::TextOf;
use serde::Serialize;
use tauri::State;
use ts_rs::TS;

use super::AppState;
use crate::errors::{AppError, CmdResult};

/// A document's pseudonymised copy, or why there is none yet.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(tag = "state", rename_all = "snake_case")]
#[ts(export)]
pub enum PseudonymisedDocument {
    Ready {
        copy: PseudonymisedCopy,
    },
    /// Read more than once, with no reading preferred: the researcher chooses one first.
    Undecided,
    /// Nothing has been read into text from it yet.
    NoText,
}

/// The text a document is read in, with its title.
enum Read {
    Text { title: String, text: String },
    Undecided,
    NoText,
}

fn read(
    projects: &kalamu_projects::Projects,
    engine: &kalamu_engine::Engine,
    project: ProjectId,
    document: DocumentId,
) -> CmdResult<Read> {
    let Some(chosen) = projects.document_texts(project, &[document])?.pop() else {
        return Ok(Read::NoText);
    };
    let text = match chosen.text {
        TextOf::Result {
            job_id,
            setup_id,
            source_id,
        } => engine.corrected_text(job_id, setup_id, source_id)?,
        TextOf::Own(source) => engine.own_text(&source)?,
        TextOf::Undecided => return Ok(Read::Undecided),
        TextOf::Nothing => return Ok(Read::NoText),
    };
    if text.trim().is_empty() {
        return Ok(Read::NoText);
    }
    Ok(Read::Text {
        title: chosen.title,
        text,
    })
}

/// Gives a row of the dictionary a replacement, or takes it away (`None`).
#[tauri::command]
pub fn dictionary_set_replacement(
    state: State<'_, AppState>,
    project: ProjectId,
    namespace: String,
    item: Item,
    replacement: Option<String>,
) -> CmdResult<()> {
    Ok(state
        .dictionary
        .set_replacement(project, &namespace, &item, replacement.as_deref())?)
}

/// A replacement proposed by rule, `kind` and the next free number; the researcher edits it.
#[tauri::command]
pub fn dictionary_suggest_replacement(
    state: State<'_, AppState>,
    project: ProjectId,
    kind: String,
) -> CmdResult<String> {
    Ok(state.dictionary.suggest_replacement(project, &kind)?)
}

/// How many of the project's entries have a replacement: a document's page offers its copy only
/// when there is one.
#[tauri::command]
pub fn dictionary_replacement_count(
    state: State<'_, AppState>,
    project: ProjectId,
) -> CmdResult<u32> {
    Ok(state.dictionary.replacement_count(project)?)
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
        Ok(match read(&projects, &engine, project, document)? {
            Read::Text { title, text } => PseudonymisedDocument::Ready {
                copy: dictionary.pseudonymise(project, document, &title, &text)?,
            },
            Read::Undecided => PseudonymisedDocument::Undecided,
            Read::NoText => PseudonymisedDocument::NoText,
        })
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
        let Read::Text { text, .. } = read(&projects, &engine, project, document)? else {
            return Err(AppError::from(kalamu_core::DictionaryError::CopyChanged));
        };
        Ok(dictionary.leave_as_written(
            project,
            document,
            &text,
            &sha256,
            (at, entry, &written),
            leave,
        )?)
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
        let Read::Text { text, .. } = read(&projects, &engine, project, document)? else {
            return Err(AppError::from(kalamu_core::DictionaryError::CopyChanged));
        };
        let copy = dictionary.pseudonymised_text(project, document, &text, &sha256, &made_with)?;
        super::write_whole(Path::new(&path), copy.as_bytes())
    })
    .await
}

/// Freezes the pseudonymised copy shown for a document as a text snapshot so it can be sent to
/// an analysis preset or indirect-identifier check without mutating the document or exposing the
/// original file path in provenance.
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
        let Some(chosen) = projects.document_texts(project, &[document])?.pop() else {
            return Err(AppError::from(kalamu_core::DictionaryError::CopyChanged));
        };
        match chosen.text {
            TextOf::Result {
                job_id,
                setup_id,
                source_id,
            } => {
                let text = engine.corrected_text(job_id, setup_id, source_id)?;
                let copy =
                    dictionary.pseudonymised_text(project, document, &text, &sha256, &made_with)?;
                let mut roles = std::collections::BTreeMap::new();
                if let Some(piece) = engine
                    .source_pieces(job_id, source_id)?
                    .into_iter()
                    .find(|p| p.setup_id == setup_id)
                {
                    let resolved = kalamu_core::speakers::resolved_speaker_roles(
                        &piece.speaker_names,
                        &piece.speaker_roles,
                    );
                    for (speaker, role) in resolved {
                        let mapped = dictionary
                            .pseudonymise(project, document, &speaker, "")?
                            .title;
                        roles.insert(mapped, role);
                    }
                }
                Ok(engine
                    .snapshot_pseudonymised(job_id, setup_id, source_id, copy, made_with, roles)?)
            }
            TextOf::Own(source) => {
                let text = engine.own_text(&source)?;
                let copy =
                    dictionary.pseudonymised_text(project, document, &text, &sha256, &made_with)?;
                let file_name = format!("{}-pseudonymised.txt", chosen.title);
                engine
                    .text_sources(&[(file_name, copy)])?
                    .into_iter()
                    .next()
                    .ok_or_else(|| AppError::from(kalamu_core::DictionaryError::CopyChanged))
            }
            TextOf::Undecided | TextOf::Nothing => {
                Err(AppError::from(kalamu_core::DictionaryError::CopyChanged))
            }
        }
    })
    .await
}
