//! Placed extractions imported from PAGE XML and ALTO XML (#699): looked at offline, imported
//! as a finished job, and paired with scans or a PDF now or later. `kalamu-cli ocr` calls the
//! exact same engine methods.

use std::path::{Path, PathBuf};

use kalamu_core::{Job, JobId, SourceId};
use kalamu_engine::{OcrXmlImport, OcrXmlLook, PairedScan, ScanLook};
use tauri::AppHandle;

use super::with_state;
use crate::errors::CmdResult;

/// Inspects PAGE XML and ALTO XML files offline before importing, returning each file's preview
/// (or element/line error) and any scan/PDF matched beside it.
#[tauri::command]
pub async fn look_at_ocr_xml(app: AppHandle, paths: Vec<String>) -> CmdResult<Vec<OcrXmlLook>> {
    with_state(app, move |state| {
        state.grants.keep(&paths);
        Ok(state.engine.look_at_ocr_xml(&paths))
    })
    .await
}

/// Checks candidate scan/PDF file(s) against XML page dimensions before pairing.
#[tauri::command]
pub async fn look_at_scan(
    app: AppHandle,
    paths: Vec<String>,
    xml_pages: Vec<(u32, u32)>,
) -> CmdResult<ScanLook> {
    with_state(app, move |state| {
        state.grants.keep(&paths);
        let refs: Vec<&Path> = paths.iter().map(Path::new).collect();
        Ok(state.engine.look_at_scan(&refs, &xml_pages)?)
    })
    .await
}

/// Imports PAGE XML or ALTO XML documents as one finished placed-extraction job.
#[tauri::command]
pub async fn import_ocr_xml(app: AppHandle, import: OcrXmlImport) -> CmdResult<Job> {
    with_state(app, move |state| Ok(state.engine.import_ocr_xml(import)?)).await
}

/// Returns all imported PAGE/ALTO XML sources in `job_id` that currently have a paired scan/PDF.
#[tauri::command]
pub async fn paired_scans(app: AppHandle, job_id: JobId) -> CmdResult<Vec<PairedScan>> {
    with_state(app, move |state| Ok(state.engine.paired_scans(job_id)?)).await
}

/// Pairs scan/PDF file(s) with an imported PAGE/ALTO XML source (or removes pairing when empty).
#[tauri::command]
pub async fn pair_scan(
    app: AppHandle,
    job_id: JobId,
    source_id: SourceId,
    scans: Option<Vec<String>>,
) -> CmdResult<Option<ScanLook>> {
    with_state(app, move |state| {
        if let Some(paths) = &scans {
            state.grants.keep(paths);
        }
        let paths: Option<Vec<PathBuf>> =
            scans.map(|list| list.into_iter().map(PathBuf::from).collect());
        let paired = state
            .engine
            .pair_scan(job_id, source_id, paths.as_deref())?;
        // Clear any cached preview for this source so the newly paired (or removed) scan shows at once.
        let mut preview = crate::lock(&state.preview);
        if preview.as_ref().is_some_and(|(id, _)| *id == source_id) {
            *preview = None;
        }
        Ok(paired)
    })
    .await
}
