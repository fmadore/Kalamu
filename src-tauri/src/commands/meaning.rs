//! The search by meaning and the map of a project's documents. Choosing a model and reading
//! the estimate send nothing; preparing sends the project's text only once the researcher starts
//! it, and with a cloud model only after they agreed; each question is embedded through the
//! engine too. The work runs off the window's thread, the preparation's progress sent as
//! [`MEANING_PROGRESS_EVENT`](crate::MEANING_PROGRESS_EVENT).

use kalamu_core::{DocumentId, EmbeddingSpace, ProjectId, ProviderId, SpaceChoice};
use kalamu_engine::{AnswerAsk, AnswerEstimate, MeaningStatus, ProjectAnswer};
use kalamu_search::{MapView, MeaningRequest, MeaningView, Neighbour};
use tauri::State;

use super::{AppState, off_thread};
use crate::errors::CmdResult;

/// The project's model, what preparing would embed and cost (nothing sent), the run in
/// progress, the runs recorded and what the index holds.
#[tauri::command]
pub async fn meaning_status(
    state: State<'_, AppState>,
    project: ProjectId,
) -> CmdResult<MeaningStatus> {
    let meaning = state.meaning.clone();
    off_thread(move || Ok(meaning.status(project)?)).await
}

/// Makes a model the project's. Nothing is sent.
#[tauri::command]
pub async fn choose_meaning_model(
    app: tauri::AppHandle,
    project: ProjectId,
    provider: ProviderId,
    model: String,
) -> CmdResult<SpaceChoice> {
    super::with_state(app, move |state| {
        Ok(state.meaning.choose(project, &provider, &model)?)
    })
    .await
}

/// Records the researcher's consent to send the project's text, and then its questions, to its
/// model's provider.
#[tauri::command]
pub async fn consent_meaning(app: tauri::AppHandle, project: ProjectId) -> CmdResult<()> {
    super::with_state(app, move |state| Ok(state.meaning.consent(project)?)).await
}

/// Starts preparing the project's text: refused at once without a model, its consent, its key
/// or its download; otherwise it runs on, batch by batch, telling the interface.
#[tauri::command]
pub async fn prepare_meaning(app: tauri::AppHandle, project: ProjectId) -> CmdResult<()> {
    super::with_state(app, move |state| {
    let ready = state.meaning.check(project)?;
    let meaning = state.meaning.clone();
    tauri::async_runtime::spawn(async move {
        if let Err(e) = meaning.run(ready).await {
            tracing::warn!(project = %project, error = %e, "preparation for the search by meaning stopped");
        }
    });
    Ok(())
})
    .await
}

/// Starts preparing the project's images, audio and video for multimodal search by meaning
/// (#475): refused at once if the model does not support media or its multimodal projector is not
/// downloaded yet.
#[tauri::command]
pub async fn prepare_meaning_media(app: tauri::AppHandle, project: ProjectId) -> CmdResult<()> {
    super::with_state(app, move |state| {
    let ready = state.meaning.check_media(project)?;
    let meaning = state.meaning.clone();
    tauri::async_runtime::spawn(async move {
        if let Err(e) = meaning.run_media(ready).await {
            tracing::warn!(project = %project, error = %e, "multimodal preparation for the search by meaning stopped");
        }
    });
    Ok(())
})
    .await
}

/// Pauses the preparation after the batch in flight; what was embedded is kept.
#[tauri::command]
pub fn pause_meaning(state: State<'_, AppState>, project: ProjectId) {
    state.meaning.pause(project);
}

/// Cancels the preparation after the batch in flight; what was embedded is kept.
#[tauri::command]
pub fn cancel_meaning(state: State<'_, AppState>, project: ProjectId) {
    state.meaning.cancel(project);
}

/// Removes the vectors one model made of the project's documents.
#[tauri::command]
pub async fn remove_meaning_space(
    state: State<'_, AppState>,
    project: ProjectId,
    space: EmbeddingSpace,
) -> CmdResult<()> {
    let meaning = state.meaning.clone();
    off_thread(move || Ok(meaning.remove_space(project, &space)?)).await
}

/// Searches the project by meaning: the question embedded by its model, then compared with
/// every chunk prepared.
#[tauri::command]
pub async fn meaning_search(
    state: State<'_, AppState>,
    project: ProjectId,
    request: MeaningRequest,
) -> CmdResult<MeaningView> {
    let meaning = state.meaning.clone();
    Ok(meaning.search(project, request).await?)
}

/// The map of the project's documents.
#[tauri::command]
pub async fn meaning_map(state: State<'_, AppState>, project: ProjectId) -> CmdResult<MapView> {
    let meaning = state.meaning.clone();
    off_thread(move || Ok(meaning.map(project)?)).await
}

/// The documents most like one of the project's.
#[tauri::command]
pub async fn meaning_neighbours(
    state: State<'_, AppState>,
    project: ProjectId,
    document: DocumentId,
) -> CmdResult<Vec<Neighbour>> {
    let meaning = state.meaning.clone();
    off_thread(move || Ok(meaning.neighbours(project, document)?)).await
}

/// What an answer written from the passages the project's last search by meaning found would
/// send and cost (#323); refused as asking would be. Nothing is sent.
#[tauri::command]
pub async fn meaning_answer_estimate(
    state: State<'_, AppState>,
    project: ProjectId,
    ask: AnswerAsk,
) -> CmdResult<AnswerEstimate> {
    let meaning = state.meaning.clone();
    off_thread(move || Ok(meaning.answer_estimate(project, &ask)?)).await
}

/// Writes an answer from the passages the project's last search of this question found, with
/// the model chosen, through the engine. Refused without the researcher's consent to send to the
/// model's provider, and, in the engine, for a project kept on this computer when the model is
/// not on it.
#[tauri::command]
pub async fn meaning_answer(
    state: State<'_, AppState>,
    project: ProjectId,
    ask: AnswerAsk,
) -> CmdResult<ProjectAnswer> {
    state
        .engine
        .check_kept_project_provider(project, &ask.provider)?;
    super::consented(&state, &ask.provider)?;
    let meaning = state.meaning.clone();
    Ok(meaning.answer(project, ask).await?)
}

/// Stops waiting for an answer; one that still comes is kept, so asking again costs nothing.
#[tauri::command]
pub fn cancel_meaning_answer(state: State<'_, AppState>, id: String) {
    state.meaning.cancel_answer(&id);
}
