//! App information, settings and the model catalogue.

use kalamu_catalog::{Catalog, CatalogError, Release};
use kalamu_core::{ProviderId, PrunedResults, UnusedResults};
use kalamu_engine::{EngineError, TaskRules};
use tauri::State;

use super::{AppInfo, AppState, INTERRUPTED, SERVERS_SET_ASIDE, SETTINGS_SET_ASIDE};
use crate::errors::{AppError, CmdResult, id};
use crate::platform;
use crate::settings::Settings;

#[tauri::command]
pub async fn app_info(state: State<'_, AppState>) -> CmdResult<AppInfo> {
    let engine = state.engine.clone();
    let data = state.paths.data.clone();
    let logs = state.paths.logs.clone();
    // The jobs this version cannot read are looked for in the database: off the window's
    // thread.
    super::off_thread(move || {
        let shown = |file: &Option<std::path::PathBuf>| {
            let file = file.as_deref()?;
            Some(platform::shown_path(file).display().to_string())
        };
        Ok(AppInfo {
            version: env!("CARGO_PKG_VERSION").into(),
            data_dir: platform::shown_path(&data).display().to_string(),
            logs_dir: platform::shown_path(&logs).display().to_string(),
            interrupted: crate::lock(&INTERRUPTED).clone(),
            // Asked of the system rather than the webview (`kalamu_shell::settings`), as a
            // synthesis's language is.
            system_languages: kalamu_shell::settings::system_languages(),
            app_store: platform::access().sandboxed,
            settings_set_aside: shown(&crate::lock(&SETTINGS_SET_ASIDE)),
            servers_set_aside: shown(&crate::lock(&SERVERS_SET_ASIDE)),
            unreadable_jobs: match engine.unreadable_jobs() {
                Ok(jobs) => jobs,
                Err(e) => {
                    tracing::warn!(error = %e, "jobs that cannot be read not looked for");
                    Vec::new()
                }
            },
        })
    })
    .await
}

/// A release newer than this copy, as the catalogue in use names it. Never for a copy a store
/// keeps up to date (the Microsoft Store's, the Mac App Store's), which must not offer one.
#[tauri::command]
pub fn newer_release(state: State<'_, AppState>) -> Option<Release> {
    if platform::updated_by_store() {
        return None;
    }
    state
        .engine
        .catalog()
        .newer_release(env!("CARGO_PKG_VERSION"))
}

/// What [`clear_unused_results`] would remove: how many stored answers no job holds, and about
/// how much space they take, so Settings can say "nothing to remove" without
/// asking, or say what it will remove before asking. Only reads, so allowed while jobs run.
#[tauri::command]
pub async fn unused_results(state: State<'_, AppState>) -> CmdResult<UnusedResults> {
    let cache = state.result_cache.clone();
    super::off_thread(move || Ok(cache.unused_results().map_err(EngineError::from)?)).await
}

/// Deletes the stored answers no job holds, those of deleted jobs above all and those a project
/// asked for outside a job, and gives their space back to the disk. Refused while a job runs: the database is held while it
/// is compacted, which on a large one takes a while.
#[tauri::command]
pub async fn clear_unused_results(state: State<'_, AppState>) -> CmdResult<PrunedResults> {
    if super::window::at_work(&state).any() {
        return Err(AppError::new(id::JOBS_RUNNING, "clear unused results"));
    }
    let engine = state.engine.clone();
    let pruned = super::off_thread(move || Ok(engine.prune_results()?)).await?;
    tracing::info!(
        results = pruned.results,
        bytes = pruned.bytes,
        "unused results cleared"
    );
    Ok(pruned)
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Settings {
    crate::lock(&state.settings).clone()
}

#[tauri::command]
pub async fn save_settings(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    settings: Settings,
) -> CmdResult<()> {
    // Taken before anything else, so that saves land in the order they were asked.
    let _turn = state.settings_writes.lock().await;
    super::with_state(app, move |state| {
        // Held to the end, as `consent_providers` and a server's change hold it: consent is
        // given by `consent_providers` alone, and withdrawn only when a server of the
        // researcher's own changes address or is removed (`commands::servers`), so saving a
        // copy of the settings read before either never undoes the one nor brings back the
        // other. What is saved is made what runs as the command line's `settings set` makes it.
        let mut current = crate::lock(&state.settings);
        let settings = settings.into_saved(&current);
        put(state, &mut current, settings)
    })
    .await
}

/// THE ONE PLACE changed settings are saved and made what runs: the window's save, and a
/// command `kalamu-cli` hands the app (`ipc.rs`), each in a turn of `settings_writes` and with
/// `current`, the settings' lock, held to the end. Nothing is kept when the file cannot be
/// written.
pub(crate) fn put(
    state: &AppState,
    current: &mut Settings,
    settings: Settings,
) -> Result<(), AppError> {
    // The results folder, just picked, is needed again at later launches.
    let folders = [
        settings.last_folder.as_deref(),
        destination_folder(&settings.destination),
    ];
    state.grants.keep(folders.into_iter().flatten());
    settings
        .save(&state.paths.settings)
        .map_err(|e| AppError::new(id::SETTINGS, e))?;
    make_run(
        &settings,
        &state.engine,
        &[
            state.offline.llama.as_ref() as &dyn GraphicsChoice,
            state.offline.whisper.as_ref(),
        ],
    );
    *current = settings;
    Ok(())
}

/// An engine inside Kalamu that reads on a graphics processor, as Settings tells it which.
pub(crate) trait GraphicsChoice {
    fn use_graphics_processor(&self, wanted: bool);
    fn prefer_graphics_processor(&self, name: Option<String>);
}

impl GraphicsChoice for kalamu_offline::LlamaHost {
    fn use_graphics_processor(&self, wanted: bool) {
        kalamu_offline::LlamaHost::use_graphics_processor(self, wanted);
    }
    fn prefer_graphics_processor(&self, name: Option<String>) {
        kalamu_offline::LlamaHost::prefer_graphics_processor(self, name);
    }
}

impl GraphicsChoice for kalamu_offline::Whisper {
    fn use_graphics_processor(&self, wanted: bool) {
        kalamu_offline::Whisper::use_graphics_processor(self, wanted);
    }
    fn prefer_graphics_processor(&self, name: Option<String>) {
        kalamu_offline::Whisper::prefer_graphics_processor(self, name);
    }
}

/// Saved settings made what runs, at once, for the calls of jobs already running too: each
/// provider's pace, the spending rules, and for every engine that reads on a graphics processor
/// whether to and on which. All of it, whoever saved them (a test holds it to that).
pub(crate) fn make_run(
    settings: &Settings,
    engine: &kalamu_engine::Engine,
    graphics: &[&dyn GraphicsChoice],
) {
    engine.set_requests_per_minute(settings.per_minute());
    engine.set_spending_rules(settings.spending_rules());
    tell_graphics(settings, graphics);
}

fn tell_graphics(settings: &Settings, graphics: &[&dyn GraphicsChoice]) {
    for reader in graphics {
        reader.use_graphics_processor(settings.ocr_graphics_processor);
        // A device of its own to each engine that can use the one chosen; a change of device
        // leaves a failure on the other behind.
        reader.prefer_graphics_processor(settings.graphics_processor.clone());
    }
}

/// The catalogue in use: the model list with the researcher's servers merged in, and the
/// decision models among the others (`Catalog::for_interface`).
#[tauri::command]
pub fn get_catalog(state: State<'_, AppState>) -> Catalog {
    kalamu_catalog::Catalog::clone(&state.engine.catalog()).for_interface()
}

/// Which sources, models and formats suit each task, against the catalogue in use; fetched
/// again after the catalogue is refreshed.
#[tauri::command]
pub fn task_rules(state: State<'_, AppState>) -> Vec<TaskRules> {
    state.engine.task_rules()
}

/// Whether the last model list downloaded, or the one kept from before, failed its checks and
/// was set aside: Settings says so under its list's date until a list passes.
static CATALOG_REFUSED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn catalog_refused_now(refused: bool) {
    CATALOG_REFUSED.store(refused, std::sync::atomic::Ordering::Relaxed);
}

/// The list to start with: the one kept from the last download when it passes its checks and
/// is newer than the bundled one, else the bundled one. A kept list that fails its checks is
/// deleted, so it is not read again at every launch.
pub(crate) fn cached_catalog(cache: &std::path::Path) -> Catalog {
    let Ok(text) = std::fs::read_to_string(cache) else {
        return Catalog::bundled();
    };
    if let Err(e) = Catalog::from_json(&text) {
        tracing::warn!(error = %e, "the model list kept from before is set aside");
        let _ = std::fs::remove_file(cache);
        catalog_refused_now(!matches!(e, CatalogError::TooNew));
    }
    Catalog::newest(Some(&text))
}

/// Whether a model list was set aside for failing its checks (see [`CATALOG_REFUSED`]).
#[tauri::command]
pub fn catalog_refused() -> bool {
    CATALOG_REFUSED.load(std::sync::atomic::Ordering::Relaxed)
}

/// Downloads the catalogue from the repository and keeps it when its revision is higher than
/// the one in use, the researcher's servers merged in as always. A list larger than
/// [`kalamu_catalog::MAX_BYTES`] is not downloaded further, and one that fails its checks is
/// dropped: the list in use stays, and Settings says so.
#[tauri::command]
pub async fn refresh_catalog(state: State<'_, AppState>) -> CmdResult<Catalog> {
    use kalamu_shell::catalog::{self, RefreshError};
    // Downloaded and checked as `kalamu-cli models --refresh` downloads and checks it.
    let (text, downloaded) = match catalog::download(&state.http, kalamu_catalog::UPDATE_URL).await
    {
        Ok(fetched) => fetched,
        Err(RefreshError::Download(e)) => return Err(AppError::new(id::CATALOG_DOWNLOAD, e)),
        Err(RefreshError::TooLarge) => {
            catalog_refused_now(true);
            let detail = format!("larger than {} bytes", kalamu_catalog::MAX_BYTES);
            tracing::warn!(detail, "the downloaded model list is set aside");
            return Err(AppError::new(id::CATALOG_REFUSED, detail));
        }
        // A list for a newer version of Kalamu is not a bad one: nothing to say in Settings.
        Err(RefreshError::TooNew(e)) => return Err(e.into()),
        Err(RefreshError::Refused(e)) => {
            tracing::warn!(error = %e, "the downloaded model list is set aside");
            catalog_refused_now(true);
            return Err(e.into());
        }
    };
    catalog_refused_now(false);
    let current = state.engine.catalog();
    if downloaded.is_newer_than(&current) {
        // Only the text downloaded is kept; the engine is handed it with the researcher's
        // servers merged in, which no list on disk ever holds. One that cannot be written is
        // fetched again at the next launch.
        catalog::keep(&state.paths.catalog_cache, &text);
        return Ok(super::servers::use_catalog(&state, &downloaded).for_interface());
    }
    Ok(kalamu_catalog::Catalog::clone(&current).for_interface())
}

/// The folder a destination names, if it names one.
pub(crate) fn destination_folder(destination: &kalamu_core::OutputDestination) -> Option<&str> {
    match destination {
        kalamu_core::OutputDestination::Folder(folder) => Some(folder),
        kalamu_core::OutputDestination::BesideSources => None,
    }
}

/// The cloud providers among these the researcher has not yet agreed to send their files to.
/// Offline engines are never asked about: nothing leaves the computer.
#[tauri::command]
pub fn providers_to_consent(
    state: State<'_, AppState>,
    providers: Vec<ProviderId>,
) -> Vec<ProviderId> {
    super::unconsented(&state, providers)
}

/// Records that the researcher agreed to send their files to these providers.
#[tauri::command]
pub async fn consent_providers(
    state: State<'_, AppState>,
    providers: Vec<ProviderId>,
) -> CmdResult<()> {
    let _turn = state.settings_writes.lock().await;
    let shared = state.settings.clone();
    let path = state.paths.settings.clone();
    super::off_thread(move || {
        let mut settings = crate::lock(&shared);
        let mut changed = false;
        for provider in providers {
            if !settings.ai_consent.contains(&provider) {
                settings.ai_consent.push(provider);
                changed = true;
            }
        }
        if changed {
            settings
                .save(&path)
                .map_err(|e| AppError::new(id::SETTINGS, e))?;
        }
        Ok(())
    })
    .await
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    #[derive(Default)]
    struct Told(Mutex<Vec<(bool, Option<String>)>>);

    impl GraphicsChoice for Told {
        fn use_graphics_processor(&self, wanted: bool) {
            crate::lock(&self.0).push((wanted, None));
        }
        fn prefer_graphics_processor(&self, name: Option<String>) {
            crate::lock(&self.0).push((false, name));
        }
    }

    /// Settings saved by the window or by a command `kalamu-cli` handed the app reach every
    /// engine that reads on a graphics processor: whether to, and on which.
    #[test]
    fn saved_settings_tell_every_engine_its_graphics_processor() {
        let settings = Settings {
            ocr_graphics_processor: true,
            graphics_processor: Some("Radeon".into()),
            ..Settings::default()
        };
        let (llama, whisper) = (Told::default(), Told::default());
        tell_graphics(&settings, &[&llama, &whisper]);
        for told in [llama, whisper] {
            assert_eq!(
                *crate::lock(&told.0),
                vec![(true, None), (false, Some("Radeon".to_string()))]
            );
        }
    }
}
