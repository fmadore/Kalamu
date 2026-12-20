//! The middle of a launch, the same in both shells: from the researcher's settings and servers
//! to the providers ([`providers`]) and to an engine made and configured ([`engine`]).
//!
//! What comes before stays each shell's own: the data folder held, the job database opened
//! through its protection (the app offers a copy of a damaged one, the command line never
//! chooses), the settings and the libraries read. So does what comes after: the app's search by
//! meaning, the work left from its last close picked up, every run recovered; the command
//! line's jobs recovered, and only the run it is asked about.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use kalamu_catalog::{Catalog, OwnServers};
use kalamu_core::{Embedder, Provider};
use kalamu_engine::{Engine, FreeSpace, KeySource};
use kalamu_media::{Ffmpeg, Playback};
use kalamu_prompts::PromptLibrary;
use kalamu_providers::Addresses;
use kalamu_store::SqliteStore;

use super::providers::Offline;
use super::settings::Settings;

/// The providers and embedders a shell runs with.
pub struct Made {
    /// The one client every provider and embedder sends through.
    pub http: reqwest::Client,
    /// The engines inside Kalamu and their model folders.
    pub offline: Offline,
    /// The providers that never change while the shell runs: the cloud services' and the
    /// engines inside Kalamu.
    pub fixed_providers: Vec<Arc<dyn Provider>>,
    /// The fixed ones, then one per server of the researcher's own.
    pub providers: Vec<Arc<dyn Provider>>,
    /// The search by meaning's embedders that never change: the cloud providers', then the
    /// one run on this computer. The servers' are asked apart ([`super::servers::embedders`]).
    pub fixed_embedders: Vec<Arc<dyn Embedder>>,
}

/// The providers as both shells make them: the engines inside Kalamu, on the graphics
/// processor Settings names, with their files in `data` and their programs in `programs`; each
/// cloud provider at its address in `addresses`; one provider per server in `servers`.
pub fn providers(
    data: &Path,
    settings: &Settings,
    servers: &OwnServers,
    programs: &[PathBuf],
    addresses: &Addresses,
) -> Made {
    let http = kalamu_providers::client();
    let offline = super::providers::offline(
        data,
        programs,
        settings.ocr_graphics_processor,
        settings.graphics_processor.clone(),
    );
    let fixed_providers = super::providers::fixed(&http, addresses, &offline);
    let providers = super::servers::providers(&fixed_providers, &http, servers);
    let fixed_embedders = super::search::embedders(&http, addresses, &offline.embedder);
    Made {
        http,
        offline,
        fixed_providers,
        providers,
        fixed_embedders,
    }
}

/// What an engine is made from, beyond the data folder and the settings.
pub struct Parts {
    pub store: Arc<SqliteStore>,
    pub providers: Vec<Arc<dyn Provider>>,
    /// The model list in use, the researcher's servers merged in.
    pub catalog: Catalog,
    pub prompts: PromptLibrary,
    pub keys: Arc<dyn KeySource>,
    /// The bundled FFmpeg, when it was found.
    pub ffmpeg: Option<Ffmpeg>,
    /// The formats the review's player plays on this system.
    pub playback: Playback,
    /// The free space on a disk, as the shell asks the system.
    pub free_space: FreeSpace,
    /// What provenance says wrote the files, when it is not the app's window.
    pub interface: Option<String>,
    /// The settings as the shell holds and changes them, which the engine asks for the
    /// researcher's consent before work leaves this computer ([`crate::consent::Agreed`]).
    /// Required: an engine that is not handed them sends nothing off this computer.
    pub settings_now: Arc<Mutex<Settings>>,
}

/// The engine made and configured as both shells run it: its working folders in `data`,
/// Settings' pages at once, limits a minute and spending rules, the projects (whose
/// documents a source is, which are kept on this computer), and the researcher's consent to
/// each provider, read from the settings the shell holds whenever work is made or started. Nothing is recovered or resumed
/// here: each shell picks up its own.
pub fn engine(data: &Path, settings: &Settings, parts: Parts) -> Arc<Engine> {
    let mut config = super::engine::config(
        data,
        settings,
        parts.ffmpeg,
        parts.playback,
        Some(parts.free_space),
    );
    config.interface = parts.interface;
    let engine = Engine::new(
        parts.store.clone(),
        parts.providers,
        parts.catalog,
        parts.prompts,
        parts.keys,
        config,
    );
    super::engine::configure(&engine, settings, &parts.store);
    engine.set_consents(super::consent::Agreed::new(parts.settings_now));
    engine
}
