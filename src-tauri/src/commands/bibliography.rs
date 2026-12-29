//! The works a publication cites (#664): for New job, the pages of a document to read, typed or
//! looked for as those of its bibliography; for the review, a document's references, changed one
//! at a time; and those of a whole job written as one file for a reference manager, with the
//! table that says where each was read. `kalamu-cli run --pages`, `--bibliography-pages` and
//! `kalamu-cli references` do the same through the engine and `crates/shell/src/bibliographies.rs`.

use kalamu_core::bibliography::{
    DocumentReferences, PrintedAt, ReferenceAt, ReferenceCounts, ReferenceEdit, ReferenceEditError,
    ReferenceLosses,
};
use kalamu_core::{ExportFormat, JobId, PageRange, ProjectError, SetupId, SourceFile, SourceId};
use kalamu_core::{page_ranges, records};
use kalamu_engine::EngineError;
use kalamu_shell::bibliographies;
use serde::Serialize;
use tauri::AppHandle;
use ts_rs::TS;

use super::renamed;
use crate::errors::CmdResult;

/// The pages typed for a document (`24-31, 60`), none for all of them; refused when they are
/// not pages it has.
#[tauri::command]
pub fn typed_pages(source: SourceFile, typed: String) -> CmdResult<Vec<PageRange>> {
    page_ranges::read(&typed, source.page_count).map_err(|pages| {
        let file = source.file_name;
        EngineError::ChosenPages { file, pages }.into()
    })
}

/// The pages a document prints its bibliography on, looked for in the text it has.
#[tauri::command]
pub async fn bibliography_pages(app: AppHandle, source: SourceFile) -> CmdResult<PrintedAt> {
    super::with_state(app, move |state| {
        Ok(state.engine.bibliography_pages(&source)?)
    })
    .await
}

/// The references a job read in one of its documents, as the researcher left them.
#[tauri::command]
pub async fn document_references(
    app: AppHandle,
    job_id: JobId,
    setup_id: SetupId,
    source_id: SourceId,
) -> CmdResult<DocumentReferences> {
    super::with_state(app, move |state| {
        Ok(state.engine.references(job_id, setup_id, source_id)?)
    })
    .await
}

/// Changes one of them, beside what the model read; the document's files are written again a
/// few seconds later, as after any correction.
#[tauri::command]
pub async fn edit_reference(
    app: AppHandle,
    job_id: JobId,
    setup_id: SetupId,
    source_id: SourceId,
    at: ReferenceAt,
    change: ReferenceEdit,
) -> CmdResult<()> {
    super::with_state(app, move |state| {
        let engine = &state.engine;
        Ok(engine.edit_reference(job_id, setup_id, source_id, at, &change)?)
    })
    .await
}

/// How many references a job read under a set-up, and what became of them: said before they are
/// written, and leading to those still to check.
#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct JobReferences {
    /// Those of every document together.
    pub total: ReferenceCounts,
    /// Each document's, in the job's order.
    pub documents: Vec<DocumentCounts>,
}

/// How many references a document of a job has.
#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct DocumentCounts {
    pub source_id: SourceId,
    pub counts: ReferenceCounts,
}

/// The references of a job's documents, counted.
#[tauri::command]
pub async fn reference_counts(
    app: AppHandle,
    job_id: JobId,
    setup_id: SetupId,
) -> CmdResult<JobReferences> {
    super::with_state(app, move |state| {
        let job = state.engine.job(job_id)?;
        let counted = bibliographies::counted(&state.engine, &job, setup_id)?;
        let each = counted.iter().map(|(_, counts)| *counts);
        Ok(JobReferences {
            total: each.fold(ReferenceCounts::default(), ReferenceCounts::and),
            documents: counted
                .into_iter()
                .map(|(source_id, counts)| DocumentCounts { source_id, counts })
                .collect(),
        })
    })
    .await
}

/// What writing a job's references came to.
#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct ReferencesWritten {
    pub counts: ReferenceCounts,
    /// What the file could not hold of them, which the table beside it does.
    pub lost: ReferenceLosses,
    /// The files written under another name than the chosen one's.
    pub renamed: Vec<String>,
}

/// Writes the references of every document of a job where the researcher chose, in `format`
/// (BibTeX, RIS, CSL JSON, or the workbook alone), the table beside it.
#[tauri::command]
pub async fn export_references(
    app: AppHandle,
    job_id: JobId,
    setup_id: SetupId,
    format: ExportFormat,
    path: String,
) -> CmdResult<ReferencesWritten> {
    super::with_state(app, move |state| {
        let job = state.engine.job(job_id)?;
        let documents = bibliographies::read(&state.engine, &job, setup_id, None)?;
        let schema = job
            .setups
            .iter()
            .find(|setup| setup.id == setup_id)
            .and_then(|setup| setup.prompt.schema.as_ref())
            .filter(|schema| records::is_records(schema))
            .ok_or(EngineError::Reference(ReferenceEditError::NotABibliography))?;
        let path = std::path::Path::new(&path);
        let mut said = None;
        let written = bibliographies::write(path, format, &documents, schema, &state.exports);
        let files = written.map(|written| {
            said = Some((written.counts, written.lost));
            written.files
        });
        let renamed = renamed(files, |m| ProjectError::Export(m).into())?;
        let (counts, lost) = said.unwrap_or_default();
        Ok(ReferencesWritten {
            counts,
            lost,
            renamed,
        })
    })
    .await
}
