//! Transcripts imported from subtitle files (#674): the files looked at, imported as a finished
//! job, and paired with the recordings they were made of. `kalamu-cli transcripts` does the same
//! through the engine. No model is asked, nothing is sent and no file is changed.

use std::path::Path;

use kalamu_core::{Job, JobId, SourceId};
use kalamu_engine::{CaptionsImport, CaptionsLook, PairedRecording, RecordingLook};
use tauri::AppHandle;

use super::with_state;
use crate::errors::CmdResult;

/// What each of these subtitle files holds, for the researcher to check before importing them,
/// and the recording that lies beside each.
#[tauri::command]
pub async fn look_at_captions(app: AppHandle, paths: Vec<String>) -> CmdResult<Vec<CaptionsLook>> {
    with_state(app, move |state| {
        // Dropped or chosen: read again when they are imported, the app closed meanwhile or not.
        state.grants.keep(&paths);
        Ok(state.engine.look_at_captions(&paths))
    })
    .await
}

/// A recording chosen for a transcript whose last subtitle ends at `subtitles_ms`: how long it
/// is, and whether it may be another one's.
#[tauri::command]
pub async fn look_at_recording(
    app: AppHandle,
    path: String,
    subtitles_ms: u64,
) -> CmdResult<RecordingLook> {
    with_state(app, move |state| {
        state.grants.keep(std::slice::from_ref(&path));
        Ok(state
            .engine
            .look_at_recording(Path::new(&path), subtitles_ms)?)
    })
    .await
}

/// Imports subtitle files as one finished job: all of them, or none.
#[tauri::command]
pub async fn import_captions(app: AppHandle, import: CaptionsImport) -> CmdResult<Job> {
    with_state(app, move |state| {
        Ok(state.engine.import_captions(import)?)
    })
    .await
}

/// The recordings a job's imported transcripts are paired with.
#[tauri::command]
pub async fn paired_recordings(app: AppHandle, job_id: JobId) -> CmdResult<Vec<PairedRecording>> {
    with_state(app, move |state| {
        Ok(state.engine.paired_recordings(job_id)?)
    })
    .await
}

/// Pairs a recording with an imported transcript, in place of any other; none takes it away.
#[tauri::command]
pub async fn pair_recording(
    app: AppHandle,
    job_id: JobId,
    source_id: SourceId,
    recording: Option<String>,
) -> CmdResult<Option<RecordingLook>> {
    with_state(app, move |state| {
        if let Some(path) = &recording {
            state.grants.keep(std::slice::from_ref(path));
        }
        let recording = recording.as_deref().map(Path::new);
        Ok(state.engine.pair_recording(job_id, source_id, recording)?)
    })
    .await
}
