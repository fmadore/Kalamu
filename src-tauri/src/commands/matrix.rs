//! *Comparison table* (#675): a project's documents side by side, one row each, with what its
//! analyses answered of them. Read by `crates/shell/src/matrix.rs` as `kalamu-cli projects
//! matrix` reads it, a page at a time for the screen and whole for its two files. What is stored
//! is read; no model is called, and nothing is kept.

use kalamu_core::ProjectError;
use kalamu_projects::{AnswerMatrix, MatrixAsk, MatrixPage};
use kalamu_shell::decided::words;
use tauri::AppHandle;

use super::projects::{not_read, write_table};
use super::{AppState, Asked};
use crate::errors::CmdResult;

/// The table asked for, whole; `language` is the interface's, the words decisions are read in.
fn read(state: &AppState, ask: &MatrixAsk, language: &str) -> CmdResult<AnswerMatrix> {
    let pipelines = crate::lock(&state.pipelines).list();
    let words = words(language);
    kalamu_shell::matrix::read(&state.engine, &state.projects, &pipelines, &words, ask)
        .map_err(not_read)
}

/// The rows from `from`, at most `most` of them, with what each analysis read, what it lacks
/// and its columns.
#[tauri::command]
pub async fn answer_matrix(
    app: AppHandle,
    ask: MatrixAsk,
    from: u32,
    most: u32,
    language: String,
) -> CmdResult<MatrixPage> {
    super::with_state(app, move |state| {
        Ok(read(state, &ask, &language)?.page(from, most))
    })
    .await
}

/// Writes the table as it is filtered where the researcher chose: as `.xlsx` with `.csv` beside
/// it; or, through the columns of a saved export profile, as `.json` with both beside it.
/// Returns the files written under another name than the chosen one's ([`super::write_table`]).
#[tauri::command]
pub async fn export_answer_matrix(
    app: AppHandle,
    ask: MatrixAsk,
    profile: Option<String>,
    path: String,
    language: String,
) -> CmdResult<Vec<String>> {
    super::with_state(app, move |state| {
        let path = std::path::Path::new(&path);
        let profile = match profile {
            Some(id) => Some(crate::lock(&state.profiles).get(&id)?),
            None => None,
        };
        let matrix = read(state, &ask, &language)?;
        let Some(profile) = profile else {
            let table = matrix.comparison();
            return write_table(path, Asked::Workbook, &table, &state.exports);
        };
        let (json, table) = kalamu_shell::projects::profiled(
            &state.projects,
            &state.dictionary,
            matrix.project.id,
            &matrix,
            &profile,
        )
        .map_err(not_read)?;
        write_table(path, Asked::Json(json), &table, &state.exports)
    })
    .await
}

/// Writes the answers of the rows shown that quote the text, a row for each passage, as `.xlsx`
/// with `.csv` beside it. Refused when no column shown quotes anything.
#[tauri::command]
pub async fn export_matrix_evidence(
    app: AppHandle,
    ask: MatrixAsk,
    path: String,
    language: String,
) -> CmdResult<Vec<String>> {
    super::with_state(app, move |state| {
        let matrix = read(state, &ask, &language)?;
        if !matrix.cites() {
            return Err(ProjectError::Export("no column shown quotes its text".into()).into());
        }
        let table = matrix.evidence();
        write_table(
            std::path::Path::new(&path),
            Asked::Workbook,
            &table,
            &state.exports,
        )
    })
    .await
}
