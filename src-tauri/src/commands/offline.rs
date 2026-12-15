//! Offline engines' downloads: Whisper's models, as in Live Translation, Tesseract's language
//! data, one file per language, the OCR and language models, each with its encoder, and the
//! search by meaning's embedding model.

use std::sync::Arc;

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
    /// Cohere Transcribe 2's speech models.
    pub cohere_models: Vec<ModelStatus>,
    /// Whether this copy of the app carries `transcribe-helper`.
    pub cohere_engine: bool,
    /// Offline speaker diarisation shared by Whisper and Cohere Transcribe 2.
    pub diarisation_models: Vec<ModelStatus>,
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
    /// The graphics processor the OCR and language models run on, on Windows and Linux: the
    /// one chosen in Settings when they can use it, else the one Kalamu chose; whether or not
    /// Settings lets them use it. `None` when there is none it can use.
    pub ocr_graphics_processor: Option<String>,
    /// The graphics processors the researcher may choose among in Settings, by name, best
    /// first (Kalamu's own order), each once: those the OCR and language models can use, then
    /// any only Whisper can. Empty when there is none, or while they are still being asked.
    pub graphics_processors: Vec<String>,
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
pub async fn offline_status(state: State<'_, AppState>) -> CmdResult<OfflineStatus> {
    let engines = Engines::of(&state);
    // Listing the models reads their folders: off the window's thread.
    super::off_thread(move || Ok(engines.status())).await
}

/// The offline engines as they are now, for Settings and the diagnostics file.
pub(crate) fn status(state: &AppState) -> OfflineStatus {
    Engines::of(state).status()
}

/// What [`status`] reads, taken from the app's state so it can be read on another thread.
struct Engines {
    models: ModelManager,
    tessdata: ModelManager,
    vision: Arc<kalamu_offline::Vision>,
    llm: Arc<kalamu_offline::LocalLlm>,
    embedder: Arc<kalamu_offline::LocalEmbedder>,
    llama: Arc<kalamu_offline::LlamaHost>,
    whisper: Arc<kalamu_offline::Whisper>,
    cohere: Arc<kalamu_offline::CohereTranscribe>,
    diarizer: Arc<kalamu_offline::Diarizer>,
}

impl Engines {
    fn of(state: &AppState) -> Self {
        Self {
            models: state.models.clone(),
            tessdata: state.tessdata.clone(),
            vision: state.vision.clone(),
            llm: state.llm.clone(),
            embedder: state.embedder.clone(),
            llama: state.llama.clone(),
            whisper: state.whisper.clone(),
            cohere: state.cohere.clone(),
            diarizer: state.diarizer.clone(),
        }
    }

    fn status(&self) -> OfflineStatus {
        OfflineStatus {
            models: self.models.list(),
            cohere_models: self.cohere.models().list(),
            cohere_engine: self.cohere.available(),
            diarisation_models: self.diarizer.models().list(),
            language_data: self.tessdata.list(),
            tesseract_version: kalamu_offline::Tesseract::version(),
            ocr_models: self.vision.models().list(),
            ocr_engine: self.vision.available(),
            ocr_seconds_per_page: self.vision.speeds(),
            ocr_devices: self
                .vision
                .placements()
                .into_iter()
                .map(|(model, placement)| (model, placement.kind().to_owned()))
                .collect(),
            // The OCR models' graphics build, or else Whisper's helper: the one Settings choice
            // covers both.
            ocr_graphics_processor: self
                .llama
                .graphics_processor()
                .or_else(|| self.whisper.graphics_processor()),
            graphics_processors: choices(
                self.llama.graphics_processors(),
                self.whisper.graphics_processors(),
            ),
            llm_models: self.llm.models().list(),
            llm_engine: self.llm.available(),
            llm_devices: self
                .llm
                .placements()
                .into_iter()
                .map(|(model, placement)| (model, placement.kind().to_owned()))
                .collect(),
            embedding_models: self.embedder.models().list(),
            embedding_engine: self.embedder.available(),
            missing_cpu: kalamu_offline::missing_features().to_vec(),
        }
    }
}

/// The graphics processors Settings offers: the llama.cpp builds' in their order, then those
/// only Whisper's helper lists, each name once.
fn choices(llama: Vec<String>, whisper: Vec<String>) -> Vec<String> {
    let mut names = llama;
    for name in whisper {
        if !names.iter().any(|n| n.eq_ignore_ascii_case(&name)) {
            names.push(name);
        }
    }
    names
}

/// The engine whose file `id` is: Tesseract's language data, an OCR or language model or,
/// failing those, Whisper's models, which report an unknown id.
fn manager<'a>(state: &'a AppState, id: &str) -> &'a ModelManager {
    if state.tessdata.find(id).is_some() {
        &state.tessdata
    } else if state.cohere.models().find(id).is_some() {
        state.cohere.models()
    } else if state.diarizer.models().find(id).is_some() {
        state.diarizer.models()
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
    state.cohere.models().cancel_download();
    state.diarizer.models().cancel_download();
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_graphics_processor_is_offered_once_in_kalamu_s_order() {
        let names = |list: &[&str]| list.iter().map(|&n| n.to_owned()).collect::<Vec<_>>();
        assert_eq!(
            choices(
                names(&["NVIDIA GeForce RTX 4070", "AMD Radeon RX 6600"]),
                names(&[
                    "NVIDIA GeForce RTX 4070",
                    "AMD Radeon RX 6600",
                    "Intel(R) Arc(TM) A380 Graphics"
                ]),
            ),
            names(&[
                "NVIDIA GeForce RTX 4070",
                "AMD Radeon RX 6600",
                "Intel(R) Arc(TM) A380 Graphics"
            ])
        );
        assert_eq!(
            choices(Vec::new(), names(&["AMD Radeon RX 6600"])),
            names(&["AMD Radeon RX 6600"])
        );
        assert!(choices(Vec::new(), Vec::new()).is_empty());
    }
}
