//! Starts the local loopback IPC listener so `kalamu-cli` can delegate commands to the running
//! desktop app's engine instead of failing on `kalamu.lock` (#345), and lends a handed command
//! the app's own state ([`AppHost`]): its settings, servers and keys changed under the app's
//! locks and through the functions its window's commands call, its offline engines, its
//! embedders, the job database's protection. What a command changed on the disk that the app
//! holds a copy of (a library, the model list) is read again when it ends ([`reload`]).

use std::sync::{Arc, Mutex};

use kalamu_catalog::OwnServers;
use kalamu_cli::ipc::{Changed, Host, IpcServer, Keychain, LiveApp, OfflineEngines, ServersKept};
use kalamu_core::ProviderId;
use kalamu_engine::KeySource;
use tauri::{AppHandle, Emitter, Manager};

use crate::commands::{self, AppState};
use crate::secrets::CredentialKeys;
use crate::settings::Settings;
use crate::{
    CATALOG_CHANGED_EVENT, OFFLINE_CHANGED_EVENT, STATE_CHANGED_EVENT, StateChanged, lock,
};

/// Managed Tauri state holding the running IPC server guard so [`stop`] removes `kalamu-ipc.json`
/// cleanly on exit.
#[derive(Default)]
pub(crate) struct CliChannel(Mutex<Option<IpcServer>>);

/// Spawns the loopback IPC listener on `127.0.0.1:0` for the running app's data folder.
pub(crate) fn start(app: &AppHandle) {
    let state = app.state::<AppState>();
    let live = Arc::new(LiveApp {
        engine: state.engine.clone(),
        store: state.result_cache.clone(),
        search: state.search.clone(),
        meaning: state.meaning.clone(),
        data: state.paths.data.clone(),
        logs: state.paths.logs.clone(),
        version: env!("CARGO_PKG_VERSION").into(),
        host: Arc::new(AppHost { app: app.clone() }),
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

/// The app's state as a command handed by `kalamu-cli` reads and changes it.
struct AppHost {
    app: AppHandle,
}

/// Waits for one of the app's turns (`settings_writes`, `server_edits`) from the thread a handed
/// command runs on, which is not one of the runtime's own (`kalamu_cli::ipc`): the runtime is
/// told first where it is entered, as the command line's own waits tell it.
fn wait<F: std::future::Future>(turn: F) -> F::Output {
    tokio::task::block_in_place(|| tauri::async_runtime::block_on(turn))
}

/// An error as a terminal reads it: what happened, rather than the interface's id for it.
fn said(e: crate::errors::AppError) -> String {
    e.detail.unwrap_or(e.id)
}

impl Host for AppHost {
    fn settings(&self) -> Settings {
        lock(&self.app.state::<AppState>().settings).clone()
    }

    /// In a turn of `settings_writes` and with the settings' lock held to the end, as
    /// `save_settings` and `consent_providers` hold them, then saved and made what runs by the
    /// function `save_settings` calls: a save from the window lands before or after, never
    /// across, so consent withdrawn here does not come back with it.
    fn change_settings(
        &self,
        change: &mut dyn FnMut(&Settings) -> Result<Settings, String>,
    ) -> Result<Settings, String> {
        let state = self.app.state::<AppState>();
        let _turn = wait(state.settings_writes.lock());
        let mut current = lock(&state.settings);
        let next = change(&current)?;
        commands::settings::put(&state, &mut current, next).map_err(said)?;
        // The window holds the settings it read: it reads them again, so a save from it does
        // not put back what this command changed.
        tell(&self.app, StateChanged::Settings);
        Ok(current.clone())
    }

    fn servers(&self) -> OwnServers {
        lock(&self.app.state::<AppState>().servers).clone()
    }

    /// In a turn of `server_edits`, as `save_server` and `remove_server` take it, and handed
    /// to the engine by the function they call.
    fn publish_servers(&self, from: &OwnServers, next: &OwnServers) -> Result<(), ServersKept> {
        let state = self.app.state::<AppState>();
        let _edit = wait(state.server_edits.lock());
        if *lock(&state.servers) != *from {
            return Err(ServersKept::Changed);
        }
        kalamu_shell::servers::write(&state.paths.servers, next)
            .map_err(|e| ServersKept::Write(e.to_string()))?;
        *lock(&state.servers) = next.clone();
        commands::servers::hand_over(&self.app, &state);
        tell(&self.app, StateChanged::Servers);
        Ok(())
    }

    fn keychain(&self) -> Arc<dyn Keychain> {
        Arc::new(AppKeychain {
            keys: self.app.state::<AppState>().keys.clone(),
            app: self.app.clone(),
        })
    }

    fn keys(&self) -> Arc<dyn KeySource> {
        self.app.state::<AppState>().keys.clone()
    }

    fn offline(&self) -> OfflineEngines {
        let state = self.app.state::<AppState>();
        OfflineEngines {
            models: state.models.clone(),
            tessdata: state.tessdata.clone(),
            llama: state.llama.clone(),
            vision: state.vision.clone(),
            llm: state.llm.clone(),
            decisions: state.decisions.clone(),
            embedder: state.embedder.clone(),
            whisper: state.whisper.clone(),
            cohere: state.cohere.clone(),
            gigaam: state.gigaam.clone(),
            diarizer: state.diarizer.clone(),
        }
    }

    fn embedders(&self) -> Vec<Arc<dyn kalamu_core::Embedder>> {
        let state = self.app.state::<AppState>();
        let servers = lock(&state.servers).clone();
        let mut embedders = state.fixed_embedders.clone();
        embedders.extend(commands::servers::embedders(&state.http, &servers));
        embedders
    }

    fn protection(&self) -> Arc<kalamu_store::protect::Protection> {
        self.app
            .state::<crate::database::Database>()
            .protection
            .clone()
    }

    /// Kept where `send_second` keeps it, and Settings' *Safety copies* told as it is after
    /// the launch's check and when a project is kept on this computer or no longer
    /// (`database::kept_changed`): it reads the copies again.
    fn second_place_changed(&self, sent: Option<kalamu_shell::second_place::Second>) {
        let database = self.app.state::<crate::database::Database>();
        lock(&database.launch).second = sent;
        let _ = self.app.emit(crate::database::DATABASE_CHECKED_EVENT, ());
    }

    fn exports(&self) -> Arc<kalamu_shell::exports::ExportLedger> {
        self.app.state::<AppState>().exports.clone()
    }

    fn changed(&self, changed: Changed) {
        reload(&self.app, changed);
    }

    fn restrict_endpoint_file(&self, path: &std::path::Path) -> std::io::Result<()> {
        crate::platform::restrict_to_current_user(path)
    }
}

/// The keychain as a handed command reads and writes it: through the keys the app holds in
/// memory, by the functions Settings' *Save* and *Remove* call (`set_api_key`,
/// `clear_api_key`), so the app's engine never goes on with a key replaced or removed.
struct AppKeychain {
    keys: Arc<CredentialKeys>,
    /// The window is told of a key saved or removed, so Settings shows it.
    app: AppHandle,
}

impl Keychain for AppKeychain {
    fn read(&self, provider: &ProviderId) -> Result<Option<String>, String> {
        self.keys.before_replacement(provider).map_err(said)
    }

    fn save(&self, provider: &ProviderId, key: &str) -> Result<(), String> {
        self.keys.set(provider, key).map_err(said)?;
        tell(&self.app, StateChanged::Keys);
        Ok(())
    }

    fn remove(&self, provider: &ProviderId) -> Result<(), String> {
        self.keys.clear(provider).map_err(said)?;
        tell(&self.app, StateChanged::Keys);
        Ok(())
    }
}

/// Tells the window that a handed command changed what it holds a copy of
/// ([`STATE_CHANGED_EVENT`]): it reads that again.
fn tell(app: &AppHandle, what: StateChanged) {
    let _ = app.emit(STATE_CHANGED_EVENT, what);
}

/// Reads again what a CLI command changed on the disk that the app holds a copy of. The
/// settings, the servers and the keys are not among them: those a handed command changes
/// through [`AppHost`], in the app's own turns.
fn reload(app: &AppHandle, changed: Changed) {
    let state = app.state::<AppState>();
    if changed.catalog {
        let kept = commands::settings::cached_catalog(&state.paths.catalog_cache);
        commands::servers::use_catalog(&state, &kept);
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
        && let Ok(fresh) = kalamu_shell::profiles::open(&state.paths.data)
    {
        *lock(&state.profiles) = fresh;
    }
    if changed.questions
        && let Ok(fresh) = kalamu_shell::questions::open(&state.paths.data)
    {
        *lock(&state.questions) = fresh;
    }
}
