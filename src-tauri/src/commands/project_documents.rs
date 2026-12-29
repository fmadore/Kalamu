//! A project's collections, tags and documents: made, renamed, described, merged, read. Organising
//! only: none of these calls a model, moves a file or changes a result; a change to what a
//! result's provenance names of its documents writes it again (`projects::refresh_provenance`).

use kalamu_core::{
    Collection, CollectionId, DocumentId, Project, ProjectId, SourceDescription, SourceFile,
};
use kalamu_projects::DocumentDetail;
use kalamu_shell::starts::DocumentSources;
use tauri::{AppHandle, State};

use super::AppState;
use super::projects::{not_read, refresh_provenance};
use crate::errors::CmdResult;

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

/// Files inspected by `inspect_files`, added as documents. Into a project kept on this
/// computer, a job running now that would send one of them elsewhere is paused. `given` is what
/// the researcher chose or dropped to add them: the project looks in the folders among it from
/// now on for what is new (#589).
#[tauri::command]
pub async fn add_documents(
    app: AppHandle,
    project: ProjectId,
    sources: Vec<SourceFile>,
    collection: Option<CollectionId>,
    given: Vec<String>,
) -> CmdResult<Vec<DocumentId>> {
    super::with_state(app, move |state| {
        let documents = state.projects.add_documents(project, sources, collection)?;
        super::new_files::looker(state).added_from(project, &given)?;
        state.engine.pause_kept_jobs();
        Ok(documents)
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
        kalamu_shell::search::forget_deleted_documents(&state.search);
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

/// Freezes the text of each chosen document, as `crates/shell/src/starts.rs` does it for both shells:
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
        kalamu_shell::starts::document_sources(&projects, &engine, project, &documents)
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
        kalamu_shell::search::forget_deleted_documents(&state.search);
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
