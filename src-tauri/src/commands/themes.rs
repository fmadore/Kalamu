//! Cross-interview themes, matrices, whole-project REFI-QDA exports and cross-case syntheses.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use kalamu_core::ProjectId;
use kalamu_engine::{
    CrossInterviewEstimate, NextInterviewBrief, NextInterviewRequest, ProjectQdaDoc,
    ProjectQdaInput, ThemeSynthesisRequest, ThemeSynthesisResult,
};
use kalamu_projects::{ThemeMatrix, theme_matrix_table, theme_quotations_table};
use tauri::State;

use super::AppState;
use crate::errors::{AppError, CmdResult, id};

/// Case × Theme matrix over all documents of a project, reconciled through the dictionary.
#[tauri::command]
pub async fn project_theme_matrix(
    state: State<'_, AppState>,
    project: ProjectId,
) -> CmdResult<ThemeMatrix> {
    let projects = state.projects.clone();
    let dictionary = state.dictionary.clone();
    super::off_thread(move || {
        let labels = dictionary.label_map(project, "themes")?;
        Ok(projects.theme_matrix(project, &labels)?)
    })
    .await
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
        let labels = dictionary.label_map(project, "themes")?;
        let matrix = projects.theme_matrix(project, &labels)?;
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
        let labels = dictionary.label_map(project, "themes")?;
        let matrix = projects.theme_matrix(project, &labels)?;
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
        let view = projects.view(project)?;
        let theme_labels = dictionary.label_map(project, "themes")?;
        let emic_labels = dictionary.label_map(project, "local_terms_and_idioms")?;
        let mut labels = BTreeMap::new();
        for (raw, canonical) in theme_labels {
            labels.insert(("themes".into(), raw), canonical);
        }
        for (raw, canonical) in emic_labels {
            labels.insert(("local_terms_and_idioms".into(), raw), canonical);
        }
        let matrix = projects.theme_matrix(project, &BTreeMap::new())?;
        let col_names: HashMap<_, _> = view
            .collections
            .iter()
            .map(|c| (c.collection.id, c.collection.name.clone()))
            .collect();
        let doc_texts = projects.document_texts(
            project,
            &view
                .documents
                .iter()
                .map(|d| d.document.id)
                .collect::<Vec<_>>(),
        )?;
        let texts_by_doc: HashMap<_, _> = doc_texts.into_iter().map(|t| (t.document, t)).collect();
        let matrix_docs: HashMap<_, _> = matrix.documents.into_iter().map(|d| (d.id, d)).collect();

        let mut docs = Vec::with_capacity(view.documents.len());
        for row in &view.documents {
            let doc = &row.document;
            let md = matrix_docs.get(&doc.id);
            let analysis = md.and_then(|m| match (m.job_id, m.setup_id) {
                (Some(j), Some(s)) => {
                    let detail = projects.document(project, doc.id).ok()?;
                    let res = detail
                        .results
                        .into_iter()
                        .find(|r| r.job_id == j && r.setup_id == s)?;
                    Some((j, s, res.source_id))
                }
                _ => None,
            });
            let fallback_text_source = texts_by_doc.get(&doc.id).and_then(|t| match &t.text {
                kalamu_projects::TextOf::Result {
                    job_id,
                    setup_id,
                    source_id,
                } => Some((*job_id, *setup_id, *source_id)),
                _ => None,
            });
            let collections = row
                .collections
                .iter()
                .filter_map(|id| col_names.get(id).cloned())
                .collect();
            docs.push(ProjectQdaDoc {
                title: doc.title.clone(),
                metadata: doc.source_description.clone(),
                collections,
                tags: doc.tags.clone(),
                analysis,
                fallback_text_source,
            });
        }
        let memos = projects.memos(project, None)?;
        let origin = format!("Kalamu {}", env!("CARGO_PKG_VERSION"));
        let qda = engine.project_qda(
            ProjectQdaInput {
                name: view.project.name,
                documents: docs,
                memos,
                labels,
            },
            &origin,
        )?;
        let bytes = kalamu_export::qdpx(&qda).map_err(|e| AppError::new(id::FILE, e))?;
        let target = Path::new(&path);
        crate::storage::room_at(target, kalamu_core::disk::room_to_write(bytes.len() as u64))?;
        super::write_whole(target, &bytes)
    })
    .await
}

/// Estimates cost and size of synthesising a theme across interviews.
#[tauri::command]
pub fn estimate_theme_synthesis(
    state: State<'_, AppState>,
    request: ThemeSynthesisRequest,
) -> CmdResult<CrossInterviewEstimate> {
    Ok(state.engine.estimate_theme_synthesis(&request)?)
}

/// Synthesises a reconciled theme across interviews through the engine, checking quotations word
/// for word against the supplied passages.
#[tauri::command]
pub async fn synthesise_theme(
    state: State<'_, AppState>,
    request: ThemeSynthesisRequest,
) -> CmdResult<ThemeSynthesisResult> {
    state
        .engine
        .check_kept_project_provider(request.project_id, &request.provider)?;
    super::consented(&state, &request.provider)?;
    Ok(state.engine.synthesise_theme(request).await?)
}

/// Estimates cost and size of building the next-interview preparation brief.
#[tauri::command]
pub fn estimate_next_interview(
    state: State<'_, AppState>,
    request: NextInterviewRequest,
) -> CmdResult<CrossInterviewEstimate> {
    Ok(state.engine.estimate_next_interview(&request)?)
}

/// Prepares a fieldwork brief for the next interview based on corpus coverage and leads.
#[tauri::command]
pub async fn next_interview_brief(
    state: State<'_, AppState>,
    request: NextInterviewRequest,
) -> CmdResult<NextInterviewBrief> {
    state
        .engine
        .check_kept_project_provider(request.project_id, &request.provider)?;
    super::consented(&state, &request.provider)?;
    Ok(state.engine.next_interview_brief(request).await?)
}
