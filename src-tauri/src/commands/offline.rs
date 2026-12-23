//! Offline engines' downloads: Whisper's models, as in Live Translation, Tesseract's language
//! data, one file per language, the OCR and language models, each with its encoder, the
//! decision model for quick decisions on this computer, with its image encoder, and the search
//! by meaning's embedding model. Which engine a file is, and every download stopped, are
//! `kalamu_shell::offline`'s, which `kalamu-cli offline` runs too.

use kalamu_core::Task;
use kalamu_offline::{EngineName, HardwareProfile, ModelStatus, ModelUsability};
use serde::Serialize;
use tauri::{Emitter, State};
use ts_rs::TS;

use super::AppState;
use crate::OFFLINE_DOWNLOAD_EVENT;
use crate::errors::CmdResult;
use kalamu_shell::offline::{
    cancel_downloads, engines, graphics_choices, hardware_and_usability, manager,
};
use kalamu_shell::providers::Offline;

/// One engine inside Kalamu, as `kalamu_shell::offline::engines` lists it.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct OfflineEngine {
    pub name: EngineName,
    /// The task Settings lists it under, if it runs one.
    pub task: Option<Task>,
    /// Whether this copy of the app carries the program it runs with.
    pub available: bool,
    /// Its models, each counted with its encoder; for Tesseract its language data, each file
    /// with the languages it reads.
    pub models: Vec<ModelStatus>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct OfflineStatus {
    /// Every engine, in the order Settings lists them.
    pub engines: Vec<OfflineEngine>,
    /// The version of the Tesseract built into the app.
    pub tesseract_version: String,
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
    /// Where each language model's next request goes: `cpu`, `metal` or `vulkan`.
    pub llm_devices: std::collections::BTreeMap<String, String>,
    /// The non-free licence carried by Mistral 5 Nano among the offline language models: its name
    /// and where it is read.
    pub llm_licence: Licence,
    /// The decision models' licence, which the download names: its name and where it is read.
    pub decision_licence: Licence,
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
    let offline = state.offline.clone();
    // Listing the models reads their folders: off the window's thread.
    super::off_thread(move || Ok(read(&offline))).await
}

/// The offline engines as they are now, for Settings and the diagnostics file.
pub(crate) fn status(state: &AppState) -> OfflineStatus {
    read(&state.offline)
}

/// What Settings shows of `offline`; it reads the models' folders.
fn read(offline: &Offline) -> OfflineStatus {
    let (hardware, model_usability) = hardware_and_usability(offline);
    OfflineStatus {
        engines: engines(offline)
            .into_iter()
            .map(|engine| OfflineEngine {
                name: engine.name,
                task: engine.name.task(),
                available: engine.available,
                models: engine.models.list(),
            })
            .collect(),
        tesseract_version: kalamu_offline::Tesseract::version(),
        ocr_seconds_per_page: offline.vision.speeds(),
        ocr_devices: offline
            .vision
            .placements()
            .into_iter()
            .map(|(model, placement)| (model, placement.kind().to_owned()))
            .collect(),
        // The OCR models' graphics build, or else Whisper's helper: the one Settings choice
        // covers both.
        ocr_graphics_processor: offline
            .llama
            .graphics_processor()
            .or_else(|| offline.whisper.graphics_processor()),
        graphics_processors: graphics_choices(
            offline.llama.graphics_processors(),
            offline.whisper.graphics_processors(),
        ),
        llm_devices: offline
            .llm
            .placements()
            .into_iter()
            .map(|(model, placement)| (model, placement.kind().to_owned()))
            .collect(),
        llm_licence: Licence {
            name: kalamu_offline::LLM_LICENCE.to_owned(),
            url: kalamu_offline::LLM_LICENCE_URL.to_owned(),
        },
        decision_licence: Licence {
            name: kalamu_offline::DECISION_LICENCE.to_owned(),
            url: kalamu_offline::DECISION_LICENCE_URL.to_owned(),
        },
        can_work: offline.can_work(),
        missing_cpu: kalamu_offline::missing_features().to_vec(),
        hardware,
        model_usability,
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
    let models = manager(&state.offline, &id).clone();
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
    cancel_downloads(&state.offline);
}

#[tauri::command]
pub async fn remove_model(state: State<'_, AppState>, id: String) -> CmdResult<()> {
    let models = manager(&state.offline, &id).clone();
    super::off_thread(move || Ok(models.remove(&id)?)).await
}
