//! Offline engines' downloads: Whisper's models, as in Live Translation, Tesseract's language
//! data, one file per language, the OCR and language models, each with its encoder, and the
//! search by meaning's embedding model.

use kalamu_offline::{ModelManager, ModelStatus};
use serde::Serialize;
use tauri::State;
use ts_rs::TS;

use super::AppState;
use crate::errors::CmdResult;

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct OfflineStatus {
    /// Whisper's speech models.
    pub models: Vec<ModelStatus>,
    /// Tesseract's language data, each file with the languages it reads.
    pub language_data: Vec<ModelStatus>,
    /// The version of the Tesseract built into the app.
    pub tesseract_version: String,
    /// The OCR vision models, each counted with its image encoder.
    pub ocr_models: Vec<ModelStatus>,
    /// Whether this copy of the app carries the engine that runs them.
    pub ocr_engine: bool,
    /// Seconds a page has taken on this computer, by model, from the pages it read last, on
    /// the device that model's next page goes to.
    pub ocr_seconds_per_page: std::collections::BTreeMap<String, f32>,
    /// Where each model's next page goes: `cpu`, `metal`, `vulkan` or `opencl` (the image
    /// encoder on the graphics processor, the rest on the processor).
    pub ocr_devices: std::collections::BTreeMap<String, String>,
    /// The graphics processor Kalamu found for the OCR and language models on Windows and Linux, whether
    /// or not Settings lets them use it; `None` when there is none it can use.
    pub ocr_graphics_processor: Option<String>,
    /// The offline language models, each counted with its encoder.
    pub llm_models: Vec<ModelStatus>,
    /// Whether this copy of the app carries the programs that run them.
    pub llm_engine: bool,
    /// Where each language model's next request goes: `cpu`, `metal` or `vulkan`.
    pub llm_devices: std::collections::BTreeMap<String, String>,
    /// The embedding models of the search by meaning on this computer.
    pub embedding_models: Vec<ModelStatus>,
    /// Whether this copy of the app carries the program that runs them.
    pub embedding_engine: bool,
    /// Instruction-set extensions this processor lacks; empty when Whisper can run here.
    pub missing_cpu: Vec<String>,
}

#[tauri::command]
pub fn offline_status(state: State<'_, AppState>) -> OfflineStatus {
    status(&state)
}

/// The offline engines as they are now, for Settings and the diagnostics file.
pub(crate) fn status(state: &AppState) -> OfflineStatus {
    OfflineStatus {
        models: state.models.list(),
        language_data: state.tessdata.list(),
        tesseract_version: kalamu_offline::Tesseract::version(),
        ocr_models: state.vision.models().list(),
        ocr_engine: state.vision.available(),
        ocr_seconds_per_page: state.vision.speeds(),
        ocr_devices: state
            .vision
            .placements()
            .into_iter()
            .map(|(model, placement)| (model, placement.kind().to_owned()))
            .collect(),
        // The OCR models' graphics build, or else Whisper's helper: the one Settings choice
        // covers both.
        ocr_graphics_processor: state
            .llama
            .graphics_processor()
            .or_else(|| state.whisper.graphics_processor()),
        llm_models: state.llm.models().list(),
        llm_engine: state.llm.available(),
        llm_devices: state
            .llm
            .placements()
            .into_iter()
            .map(|(model, placement)| (model, placement.kind().to_owned()))
            .collect(),
        embedding_models: state.embedder.models().list(),
        embedding_engine: state.embedder.available(),
        missing_cpu: kalamu_offline::missing_features().to_vec(),
    }
}

/// The engine whose file `id` is: Tesseract's language data, an OCR or language model or,
/// failing those, Whisper's models, which report an unknown id.
fn manager<'a>(state: &'a AppState, id: &str) -> &'a ModelManager {
    if state.tessdata.find(id).is_some() {
        &state.tessdata
    } else if state.vision.models().find(id).is_some() {
        state.vision.models()
    } else if state.llm.models().find(id).is_some() {
        state.llm.models()
    } else if state.embedder.models().find(id).is_some() {
        state.embedder.models()
    } else {
        &state.models
    }
}

/// Returns when the download has finished, failed or been cancelled; the interface polls
/// [`offline_status`] meanwhile for the bytes received.
#[tauri::command]
pub async fn download_model(state: State<'_, AppState>, id: String) -> CmdResult<()> {
    let models = manager(&state, &id).clone();
    Ok(models.download(&id).await?)
}

#[tauri::command]
pub fn cancel_model_download(state: State<'_, AppState>) {
    state.models.cancel_download();
    state.tessdata.cancel_download();
    state.vision.models().cancel_download();
    state.llm.models().cancel_download();
    state.embedder.models().cancel_download();
}

#[tauri::command]
pub async fn remove_model(state: State<'_, AppState>, id: String) -> CmdResult<()> {
    let models = manager(&state, &id).clone();
    super::off_thread(move || Ok(models.remove(&id)?)).await
}
