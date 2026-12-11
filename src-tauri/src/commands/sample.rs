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
pub async fn rest_estimate(
    state: State<'_, AppState>,
    job: JobId,
    setup: SetupId,
) -> CmdResult<RestEstimate> {
    let engine = state.engine.clone();
    off_thread(move || Ok(engine.rest_estimate(job, setup)?)).await
}

/// The job that reads every page of the sample `job`'s documents with its set-up `setup`,
/// named `name`; not started.
#[tauri::command]
pub async fn rest_of_sample(
    state: State<'_, AppState>,
    job: JobId,
    setup: SetupId,
    name: String,
) -> CmdResult<Job> {
    let engine = state.engine.clone();
    let (sample, providers) = off_thread(move || {
        let sample = engine.job(job)?;
        let providers: Vec<ProviderId> = sample
            .setups
            .iter()
            .find(|s| s.id == setup)
            .map(|chosen| {
                std::iter::once(chosen.provider.clone())
                    .chain(chosen.merge.as_ref().map(|m| m.provider.clone()))
                    .collect()
            })
            .unwrap_or_default();
        if !providers.is_empty() {
            engine.check_kept_from_job(job, None, &providers)?;
        }
        Ok((sample, providers))
    })
    .await?;
    for provider in &providers {
        super::consented(&state, provider)?;
    }
    let engine = state.engine.clone();
    let projects = state.projects.clone();
    off_thread(move || {
        let made = engine.rest_of_sample(job, setup, name)?;
        join_projects(&projects, &sample, &made);
        Ok(made)
    })
    .await
}

/// The job that reads the sample `job`'s pages again with its set-ups and with `model` of
/// `provider` beside them, named `name`; not started.
#[tauri::command]
pub async fn compare_sample(
    state: State<'_, AppState>,
    job: JobId,
    provider: ProviderId,
    model: String,
    name: String,
) -> CmdResult<Job> {
    let engine = state.engine.clone();
    let check_provider = provider.clone();
    off_thread(move || {
        engine.check_kept_from_job(job, None, std::slice::from_ref(&check_provider))?;
        Ok(())
    })
    .await?;
    super::consented(&state, &provider)?;
    let engine = state.engine.clone();
    let projects = state.projects.clone();
    off_thread(move || {
        let sample = engine.job(job)?;
        let made = engine.compare_sample(job, provider, model, name)?;
        join_projects(&projects, &sample, &made);
        Ok(made)
    })
    .await
}

/// A comparison of the finished job `request.job` with another model, or the same one asked
/// otherwise, on the documents chosen; not started. The earlier job's corrections and reviewed
/// pages on them are frozen as its reference.
#[tauri::command]
pub async fn compare_job(state: State<'_, AppState>, request: CompareRequest) -> CmdResult<Job> {
    let engine = state.engine.clone();
    let check_job = request.job;
    let check_sources = request.sources.clone();
    let check_provider = request.provider.clone();
    off_thread(move || {
        engine.check_kept_from_job(
            check_job,
            check_sources.as_deref(),
            std::slice::from_ref(&check_provider),
        )?;
        Ok(())
    })
    .await?;
    super::consented(&state, &request.provider)?;
    let engine = state.engine.clone();
    let projects = state.projects.clone();
    off_thread(move || {
        let earlier = engine.job(request.job)?;
        let made = engine.compare_job(request)?;
        join_projects(&projects, &earlier, &made);
        Ok(made)
    })
    .await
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
fn join_projects(projects_svc: &kalamu_projects::Projects, from: &Job, made: &Job) {
    let mut projects = Vec::new();
    for source in &made.sources {
        let Ok(documents) = projects_svc.documents(from.id, source.id) else {
            continue;
        };
        for document in documents {
            if !projects.contains(&document.project_id) {
                projects.push(document.project_id);
            }
        }
    }
    for project in projects {
        if let Err(e) = projects_svc.link_job(project, made.id, None) {
            tracing::warn!(job = %made.id, error = %e, "the job made from an earlier one joined no project");
        }
    }
}
