//! A table of contents' document units (#50): made from its entries, corrected, and read,
//! analysed or exported one by one.

use std::path::Path;

use kalamu_core::{DocumentUnit, JobId, SetupId, SourceFile, SourceId, UnitId};
use kalamu_engine::{SeedReport, UnitEdit, UnitsView};
use tauri::State;

use super::AppState;
use crate::errors::CmdResult;

#[tauri::command]
pub async fn units_view(
    app: tauri::AppHandle,
    job_id: JobId,
    setup_id: SetupId,
    source_id: SourceId,
) -> CmdResult<UnitsView> {
    super::with_state(app, move |state| {
        Ok(state.engine.units_view(job_id, setup_id, source_id)?)
    })
    .await
}

/// One unit per corrected entry, once.
#[tauri::command]
pub async fn seed_units(
    app: tauri::AppHandle,
    job_id: JobId,
    setup_id: SetupId,
    source_id: SourceId,
) -> CmdResult<SeedReport> {
    super::with_state(app, move |state| {
        Ok(state.engine.seed_units(job_id, setup_id, source_id)?)
    })
    .await
}

#[tauri::command]
pub async fn save_unit(app: tauri::AppHandle, edit: UnitEdit) -> CmdResult<DocumentUnit> {
    super::with_state(app, move |state| Ok(state.engine.save_unit(edit)?)).await
}

#[tauri::command]
pub async fn delete_unit(app: tauri::AppHandle, id: UnitId) -> CmdResult<()> {
    super::with_state(app, move |state| Ok(state.engine.delete_unit(id)?)).await
}

#[tauri::command]
pub async fn join_units(
    app: tauri::AppHandle,
    first: UnitId,
    second: UnitId,
) -> CmdResult<DocumentUnit> {
    super::with_state(app, move |state| {
        Ok(state.engine.join_units(first, second)?)
    })
    .await
}

#[tauri::command]
pub async fn split_unit(
    app: tauri::AppHandle,
    id: UnitId,
    at: u32,
) -> CmdResult<[DocumentUnit; 2]> {
    super::with_state(app, move |state| Ok(state.engine.split_unit(id, at)?)).await
}

/// The units' pages frozen as PDFs, as sources for a new job to read. Cutting a large volume's
/// pages takes a while, so it runs off the window's thread.
#[tauri::command]
pub async fn unit_sources(
    state: State<'_, AppState>,
    ids: Vec<UnitId>,
) -> CmdResult<Vec<SourceFile>> {
    let engine = state.engine.clone();
    super::off_thread(move || Ok(engine.unit_sources(&ids)?)).await
}

/// Each unit's pages as a PDF in the chosen folder, with the list of them, off the window's
/// thread.
#[tauri::command]
pub async fn export_units(
    state: State<'_, AppState>,
    ids: Vec<UnitId>,
    folder: String,
) -> CmdResult<Vec<String>> {
    let engine = state.engine.clone();
    super::off_thread(move || Ok(engine.export_units(&ids, Path::new(&folder))?)).await
}
