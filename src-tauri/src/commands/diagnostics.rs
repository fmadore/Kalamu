//! Settings › About › Save a diagnostics file… (#289): one zip the researcher may attach to a
//! report, with the last days' logs, `panic.log`, the versions, the engines installed and the
//! settings. Kalamu sends nothing. What goes in and how every line is cut down are
//! `kalamu_diagnostics`'s, tested there; this gathers it and writes the zip where the
//! researcher chose. The interface lists what the file holds before it is saved, from the same
//! preparation as the zip. The saved servers are asked what they hold in memory
//! ([`super::servers_running`], #375) before the file is prepared.

use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::sync::Arc;

use kalamu_diagnostics::{DiagnosticsEntry, Inputs, NamedText};
use kalamu_offline::ModelStatus;
use tauri::{AppHandle, Manager, State};

use super::AppState;
use crate::errors::{AppError, CmdResult, id};
use crate::platform;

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
        let prepared = kalamu_diagnostics::prepare(&gathered.inputs());
        let mut zip = std::io::Cursor::new(Vec::new());
        prepared
            .write(&mut zip)
            .map_err(|e| AppError::new(id::FILE, e))?;
        // Written straight to the file chosen: the Mac App Store's build may write that file
        // alone, not a temporary one beside it.
        std::fs::write(&path, zip.into_inner()).map_err(|e| AppError::new(id::FILE, e))?;
        tracing::info!("diagnostics file saved");
        Ok(prepared.entries())
    })
    .await
}

/// What is read on the window's thread, quickly; the programs asked for their versions and the
/// logs read from disk wait for [`Gathered::inputs`], off it.
struct Gathered {
    logs: PathBuf,
    about: serde_json::Map<String, serde_json::Value>,
    settings: serde_json::Value,
    private: Vec<String>,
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

        // The user name, as the system and the home folder give it, and each server's name and
        // address: taken out wherever a line still holds them.
        let mut private: Vec<String> = ["USERNAME", "USER"]
            .iter()
            .filter_map(|name| std::env::var(name).ok())
            .collect();
        if let Some(home) = app
            .path()
            .home_dir()
            .ok()
            .and_then(|home| home.file_name().map(|n| n.to_string_lossy().into_owned()))
        {
            private.push(home);
        }
        for server in &servers.servers {
            private.push(server.name.clone());
            private.push(server.address.clone());
            private.push(kalamu_core::address::host_of(&server.address));
        }

        let installed = |models: &[ModelStatus]| -> Vec<String> {
            models
                .iter()
                .filter(|m| m.installed)
                .map(|m| m.id.clone())
                .collect()
        };
        let mut about = serde_json::Map::new();
        let mut put = |key: &str, value: serde_json::Value| {
            about.insert(key.to_owned(), value);
        };
        put(
            "created",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or_default()
                .into(),
        );
        put("app", env!("CARGO_PKG_VERSION").into());
        put("build", std::env::consts::ARCH.into());
        put("copy", platform::copy_source().into());
        put("webview", tauri::webview_version().ok().into());
        put("tesseract", offline.tesseract_version.clone().into());
        put(
            "graphics_processor",
            offline.ocr_graphics_processor.clone().into(),
        );
        put(
            "whisper_graphics_processor",
            state.whisper.graphics_processor().into(),
        );
        put(
            "graphics_processors",
            offline.graphics_processors.clone().into(),
        );
        put(
            "graphics_processor_chosen",
            settings.graphics_processor.clone().into(),
        );
        put(
            "engines",
            serde_json::json!({
                "whisper_models": installed(&offline.models),
                "cohere_engine": offline.cohere_engine,
                "cohere_models": installed(&offline.cohere_models),
                "diarisation_models": installed(&offline.diarisation_models),
                "language_data": installed(&offline.language_data),
                "ocr_engine": offline.ocr_engine,
                "ocr_models": installed(&offline.ocr_models),
                "ocr_devices": offline.ocr_devices,
                "ocr_seconds_per_page": offline.ocr_seconds_per_page,
                "language_model_engine": offline.llm_engine,
                "language_models": installed(&offline.llm_models),
                "language_model_devices": offline.llm_devices,
                "embedding_engine": offline.embedding_engine,
                "embedding_models": installed(&offline.embedding_models),
                "missing_processor_features": offline.missing_cpu,
            }),
        );
        // How many servers of the researcher's own and what each does, never their names or
        // addresses.
        put(
            "own_servers",
            servers
                .servers
                .iter()
                .map(|server| {
                    let this_computer = kalamu_core::address::on_this_computer(&server.address);
                    let reading_pages = server.models.iter().filter(|m| m.reads_pages).count();
                    let filling_forms = server.models.iter().filter(|m| m.fills_forms).count();
                    let transcribing_audio =
                        server.models.iter().filter(|m| m.transcribes_audio).count();
                    serde_json::json!({
                        "dialect": server.dialect,
                        "this_computer": this_computer,
                        "key": server.key,
                        "at_once": server.at_once,
                        "models": server.models.len(),
                        "models_reading_pages": reading_pages,
                        "models_filling_forms": filling_forms,
                        "models_transcribing_audio": transcribing_audio,
                    })
                })
                .collect::<Vec<_>>()
                .into(),
        );

        Self {
            logs: state.paths.logs.clone(),
            about,
            settings: serde_json::to_value(settings).unwrap_or_default(),
            private,
            ffmpeg: state.engine.ffmpeg().cloned(),
            llama: state.llama.clone(),
            servers: Vec::new(),
        }
    }

    /// Everything the file is made from, once the slower parts are read.
    fn inputs(&self) -> Inputs {
        let mut about = self.about.clone();
        // Windows runs `ver` for it: off the window's thread, as the programs below are.
        about.insert("system".into(), platform::system_version().into());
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
        let names: Vec<String> = std::fs::read_dir(&self.logs)
            .map(|entries| {
                entries
                    .filter_map(Result::ok)
                    .map(|entry| entry.file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        let read = |name: &str| {
            read_end(&self.logs.join(name)).map(|text| NamedText {
                name: name.to_owned(),
                text,
            })
        };
        Inputs {
            about: serde_json::Value::Object(about),
            settings: self.settings.clone(),
            logs: kalamu_diagnostics::recent_logs(&names)
                .iter()
                .filter_map(|name| read(name.as_str()))
                .collect(),
            panics: kalamu_diagnostics::PANIC_LOGS
                .into_iter()
                .filter_map(read)
                .collect(),
            private: self.private.clone(),
            servers: self.servers.clone(),
        }
    }
}

/// The end of a log, [`kalamu_diagnostics::LOG_BYTES`] at most; `None` when it cannot be read.
fn read_end(path: &std::path::Path) -> Option<String> {
    let mut file = std::fs::File::open(path).ok()?;
    let length = file.metadata().ok()?.len();
    let cut = length > kalamu_diagnostics::LOG_BYTES;
    if cut {
        file.seek(SeekFrom::Start(length - kalamu_diagnostics::LOG_BYTES))
            .ok()?;
    }
    let mut bytes = Vec::new();
    file.take(kalamu_diagnostics::LOG_BYTES)
        .read_to_end(&mut bytes)
        .ok()?;
    Some(kalamu_diagnostics::text_from_tail(&bytes, cut))
}
