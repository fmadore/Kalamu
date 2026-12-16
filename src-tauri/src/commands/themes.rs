//! Cross-interview themes, matrices, whole-project REFI-QDA exports and cross-case syntheses.

use std::path::Path;

use kalamu_core::{ProjectId, ProviderId};
use kalamu_engine::{
    CrossInterviewEstimate, EngineError, NextInterviewBrief, NextInterviewRequest,
    ThemeSynthesisRequest, ThemeSynthesisResult,
};
use kalamu_projects::{ThemeMatrix, theme_matrix_table, theme_quotations_table};
use tauri::State;

use super::AppState;
use crate::errors::{AppError, CmdResult, id};

/// The matrix as both shells read it (`headless::themes`).
fn matrix(
    projects: &kalamu_projects::Projects,
    dictionary: &kalamu_dictionary::Dictionary,
    project: ProjectId,
) -> Result<ThemeMatrix, AppError> {
    use crate::headless::projects::NotRead;
    crate::headless::themes::matrix(projects, dictionary, project).map_err(|e| match e {
        NotRead::Project(e) => e.into(),
        NotRead::Engine(e) => e.into(),
        NotRead::Dictionary(e) => e.into(),
    })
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
#[tauri::command]
pub async fn export_project_qda(
    state: State<'_, AppState>,
    project: ProjectId,
    path: String,
) -> CmdResult<()> {
    let projects = state.projects.clone();
    let dictionary = state.dictionary.clone();
    let engine = state.engine.clone();
    super::off_thread(move || {
        let labels =
            dictionary.labels_by_namespace(project, &["themes", "local_terms_and_idioms"])?;
        let input = projects.qda_input(project, labels)?;
        let origin = format!("Kalamu {}", env!("CARGO_PKG_VERSION"));
        let qda = engine.project_qda(input, &origin)?;
        let bytes = kalamu_export::qdpx(&qda).map_err(|e| AppError::new(id::FILE, e))?;
        let target = Path::new(&path);
        crate::storage::room_at(target, kalamu_core::disk::room_to_write(bytes.len() as u64))?;
        super::write_whole(target, &bytes)
    })
    .await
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

    /// What synthesising `theme` across interviews sends, built as the command line builds it
    /// (`headless::themes`). A theme no longer in the matrix has nothing to send.
    fn synthesis(
        &self,
        project: ProjectId,
        theme: &str,
        provider: ProviderId,
        model: String,
        counter_reading: bool,
    ) -> Result<ThemeSynthesisRequest, AppError> {
        use crate::headless::themes as shared;
        let matrix = matrix(&self.projects, &self.dictionary, project)?;
        let row = shared::row(&matrix, theme).ok_or(EngineError::NothingRead)?;
        Ok(shared::synthesis_request(
            project,
            row,
            shared::language(None, &self.interface),
            provider,
            model,
            counter_reading,
        ))
    }

    /// What the next interview's brief sends, built from what was typed (the guide and the
    /// leads one a line) as the command line builds it (`headless::themes`).
    fn brief(
        &self,
        project: ProjectId,
        typed: [String; 3],
        provider: ProviderId,
        model: String,
    ) -> Result<NextInterviewRequest, AppError> {
        use crate::headless::themes as shared;
        let [research_question, guide, leads] = typed;
        let matrix = matrix(&self.projects, &self.dictionary, project)?;
        Ok(shared::brief_request(
            project,
            &matrix,
            shared::BriefAsked {
                research_question: Some(research_question),
                guide: Some(guide),
                leads: vec![leads],
                language: shared::language(None, &self.interface),
                provider,
                model,
            },
        ))
    }
}

/// Estimates cost and size of synthesising a theme across interviews.
#[tauri::command]
pub async fn estimate_theme_synthesis(
    state: State<'_, AppState>,
    project: ProjectId,
    theme: String,
    provider: ProviderId,
    model: String,
    counter_reading: bool,
) -> CmdResult<CrossInterviewEstimate> {
    let built = Built::of(&state);
    let engine = state.engine.clone();
    super::off_thread(move || {
        let request = built.synthesis(project, &theme, provider, model, counter_reading)?;
        Ok(engine.estimate_theme_synthesis(&request)?)
    })
    .await
}

/// Synthesises a reconciled theme across interviews through the engine, checking quotations word
/// for word against the theme's passages.
#[tauri::command]
pub async fn synthesise_theme(
    state: State<'_, AppState>,
    project: ProjectId,
    theme: String,
    provider: ProviderId,
    model: String,
    counter_reading: bool,
) -> CmdResult<ThemeSynthesisResult> {
    state
        .engine
        .check_kept_project_provider(project, &provider)?;
    super::consented(&state, &provider)?;
    let built = Built::of(&state);
    let request = super::off_thread(move || {
        built.synthesis(project, &theme, provider, model, counter_reading)
    })
    .await?;
    Ok(state.engine.synthesise_theme(request).await?)
}

/// Estimates cost and size of building the next-interview preparation brief.
#[tauri::command]
pub async fn estimate_next_interview(
    state: State<'_, AppState>,
    project: ProjectId,
    research_question: String,
    guide: String,
    leads: String,
    provider: ProviderId,
    model: String,
) -> CmdResult<CrossInterviewEstimate> {
    let built = Built::of(&state);
    let typed = [research_question, guide, leads];
    let engine = state.engine.clone();
    super::off_thread(move || {
        let request = built.brief(project, typed, provider, model)?;
        Ok(engine.estimate_next_interview(&request)?)
    })
    .await
}

/// Prepares a fieldwork brief for the next interview based on corpus coverage and leads.
#[tauri::command]
pub async fn next_interview_brief(
    state: State<'_, AppState>,
    project: ProjectId,
    research_question: String,
    guide: String,
    leads: String,
    provider: ProviderId,
    model: String,
) -> CmdResult<NextInterviewBrief> {
    state
        .engine
        .check_kept_project_provider(project, &provider)?;
    super::consented(&state, &provider)?;
    let built = Built::of(&state);
    let typed = [research_question, guide, leads];
    let request = super::off_thread(move || built.brief(project, typed, provider, model)).await?;
    Ok(state.engine.next_interview_brief(request).await?)
}
