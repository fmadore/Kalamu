//! A project's ties to jobs (a job's files attached as documents, a preferred result, a job
//! linked or detached), its review list (the queue, a sample of it, results set aside, the
//! list exported) and the table of the models that read it. Organising only: none of these calls a model or changes a result; a change
//! to what a result's provenance names writes it again (`projects::refresh_provenance`), and a
//! running job tied to a project kept on this computer is paused if it sends its files elsewhere.

use kalamu_core::{
    CollectionId, DocumentId, JobId, ProjectId, ReviewQueue, SampleSpec, SetupId, SourceId, Task,
};
use kalamu_engine::ModelScores;
use kalamu_projects::{
    AttachChoice, QueueItemKey, QueueSelection, ResultChoice, ResultKey, SourceMatch,
};
use kalamu_shell::projects::sources_of_job;
use serde::Serialize;
use tauri::{AppHandle, State};
use ts_rs::TS;

use super::AppState;
use super::projects::{not_read, refresh_job, refresh_provenance, write_table};
use crate::errors::CmdResult;

#[tauri::command]
pub async fn set_preferred(
    app: AppHandle,
    project: ProjectId,
    document: DocumentId,
    task: Task,
    job: Option<JobId>,
    setup: Option<SetupId>,
) -> CmdResult<()> {
    super::with_state(app, move |state| {
        let choice = job.zip(setup);
        Ok(state
            .projects
            .set_preferred(project, document, task, choice)?)
    })
    .await
}

#[tauri::command]
pub async fn attach_plan(
    app: AppHandle,
    project: ProjectId,
    job: JobId,
) -> CmdResult<Vec<SourceMatch>> {
    super::with_state(app, move |state| {
        Ok(state.projects.attach_plan(project, job)?)
    })
    .await
}

#[tauri::command]
pub async fn attach_job(
    app: AppHandle,
    project: ProjectId,
    job: JobId,
    choices: Vec<AttachChoice>,
    collection: Option<CollectionId>,
) -> CmdResult<Vec<DocumentId>> {
    super::with_state(app, move |state| {
        let documents = state.projects.attach(project, job, &choices, collection)?;
        state.engine.pause_kept_jobs();
        refresh_job(state, job);
        Ok(documents)
    })
    .await
}

/// Ties a job just created from the project to its documents.
#[tauri::command]
pub async fn link_job(
    app: AppHandle,
    project: ProjectId,
    job: JobId,
    collection: Option<CollectionId>,
) -> CmdResult<Vec<DocumentId>> {
    super::with_state(app, move |state| {
        let documents = state.projects.link_job(project, job, collection)?;
        state.engine.pause_kept_jobs();
        // A job already run, added from its menu; one just created has written nothing yet.
        refresh_job(state, job);
        Ok(documents)
    })
    .await
}

/// Ties several jobs to their documents as [`link_job`] ties one, all or none: the jobs chosen
/// on the Jobs page, added to a project.
#[tauri::command]
pub async fn link_jobs(
    state: State<'_, AppState>,
    project: ProjectId,
    jobs: Vec<JobId>,
    collection: Option<CollectionId>,
) -> CmdResult<Vec<DocumentId>> {
    let projects = state.projects.clone();
    let engine = state.engine.clone();
    let (documents, sources) = super::off_thread(move || {
        let documents = projects.link_jobs(project, &jobs, collection)?;
        engine.pause_kept_jobs();
        let sources: Vec<(JobId, SourceId)> = jobs
            .iter()
            .flat_map(|job| sources_of_job(&engine, *job))
            .collect();
        Ok((documents, sources))
    })
    .await?;
    refresh_provenance(&state, sources);
    Ok(documents)
}

#[tauri::command]
pub async fn detach_job(
    app: AppHandle,
    project: ProjectId,
    document: DocumentId,
    job: JobId,
    source: SourceId,
) -> CmdResult<()> {
    super::with_state(app, move |state| {
        state.projects.detach(project, document, job, source)?;
        refresh_provenance(state, vec![(job, source)]);
        Ok(())
    })
    .await
}

/// The review queue of a project, a collection or a selection, with the results it reads.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct QueueView {
    pub queue: ReviewQueue,
    /// Results that stand for documents without a preferred one, which the researcher can set
    /// aside.
    pub choices: Vec<ResultChoice>,
    /// Documents and tasks read through a preferred result.
    pub preferred: u32,
}

/// The pages and answers that need the researcher, read from what is stored: no model is
/// called. The project chooses the results, the engine says what each needs.
#[tauri::command]
pub async fn review_queue(
    state: State<'_, AppState>,
    project: ProjectId,
    selection: QueueSelection,
) -> CmdResult<QueueView> {
    queue_view(&state, project, &selection).await
}

async fn queue_view(
    state: &AppState,
    project: ProjectId,
    selection: &QueueSelection,
) -> CmdResult<QueueView> {
    let projects = state.projects.clone();
    let engine = state.engine.clone();
    let selection = selection.clone();
    super::off_thread(move || {
        let (plan, queue) =
            kalamu_shell::projects::review_queue(&projects, &engine, project, &selection)
                .map_err(not_read)?;
        Ok(QueueView {
            queue,
            choices: plan.choices,
            preferred: plan.preferred,
        })
    })
    .await
}

/// Draws a new random sample of `size` pages nothing flags in the queue over `selection` (with
/// `seed`, or a new one), kept with the project; without a size, removes the sample.
#[tauri::command]
pub async fn set_review_sample(
    app: AppHandle,
    project: ProjectId,
    selection: QueueSelection,
    size: Option<u32>,
    seed: Option<u32>,
) -> CmdResult<Option<SampleSpec>> {
    super::with_state(app, move |state| {
        Ok(match size {
            Some(size) => Some(
                state
                    .projects
                    .draw_sample(project, &selection, size, seed)?,
            ),
            None => {
                state.projects.clear_sample(project, &selection)?;
                None
            }
        })
    })
    .await
}

/// Sets a result aside from the queue over `selection`, kept with the project for that scope;
/// with `aside` false, brings it back. The sample is drawn from what the queue reads.
#[tauri::command]
pub async fn set_result_aside(
    app: AppHandle,
    project: ProjectId,
    selection: QueueSelection,
    result: ResultKey,
    aside: bool,
) -> CmdResult<()> {
    super::with_state(app, move |state| {
        Ok(state
            .projects
            .set_result_aside(project, &selection, result, aside)?)
    })
    .await
}

/// Keeps an item of the queue aside with a note, for the answer it holds; without a note,
/// puts it back among the others.
#[tauri::command]
pub async fn keep_aside(
    app: AppHandle,
    project: ProjectId,
    item: QueueItemKey,
    revision: Option<String>,
    note: Option<String>,
) -> CmdResult<()> {
    super::with_state(app, move |state| {
        Ok(state
            .projects
            .keep_aside(project, &item, revision, note.as_deref())?)
    })
    .await
}

/// Writes the review manifest of the queue over `selection` where the researcher chose, as
/// `.json`, with `.xlsx` and `.csv` beside it: every item, the sample included, with its
/// identities, reasons and the researcher's decisions; the JSON also names the results set
/// aside. Read from what is stored: no model is called. Returns the files written under another
/// name than the JSON's ([`super::write_table`]).
#[tauri::command]
pub async fn export_review_manifest(
    state: State<'_, AppState>,
    project: ProjectId,
    selection: QueueSelection,
    path: String,
) -> CmdResult<Vec<String>> {
    let projects = state.projects.clone();
    let engine = state.engine.clone();
    let ledger = state.exports.clone();
    super::off_thread(move || {
        let manifest =
            kalamu_shell::projects::review_manifest(&projects, &engine, project, &selection)
                .map_err(not_read)?;
        write_manifest(
            std::path::Path::new(&path),
            manifest.json()?,
            &manifest.table(),
            &ledger,
        )
    })
    .await
}

/// Which model, prompt and options read the project's documents with the fewest errors, from the
/// pages the researcher reviewed, for every document or those of a collection, with a tag, or
/// both: no model is called.
#[tauri::command]
pub async fn project_models(
    state: State<'_, AppState>,
    project: ProjectId,
    collection: Option<CollectionId>,
    tag: Option<String>,
) -> CmdResult<ModelScores> {
    model_scores(&state, project, collection, tag).await
}

/// Writes that table as a workbook at `path` and as CSV beside it.
#[tauri::command]
pub async fn export_project_models(
    state: State<'_, AppState>,
    project: ProjectId,
    collection: Option<CollectionId>,
    tag: Option<String>,
    path: String,
) -> CmdResult<Vec<String>> {
    let table = model_scores(&state, project, collection, tag)
        .await?
        .table();
    let ledger = state.exports.clone();
    super::off_thread(move || {
        let path = std::path::Path::new(&path);
        write_table(path, super::Asked::Workbook, &table, &ledger)
    })
    .await
}

async fn model_scores(
    state: &AppState,
    project: ProjectId,
    collection: Option<CollectionId>,
    tag: Option<String>,
) -> CmdResult<ModelScores> {
    let projects = state.projects.clone();
    let engine = state.engine.clone();
    super::off_thread(move || {
        let tag = tag.as_deref();
        kalamu_shell::projects::model_scores(&projects, &engine, project, collection, tag)
            .map_err(not_read)
    })
    .await
}

fn write_manifest(
    path: &std::path::Path,
    json: String,
    table: &kalamu_core::Table,
    ledger: &crate::exports::ExportLedger,
) -> CmdResult<Vec<String>> {
    write_table(path, super::Asked::Json(json), table, ledger)
}

#[cfg(test)]
mod tests {
    use super::super::table_export_tests::{
        keeps_the_researchers_files, replaces_its_own_files, table,
    };
    use super::*;
    use crate::exports::ExportLedger;
    use std::path::Path;

    fn manifest(path: &Path, ledger: &ExportLedger) -> CmdResult<Vec<String>> {
        write_manifest(path, "{\"items\":[]}".into(), &table(), ledger)
    }

    #[test]
    fn the_review_list_keeps_a_workbook_and_a_csv_it_did_not_write() {
        keeps_the_researchers_files("review list.json", &["xlsx", "csv"], &manifest);
        replaces_its_own_files("review list.json", &["xlsx", "csv"], &manifest);
    }
}
