//! The engine as each shell builds it from the data folder and the researcher's settings: the
//! same pages at once, limits a minute, spending rules and projects, so a job runs alike from the
//! app and from `kalamu-cli`.

use std::path::Path;
use std::sync::Arc;

use kalamu_engine::{Engine, EngineConfig, FreeSpace};
use kalamu_media::{Ffmpeg, Playback};
use kalamu_store::SqliteStore;

use super::settings::Settings;

/// The engine's configuration: its working folders in `data`, Settings' pages at once, and what
/// the shell gives (the bundled FFmpeg, the player's formats, the disk's free space).
pub fn config(
    data: &Path,
    settings: &Settings,
    ffmpeg: Option<Ffmpeg>,
    playback: Playback,
    free_space: Option<FreeSpace>,
) -> EngineConfig {
    EngineConfig {
        concurrency: settings.pages_at_once() as usize,
        app_version: env!("CARGO_PKG_VERSION").into(),
        ffmpeg,
        listening_cache: data.join("listening"),
        playback,
        snapshots: data.join("snapshots"),
        // Asked before a job starts: a disk too full pauses it, saying so (#288).
        free_space,
        ..EngineConfig::default()
    }
}

/// What the engine takes from Settings once made, and the projects: whose documents a source
/// is, named in its results' provenance, and which are kept on this computer, refused work that
/// would leave it (#282).
pub fn configure(engine: &Engine, settings: &Settings, store: &Arc<SqliteStore>) {
    // The researcher's limits per provider, from Settings › API keys › More choices.
    engine.set_requests_per_minute(settings.per_minute());
    // The default ceiling and the pause past the estimate, from Settings › Spending.
    engine.set_spending_rules(settings.spending_rules());
    engine.set_source_documents(Arc::new(kalamu_projects::Projects::new(
        store.clone(),
        store.clone(),
    )));
}
