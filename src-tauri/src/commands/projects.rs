//! Project workspaces: projects, collections, documents and their ties to jobs. Organising only:
//! none of these calls a model, moves a file or changes a result. A change to what a result's
//! provenance names of its documents (their titles, descriptions, projects, ties) writes that
//! `provenance.json`, and the `.json` result holding it, again.

use kalamu_core::{
    Collection, CollectionId, DocumentId, JobId, KeptProject, Project, ProjectId, ReviewQueue,
    SampleSpec, SetupId, SourceDescription, SourceFile, SourceId, Task,
};
use kalamu_projects::{
    AttachChoice, DocumentDetail, ProjectSummary, ProjectView, QueueItemKey, QueueSelection,
    ResultChoice, ResultKey, SourceMatch,
};
use serde::Serialize;
use tauri::{AppHandle, State};
use ts_rs::TS;

use super::AppState;
use crate::errors::CmdResult;

/// Writes again, away from the command, the provenance of these job sources' results, so that
/// it names their documents as they now stand
/// ([`crate::headless::projects::rewrite_provenance`], which the command line runs too).
pub(super) fn refresh_provenance(state: &AppState, sources: Vec<(JobId, SourceId)>) {
    if sources.is_empty() {
        return;
    }
    let engine = state.engine.clone();
    tauri::async_runtime::spawn_blocking(move || {
        crate::headless::projects::rewrite_provenance(&engine, &sources);
    });
}

/// [`refresh_provenance`] for every source of a job.
fn refresh_job(state: &AppState, job: JobId) {
    refresh_provenance(state, sources_of_job(&state.engine, job));
}

use crate::headless::projects::sources_of_job;
use crate::headless::starts::DocumentSources;

#[tauri::command]
pub async fn list_projects(state: State<'_, AppState>) -> CmdResult<Vec<ProjectSummary>> {
    let projects = state.projects.clone();
    super::off_thread(move || Ok(projects.list()?)).await
}

#[tauri::command]
pub async fn create_project(
    app: AppHandle,
    name: String,
    description: String,
) -> CmdResult<Project> {
    super::with_state(app, move |state| {
        Ok(state.projects.create(&name, &description)?)
    })
    .await
}

#[tauri::command]
pub async fn update_project(
    app: AppHandle,
    id: ProjectId,
    name: String,
    description: String,
) -> CmdResult<Project> {
    super::with_app(app, move |app, state| {
        let project = state.projects.update(id, &name, &description)?;
        refresh_provenance(state, state.projects.sources_of(id, None)?);
        crate::database::kept_changed(app);
        Ok(project)
    })
    .await
}

#[tauri::command]
pub async fn archive_project(app: AppHandle, id: ProjectId, archived: bool) -> CmdResult<Project> {
    super::with_state(app, move |state| {
        Ok(state.projects.set_archived(id, archived)?)
    })
    .await
}

/// Keeps the project on this computer, or lifts that (#282). Nothing is sent or read again;
/// the provenance of its results already written says it, written again away from the
/// command. The second place for the safety copies is told at once (#381).
#[tauri::command]
pub async fn set_project_kept_here(
    app: AppHandle,
    state: State<'_, AppState>,
    id: ProjectId,
    kept: bool,
) -> CmdResult<Project> {
    let projects = state.projects.clone();
    let (project, sources) = super::off_thread(move || {
        let project = projects.set_kept_here(id, kept)?;
        let sources = projects.sources_of(id, None)?;
        Ok((project, sources))
    })
    .await?;
    refresh_provenance(&state, sources);
    crate::database::kept_changed(&app);
    Ok(project)
}

/// The kept project, if any, that work asked of a job would touch (#282): a passage or region
/// asked from its review (of `source_id` alone, when named) or its sample's next step. The
/// interface then offers only engines on this computer; the engine refuses any other whatever
/// is offered.
#[tauri::command]
pub async fn job_kept_here(
    state: State<'_, AppState>,
    job_id: JobId,
    source_id: Option<SourceId>,
) -> CmdResult<Option<KeptProject>> {
    let engine = state.engine.clone();
    super::off_thread(move || Ok(engine.job_kept_here(job_id, source_id)?)).await
}

/// The kept project, if any, that files chosen for new work belong to (#282), wherever they
/// were chosen from: New job and a workflow's start then offer only engines on this computer.
/// The engine refuses any other whatever is offered.
#[tauri::command]
pub async fn sources_kept_here(
    state: State<'_, AppState>,
    sources: Vec<SourceFile>,
) -> CmdResult<Option<KeptProject>> {
    let engine = state.engine.clone();
    super::off_thread(move || Ok(engine.sources_kept_here(&sources)?)).await
}

/// Deletes the project's rows, then, away from the command, the original files Kalamu copied
/// into its data folder when it was opened from a file (#274): only its own folder there, never
/// a file kept elsewhere. A file that cannot be removed is logged and tried again at the next
/// launch; the project stays deleted.
#[tauri::command]
pub async fn delete_project(
    app: AppHandle,
    state: State<'_, AppState>,
    id: ProjectId,
) -> CmdResult<()> {
    let projects = state.projects.clone();
    let sources = super::off_thread(move || {
        let sources = projects.sources_of(id, None)?;
        projects.delete(id)?;
        Ok(sources)
    })
    .await?;
    let archive = state.archive.clone();
    let places = crate::headless::projects::places(&state.paths.data);
    tauri::async_runtime::spawn_blocking(move || {
        crate::headless::projects::remove_copied_originals(archive.as_ref(), id, &places);
    });
    refresh_provenance(&state, sources);
    crate::database::kept_changed(&app);
    Ok(())
}

/// The project as its screen shows it, with how many original files deleting it would remove.
#[tauri::command]
pub async fn project_view(state: State<'_, AppState>, id: ProjectId) -> CmdResult<ProjectView> {
    let projects = state.projects.clone();
    let archive = state.archive.clone();
    let places = crate::headless::projects::places(&state.paths.data);
    super::off_thread(move || {
        let mut view = projects.view(id)?;
        // Read in every language's words; which one decisions are given in does not matter.
        view.read_decisions(&crate::headless::decided::words("en"));
        view.copied_originals =
            crate::headless::projects::copied_originals(archive.as_ref(), id, &places);
        Ok(view)
    })
    .await
}

#[tauri::command]
pub async fn create_collection(
    app: AppHandle,
    project: ProjectId,
    name: String,
) -> CmdResult<Collection> {
    super::with_state(app, move |state| {
        Ok(state.projects.create_collection(project, &name)?)
    })
    .await
}

#[tauri::command]
pub async fn rename_collection(
    app: AppHandle,
    project: ProjectId,
    id: CollectionId,
    name: String,
) -> CmdResult<()> {
    super::with_state(app, move |state| {
        Ok(state.projects.rename_collection(project, id, &name)?)
    })
    .await
}

#[tauri::command]
pub async fn delete_collection(
    app: AppHandle,
    project: ProjectId,
    id: CollectionId,
) -> CmdResult<()> {
    super::with_state(app, move |state| {
        Ok(state.projects.delete_collection(project, id)?)
    })
    .await
}

/// Files inspected by `inspect_files`, added as documents.
#[tauri::command]
pub async fn add_documents(
    app: AppHandle,
    project: ProjectId,
    sources: Vec<SourceFile>,
    collection: Option<CollectionId>,
) -> CmdResult<Vec<DocumentId>> {
    super::with_state(app, move |state| {
        Ok(state.projects.add_documents(project, sources, collection)?)
    })
    .await
}

#[tauri::command]
pub async fn rename_document(
    app: AppHandle,
    project: ProjectId,
    id: DocumentId,
    title: String,
) -> CmdResult<()> {
    super::with_state(app, move |state| {
        state.projects.rename_document(project, id, &title)?;
        refresh_provenance(state, state.projects.sources_of(project, Some(&[id]))?);
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn delete_documents(
    app: AppHandle,
    project: ProjectId,
    ids: Vec<DocumentId>,
) -> CmdResult<()> {
    super::with_state(app, move |state| {
        let sources = state.projects.sources_of(project, Some(&ids))?;
        state.projects.delete_documents(project, &ids)?;
        refresh_provenance(state, sources);
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn add_to_collection(
    app: AppHandle,
    project: ProjectId,
    collection: CollectionId,
    ids: Vec<DocumentId>,
) -> CmdResult<()> {
    super::with_state(app, move |state| {
        Ok(state
            .projects
            .add_to_collection(project, collection, &ids)?)
    })
    .await
}

#[tauri::command]
pub async fn remove_from_collection(
    app: AppHandle,
    project: ProjectId,
    collection: CollectionId,
    ids: Vec<DocumentId>,
) -> CmdResult<()> {
    super::with_state(app, move |state| {
        Ok(state
            .projects
            .remove_from_collection(project, collection, &ids)?)
    })
    .await
}

#[tauri::command]
pub async fn tag_documents(
    app: AppHandle,
    project: ProjectId,
    ids: Vec<DocumentId>,
    tag: String,
) -> CmdResult<()> {
    super::with_state(app, move |state| {
        Ok(state.projects.tag_documents(project, &ids, &tag)?)
    })
    .await
}

#[tauri::command]
pub async fn untag_documents(
    app: AppHandle,
    project: ProjectId,
    ids: Vec<DocumentId>,
    tag: String,
) -> CmdResult<()> {
    super::with_state(app, move |state| {
        Ok(state.projects.untag_documents(project, &ids, &tag)?)
    })
    .await
}

/// Sets a document's own description of its source.
#[tauri::command]
pub async fn describe_document(
    app: AppHandle,
    project: ProjectId,
    id: DocumentId,
    description: SourceDescription,
) -> CmdResult<()> {
    super::with_state(app, move |state| {
        state.projects.describe_document(project, id, description)?;
        refresh_provenance(state, state.projects.sources_of(project, Some(&[id]))?);
        Ok(())
    })
    .await
}

/// Sets the parts of the description a project's documents share.
#[tauri::command]
pub async fn set_source_defaults(
    app: AppHandle,
    id: ProjectId,
    defaults: SourceDescription,
) -> CmdResult<Project> {
    super::with_state(app, move |state| {
        let project = state.projects.set_source_defaults(id, defaults)?;
        refresh_provenance(state, state.projects.sources_of(id, None)?);
        Ok(project)
    })
    .await
}

/// Renames a tag on every document of the project; returns how many changed and its name now.
#[tauri::command]
pub async fn rename_tag(
    app: AppHandle,
    project: ProjectId,
    from: String,
    to: String,
) -> CmdResult<kalamu_projects::TagRenamed> {
    super::with_state(app, move |state| {
        Ok(state.projects.rename_tag(project, &from, &to)?)
    })
    .await
}

/// Writes the documents' descriptions where the researcher chose, as `.json`, with `.xlsx` and
/// `.csv` beside it: every part with where it came from, or the columns of a saved export
/// profile. Off the window's thread, since it reads every document of the project. Returns the
/// files written under another name than the JSON's ([`super::write_table`]).
#[tauri::command]
pub async fn export_descriptions(
    state: State<'_, AppState>,
    project: ProjectId,
    collection: Option<CollectionId>,
    profile: Option<String>,
    path: String,
) -> CmdResult<Vec<String>> {
    let profile = match profile {
        Some(id) => Some(crate::lock(&state.profiles).get(&id)?),
        None => None,
    };
    let projects = state.projects.clone();
    let dictionary = state.dictionary.clone();
    let ledger = state.exports.clone();
    super::off_thread(move || {
        let path = std::path::Path::new(&path);
        let (json, table) = crate::headless::projects::descriptions(
            &projects,
            &dictionary,
            project,
            collection,
            profile.as_ref(),
        )
        .map_err(not_read)?;
        write_descriptions(path, json, &table, &ledger)
    })
    .await
}

fn write_descriptions(
    path: &std::path::Path,
    json: String,
    table: &kalamu_core::Table,
    ledger: &crate::exports::ExportLedger,
) -> CmdResult<Vec<String>> {
    write_table(path, super::Asked::Json(json), table, ledger)
}

/// A project's export, its table beside it ([`super::write_table`]), a failure said as the
/// project export's.
fn write_table(
    path: &std::path::Path,
    asked: super::Asked,
    table: &kalamu_core::Table,
    ledger: &crate::exports::ExportLedger,
) -> CmdResult<Vec<String>> {
    super::write_table(
        path,
        asked,
        table,
        |m| kalamu_core::ProjectError::Export(m).into(),
        ledger,
    )
}

/// One analysis's answers over the project's documents, one row per document with the
/// researcher's tags beside them, as a workbook at `path` and as CSV beside it: the screening
/// table (#51), or any analysis's. From what is stored only. Returns the CSV's path when it was
/// written under another name than the workbook's ([`super::write_table`]).
#[tauri::command]
pub async fn export_answers(
    state: State<'_, AppState>,
    project: ProjectId,
    job: JobId,
    setup: SetupId,
    path: String,
) -> CmdResult<Vec<String>> {
    let projects = state.projects.clone();
    let ledger = state.exports.clone();
    super::off_thread(move || {
        write_answers(
            std::path::Path::new(&path),
            &projects.answers_table(project, job, setup)?,
            &ledger,
        )
    })
    .await
}

fn write_answers(
    path: &std::path::Path,
    table: &kalamu_core::Table,
    ledger: &crate::exports::ExportLedger,
) -> CmdResult<Vec<String>> {
    write_table(path, super::Asked::Workbook, table, ledger)
}

/// Freezes the text of each chosen document, as `headless/starts.rs` does it for both shells:
/// its preferred (or only) reading's corrected text, or its own words when it is a text file
/// nothing has read. Nothing is sent.
#[tauri::command]
pub async fn document_sources(
    state: State<'_, AppState>,
    project: ProjectId,
    documents: Vec<DocumentId>,
) -> CmdResult<DocumentSources> {
    let projects = state.projects.clone();
    let engine = state.engine.clone();
    super::off_thread(move || {
        crate::headless::starts::document_sources(&projects, &engine, project, &documents)
            .map_err(not_read)
    })
    .await
}

/// Whether the chosen documents of a project can be compared with another model from the one
/// job their texts were read by (#361), and if not, why. Nothing is made or sent.
#[tauri::command]
pub async fn selection_comparison(
    state: State<'_, AppState>,
    project: ProjectId,
    documents: Vec<DocumentId>,
) -> CmdResult<kalamu_projects::SelectionComparison> {
    let projects = state.projects.clone();
    super::off_thread(move || Ok(projects.selection_comparison(project, &documents)?)).await
}

#[tauri::command]
pub async fn merge_documents(
    app: AppHandle,
    project: ProjectId,
    from: DocumentId,
    into: DocumentId,
) -> CmdResult<()> {
    super::with_state(app, move |state| {
        state.projects.merge_documents(project, from, into)?;
        refresh_provenance(state, state.projects.sources_of(project, Some(&[into]))?);
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn document_detail(
    app: AppHandle,
    project: ProjectId,
    id: DocumentId,
) -> CmdResult<DocumentDetail> {
    super::with_state(app, move |state| {
        Ok(state.projects.document(project, id)?)
    })
    .await
}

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

/// A queue, a manifest or descriptions not read, as the interface says it.
fn not_read(e: crate::headless::projects::NotRead) -> crate::errors::AppError {
    use crate::headless::projects::NotRead;
    match e {
        NotRead::Project(e) => e.into(),
        NotRead::Engine(e) => e.into(),
        NotRead::Dictionary(e) => e.into(),
    }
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
            crate::headless::projects::review_queue(&projects, &engine, project, &selection)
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
            crate::headless::projects::review_manifest(&projects, &engine, project, &selection)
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

    fn descriptions(path: &Path, ledger: &ExportLedger) -> CmdResult<Vec<String>> {
        write_descriptions(path, "[]".into(), &table(), ledger)
    }

    fn answers(path: &Path, ledger: &ExportLedger) -> CmdResult<Vec<String>> {
        write_answers(path, &table(), ledger)
    }

    fn manifest(path: &Path, ledger: &ExportLedger) -> CmdResult<Vec<String>> {
        write_manifest(path, "{\"items\":[]}".into(), &table(), ledger)
    }

    #[test]
    fn descriptions_keep_a_workbook_and_a_csv_they_did_not_write() {
        keeps_the_researchers_files("inventory.json", &["xlsx", "csv"], &descriptions);
        replaces_its_own_files("inventory.json", &["xlsx", "csv"], &descriptions);
    }

    #[test]
    fn an_analysis_table_keeps_a_csv_it_did_not_write() {
        keeps_the_researchers_files("screening.xlsx", &["csv"], &answers);
        replaces_its_own_files("screening.xlsx", &["csv"], &answers);
    }

    #[test]
    fn the_review_list_keeps_a_workbook_and_a_csv_it_did_not_write() {
        keeps_the_researchers_files("review list.json", &["xlsx", "csv"], &manifest);
        replaces_its_own_files("review list.json", &["xlsx", "csv"], &manifest);
    }
}
