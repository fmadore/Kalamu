//! References from a bibliography file (#217): a file exported from Zotero read on this
//! computer, matched to a project's documents and shown before anything is written; the
//! descriptions then filled, and taken back if asked. Reading and matching are
//! `kalamu-references`', the rule for what a fill writes `kalamu-projects`', put together in
//! `crates/shell/src/references.rs` for both shells. Nothing is sent anywhere, and the file's paths are
//! not kept.

use kalamu_core::{DocumentId, ProjectId};
use kalamu_projects::{Fill, Filled};
use tauri::State;

use super::AppState;
use crate::errors::{AppError, CmdResult, id};
use kalamu_shell::references::{self as shared, NotFilled, ReferencesRead};

fn not_filled(e: NotFilled) -> AppError {
    match e {
        NotFilled::File(e) => AppError::new(id::FILE, e),
        NotFilled::Reference(e) => e.into(),
        NotFilled::Project(e) => e.into(),
    }
}

/// Reads the bibliography file at `path` (CSL JSON, BibTeX or RIS, told from its bytes) and matches
/// it to the project's documents. Nothing is written.
#[tauri::command]
pub async fn read_references(
    state: State<'_, AppState>,
    project: ProjectId,
    path: String,
) -> CmdResult<ReferencesRead> {
    let projects = state.projects.clone();
    super::off_thread(move || {
        shared::read(&projects, project, std::path::Path::new(&path)).map_err(not_filled)
    })
    .await
}

/// Fills the descriptions of the matches the researcher ticked, keeping every part a document
/// already has; returns what was written, for `unfill_references`.
#[tauri::command]
pub async fn fill_references(
    state: State<'_, AppState>,
    project: ProjectId,
    fills: Vec<Fill>,
) -> CmdResult<Vec<Filled>> {
    let projects = state.projects.clone();
    let (filled, sources) =
        super::off_thread(move || Ok(shared::fill(&projects, project, &fills)?)).await?;
    super::projects::refresh_provenance(&state, sources);
    Ok(filled)
}

/// Takes back what `fill_references` wrote, where it is still as written; returns how many
/// documents changed.
#[tauri::command]
pub async fn unfill_references(
    state: State<'_, AppState>,
    project: ProjectId,
    filled: Vec<Filled>,
) -> CmdResult<u32> {
    let projects = state.projects.clone();
    let (changed, sources) =
        super::off_thread(move || Ok(shared::unfill(&projects, project, &filled)?)).await?;
    super::projects::refresh_provenance(&state, sources);
    Ok(changed)
}

/// Forgets a document's reference, its description left as it is; whether it had one.
#[tauri::command]
pub async fn forget_reference(
    state: State<'_, AppState>,
    project: ProjectId,
    document: DocumentId,
) -> CmdResult<bool> {
    let projects = state.projects.clone();
    let (had, sources) =
        super::off_thread(move || Ok(shared::forget(&projects, project, document)?)).await?;
    super::projects::refresh_provenance(&state, sources);
    Ok(had)
}
