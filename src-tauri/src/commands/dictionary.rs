//! A project's dictionary: its names gathered from the analyses, and the researcher's entries.
//! Reading and deciding, and asking a model to propose merges, which runs as an ordinary job
//! through the engine; nothing here changes a result, and no proposal is applied unasked.

use kalamu_core::{CollectionId, Entry, EntryId, Job, Pace, ProjectId};
use kalamu_dictionary::{DictionaryView, Evidence, Item, ProposalsView};
use kalamu_engine::SetupRequest;
use tauri::State;

use super::AppState;
use crate::errors::{AppError, CmdResult, id};
use kalamu_shell::dictionary::{self as shared, NotProposed, ProposalPlan};

/// A request for proposals refused as the interface says it.
fn not_proposed(e: NotProposed) -> AppError {
    match e {
        NotProposed::Dictionary(e) => e.into(),
        NotProposed::Engine(e) => e.into(),
        NotProposed::Folder(e) => AppError::new(id::INTERNAL, e),
    }
}

/// What asking `setup`'s model for proposals would send it: the rows in as many requests as it
/// takes to read them.
#[tauri::command]
pub async fn dictionary_plan(
    state: State<'_, AppState>,
    project: ProjectId,
    collection: Option<CollectionId>,
    namespace: String,
    setup: SetupRequest,
) -> CmdResult<ProposalPlan> {
    let dictionary = state.dictionary.clone();
    let engine = state.engine.clone();
    super::off_thread(move || {
        shared::plan(
            &dictionary,
            &engine,
            project,
            collection,
            &namespace,
            &setup,
        )
        .map_err(not_proposed)
    })
    .await
}

/// Asks a model to propose merges among a field's rows: a job of its own, named in the
/// interface's language, kept with the rows each of its sources sent, and started at once
/// ([`shared::proposal_job`], shared with the command line). Async, like every command that
/// starts the engine.
#[tauri::command]
pub async fn dictionary_propose(
    state: State<'_, AppState>,
    project: ProjectId,
    collection: Option<CollectionId>,
    namespace: String,
    name: String,
    setup: SetupRequest,
    pace: Pace,
) -> CmdResult<Job> {
    // A project kept on this computer sends its names to no model off it: asked first, and
    // again by the engine when the job is made for the project.
    let engine = state.engine.clone();
    let setup = super::off_thread(move || {
        engine.check_kept_project(project, &setup)?;
        Ok(setup)
    })
    .await?;
    let dictionary = state.dictionary.clone();
    let engine = state.engine.clone();
    let data = state.paths.data.clone();
    let job = super::off_thread(move || {
        shared::proposal_job(
            &dictionary,
            &engine,
            &data,
            project,
            collection,
            &namespace,
            name,
            setup,
            pace,
        )
        .map_err(not_proposed)
    })
    .await?;
    state.engine.start(job.id)?;
    Ok(job)
}

#[tauri::command]
pub async fn dictionary_proposals(
    state: State<'_, AppState>,
    project: ProjectId,
) -> CmdResult<ProposalsView> {
    let dictionary = state.dictionary.clone();
    super::off_thread(move || Ok(dictionary.proposals(project)?)).await
}

#[tauri::command]
pub async fn dictionary_dismiss(
    app: tauri::AppHandle,
    project: ProjectId,
    namespace: String,
    key: String,
    dismissed: bool,
) -> CmdResult<()> {
    super::with_state(app, move |state| {
        Ok(state
            .dictionary
            .dismiss(project, &namespace, &key, dismissed)?)
    })
    .await
}

/// Forgets a request and its proposals; the job stays among the jobs.
#[tauri::command]
pub async fn dictionary_forget_request(
    app: tauri::AppHandle,
    project: ProjectId,
    request: String,
) -> CmdResult<()> {
    super::with_state(app, move |state| {
        Ok(state.dictionary.forget_request(project, &request)?)
    })
    .await
}

#[tauri::command]
pub async fn dictionary_view(
    state: State<'_, AppState>,
    project: ProjectId,
    collection: Option<CollectionId>,
) -> CmdResult<DictionaryView> {
    let dictionary = state.dictionary.clone();
    super::off_thread(move || Ok(dictionary.view(project, collection)?)).await
}

#[tauri::command]
pub async fn dictionary_evidence(
    state: State<'_, AppState>,
    project: ProjectId,
    namespace: String,
    forms: Vec<String>,
) -> CmdResult<Vec<Evidence>> {
    let dictionary = state.dictionary.clone();
    super::off_thread(move || Ok(dictionary.evidence(project, &namespace, &forms)?)).await
}

#[tauri::command]
pub async fn dictionary_merge(
    app: tauri::AppHandle,
    project: ProjectId,
    namespace: String,
    items: Vec<Item>,
    label: String,
) -> CmdResult<Entry> {
    super::with_state(app, move |state| {
        Ok(state
            .dictionary
            .merge(project, &namespace, &items, &label)?)
    })
    .await
}

#[tauri::command]
pub async fn dictionary_split(
    app: tauri::AppHandle,
    project: ProjectId,
    entry: EntryId,
    forms: Vec<String>,
) -> CmdResult<()> {
    super::with_state(app, move |state| {
        Ok(state.dictionary.split(project, entry, &forms)?)
    })
    .await
}

#[tauri::command]
pub async fn dictionary_relabel(
    app: tauri::AppHandle,
    project: ProjectId,
    entry: EntryId,
    label: String,
) -> CmdResult<Entry> {
    super::with_state(app, move |state| {
        Ok(state.dictionary.relabel(project, entry, &label)?)
    })
    .await
}

#[tauri::command]
pub async fn dictionary_set_reviewed(
    app: tauri::AppHandle,
    project: ProjectId,
    namespace: String,
    items: Vec<Item>,
    reviewed: bool,
) -> CmdResult<()> {
    super::with_state(app, move |state| {
        Ok(state
            .dictionary
            .set_reviewed(project, &namespace, &items, reviewed)?)
    })
    .await
}

#[tauri::command]
pub async fn dictionary_keep_apart(
    app: tauri::AppHandle,
    project: ProjectId,
    namespace: String,
    a: Item,
    b: Item,
) -> CmdResult<()> {
    super::with_state(app, move |state| {
        Ok(state.dictionary.keep_apart(project, &namespace, &a, &b)?)
    })
    .await
}

#[tauri::command]
pub async fn dictionary_undo_apart(
    app: tauri::AppHandle,
    project: ProjectId,
    a: EntryId,
    b: EntryId,
) -> CmdResult<()> {
    super::with_state(app, move |state| {
        Ok(state.dictionary.undo_apart(project, a, b)?)
    })
    .await
}

/// Writes the entries as `.json` at the path chosen and every listed form with its entry as
/// `.xlsx` and `.csv` beside it, never over a file an export did not write
/// ([`super::write_table`]). Returns the files written under another name than the JSON's.
/// Off the window's thread, like every table export: a large dictionary written to a synced
/// folder would otherwise freeze the window.
#[tauri::command]
pub async fn export_dictionary(
    state: State<'_, AppState>,
    project: ProjectId,
    path: String,
) -> CmdResult<Vec<String>> {
    let (dictionary, ledger) = (state.dictionary.clone(), state.exports.clone());
    super::off_thread(move || {
        write_dictionary(
            std::path::Path::new(&path),
            dictionary.export_json(project)?,
            &dictionary.forms_table(project)?,
            &ledger,
        )
    })
    .await
}

fn write_dictionary(
    path: &std::path::Path,
    json: String,
    forms: &kalamu_core::Table,
    ledger: &crate::exports::ExportLedger,
) -> CmdResult<Vec<String>> {
    super::write_table(
        path,
        super::Asked::Json(json),
        forms,
        |m| kalamu_core::DictionaryError::Export(m).into(),
        ledger,
    )
}

#[cfg(test)]
mod tests {
    use super::super::table_export_tests::{
        keeps_the_researchers_files, replaces_its_own_files, table,
    };
    use super::*;

    fn export(
        path: &std::path::Path,
        ledger: &crate::exports::ExportLedger,
    ) -> CmdResult<Vec<String>> {
        write_dictionary(path, "{\"entries\":[]}".into(), &table(), ledger)
    }

    #[test]
    fn the_dictionary_keeps_a_workbook_and_a_csv_it_did_not_write() {
        keeps_the_researchers_files("Letters dictionary.json", &["xlsx", "csv"], &export);
    }

    #[test]
    fn the_dictionary_exported_again_replaces_its_own_files() {
        replaces_its_own_files("Letters dictionary.json", &["xlsx", "csv"], &export);
    }
}

/// Gives a row its translation into `language` (a code), or takes it away (`None`), for a
/// translation's glossary (#167).
#[tauri::command]
pub async fn dictionary_set_translation(
    app: tauri::AppHandle,
    project: ProjectId,
    namespace: String,
    item: Item,
    language: String,
    translation: Option<String>,
) -> CmdResult<()> {
    super::with_state(app, move |state| {
        Ok(state.dictionary.set_translation(
            project,
            &namespace,
            &item,
            &language,
            translation.as_deref(),
        )?)
    })
    .await
}

/// The glossary the project's translations into `language` make, one term a line as New job's
/// *Glossary* takes it; empty when no entry has one.
#[tauri::command]
pub async fn dictionary_glossary(
    app: tauri::AppHandle,
    project: ProjectId,
    language: String,
) -> CmdResult<String> {
    super::with_state(app, move |state| {
        Ok(state.dictionary.glossary(project, &language)?)
    })
    .await
}
