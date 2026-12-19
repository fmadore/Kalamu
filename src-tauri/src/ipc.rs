//! Starts the local loopback IPC listener so `kalamu-cli` can delegate commands to the running
//! desktop app's engine instead of failing on `kalamu.lock` (#345), and reloads in-memory app
//! state when a CLI command modifies settings, servers, libraries or offline models on disk.

use std::sync::{Arc, Mutex};

use kalamu_cli::ipc::{Changed, IpcServer, LiveApp};
use tauri::{AppHandle, Emitter, Manager};

use crate::commands::{self, AppState};
use crate::headless;
use crate::{CATALOG_CHANGED_EVENT, OFFLINE_CHANGED_EVENT, lock};

/// Managed Tauri state holding the running IPC server guard so [`stop`] removes `kalamu-ipc.json`
/// cleanly on exit.
#[derive(Default)]
pub(crate) struct CliChannel(Mutex<Option<IpcServer>>);

/// Spawns the loopback IPC listener on `127.0.0.1:0` for the running app's data folder.
pub(crate) fn start(app: &AppHandle) {
    let state = app.state::<AppState>();
    let servers = lock(&state.servers).clone();
    let mut embedders = headless::search::embedders(
        &state.http,
        &kalamu_providers::Addresses::default(),
        &state.embedder,
    );
    embedders.extend(headless::servers::embedders(&state.http, &servers));

    let handle = app.clone();
    let live = Arc::new(LiveApp {
        engine: state.engine.clone(),
        store: state.result_cache.clone(),
        search: state.search.clone(),
        meaning: state.meaning.clone(),
        data: state.paths.data.clone(),
        logs: state.paths.logs.clone(),
        embedders,
        on_changed: Arc::new(move |changed| reload(&handle, changed)),
    });

    let app_handle = app.clone();
    tauri::async_runtime::spawn(async move {
        match kalamu_cli::ipc::serve(live).await {
            Ok(server) => {
                tracing::info!(
                    port = server.port(),
                    "local CLI channel listening on 127.0.0.1"
                );
                if let Some(holder) = app_handle.try_state::<CliChannel>() {
                    *lock(&holder.0) = Some(server);
                }
            }
            Err(e) => {
                tracing::warn!(error = %e, "could not start local CLI channel");
            }
        }
    });
}

/// Stops the IPC listener and removes `<data_dir>/kalamu-ipc.json` before the app exits.
pub(crate) fn stop(app: &AppHandle) {
    if let Some(holder) = app.try_state::<CliChannel>()
        && let Some(server) = lock(&holder.0).take()
    {
        server.stop();
    }
}

/// Reloads any in-memory app libraries or settings a CLI command updated on disk.
fn reload(app: &AppHandle, changed: Changed) {
    let state = app.state::<AppState>();
    if changed.settings {
        let (settings, _) = crate::settings::Settings::load(&state.paths.settings);
        headless::engine::configure(&state.engine, &settings, &state.result_cache);
        *lock(&state.settings) = settings;
    }
    if changed.servers {
        let servers = commands::servers::load(&state.paths.servers);
        *lock(&state.servers) = servers;
        commands::servers::hand_over(app, &state);
    } else if changed.catalog {
        let kept = commands::settings::cached_catalog(&state.paths.catalog_cache);
        let servers = lock(&state.servers).clone();
        let catalog = commands::servers::catalogue(&kept, &servers);
        state.engine.set_catalog(catalog);
        let _ = app.emit(CATALOG_CHANGED_EVENT, ());
    }
    if changed.offline {
        let _ = app.emit(OFFLINE_CHANGED_EVENT, ());
    }
    if changed.pipelines
        && let Ok(fresh) =
            kalamu_prompts::PipelineLibrary::open(&state.paths.data.join("pipelines"))
    {
        *lock(&state.pipelines) = fresh;
    }
    if changed.workflows
        && let Ok(fresh) =
            kalamu_prompts::WorkflowLibrary::open(&state.paths.data.join("workflows"))
    {
        *lock(&state.workflows) = fresh;
    }
    if changed.profiles
        && let Ok(fresh) = headless::profiles::open(&state.paths.data)
    {
        *lock(&state.profiles) = fresh;
    }
    if changed.questions
        && let Ok(fresh) = headless::questions::open(&state.paths.data)
    {
        *lock(&state.questions) = fresh;
    }
}
