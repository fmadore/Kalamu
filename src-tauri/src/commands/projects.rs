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
/// it names their documents as they now stand. Only files already written are; a failure is
/// logged, the change it follows kept.
pub(super) fn refresh_provenance(state: &AppState, sources: Vec<(JobId, SourceId)>) {
    if sources.is_empty() {
        return;
    }
    let engine = state.engine.clone();
    tauri::async_runtime::spawn_blocking(move || {
        for (job, source) in sources {
            if let Err(e) = engine.rewrite_provenance(job, source) {
                tracing::warn!(job = %job, error = %e, "provenance not written again");
            }
        }
    });
}

/// [`refresh_provenance`] for every source of a job.
fn refresh_job(state: &AppState, job: JobId) {
    refresh_provenance(state, sources_of_job(&state.engine, job));
}

/// Every source of a job, as [`refresh_provenance`] takes them; none when the job is gone.
fn sources_of_job(engine: &kalamu_engine::Engine, job: JobId) -> Vec<(JobId, SourceId)> {
    match engine.job(job) {
        Ok(job) => job.sources.iter().map(|s| (job.id, s.id)).collect(),
        Err(_) => Vec::new(),
    }
}

#[tauri::command]
pub async fn list_projects(state: State<'_, AppState>) -> CmdResult<Vec<ProjectSummary>> {
    let projects = state.projects.clone();
    super::off_thread(move || Ok(projects.list()?)).await
}

#[tauri::command]
pub fn create_project(
    state: State<'_, AppState>,
    name: String,
    description: String,
) -> CmdResult<Project> {
    Ok(state.projects.create(&name, &description)?)
}

#[tauri::command]
pub fn update_project(
    app: AppHandle,
    state: State<'_, AppState>,
    id: ProjectId,
    name: String,
    description: String,
) -> CmdResult<Project> {
    let project = state.projects.update(id, &name, &description)?;
    refresh_provenance(&state, state.projects.sources_of(id, None)?);
    crate::database::kept_changed(&app);
    Ok(project)
}

#[tauri::command]
pub fn archive_project(
    state: State<'_, AppState>,
    id: ProjectId,
    archived: bool,
) -> CmdResult<Project> {
    Ok(state.projects.set_archived(id, archived)?)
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
    let places = super::project_file::places(&state.paths.data);
    tauri::async_runtime::spawn_blocking(move || {
        match archive.remove_copied_originals(id, &places) {
            Ok(done) if done.failed > 0 => tracing::warn!(
                project = %id,
                failed = done.failed,
                "copied-in originals not all removed: tried again at the next launch"
            ),
            Ok(_) => {}
            Err(e) => tracing::warn!(
                project = %id,
                error = %e,
                "copied-in originals not removed: tried again at the next launch"
            ),
        }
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
    let places = super::project_file::places(&state.paths.data);
    super::off_thread(move || {
        let mut view = projects.view(id)?;
        view.copied_originals = archive.copied_originals(id, &places).unwrap_or_else(|e| {
            tracing::warn!(project = %id, error = %e, "copied-in originals not counted");
            0
        });
        Ok(view)
    })
    .await
}

#[tauri::command]
pub fn create_collection(
    state: State<'_, AppState>,
    project: ProjectId,
    name: String,
) -> CmdResult<Collection> {
    Ok(state.projects.create_collection(project, &name)?)
}

#[tauri::command]
pub fn rename_collection(
    state: State<'_, AppState>,
    project: ProjectId,
    id: CollectionId,
    name: String,
) -> CmdResult<()> {
    Ok(state.projects.rename_collection(project, id, &name)?)
}

#[tauri::command]
pub fn delete_collection(
    state: State<'_, AppState>,
    project: ProjectId,
    id: CollectionId,
) -> CmdResult<()> {
    Ok(state.projects.delete_collection(project, id)?)
}

/// Files inspected by `inspect_files`, added as documents.
#[tauri::command]
pub fn add_documents(
    state: State<'_, AppState>,
    project: ProjectId,
    sources: Vec<SourceFile>,
    collection: Option<CollectionId>,
) -> CmdResult<Vec<DocumentId>> {
    Ok(state.projects.add_documents(project, sources, collection)?)
}

#[tauri::command]
pub fn rename_document(
    state: State<'_, AppState>,
    project: ProjectId,
    id: DocumentId,
    title: String,
) -> CmdResult<()> {
    state.projects.rename_document(project, id, &title)?;
    refresh_provenance(&state, state.projects.sources_of(project, Some(&[id]))?);
    Ok(())
}

#[tauri::command]
pub fn delete_documents(
    state: State<'_, AppState>,
    project: ProjectId,
    ids: Vec<DocumentId>,
) -> CmdResult<()> {
    let sources = state.projects.sources_of(project, Some(&ids))?;
    state.projects.delete_documents(project, &ids)?;
    refresh_provenance(&state, sources);
    Ok(())
}

#[tauri::command]
pub fn add_to_collection(
    state: State<'_, AppState>,
    project: ProjectId,
    collection: CollectionId,
    ids: Vec<DocumentId>,
) -> CmdResult<()> {
    Ok(state
        .projects
        .add_to_collection(project, collection, &ids)?)
}

#[tauri::command]
pub fn remove_from_collection(
    state: State<'_, AppState>,
    project: ProjectId,
    collection: CollectionId,
    ids: Vec<DocumentId>,
) -> CmdResult<()> {
    Ok(state
        .projects
        .remove_from_collection(project, collection, &ids)?)
}

#[tauri::command]
pub fn tag_documents(
    state: State<'_, AppState>,
    project: ProjectId,
    ids: Vec<DocumentId>,
    tag: String,
) -> CmdResult<()> {
    Ok(state.projects.tag_documents(project, &ids, &tag)?)
}

#[tauri::command]
pub fn untag_documents(
    state: State<'_, AppState>,
    project: ProjectId,
    ids: Vec<DocumentId>,
    tag: String,
) -> CmdResult<()> {
    Ok(state.projects.untag_documents(project, &ids, &tag)?)
}

/// Sets a document's own description of its source.
#[tauri::command]
pub fn describe_document(
    state: State<'_, AppState>,
    project: ProjectId,
    id: DocumentId,
    description: SourceDescription,
) -> CmdResult<()> {
    state.projects.describe_document(project, id, description)?;
    refresh_provenance(&state, state.projects.sources_of(project, Some(&[id]))?);
    Ok(())
}

/// Sets the parts of the description a project's documents share.
#[tauri::command]
pub fn set_source_defaults(
    state: State<'_, AppState>,
    id: ProjectId,
    defaults: SourceDescription,
) -> CmdResult<Project> {
    let project = state.projects.set_source_defaults(id, defaults)?;
    refresh_provenance(&state, state.projects.sources_of(id, None)?);
    Ok(project)
}

/// Renames a tag on every document of the project; returns how many changed and its name now.
#[tauri::command]
pub fn rename_tag(
    state: State<'_, AppState>,
    project: ProjectId,
    from: String,
    to: String,
) -> CmdResult<kalamu_projects::TagRenamed> {
    Ok(state.projects.rename_tag(project, &from, &to)?)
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
        let (json, table) = if let Some(profile) = profile {
            // The dictionary is read only when a column writes through its labels.
            let labels = if profile.columns.iter().any(|c| c.value.reads_labels()) {
                dictionary.labels(project)?
            } else {
                kalamu_core::Labels::default()
            };
            (
                projects.export_profiled_json(project, collection, &profile, &labels)?,
                projects.profiled_table(project, collection, &profile, &labels)?,
            )
        } else {
            (
                projects.export_descriptions_json(project, collection)?,
                projects.descriptions_table(project, collection)?,
            )
        };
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

/// The text each chosen document of a project is read in, frozen as sources a new analysis
/// reads (the screening of #51), and the documents left out, by title.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct DocumentSources {
    pub sources: Vec<SourceFile>,
    /// Nothing has been read into text from them yet.
    pub no_text: Vec<String>,
    /// Read more than once, with no reading preferred: the researcher chooses one first.
    pub undecided: Vec<String>,
}

/// Freezes the text of each chosen document: its preferred (or only) reading's corrected text,
/// as *Use this text* freezes it, or its own words when it is a text file nothing has read.
/// The project chooses, the engine freezes; nothing is sent.
#[tauri::command]
pub async fn document_sources(
    state: State<'_, AppState>,
    project: ProjectId,
    documents: Vec<DocumentId>,
) -> CmdResult<DocumentSources> {
    let projects = state.projects.clone();
    let engine = state.engine.clone();
    super::off_thread(move || {
        let mut out = DocumentSources {
            sources: Vec::new(),
            no_text: Vec::new(),
            undecided: Vec::new(),
        };
        for text in projects.document_texts(project, &documents)? {
            match text.text {
                kalamu_projects::TextOf::Result {
                    job_id,
                    setup_id,
                    source_id,
                } => {
                    let frozen = engine.snapshot_sources(job_id, setup_id, Some(source_id))?;
                    if frozen.is_empty() {
                        out.no_text.push(text.title);
                    }
                    out.sources.extend(frozen);
                }
                kalamu_projects::TextOf::Own(source) => out.sources.push(*source),
                kalamu_projects::TextOf::Undecided => out.undecided.push(text.title),
                kalamu_projects::TextOf::Nothing => out.no_text.push(text.title),
            }
        }
        Ok(out)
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
pub fn merge_documents(
    state: State<'_, AppState>,
    project: ProjectId,
    from: DocumentId,
    into: DocumentId,
) -> CmdResult<()> {
    state.projects.merge_documents(project, from, into)?;
    refresh_provenance(&state, state.projects.sources_of(project, Some(&[into]))?);
    Ok(())
}

#[tauri::command]
pub fn document_detail(
    state: State<'_, AppState>,
    project: ProjectId,
    id: DocumentId,
) -> CmdResult<DocumentDetail> {
    Ok(state.projects.document(project, id)?)
}

#[tauri::command]
pub fn set_preferred(
    state: State<'_, AppState>,
    project: ProjectId,
    document: DocumentId,
    task: Task,
    job: Option<JobId>,
    setup: Option<SetupId>,
) -> CmdResult<()> {
    let choice = job.zip(setup);
    Ok(state
        .projects
        .set_preferred(project, document, task, choice)?)
}

#[tauri::command]
pub fn attach_plan(
    state: State<'_, AppState>,
    project: ProjectId,
    job: JobId,
) -> CmdResult<Vec<SourceMatch>> {
    Ok(state.projects.attach_plan(project, job)?)
}

#[tauri::command]
pub fn attach_job(
    state: State<'_, AppState>,
    project: ProjectId,
    job: JobId,
    choices: Vec<AttachChoice>,
    collection: Option<CollectionId>,
) -> CmdResult<Vec<DocumentId>> {
    let documents = state.projects.attach(project, job, &choices, collection)?;
    refresh_job(&state, job);
    Ok(documents)
}

/// Ties a job just created from the project to its documents.
#[tauri::command]
pub fn link_job(
    state: State<'_, AppState>,
    project: ProjectId,
    job: JobId,
    collection: Option<CollectionId>,
) -> CmdResult<Vec<DocumentId>> {
    let documents = state.projects.link_job(project, job, collection)?;
    // A job already run, added from its menu; one just created has written nothing yet.
    refresh_job(&state, job);
    Ok(documents)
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
pub fn detach_job(
    state: State<'_, AppState>,
    project: ProjectId,
    document: DocumentId,
    job: JobId,
    source: SourceId,
) -> CmdResult<()> {
    state.projects.detach(project, document, job, source)?;
    refresh_provenance(&state, vec![(job, source)]);
    Ok(())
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
        let plan = projects.queue_plan(project, &selection)?;
        let queue = engine.review_queue(&plan.scope)?;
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
pub fn set_review_sample(
    state: State<'_, AppState>,
    project: ProjectId,
    selection: QueueSelection,
    size: Option<u32>,
    seed: Option<u32>,
) -> CmdResult<Option<SampleSpec>> {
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
}

/// Sets a result aside from the queue over `selection`, kept with the project for that scope;
/// with `aside` false, brings it back. The sample is drawn from what the queue reads.
#[tauri::command]
pub fn set_result_aside(
    state: State<'_, AppState>,
    project: ProjectId,
    selection: QueueSelection,
    result: ResultKey,
    aside: bool,
) -> CmdResult<()> {
    Ok(state
        .projects
        .set_result_aside(project, &selection, result, aside)?)
}

/// Keeps an item of the queue aside with a note, for the answer it holds; without a note,
/// puts it back among the others.
#[tauri::command]
pub fn keep_aside(
    state: State<'_, AppState>,
    project: ProjectId,
    item: QueueItemKey,
    revision: Option<String>,
    note: Option<String>,
) -> CmdResult<()> {
    Ok(state
        .projects
        .keep_aside(project, &item, revision, note.as_deref())?)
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
    let view = queue_view(&state, project, &selection).await?;
    let projects = state.projects.clone();
    let ledger = state.exports.clone();
    super::off_thread(move || {
        let manifest = projects.review_manifest(project, &selection, &view.queue, &view.choices)?;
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
