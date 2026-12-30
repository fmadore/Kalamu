//! *Continue with the reviewed selection* (#671): the documents of a project that were kept,
//! given to a saved pipeline. Shown first, then, for the very selection shown, made into a job
//! and recorded, by `crates/shell/src/handoff.rs` as `kalamu-cli projects continue` does it; and
//! the selections that went on before, with their manifest. Nothing here sends or starts
//! anything: the interface asks for consent and starts the job as it starts any other.

use kalamu_core::{Handoff, HandoffId, HandoffSummary, JobId, ProjectId};
use kalamu_shell::decided::words;
use kalamu_shell::handoff::{
    self, HandoffAgreed, HandoffApproval, HandoffAsk, HandoffBlocker, HandoffPreview, NotApproved,
};
use tauri::{AppHandle, State};

use super::projects::{not_read, write_table};
use super::{AppState, Asked};
use crate::errors::{AppError, CmdResult, id};

/// A selection approved and refused: a project kept on this computer as everywhere else, the
/// rest shown again by the interface with what keeps it.
fn not_approved(e: NotApproved) -> AppError {
    match e {
        NotApproved::NotRead(e) => not_read(e),
        NotApproved::LeftBehind(_) => AppError::with(id::HANDOFF_LEFT_BEHIND, []),
        NotApproved::Blocked(blockers) => match blockers.into_iter().next() {
            Some(HandoffBlocker::KeptHere { project, provider }) => {
                let document = None;
                kalamu_engine::EngineError::KeptHere {
                    project,
                    provider,
                    document,
                }
                .into()
            }
            _ => AppError::with(id::HANDOFF_BLOCKED, []),
        },
    }
}

/// The selection as it stands, and what `pipeline` would make of it; `language` is the
/// interface's, the words decisions are read in.
#[tauri::command]
pub async fn handoff_preview(
    app: AppHandle,
    pipeline: String,
    ask: HandoffAsk,
    language: String,
) -> CmdResult<HandoffPreview> {
    super::with_state(app, move |state| {
        let pipeline = crate::lock(&state.pipelines).get(&pipeline)?;
        let settings = crate::lock(&state.settings).clone();
        handoff::preview(
            &state.engine,
            &state.projects,
            &settings,
            &words(&language),
            &pipeline,
            &ask,
        )
        .map_err(not_read)
    })
    .await
}

/// Makes the job of the selection the researcher approved, and records what went into it; when
/// it is no longer the one they were shown, nothing is made and it is given back as it stands.
#[tauri::command]
pub async fn approve_handoff(
    app: AppHandle,
    pipeline: String,
    ask: HandoffAsk,
    agreed: HandoffAgreed,
    language: String,
) -> CmdResult<HandoffApproval> {
    super::with_state(app, move |state| {
        let pipeline = crate::lock(&state.pipelines).get(&pipeline)?;
        let settings = crate::lock(&state.settings).clone();
        // A folder picked for the results, kept for later where a sandbox requires it.
        state.grants.keep(ask.folder.as_deref());
        handoff::approve(
            &state.engine,
            &state.projects,
            &settings,
            &words(&language),
            &pipeline,
            &ask,
            &agreed,
        )
        .map_err(not_approved)
    })
    .await
}

/// The selections of a project that went on, the last one first, without their documents.
#[tauri::command]
pub async fn handoffs(app: AppHandle, project: ProjectId) -> CmdResult<Vec<HandoffSummary>> {
    super::with_state(app, move |state| Ok(state.projects.handoffs(project)?)).await
}

/// One of them, with each of its documents.
#[tauri::command]
pub async fn handoff(app: AppHandle, id: HandoffId) -> CmdResult<Handoff> {
    super::with_state(app, move |state| Ok(state.projects.handoff(id)?)).await
}

/// The selection a job was made from, if it was made from one.
#[tauri::command]
pub async fn handoff_of_job(app: AppHandle, job: JobId) -> CmdResult<Option<HandoffSummary>> {
    super::with_state(app, move |state| Ok(state.projects.handoff_of_job(job)?)).await
}

/// Writes the manifest of a selection that went on where the researcher chose, as `.json`, with
/// `.xlsx` and `.csv` beside it: every document it was made from, with what was decided, by
/// whom, what the job read of it and as which of its sources. Returns the files written under
/// another name than the JSON's ([`super::write_table`]).
#[tauri::command]
pub async fn export_handoff(
    state: State<'_, AppState>,
    id: HandoffId,
    path: String,
) -> CmdResult<Vec<String>> {
    let projects = state.projects.clone();
    let ledger = state.exports.clone();
    super::off_thread(move || {
        let manifest = projects.selection_manifest(projects.handoff(id)?)?;
        write_table(
            std::path::Path::new(&path),
            Asked::Json(manifest.json()?),
            &manifest.table(),
            &ledger,
        )
    })
    .await
}
