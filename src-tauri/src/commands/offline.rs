//! Offline engines' downloads: Whisper's models, as in Live Translation, Tesseract's language
//! data, one file per language, the OCR and language models, each with its encoder, the
//! decision model for quick decisions on this computer, with its image encoder, and the search
//! by meaning's embedding model. Which engine a file is, and every download stopped, are
//! `kalamu_shell::offline`'s, which `kalamu-cli offline` runs too.

use kalamu_offline::{HardwareProfile, ModelStatus, ModelUsability};
use serde::Serialize;
use tauri::{Emitter, State};
use ts_rs::TS;

use super::AppState;
use crate::OFFLINE_DOWNLOAD_EVENT;
use crate::errors::CmdResult;
use kalamu_shell::offline::{cancel_downloads, graphics_choices, hardware_and_usability, manager};
use kalamu_shell::providers::Offline;

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct OfflineStatus {
    /// Whisper's speech models.
    pub models: Vec<ModelStatus>,
    /// Cohere Transcribe 2's speech models.
    pub cohere_models: Vec<ModelStatus>,
    /// GigaAM Multilingual's speech models.
    pub gigaam_models: Vec<ModelStatus>,
    /// Whether this copy of the app carries `transcribe-helper`, which runs Cohere Transcribe 2
    /// and GigaAM.
    pub transcribe_engine: bool,
    /// Offline speaker diarisation shared by the speech models.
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
    /// The non-free licence carried by Mistral 5 Nano among the offline language models: its name
    /// and where it is read.
    pub llm_licence: Licence,
    /// The decision models for quick decisions on this computer, each counted with its image
    /// encoder.
    pub decision_models: Vec<ModelStatus>,
    /// Whether this copy of the app carries the server that runs them (`llama-server`).
    pub decision_engine: bool,
    /// The decision models' licence, which the download names: its name and where it is read.
    pub decision_licence: Licence,
    /// The embedding models of the search by meaning on this computer.
    pub embedding_models: Vec<ModelStatus>,
    /// Whether this copy of the app carries the program that runs them.
    pub embedding_engine: bool,
    /// Whether something installed here can run a job without a key.
    pub can_work: bool,
    /// Instruction-set extensions this processor lacks; empty when Whisper can run here.
    pub missing_cpu: Vec<String>,
    /// Detected system memory and active graphics hardware for estimating model usability.
    pub hardware: HardwareProfile,
    /// Traffic-light usability estimate (green / yellow / red) per offline model id on this
    /// computer.
    pub model_usability: std::collections::BTreeMap<String, ModelUsability>,
}

/// A model's licence as Settings names it beside its download.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct Licence {
    pub name: String,
    pub url: String,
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

/// What [`status`] reads, taken from the app's state so it can be read on another thread: the
/// engines as both shells hold them (`kalamu_shell::providers::Offline`).
struct Engines(Offline);

impl Engines {
    fn of(state: &AppState) -> Self {
        Self(Offline {
            models: state.models.clone(),
            tessdata: state.tessdata.clone(),
            vision: state.vision.clone(),
            llm: state.llm.clone(),
            decisions: state.decisions.clone(),
            embedder: state.embedder.clone(),
            llama: state.llama.clone(),
            whisper: state.whisper.clone(),
            cohere: state.cohere.clone(),
            gigaam: state.gigaam.clone(),
            diarizer: state.diarizer.clone(),
        })
    }

    fn status(&self) -> OfflineStatus {
        let (hardware, model_usability) = hardware_and_usability(&self.0);
        OfflineStatus {
            models: self.0.models.list(),
            cohere_models: self.0.cohere.models().list(),
            gigaam_models: self.0.gigaam.models().list(),
            transcribe_engine: self.0.cohere.available(),
            diarisation_models: self.0.diarizer.models().list(),
            language_data: self.0.tessdata.list(),
            tesseract_version: kalamu_offline::Tesseract::version(),
            ocr_models: self.0.vision.models().list(),
            ocr_engine: self.0.vision.available(),
            ocr_seconds_per_page: self.0.vision.speeds(),
            ocr_devices: self
                .0
                .vision
                .placements()
                .into_iter()
                .map(|(model, placement)| (model, placement.kind().to_owned()))
                .collect(),
            // The OCR models' graphics build, or else Whisper's helper: the one Settings choice
            // covers both.
            ocr_graphics_processor: self
                .0
                .llama
                .graphics_processor()
                .or_else(|| self.0.whisper.graphics_processor()),
            graphics_processors: graphics_choices(
                self.0.llama.graphics_processors(),
                self.0.whisper.graphics_processors(),
            ),
            llm_models: self.0.llm.models().list(),
            llm_engine: self.0.llm.available(),
            llm_devices: self
                .0
                .llm
                .placements()
                .into_iter()
                .map(|(model, placement)| (model, placement.kind().to_owned()))
                .collect(),
            llm_licence: Licence {
                name: kalamu_offline::LLM_LICENCE.to_owned(),
                url: kalamu_offline::LLM_LICENCE_URL.to_owned(),
            },
            decision_models: self.0.decisions.list(),
            decision_engine: self.0.llm.decides(),
            decision_licence: Licence {
                name: kalamu_offline::DECISION_LICENCE.to_owned(),
                url: kalamu_offline::DECISION_LICENCE_URL.to_owned(),
            },
            embedding_models: self.0.embedder.models().list(),
            embedding_engine: self.0.embedder.available(),
            can_work: self.0.can_work(),
            missing_cpu: kalamu_offline::missing_features().to_vec(),
            hardware,
            model_usability,
        }
    }
}

/// How far a model's download has come, sent as [`OFFLINE_DOWNLOAD_EVENT`] while it runs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct DownloadProgress {
    /// The model asked for, as [`OfflineStatus`] lists it.
    pub id: String,
    /// The bytes received so far, the file it needs first counted, as
    /// [`ModelStatus::downloaded_bytes`] counts them.
    #[ts(type = "number")]
    pub downloaded_bytes: u64,
}

/// How often a download says how far it has come.
const DOWNLOAD_SAID_EVERY: std::time::Duration = std::time::Duration::from_millis(500);

/// Returns when the download has finished, failed or been cancelled. Meanwhile the bytes
/// received are sent to the interface twice a second ([`OFFLINE_DOWNLOAD_EVENT`]), read from
/// memory: the interface need not ask for the whole offline status, which lists every
/// engine's folder, to move one figure.
#[tauri::command]
pub async fn download_model(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> CmdResult<()> {
    let models = manager(&Engines::of(&state).0, &id).clone();
    let (said, of) = (models.clone(), id.clone());
    let saying = tauri::async_runtime::spawn(async move {
        let mut last = None;
        loop {
            tokio::time::sleep(DOWNLOAD_SAID_EVERY).await;
            let received = said.receiving(&of);
            if let Some(downloaded_bytes) = received.filter(|_| received != last) {
                let _ = app.emit(
                    OFFLINE_DOWNLOAD_EVENT,
                    DownloadProgress {
                        id: of.clone(),
                        downloaded_bytes,
                    },
                );
            }
            last = received;
        }
    });
    let ended = models.download(&id).await;
    saying.abort();
    Ok(ended?)
}

#[tauri::command]
pub fn cancel_model_download(state: State<'_, AppState>) {
    cancel_downloads(&Engines::of(&state).0);
}

#[tauri::command]
pub async fn remove_model(state: State<'_, AppState>, id: String) -> CmdResult<()> {
    let models = manager(&Engines::of(&state).0, &id).clone();
    super::off_thread(move || Ok(models.remove(&id)?)).await
}
