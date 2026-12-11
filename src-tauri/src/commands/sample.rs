//! After a sample (#215): the rest of its documents with one of its set-ups, and another model
//! on its pages; and from any finished job (#361), another model, or the same one asked
//! otherwise, on its documents or some of them. The engine makes each job from the earlier one
//! ([`kalamu_engine::Engine`]'s `rest_of_sample`, `compare_sample` and `compare_job`); each
//! joins the projects the documents it reads are in, and the interface starts it as it starts
//! any job.

use kalamu_core::{Job, JobId, ProviderId, SetupId, SourceDocuments};
use kalamu_engine::{CompareEstimate, CompareRequest, RestEstimate, ReviewedSource};
use tauri::State;

use super::{AppState, off_thread};
use crate::errors::CmdResult;

/// What reading every page with the sample's set-up `setup` would cost, the pages it read
/// taken from the cache.
#[tauri::command]
pub fn rest_estimate(
    state: State<'_, AppState>,
    job: JobId,
    setup: SetupId,
) -> CmdResult<RestEstimate> {
    Ok(state.engine.rest_estimate(job, setup)?)
}

/// The job that reads every page of the sample `job`'s documents with its set-up `setup`,
/// named `name`; not started.
#[tauri::command]
pub fn rest_of_sample(
    state: State<'_, AppState>,
    job: JobId,
    setup: SetupId,
    name: String,
) -> CmdResult<Job> {
    let sample = state.engine.job(job)?;
    if let Some(chosen) = sample.setups.iter().find(|s| s.id == setup) {
        let providers: Vec<_> = std::iter::once(chosen.provider.clone())
            .chain(chosen.merge.as_ref().map(|m| m.provider.clone()))
            .collect();
        state.engine.check_kept_from_job(job, None, &providers)?;
        for provider in &providers {
            super::consented(&state, provider)?;
        }
    }
    let made = state.engine.rest_of_sample(job, setup, name)?;
    join_projects(&state, &sample, &made);
    Ok(made)
}

/// The job that reads the sample `job`'s pages again with its set-ups and with `model` of
/// `provider` beside them, named `name`; not started.
#[tauri::command]
pub fn compare_sample(
    state: State<'_, AppState>,
    job: JobId,
    provider: ProviderId,
    model: String,
    name: String,
) -> CmdResult<Job> {
    state
        .engine
        .check_kept_from_job(job, None, std::slice::from_ref(&provider))?;
    super::consented(&state, &provider)?;
    let sample = state.engine.job(job)?;
    let made = state.engine.compare_sample(job, provider, model, name)?;
    join_projects(&state, &sample, &made);
    Ok(made)
}

/// A comparison of the finished job `request.job` with another model, or the same one asked
/// otherwise, on the documents chosen; not started. The earlier job's corrections and reviewed
/// pages on them are frozen as its reference.
#[tauri::command]
pub fn compare_job(state: State<'_, AppState>, request: CompareRequest) -> CmdResult<Job> {
    state.engine.check_kept_from_job(
        request.job,
        request.sources.as_deref(),
        std::slice::from_ref(&request.provider),
    )?;
    super::consented(&state, &request.provider)?;
    let earlier = state.engine.job(request.job)?;
    let made = state.engine.compare_job(request)?;
    join_projects(&state, &earlier, &made);
    Ok(made)
}

/// What the comparison asked would cost: the new set-up alone, and how many of the earlier
/// set-ups' pieces come from the cache.
#[tauri::command]
pub async fn compare_estimate(
    state: State<'_, AppState>,
    request: CompareRequest,
) -> CmdResult<CompareEstimate> {
    let engine = state.engine.clone();
    off_thread(move || Ok(engine.compare_estimate(&request)?)).await
}

/// The documents of the finished job `job` with a page corrected or marked reviewed, and how
/// many: what a comparison made from it is scored on.
#[tauri::command]
pub async fn reviewed_sources(
    state: State<'_, AppState>,
    job: JobId,
) -> CmdResult<Vec<ReviewedSource>> {
    let engine = state.engine.clone();
    off_thread(move || Ok(engine.reviewed_sources(job)?)).await
}

/// Links `made` to every project its files are documents of in the job it was made from, as a
/// job started from the project is: its files are the same documents. A link that fails leaves
/// the job as it is, to be added from its menu.
fn join_projects(state: &AppState, from: &Job, made: &Job) {
    let mut projects = Vec::new();
    for source in &made.sources {
        let Ok(documents) = state.projects.documents(from.id, source.id) else {
            continue;
        };
        for document in documents {
            if !projects.contains(&document.project_id) {
                projects.push(document.project_id);
            }
        }
    }
    for project in projects {
        if let Err(e) = state.projects.link_job(project, made.id, None) {
            tracing::warn!(job = %made.id, error = %e, "the job made from an earlier one joined no project");
        }
    }
}
