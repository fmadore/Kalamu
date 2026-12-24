//! Project workspaces: the projects themselves and their exports; their collections, tags and
//! documents are in `project_documents`, their ties to jobs and their review list in
//! `project_jobs`. Organising only: none of these calls a model, moves a file or changes a
//! result. A change to what a result's provenance names of its documents (their titles,
//! descriptions, projects, ties) writes that `provenance.json`, and the `.json` result holding
//! it, again.

use kalamu_core::{
    CollectionId, JobId, KeptProject, Project, ProjectId, SetupId, SourceFile, SourceId,
};
use kalamu_projects::{ProjectSummary, ProjectView};
use tauri::{AppHandle, State};

use super::AppState;
use crate::errors::CmdResult;

/// Writes again, away from the command, the provenance of these job sources' results, so that
/// it names their documents as they now stand
/// ([`kalamu_shell::projects::rewrite_provenance`], which the command line runs too).
pub(super) fn refresh_provenance(state: &AppState, sources: Vec<(JobId, SourceId)>) {
    if sources.is_empty() {
        return;
    }
    let engine = state.engine.clone();
    tauri::async_runtime::spawn_blocking(move || {
        kalamu_shell::projects::rewrite_provenance(&engine, &sources);
    });
}

/// [`refresh_provenance`] for every source of a job.
pub(super) fn refresh_job(state: &AppState, job: JobId) {
    refresh_provenance(state, sources_of_job(&state.engine, job));
}

use kalamu_shell::projects::sources_of_job;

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
/// command. A job running now that would send its files elsewhere is paused. The second place
/// for the safety copies is told at once (#381).
#[tauri::command]
pub async fn set_project_kept_here(
    app: AppHandle,
    state: State<'_, AppState>,
    id: ProjectId,
    kept: bool,
) -> CmdResult<Project> {
    let projects = state.projects.clone();
    let engine = state.engine.clone();
    let (project, sources) = super::off_thread(move || {
        let project = projects.set_kept_here(id, kept)?;
        engine.pause_kept_jobs();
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
    let search = state.search.clone();
    let sources = super::off_thread(move || {
        let sources = projects.sources_of(id, None)?;
        projects.delete(id)?;
        kalamu_shell::search::forget_deleted_documents(&search);
        Ok(sources)
    })
    .await?;
    let archive = state.archive.clone();
    let places = kalamu_shell::projects::places(&state.paths.data);
    tauri::async_runtime::spawn_blocking(move || {
        kalamu_shell::projects::remove_copied_originals(archive.as_ref(), id, &places);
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
    let places = kalamu_shell::projects::places(&state.paths.data);
    super::off_thread(move || {
        let mut view = projects.view(id)?;
        // Read in every language's words; which one decisions are given in does not matter.
        view.read_decisions(&kalamu_shell::decided::words("en"));
        view.copied_originals =
            kalamu_shell::projects::copied_originals(archive.as_ref(), id, &places);
        Ok(view)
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
        let (json, table) = kalamu_shell::projects::descriptions(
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
pub(super) fn write_table(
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

/// Of a project's files an export wrote, those under another name than the chosen one's.
pub(super) fn written_otherwise(
    written: Result<Vec<(std::path::PathBuf, bool)>, kalamu_shell::exports::TableNotWritten>,
) -> CmdResult<Vec<String>> {
    super::renamed(written, |m| kalamu_core::ProjectError::Export(m).into())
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

/// A queue, a manifest or descriptions not read, as the interface says it.
pub(super) fn not_read(e: kalamu_shell::projects::NotRead) -> crate::errors::AppError {
    use kalamu_shell::projects::NotRead;
    match e {
        NotRead::Project(e) => e.into(),
        NotRead::Engine(e) => e.into(),
        NotRead::Dictionary(e) => e.into(),
    }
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
}
