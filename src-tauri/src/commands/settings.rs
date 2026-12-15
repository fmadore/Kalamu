//! App information, settings and the model catalogue.

use kalamu_catalog::{Catalog, CatalogError, Release};
use kalamu_core::{ProviderId, PrunedResults, UnusedResults};
use kalamu_engine::{EngineError, TaskRules};
use tauri::State;

use super::{AppInfo, AppState, INTERRUPTED, SETTINGS_SET_ASIDE};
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
        Ok(AppInfo {
            version: env!("CARGO_PKG_VERSION").into(),
            data_dir: platform::shown_path(&data).display().to_string(),
            logs_dir: platform::shown_path(&logs).display().to_string(),
            interrupted: crate::lock(&INTERRUPTED).clone(),
            // Asked of the system rather than the webview: WebKit gives an app only the
            // languages its bundle declares.
            system_languages: sys_locale::get_locales().collect(),
            app_store: platform::access().sandboxed,
            settings_set_aside: crate::lock(&SETTINGS_SET_ASIDE)
                .clone()
                .map(|p| platform::shown_path(&p).display().to_string()),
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

/// What [`clear_unused_results`] would remove: how many stored answers no job refers to any
/// more, and about how much space they take, so Settings can say "nothing to remove" without
/// asking, or say what it will remove before asking. Only reads, so allowed while jobs run.
#[tauri::command]
pub async fn unused_results(state: State<'_, AppState>) -> CmdResult<UnusedResults> {
    let cache = state.result_cache.clone();
    super::off_thread(move || Ok(cache.unused_results().map_err(EngineError::from)?)).await
}

/// Deletes the stored answers no job refers to any more, those of deleted jobs above all, and
/// gives their space back to the disk. Refused while a job runs: the database is held while it
/// is compacted, which on a large one takes a while.
#[tauri::command]
pub async fn clear_unused_results(state: State<'_, AppState>) -> CmdResult<PrunedResults> {
    if super::window::jobs_running(&state) {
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
pub async fn save_settings(state: State<'_, AppState>, settings: Settings) -> CmdResult<()> {
    // Taken before anything else, so that saves land in the order they were asked.
    let _turn = state.settings_writes.lock().await;
    let shared = state.settings.clone();
    let path = state.paths.settings.clone();
    let grants = state.grants.clone();
    let engine = state.engine.clone();
    let llama = state.llama.clone();
    let whisper = state.whisper.clone();
    super::off_thread(move || {
        let mut settings = settings;
        // Held to the end, as `consent_providers` and a server's change hold it: consent is
        // given by `consent_providers` alone, and withdrawn only when a server of the
        // researcher's own changes address or is removed (`commands::servers`), so saving a
        // copy of the settings read before either never undoes the one nor brings back the
        // other.
        let mut current = crate::lock(&shared);
        settings.ai_consent = current.ai_consent.clone();
        // The field's bounds are only the browser's hint: a typed 50 is saved as what runs.
        settings.concurrency = settings.pages_at_once();
        // The results folder, just picked, is needed again at later launches.
        let folders = [
            settings.last_folder.as_deref(),
            destination_folder(&settings.destination),
        ];
        grants.keep(folders.into_iter().flatten());
        settings
            .save(&path)
            .map_err(|e| AppError::new(id::SETTINGS, e))?;
        // At once, for the calls of jobs already running too.
        engine.set_requests_per_minute(settings.per_minute());
        engine.set_spending_rules(settings.spending_rules());
        llama.use_graphics_processor(settings.ocr_graphics_processor);
        whisper.use_graphics_processor(settings.ocr_graphics_processor);
        // A device of its own to each engine that can use the one chosen; a change of device
        // leaves a failure on the other behind.
        llama.prefer_graphics_processor(settings.graphics_processor.clone());
        whisper.prefer_graphics_processor(settings.graphics_processor.clone());
        *current = settings;
        Ok(())
    })
    .await
}

/// The catalogue in use: the model list with the researcher's servers merged in.
#[tauri::command]
pub fn get_catalog(state: State<'_, AppState>) -> Catalog {
    state.engine.catalog()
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
    let download = |e: &dyn std::fmt::Display| AppError::new(id::CATALOG_DOWNLOAD, e);
    let too_large = || {
        catalog_refused_now(true);
        let detail = format!("larger than {} bytes", kalamu_catalog::MAX_BYTES);
        tracing::warn!(detail, "the downloaded model list is set aside");
        AppError::new(id::CATALOG_REFUSED, detail)
    };
    let mut response = state
        .http
        .get(kalamu_catalog::UPDATE_URL)
        .send()
        .await
        .map_err(|e| download(&e))?;
    if !response.status().is_success() {
        return Err(download(&response.status()));
    }
    let limit = kalamu_catalog::MAX_BYTES;
    if response.content_length().is_some_and(|n| n > limit as u64) {
        return Err(too_large());
    }
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|e| download(&e))? {
        body.extend_from_slice(&chunk);
        if body.len() > limit {
            return Err(too_large());
        }
    }
    let text = String::from_utf8(body)
        .map_err(|e| AppError::from(CatalogError::Invalid(e.to_string())))?;
    let downloaded = match Catalog::from_json(&text) {
        Ok(downloaded) => downloaded,
        // A list for a newer version of Kalamu is not a bad one: nothing to say in Settings.
        Err(e @ CatalogError::TooNew) => return Err(e.into()),
        Err(e) => {
            tracing::warn!(error = %e, "the downloaded model list is set aside");
            catalog_refused_now(true);
            return Err(e.into());
        }
    };
    catalog_refused_now(false);
    let current = state.engine.catalog();
    if downloaded.is_newer_than(&current) {
        // Only the text downloaded is kept; the engine is handed it with the researcher's
        // servers merged in, which no list on disk ever holds. Written whole through a file
        // beside it; one that cannot be written is fetched again at the next launch.
        let pending = state.paths.catalog_cache.with_extension("json.pending");
        if let Err(e) = std::fs::write(&pending, &text)
            .and_then(|()| std::fs::rename(&pending, &state.paths.catalog_cache))
        {
            let _ = std::fs::remove_file(&pending);
            tracing::warn!(error = %e, "the model list downloaded could not be kept");
        }
        return Ok(super::servers::use_catalog(&state, &downloaded));
    }
    Ok(current)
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
