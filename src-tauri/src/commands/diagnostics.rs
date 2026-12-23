//! Settings › About › Save a diagnostics file… (#289): one zip the researcher may attach to a
//! report, with the last days' logs, `panic.log`, the versions, the engines installed and the
//! settings. Kalamu sends nothing. What goes in and how every line is cut down are
//! `kalamu_diagnostics`'s, tested there; what both shells gather alike is
//! `kalamu_shell::diagnostics`'s, which `kalamu-cli diagnostics` uses too; this adds what only the
//! app knows (its webview, its offline engines) and writes the zip where the researcher chose.
//! The interface lists what the file holds before it is saved, from the same preparation as the
//! zip. The saved servers are asked what they hold in memory ([`super::servers_running`],
//! #375) before the file is prepared.

use std::sync::Arc;

use super::offline::OfflineEngine;
use kalamu_diagnostics::DiagnosticsEntry;
use kalamu_offline::ModelStatus;
use tauri::{AppHandle, Manager, State};

use super::AppState;
use crate::errors::{AppError, CmdResult, id};
use crate::platform;
use kalamu_shell::diagnostics as shared;

/// What the file holds, as the interface lists it before saving.
#[tauri::command]
pub async fn diagnostics_contents(
    app: AppHandle,
    state: State<'_, AppState>,
) -> CmdResult<Vec<DiagnosticsEntry>> {
    let mut gathered = Gathered::now(&app, &state);
    gathered.servers = super::servers_running::asked(&state).await;
    super::off_thread(move || Ok(kalamu_diagnostics::prepare(&gathered.inputs()).entries())).await
}

/// Writes the file at `path`, chosen in the save dialog, and returns what it holds.
#[tauri::command]
pub async fn save_diagnostics(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
) -> CmdResult<Vec<DiagnosticsEntry>> {
    let mut gathered = Gathered::now(&app, &state);
    gathered.servers = super::servers_running::asked(&state).await;
    super::off_thread(move || {
        let entries = shared::save(&gathered.inputs(), std::path::Path::new(&path))
            .map_err(|e| AppError::new(id::FILE, e))?;
        tracing::info!("diagnostics file saved");
        Ok(entries)
    })
    .await
}

/// What is read on the window's thread, quickly; the programs asked for their versions and the
/// logs read from disk wait for [`Gathered::inputs`], off it.
struct Gathered {
    shared: shared::Gathered,
    ffmpeg: Option<kalamu_media::Ffmpeg>,
    llama: Arc<kalamu_offline::LlamaHost>,
    /// What the saved servers said they hold in memory, asked after the rest.
    servers: Vec<kalamu_diagnostics::ServerRunning>,
}

impl Gathered {
    fn now(app: &AppHandle, state: &AppState) -> Self {
        let settings = crate::lock(&state.settings).clone();
        let servers = crate::lock(&state.servers).clone();
        let offline = super::offline::status(state);
        let home = app.path().home_dir().ok();
        let mut shared = shared::Gathered::new(
            state.paths.logs.clone(),
            &settings,
            &servers,
            home.as_deref(),
        );

        let installed = |models: &[ModelStatus]| -> Vec<String> {
            models
                .iter()
                .filter(|m| m.installed)
                .map(|m| m.id.clone())
                .collect()
        };
        // By engine: whether this copy carries its program, and the ids of what is downloaded.
        let by_engine = |of: &dyn Fn(&OfflineEngine) -> serde_json::Value| {
            offline
                .engines
                .iter()
                .map(|engine| (engine.name.to_string(), of(engine)))
                .collect::<serde_json::Map<_, _>>()
        };
        let available = by_engine(&|engine| engine.available.into());
        let models = by_engine(&|engine| installed(&engine.models).into());
        let mut put = |key: &str, value: serde_json::Value| shared.put(key, value);
        put("copy", platform::copy_source().into());
        put("webview", tauri::webview_version().ok().into());
        put("tesseract", offline.tesseract_version.clone().into());
        put(
            "graphics_processor",
            offline.ocr_graphics_processor.clone().into(),
        );
        put(
            "whisper_graphics_processor",
            state.offline.whisper.graphics_processor().into(),
        );
        put(
            "graphics_processors",
            offline.graphics_processors.clone().into(),
        );
        put(
            "engines",
            serde_json::json!({
                "available": available,
                "installed": models,
                "ocr_devices": offline.ocr_devices,
                "ocr_seconds_per_page": offline.ocr_seconds_per_page,
                "language_model_devices": offline.llm_devices,
                "missing_processor_features": offline.missing_cpu,
            }),
        );

        Self {
            shared,
            ffmpeg: state.engine.ffmpeg().cloned(),
            llama: state.offline.llama.clone(),
            servers: Vec::new(),
        }
    }

    /// Everything the file is made from, once the slower parts are read.
    fn inputs(&self) -> kalamu_diagnostics::Inputs {
        let mut inputs = self.shared.inputs(|about| {
            about.insert(
                "ffmpeg".into(),
                self.ffmpeg.as_ref().and_then(|f| f.version()).into(),
            );
            about.insert(
                "llama_cpp".into(),
                self.llama
                    .available()
                    .then(|| self.llama.version().to_owned())
                    .into(),
            );
        });
        inputs.servers = self.servers.clone();
        inputs
    }
}
