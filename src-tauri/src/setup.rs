//! What the app does once at launch, before the window shows: the data folder and the logs, the
//! state every command shares, progress forwarded to the interface, and the work left from the
//! last close picked up again.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use kalamu_catalog::Catalog;
use kalamu_core::JobId;
use kalamu_engine::{Engine, EngineConfig};
use kalamu_prompts::PromptLibrary;
use kalamu_store::SqliteStore;
use tauri::{Emitter, Manager};
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::prelude::*;

use crate::commands::{self, AppState, Paths};
use crate::secrets::CredentialKeys;
use crate::settings::Settings;
use crate::start_failure::{self, Cause, StartError};
use crate::{
    CATALOG_CHANGED_EVENT, MEANING_PROGRESS_EVENT, OFFLINE_CHANGED_EVENT, PROGRESS_EVENT, activity,
    grants, platform, tray,
};

type SetupResult<T> = Result<T, Box<dyn std::error::Error>>;

/// How many days of logs are kept; older daily files are deleted.
const LOG_DAYS: usize = 30;

/// Set in the environment, it makes the app crash once logging has started, to check what
/// `panic.log` says in a packaged build.
const PANIC_TEST: &str = "KALAMU_PANIC_TEST";

/// Tauri's setup: everything the app needs before its first command. A launch that cannot
/// finish tells the researcher why and ends ([`fail`]).
pub(crate) fn setup(app: &mut tauri::App, moved: platform::Moved) -> SetupResult<()> {
    let (data, logs) = match folders(app, moved) {
        Ok(found) => found,
        Err(e) => fail(app, &StartError::new(Cause::Folders, e), None),
    };
    // The window is made here rather than by Tauri before setup (`"create": false`), so a
    // webview that cannot be made (WebView2 missing or damaged) is said like any other cause,
    // with the log already started.
    if let Err(e) = main_window(app) {
        fail(
            app,
            &StartError::new(Cause::Window, e),
            Some(logs.as_path()),
        );
    }
    let (state, store, waiting, database) = match assemble(data, logs.clone()) {
        Ok(assembled) => assembled,
        Err(e) => fail(app, &e, Some(logs.as_path())),
    };
    app.manage(database);
    forward_progress(app, &state.engine, &store);
    forward_meaning(app, &state.meaning);
    keep_awake(&state.engine);
    // The tray, the taskbar and the notifications follow the engine here, not in the webview.
    app.manage(activity::Activity::default());
    activity::watch(app.handle(), state.engine.subscribe());
    resume(&state.engine, waiting);
    // The test build reaches no service but the stand-in, whatever its settings say.
    let refresh = state
        .settings
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .refresh_catalog
        && !cfg!(feature = "test-overrides");
    app.manage(state);
    // Checked whole, and copied for the day, once the window is up (#275); the copy then sent
    // to the second place, which asks the projects first (#304).
    crate::database::check_after_launch(app.handle());
    find_graphics_processor(app.handle());
    app.manage(tray::TrayMenu::default());
    // Without a tray the window can still be used; closing it just pauses jobs.
    if let Err(e) = tray::init(app.handle()) {
        tracing::warn!(error = %e, "no tray icon");
    }
    if refresh {
        let handle = app.handle().clone();
        tauri::async_runtime::spawn(async move {
            let state = handle.state::<AppState>();
            match commands::settings::refresh_catalog(state).await {
                // The interface read the catalogue at start-up, perhaps before this answer: it
                // reads it again, with the release it names.
                Ok(_) => {
                    let _ = handle.emit(CATALOG_CHANGED_EVENT, ());
                }
                Err(e) => tracing::info!(error = %e, "catalogue not refreshed"),
            }
        });
    }
    Ok(())
}

/// Ends a launch that cannot finish: the cause is logged, the window put away, and the
/// researcher told in a native message what stopped it and where the logs are; the app ends once
/// they close it. Starting anyway would leave a window whose every command fails.
fn fail(app: &tauri::App, failure: &StartError, logs: Option<&Path>) -> ! {
    tracing::error!(error = %failure, "the app could not start");
    // The log is written out first: the message waits for the researcher, who may end the
    // process instead of closing it.
    if let Some(log) = app.try_state::<Mutex<Option<WorkerGuard>>>() {
        drop(log.lock().unwrap_or_else(|p| p.into_inner()).take());
    }
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
    start_failure::tell(failure, logs);
    std::process::exit(1)
}

/// Makes the windows `tauri.conf.json` lists, as Tauri would have before setup.
fn main_window(app: &tauri::App) -> tauri::Result<()> {
    for config in &app.config().app.windows {
        tauri::WebviewWindowBuilder::from_config(app.handle(), config)?.build()?;
    }
    Ok(())
}

/// Ends a launch that failed before Tauri's setup (its `build`, or its event loop), so before
/// logging started: logging is started in the logs folder when it can be, then the researcher
/// is told as in [`fail`]. There is no app yet, and no window to put away.
pub(crate) fn fail_before_setup(failure: &StartError, logs: Option<&Path>) -> ! {
    let logs = logs.filter(|dir| std::fs::create_dir_all(dir).is_ok());
    let guard = logs.and_then(init_logging);
    tracing::error!(error = %failure, "the app could not start");
    drop(guard);
    start_failure::tell(failure, logs);
    std::process::exit(1)
}

/// Asks llama.cpp's graphics builds, which run the OCR and language models, and Whisper's Vulkan
/// helper which device they find, off the interface's thread (a driver may take seconds), so
/// the first page or recording need not wait; then tells the interface, which read the offline
/// status before the answer and reads it again to name the device in Settings.
fn find_graphics_processor(app: &tauri::AppHandle) {
    let handle = app.clone();
    std::thread::spawn(move || {
        let state = handle.state::<AppState>();
        state.llama.find_graphics_processor();
        state.whisper.find_graphics_processor();
        let _ = handle.emit(OFFLINE_CHANGED_EVENT, ());
    });
}

/// The data and log folders, made if needed, with logging started and the move of an earlier
/// data folder recorded.
fn folders(app: &mut tauri::App, moved: platform::Moved) -> SetupResult<(PathBuf, PathBuf)> {
    platform::init(app)?;
    let data = app.path().app_local_data_dir()?;
    let logs = app.path().app_log_dir()?;
    std::fs::create_dir_all(&data)?;
    std::fs::create_dir_all(&logs)?;
    if let Some(guard) = init_logging(&logs) {
        // Kept for the life of the process so buffered log lines are flushed.
        app.manage(Mutex::new(Some(guard)));
    }
    // The one way to see what a crash writes in a packaged build: started with this variable
    // set, the app panics here, once its hook is in place, and `panic.log` shows whether the
    // frames are named (docs/windows-test-pass.md, docs/mac-test-day.md). Nothing else reads it.
    if std::env::var_os(PANIC_TEST).is_some() {
        panic!("{PANIC_TEST} is set: a crash asked for, to check panic.log");
    }
    crate::storage::log_launch();
    match moved {
        platform::Moved::Nothing => {}
        platform::Moved::From(old) => {
            tracing::info!(
                "moved the data folder {} to {}",
                old.display(),
                data.display()
            )
        }
        platform::Moved::Failed(old, e) => tracing::warn!(
            error = %e,
            "could not move the data folder {}, which stays in use",
            old.display()
        ),
    }
    Ok((data, logs))
}

/// The state the commands share, the job database it opened, and the jobs whose batches the
/// providers still hold, to collect; or what kept them from being opened.
fn assemble(
    data: PathBuf,
    logs: PathBuf,
) -> Result<
    (
        AppState,
        Arc<SqliteStore>,
        Vec<JobId>,
        crate::database::Database,
    ),
    StartError,
> {
    let paths = Paths {
        settings: data.join("settings.json"),
        catalog_cache: data.join("catalog.json"),
        servers: data.join("servers.json"),
        logs,
        data: data.clone(),
    };
    let (settings, set_aside) = Settings::load(&paths.settings);
    commands::remember_settings_reset(set_aside);
    // Folders and files granted at earlier launches, opened again before the engine
    // resumes any job or workflow run that reads or writes there.
    let grants = grants::Grants::open(data.join("grants.json"), platform::access());
    let open = grants.restore();
    if open > 0 {
        tracing::info!(count = open, "granted folders and files opened again");
    }
    // The job database, copied before an update changes it, and offered back from a copy
    // when it cannot be read (#275).
    let (store, database) = crate::database::open(&data, &paths.logs)?;
    let store = Arc::new(store);
    // What a crash or an earlier version left of project files (#274): working copies of older
    // files, and the originals copied in for projects since deleted. Swept before anything can
    // open or check a file, so nothing removed is in use.
    match kalamu_core::ProjectArchive::tidy_project_files(
        store.as_ref(),
        &commands::project_file::places(&data),
    ) {
        Ok(done) if done.removed == 0 && done.failed == 0 => {}
        Ok(done) => tracing::info!(
            removed = done.removed,
            failed = done.failed,
            "project files left by an earlier session swept"
        ),
        Err(e) => tracing::warn!(error = %e, "project files left by an earlier session not swept"),
    }
    // Projects share the job database, so deleting a job unlinks it from its documents.
    let projects = kalamu_projects::Projects::new(store.clone(), store.clone());
    let dictionary =
        kalamu_dictionary::Dictionary::new(store.clone(), store.clone(), store.clone());
    // The search index is a file of its own, made again from the job database when it is
    // lost or cannot be read; it holds nothing the database does not.
    let index: Arc<dyn kalamu_core::SearchIndex> =
        match kalamu_store::SqliteIndex::open(&data.join("search.sqlite")) {
            Ok(index) => Arc::new(index),
            Err(e) => {
                tracing::warn!(error = %e, "search index kept in memory only");
                Arc::new(
                    kalamu_store::SqliteIndex::in_memory()
                        .map_err(|e| StartError::new(Cause::Database, e))?,
                )
            }
        };
    // The search by meaning's vectors, a file of their own too: lost, they cost only what
    // embedding the text again costs, which the researcher is shown before anything is sent.
    let vectors: Arc<dyn kalamu_core::VectorIndex> =
        match kalamu_store::SqliteVectors::open(&data.join("vectors.sqlite")) {
            Ok(vectors) => Arc::new(vectors),
            Err(e) => {
                tracing::warn!(error = %e, "vector index kept in memory only");
                Arc::new(
                    kalamu_store::SqliteVectors::in_memory()
                        .map_err(|e| StartError::new(Cause::Database, e))?,
                )
            }
        };
    let search = Arc::new(
        kalamu_search::Search::new(store.clone(), store.clone(), index)
            .with_vectors(vectors.clone()),
    );
    // Passages of jobs deleted while the index could not be told.
    let pruning = search.clone();
    std::thread::spawn(move || match pruning.prune() {
        Ok(0) => {}
        Ok(n) => tracing::info!(jobs = n, "deleted jobs removed from the search index"),
        Err(e) => tracing::warn!(error = %e, "search index not pruned"),
    });
    let library = |e: kalamu_prompts::PromptError| StartError::new(Cause::Libraries, e);
    let prompts = PromptLibrary::open(&data.join("presets")).map_err(library)?;
    let pipelines =
        kalamu_prompts::PipelineLibrary::open(&data.join("pipelines")).map_err(library)?;
    let workflows =
        kalamu_prompts::WorkflowLibrary::open(&data.join("workflows")).map_err(library)?;
    let profiles =
        kalamu_prompts::ProfileLibrary::open(&data.join("export-profiles")).map_err(library)?;
    // The researcher's servers, merged into the model list the engine starts with, and each a
    // provider beside the fixed ones.
    let servers = commands::servers::load(&paths.servers);
    let catalog: Catalog = commands::servers::catalogue(
        &commands::settings::cached_catalog(&paths.catalog_cache),
        &servers,
    );
    let http = kalamu_providers::client();
    // Each provider at its own service's address; in the test build, under the stand-in.
    #[cfg(not(feature = "test-overrides"))]
    let (addresses, keys) = (
        kalamu_providers::Addresses::default(),
        Arc::new(CredentialKeys::default()),
    );
    #[cfg(feature = "test-overrides")]
    let (addresses, keys) = (
        crate::test_overrides::addresses(),
        Arc::new(CredentialKeys::held(crate::test_overrides::keys())),
    );
    if !addresses.is_empty() {
        tracing::warn!("test build: the cloud providers are reached at the stand-in's address");
    }
    let models =
        kalamu_offline::ModelManager::new(data.join("whisper-models"), &kalamu_offline::WHISPER);
    let tessdata =
        kalamu_offline::ModelManager::new(data.join("tesseract-data"), &kalamu_offline::TESSDATA);
    // The bundled FFmpeg and llama.cpp sit next to the executable (Tauri's sidecar layout).
    let app_dir: Vec<std::path::PathBuf> = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(std::path::Path::to_path_buf))
        .into_iter()
        .collect();
    let ffmpeg = kalamu_media::Ffmpeg::locate(&app_dir);
    if ffmpeg.is_none() {
        tracing::warn!("FFmpeg not found: recordings are sent whole and video is unavailable");
    }
    let llama = kalamu_offline::Llama::locate(&app_dir);
    if llama.is_none() {
        tracing::warn!("llama.cpp not found: offline OCR and language models are unavailable");
    } else if !llama
        .as_ref()
        .is_some_and(kalamu_offline::Llama::reads_text)
    {
        tracing::warn!(
            "llama.cpp's text program not found: offline language models are unavailable"
        );
    }
    if llama.is_some() && !llama.as_ref().is_some_and(kalamu_offline::Llama::embeds) {
        tracing::warn!(
            "llama.cpp's embedding program not found: the offline search by meaning is unavailable"
        );
    }
    // On Windows, its builds for the graphics processor (Vulkan; OpenCL for Snapdragon's
    // Adreno), asked which one they find once the app is set up (`find_graphics_processor`).
    let graphics = [
        kalamu_offline::Llama::locate_vulkan(&app_dir)
            .map(|p| (kalamu_offline::Backend::Vulkan, p)),
        kalamu_offline::Llama::locate_opencl(&app_dir)
            .map(|p| (kalamu_offline::Backend::OpenCl, p)),
    ]
    .into_iter()
    .flatten()
    .collect();
    // Shared by the OCR and language models, which take turns. The OpenCL build's compiled
    // kernels stay where the OCR models first kept them.
    let llama = Arc::new(kalamu_offline::LlamaHost::new(
        llama,
        graphics,
        settings.ocr_graphics_processor,
        data.join("ocr-models").join("opencl-kernels"),
        // Each run's page image or text, emptied at start-up of what a crash left.
        data.join("offline-scratch"),
    ));
    let vision = Arc::new(kalamu_offline::Vision::new(
        kalamu_offline::ModelManager::new(data.join("ocr-models"), &kalamu_offline::VISION),
        llama.clone(),
    ));
    let llm = Arc::new(kalamu_offline::LocalLlm::new(
        kalamu_offline::ModelManager::new(data.join("language-models"), &kalamu_offline::LLM),
        llama.clone(),
    ));
    // The search by meaning's model on this computer, taking turns with them.
    let embedder = Arc::new(kalamu_offline::LocalEmbedder::new(
        kalamu_offline::ModelManager::new(
            data.join("embedding-models"),
            &kalamu_offline::EMBEDDING,
        ),
        llama.clone(),
    ));
    // Whisper on Windows also has a helper for the graphics processor (Vulkan), which follows
    // the same Settings choice as the OCR and language models.
    let whisper = Arc::new(kalamu_offline::Whisper::with_helper(
        models.clone(),
        kalamu_offline::Whisper::locate_helper(&app_dir),
        settings.ocr_graphics_processor,
    ));
    // Read before the engine takes the catalogue.
    let embedding_models = catalog.embedding_models().to_vec();
    // The providers that never change while the app runs; the servers' are added to them here
    // and again whenever the servers change (`commands::servers`).
    let mut fixed_providers = kalamu_providers::registry_at(http.clone(), &addresses);
    fixed_providers.push(whisper.clone());
    fixed_providers.push(Arc::new(kalamu_offline::Tesseract::new(tessdata.clone())));
    fixed_providers.push(vision.clone());
    fixed_providers.push(llm.clone());
    let providers = commands::servers::providers(&fixed_providers, &http, &servers);
    let engine = Engine::new(
        store.clone(),
        providers,
        catalog,
        prompts,
        keys.clone(),
        EngineConfig {
            concurrency: settings.pages_at_once() as usize,
            app_version: env!("CARGO_PKG_VERSION").into(),
            ffmpeg,
            listening_cache: data.join("listening"),
            playback: platform::PLAYBACK,
            snapshots: data.join("snapshots"),
            // Asked before a job starts: a disk too full pauses it, saying so (#288).
            free_space: Some(crate::storage::free_space as kalamu_engine::FreeSpace),
            ..EngineConfig::default()
        },
    );
    // The researcher's limits per provider, from Settings › API keys › More choices.
    engine.set_requests_per_minute(settings.per_minute());
    // The default ceiling and the pause past the estimate, from Settings › Spending.
    engine.set_spending_rules(settings.spending_rules());
    // Each result's provenance names the project documents its source is.
    engine.set_source_documents(Arc::new(kalamu_projects::Projects::new(
        store.clone(),
        store.clone(),
    )));
    let embedders = embedding(&http, &addresses, &embedder);
    let meaning = kalamu_engine::Meaning::new(
        engine.clone(),
        search.clone(),
        vectors,
        store.clone(),
        embedders,
        embedding_models,
    );
    // The servers' embedders, handed in again whenever the servers change (#373).
    meaning.set_server_embedders(commands::servers::embedders(&http, &servers));
    match meaning.recover() {
        Ok(0) => {}
        Ok(n) => tracing::info!(
            runs = n,
            "preparations for the search by meaning interrupted"
        ),
        Err(e) => tracing::warn!(error = %e, "preparations for the search by meaning not checked"),
    }
    let interrupted = engine.recover().unwrap_or_default();
    // Batches the provider still holds are collected below; nothing else is sent until
    // the researcher resumes the job.
    let waiting = engine.jobs_waiting_for_batches().unwrap_or_default();
    if !interrupted.is_empty() {
        tracing::info!(count = interrupted.len(), "jobs interrupted at last close");
    }
    commands::remember_interrupted(interrupted);
    let state = AppState {
        engine,
        projects,
        dictionary,
        archive: store.clone(),
        result_cache: store.clone(),
        search,
        meaning,
        search_generation: Arc::default(),
        search_preparation: Arc::default(),
        photo_check: Mutex::default(),
        models,
        whisper,
        tessdata,
        llama,
        vision,
        llm,
        embedder,
        keys,
        grants,
        exports: Arc::new(crate::exports::ExportLedger::open(
            data.join("exports.json"),
        )),
        settings: Mutex::new(settings),
        servers: Mutex::new(servers),
        server_edits: tokio::sync::Mutex::new(()),
        trials: Mutex::default(),
        trials_running: Mutex::default(),
        fixed_providers,
        paths,
        http,
        preview: Mutex::new(None),
        pipelines: Mutex::new(pipelines),
        workflows: Mutex::new(workflows),
        profiles: Mutex::new(profiles),
        quitting: std::sync::atomic::AtomicBool::new(false),
        draft_open: std::sync::atomic::AtomicBool::new(false),
    };
    Ok((state, store, waiting, database))
}

/// The embedders the search by meaning calls, given to the engine as values so that it never
/// matches on a provider's or a model's name. THE ONE PLACE they are gathered: the cloud
/// providers', then the one run on this computer. The models offered are the catalogue's.
fn embedding(
    http: &reqwest::Client,
    addresses: &kalamu_providers::Addresses,
    local: &Arc<kalamu_offline::LocalEmbedder>,
) -> Vec<Arc<dyn kalamu_core::Embedder>> {
    let mut embedders = kalamu_providers::embedders_at(http.clone(), addresses);
    embedders.push(local.clone());
    embedders
}

/// The search by meaning's progress to the interface.
fn forward_meaning(app: &tauri::App, meaning: &Arc<kalamu_engine::Meaning>) {
    let mut events = meaning.subscribe();
    let handle = app.handle().clone();
    tauri::async_runtime::spawn(async move {
        loop {
            match events.recv().await {
                Ok(progress) => {
                    let _ = handle.emit(MEANING_PROGRESS_EVENT, &progress);
                }
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {}
                Err(_) => break,
            }
        }
    });
}

/// Progress to the interface. A workflow step started from a project is tied to its documents as
/// a job started from the project is.
fn forward_progress(app: &tauri::App, engine: &Arc<Engine>, store: &Arc<SqliteStore>) {
    let mut events = engine.subscribe();
    let handle = app.handle().clone();
    let linker = kalamu_projects::Projects::new(store.clone(), store.clone());
    let runs = engine.clone();
    tauri::async_runtime::spawn(async move {
        loop {
            match events.recv().await {
                Ok(event) => {
                    if let kalamu_core::ProgressEvent::StepStarted { run_id, job_id, .. } = &event {
                        link_step(&runs, &linker, *run_id, *job_id);
                    }
                    let _ = handle.emit(PROGRESS_EVENT, &event);
                }
                Err(tokio::sync::broadcast::error::RecvError::Lagged(n)) => {
                    tracing::warn!(n, "progress events dropped");
                }
                Err(_) => break,
            }
        }
    });
}

/// Keeps the computer from sleeping while the engine runs work at once (a job's calls or an
/// offline model, the search by meaning's preparation), and lets it sleep again when none runs;
/// a job waiting for a batch keeps nothing awake. The screen may still turn off.
fn keep_awake(engine: &Arc<Engine>) {
    let mut awake = engine.awake();
    tauri::async_runtime::spawn(async move {
        let mut kept = false;
        loop {
            let wanted = *awake.borrow_and_update() > 0;
            if wanted != kept {
                platform::keep_awake(wanted);
                kept = wanted;
            }
            if awake.changed().await.is_err() {
                break;
            }
        }
        if kept {
            platform::keep_awake(false);
        }
    });
}

/// Work left from the last close: workflow steps whose input became ready, files left out of
/// date, and batches the providers still hold.
fn resume(engine: &Arc<Engine>, waiting: Vec<JobId>) {
    // Workflow steps whose input became ready as the app closed: their jobs are made,
    // and wait for the researcher like any interrupted job. After subscribing, so a
    // step of a project's run is tied to its documents as any other.
    if let Err(e) = engine.resume_runs() {
        tracing::warn!(error = %e, "workflow runs not resumed");
    }

    // Files a crash or a failed write left out of date, written off the window's thread. One
    // whose folder cannot be reached yet (a share, a folder the Mac App Store's build has no
    // grant for) keeps its mark and is tried again at the next write that asks for it.
    let writing = engine.clone();
    std::thread::spawn(move || match writing.write_outdated() {
        Ok(0) => {}
        Ok(count) => tracing::warn!(count, "files out of date not written at launch"),
        Err(e) => tracing::warn!(error = %e, "files out of date not written at launch"),
    });

    // Collect the answers of batches sent before the app was last closed, then delete what
    // ended batches left in the providers' storage (jobs collecting now clean up their own).
    let resumed = engine.clone();
    tauri::async_runtime::spawn(async move {
        for id in waiting {
            if let Err(e) = resumed.collect_waiting(id) {
                tracing::warn!(job = %id, error = %e, "batches not collected");
            }
        }
        if let Err(e) = resumed.clean_up_batches().await {
            tracing::warn!(error = %e, "batch files not cleaned up at launch");
        }
    });
}

/// Removes the daily logs last written more than [`LOG_DAYS`] days ago. The appender keeps
/// [`LOG_DAYS`] files, one for each day Kalamu ran, so on a computer it does not run on every
/// day they reached back further than the month Settings promises (1.13.0-rc2, A4).
fn remove_old_logs(dir: &std::path::Path) {
    let Some(cutoff) = std::time::SystemTime::now().checked_sub(std::time::Duration::from_secs(
        LOG_DAYS as u64 * 24 * 60 * 60,
    )) else {
        return;
    };
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let old = entry
            .metadata()
            .and_then(|m| m.modified())
            .is_ok_and(|at| at < cutoff);
        if old && name.to_string_lossy().starts_with("kalamu.log.") {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

fn init_logging(dir: &std::path::Path) -> Option<WorkerGuard> {
    remove_old_logs(dir);
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| "kalamu=info,kalamu_lib=info,kalamu_engine=info,warn".into());
    // Release builds have no console, and long batch jobs need a record: log to a daily file
    // (`kalamu.log.2026-11-10`), the last month of them kept.
    let appender = match tracing_appender::rolling::RollingFileAppender::builder()
        .rotation(tracing_appender::rolling::Rotation::DAILY)
        .filename_prefix("kalamu.log")
        .max_log_files(LOG_DAYS)
        .build(dir)
    {
        Ok(appender) => appender,
        Err(e) => {
            eprintln!("no log file in {}: {e}", dir.display());
            record_panics(dir);
            return None;
        }
    };
    let (file, guard) = tracing_appender::non_blocking(appender);
    let _ = tracing_subscriber::registry()
        .with(filter)
        .with(
            tracing_subscriber::fmt::layer()
                .with_ansi(false)
                .with_writer(file),
        )
        .with(tracing_subscriber::fmt::layer())
        .try_init();
    record_panics(dir);
    Some(guard)
}

/// Writes a panic to `panic.log` before the process ends. A panic in a command aborts the app
/// (it cannot unwind through the webview), and the daily log is written from a background thread
/// that may not get to it.
///
/// Bounded (#288): past [`kalamu_diagnostics::PANIC_LOG_LIMIT`] the file is moved to
/// `panic.log.old`, replacing the one before, and each crash's record is cut to
/// [`kalamu_diagnostics::PANIC_RECORD_LIMIT`], so a crash repeated at every launch cannot fill
/// the disk. The diagnostics file carries both.
///
/// The backtrace is written in full (`{:#}`): each frame's address beside its name, and the
/// address this very function was loaded at, its anchor. On a Mac the names are in the app
/// (`strip = "debuginfo"` keeps its symbol table). On Windows they are in `kalamu.pdb`, kept
/// with each release rather than shipped: the anchor gives where the program was loaded, so the
/// maintainer names each address from that release's PDB
/// ([decision](../../docs/decisions/2026-11-28-diagnostics-file.md)).
fn record_panics(dir: &std::path::Path) {
    let [current, earlier] = kalamu_diagnostics::PANIC_LOGS;
    let path = dir.join(current);
    let old = dir.join(earlier);
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        use std::io::Write;
        if std::fs::metadata(&path).is_ok_and(|meta| kalamu_diagnostics::panic_log_full(meta.len()))
        {
            let _ = std::fs::rename(&path, &old);
        }
        let thread = std::thread::current();
        let anchor = record_panics as fn(&std::path::Path);
        let line = format!(
            "{} panic in thread '{}': {info}
Kalamu {} ({}), anchor kalamu_lib::setup::record_panics at {anchor:p}
{:#}
",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or_default(),
            thread.name().unwrap_or("unnamed"),
            env!("CARGO_PKG_VERSION"),
            std::env::consts::ARCH,
            std::backtrace::Backtrace::force_capture(),
        );
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
        {
            let mut record =
                kalamu_diagnostics::cut_to_bytes(&line, kalamu_diagnostics::PANIC_RECORD_LIMIT)
                    .to_owned();
            if record.len() < line.len() {
                record.push_str("\n(cut)\n");
            }
            let _ = file.write_all(record.as_bytes());
        }
        tracing::error!("{info}");
        previous(info);
    }));
}

/// Ties a workflow step's job to the documents of the project its run was started from.
fn link_step(
    engine: &Engine,
    projects: &kalamu_projects::Projects,
    run: kalamu_core::RunId,
    job: kalamu_core::JobId,
) {
    let Ok(view) = engine.run_view(run) else {
        return;
    };
    if let Some(project) = view.run.project
        && let Err(e) = projects.link_job(project, job, view.run.collection)
    {
        tracing::warn!(run = %run, job = %job, error = %e, "workflow step not tied to its project");
    }
}
