//! Cross-interview themes, matrices, whole-project REFI-QDA exports and cross-case syntheses.

use std::path::Path;

use kalamu_core::{ProjectId, ProviderId};
use kalamu_engine::{
    CrossInterviewEstimate, EngineError, NextInterviewBrief, NextInterviewRequest,
    ThemeSynthesisRequest, ThemeSynthesisResult,
};
use kalamu_projects::{ThemeMatrix, theme_matrix_table, theme_quotations_table};
use serde::Deserialize;
use tauri::State;
use ts_rs::TS;

use super::AppState;
use crate::errors::{AppError, CmdResult};

/// The matrix as both shells read it (`kalamu_shell::themes`).
fn matrix(
    projects: &kalamu_projects::Projects,
    dictionary: &kalamu_dictionary::Dictionary,
    project: ProjectId,
) -> Result<ThemeMatrix, AppError> {
    kalamu_shell::themes::matrix(projects, dictionary, project).map_err(not_read)
}

fn not_read(e: kalamu_shell::projects::NotRead) -> AppError {
    use kalamu_shell::projects::NotRead;
    match e {
        NotRead::Project(e) => e.into(),
        NotRead::Engine(e) => e.into(),
        NotRead::Dictionary(e) => e.into(),
    }
}

/// Case × Theme matrix over all documents of a project, reconciled through the dictionary.
#[tauri::command]
pub async fn project_theme_matrix(
    state: State<'_, AppState>,
    project: ProjectId,
) -> CmdResult<ThemeMatrix> {
    let projects = state.projects.clone();
    let dictionary = state.dictionary.clone();
    super::off_thread(move || matrix(&projects, &dictionary, project)).await
}

/// Exports the Case × Theme matrix as an Excel workbook with a CSV beside it.
#[tauri::command]
pub async fn export_theme_matrix_csv(
    state: State<'_, AppState>,
    project: ProjectId,
    path: String,
) -> CmdResult<Vec<String>> {
    let projects = state.projects.clone();
    let dictionary = state.dictionary.clone();
    let ledger = state.exports.clone();
    super::off_thread(move || {
        let matrix = matrix(&projects, &dictionary, project)?;
        let table = theme_matrix_table(&matrix);
        super::write_table(
            Path::new(&path),
            super::Asked::Workbook,
            &table,
            |m| kalamu_core::ProjectError::Export(m).into(),
            &ledger,
        )
    })
    .await
}

/// Exports quotations for one reconciled theme (or all themes) as an Excel workbook and CSV.
#[tauri::command]
pub async fn export_theme_quotations_csv(
    state: State<'_, AppState>,
    project: ProjectId,
    theme: Option<String>,
    path: String,
) -> CmdResult<Vec<String>> {
    let projects = state.projects.clone();
    let dictionary = state.dictionary.clone();
    let ledger = state.exports.clone();
    super::off_thread(move || {
        let matrix = matrix(&projects, &dictionary, project)?;
        let table = theme_quotations_table(&matrix, theme.as_deref());
        super::write_table(
            Path::new(&path),
            super::Asked::Workbook,
            &table,
            |m| kalamu_core::ProjectError::Export(m).into(),
            &ledger,
        )
    })
    .await
}

/// Exports the whole project as REFI-QDA (`.qdpx`): transcripts/texts, reconciled codes,
/// archival & fieldwork variables, document cases, analytic memos and collection/tag sets.
/// Returns the documents the file could not hold, and why.
#[tauri::command]
pub async fn export_project_qda(
    state: State<'_, AppState>,
    project: ProjectId,
    path: String,
) -> CmdResult<kalamu_shell::qda::QdaExported> {
    let projects = state.projects.clone();
    let dictionary = state.dictionary.clone();
    let engine = state.engine.clone();
    super::off_thread(move || {
        let qda = kalamu_shell::qda::project(&projects, &dictionary, &engine, project)
            .map_err(not_read)?;
        super::write_qdpx(Path::new(&path), &qda)
    })
    .await
}

/// A synthesis as it is asked for: of one theme, by its row in the project's matrix, which gives
/// the quotations sent.
#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export)]
pub struct SynthesisAsk {
    pub project: ProjectId,
    pub theme: String,
    pub provider: ProviderId,
    pub model: String,
    pub counter_reading: bool,
}

/// The next interview's brief as it is asked for: what was typed, the guide and the leads one a
/// line, beside what the project's matrix covers.
#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export)]
pub struct BriefAsk {
    pub project: ProjectId,
    pub research_question: String,
    pub guide: String,
    pub leads: String,
    pub provider: ProviderId,
    pub model: String,
}

/// What a synthesis or a brief is built from: the project's matrix, read as the command line
/// reads it, and Settings' interface language, which the request is written in.
struct Built {
    projects: kalamu_projects::Projects,
    dictionary: kalamu_dictionary::Dictionary,
    interface: String,
}

impl Built {
    fn of(state: &AppState) -> Self {
        Self {
            projects: state.projects.clone(),
            dictionary: state.dictionary.clone(),
            interface: crate::lock(&state.settings).language.clone(),
        }
    }

    /// What synthesising a theme across interviews sends, built as the command line builds it
    /// (`kalamu_shell::themes`). A theme no longer in the matrix has nothing to send.
    fn synthesis(&self, ask: SynthesisAsk) -> Result<ThemeSynthesisRequest, AppError> {
        use kalamu_shell::themes as shared;
        let matrix = matrix(&self.projects, &self.dictionary, ask.project)?;
        let row = shared::row(&matrix, &ask.theme).ok_or(EngineError::NothingRead)?;
        Ok(shared::synthesis_request(
            ask.project,
            row,
            shared::language(None, &self.interface),
            ask.provider,
            ask.model,
            ask.counter_reading,
        ))
    }

    /// What the next interview's brief sends, built as the command line builds it
    /// (`kalamu_shell::themes`).
    fn brief(&self, ask: BriefAsk) -> Result<NextInterviewRequest, AppError> {
        use kalamu_shell::themes as shared;
        let matrix = matrix(&self.projects, &self.dictionary, ask.project)?;
        Ok(shared::brief_request(
            ask.project,
            &matrix,
            shared::BriefAsked {
                research_question: Some(ask.research_question),
                guide: Some(ask.guide),
                leads: vec![ask.leads],
                language: shared::language(None, &self.interface),
                provider: ask.provider,
                model: ask.model,
            },
        ))
    }
}

/// Estimates cost and size of synthesising a theme across interviews.
#[tauri::command]
pub async fn estimate_theme_synthesis(
    state: State<'_, AppState>,
    ask: SynthesisAsk,
) -> CmdResult<CrossInterviewEstimate> {
    let built = Built::of(&state);
    let engine = state.engine.clone();
    super::off_thread(move || Ok(engine.estimate_theme_synthesis(&built.synthesis(ask)?)?)).await
}

/// Synthesises a reconciled theme across interviews through the engine, checking quotations word
/// for word against the theme's passages. `id` is what [`cancel_cross_interview`] stops it by.
#[tauri::command]
pub async fn synthesise_theme(
    state: State<'_, AppState>,
    id: String,
    ask: SynthesisAsk,
) -> CmdResult<ThemeSynthesisResult> {
    state
        .engine
        .check_kept_project_provider(ask.project, &ask.provider)?;
    let built = Built::of(&state);
    let request = super::off_thread(move || built.synthesis(ask)).await?;
    Ok(state
        .engine
        .synthesise_theme_stoppable(&id, request)
        .await?)
}

/// Estimates cost and size of building the next-interview preparation brief.
#[tauri::command]
pub async fn estimate_next_interview(
    state: State<'_, AppState>,
    ask: BriefAsk,
) -> CmdResult<CrossInterviewEstimate> {
    let built = Built::of(&state);
    let engine = state.engine.clone();
    super::off_thread(move || Ok(engine.estimate_next_interview(&built.brief(ask)?)?)).await
}

/// Prepares a fieldwork brief for the next interview based on corpus coverage and leads. `id` is
/// what [`cancel_cross_interview`] stops it by.
#[tauri::command]
pub async fn next_interview_brief(
    state: State<'_, AppState>,
    id: String,
    ask: BriefAsk,
) -> CmdResult<NextInterviewBrief> {
    state
        .engine
        .check_kept_project_provider(ask.project, &ask.provider)?;
    let built = Built::of(&state);
    let request = super::off_thread(move || built.brief(ask)).await?;
    Ok(state
        .engine
        .next_interview_brief_stoppable(&id, request)
        .await?)
}

/// Stops waiting for a synthesis or a brief; an answer that still comes is kept, so asking again
/// costs nothing.
#[tauri::command]
pub fn cancel_cross_interview(state: State<'_, AppState>, id: String) {
    state.engine.cancel_cross_interview(&id);
}
