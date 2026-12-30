//! What the open app lends a command handed to it over the local channel ([`crate::ipc`]),
//! beyond its engine, its job database and its search.
//!
//! Standing alone, the command line reads the settings, the servers and the keys from the disk
//! and the keychain and writes them back: nothing else holds them. Inside the open app that
//! would go behind the app's back, which holds each in memory and writes it under its own
//! locks: a consent withdrawn here would come back with the window's next save, a key saved
//! here would not be the one the app's engine reads, a model removed here might be one its
//! engine has loaded. So a handed command asks the app instead, through this trait, which the
//! app implements over its own state: the same locks, the same copies, the same functions its
//! window's commands call. `kalamu-cli` still knows nothing of Tauri.

use std::sync::Arc;

use kalamu_catalog::OwnServers;
use kalamu_core::Embedder;
use kalamu_engine::KeySource;
use kalamu_shell::exports::ExportLedger;
use kalamu_shell::second_place::Second;
use kalamu_shell::settings::Settings;
use kalamu_store::protect::Protection;

use crate::ipc::Changed;
pub use crate::keys::Keychain;
pub use kalamu_shell::providers::Offline as OfflineEngines;

/// The open app's own state, as a handed command reads and changes it.
pub trait Host: Send + Sync {
    /// The settings as the app holds them now.
    fn settings(&self) -> Settings;

    /// Changes the settings in the app's turn and under its lock: `change` is handed the
    /// settings as they are at that moment and answers what to save. The app saves them, makes
    /// them what runs, as its window's save does, and keeps them; it answers what was saved.
    /// Nothing is saved when `change` refuses, and its words are answered.
    fn change_settings(
        &self,
        change: &mut dyn FnMut(&Settings) -> Result<Settings, String>,
    ) -> Result<Settings, String>;

    /// The researcher's servers as the app holds them now.
    fn servers(&self) -> OwnServers;

    /// Makes `next` the researcher's servers, in the app's turn: written to `servers.json`,
    /// kept, and handed to the engine with their providers, embedders and models. Refused when
    /// the list is no longer `from`, the one the command started from: the window changed it
    /// meanwhile.
    fn publish_servers(&self, from: &OwnServers, next: &OwnServers) -> Result<(), ServersKept>;

    /// The keychain as the app reads and writes it: through the keys it holds in memory, so a
    /// key saved or removed is the one its engine uses at the next request.
    fn keychain(&self) -> Arc<dyn Keychain>;

    /// The keys the app's engine sends with its requests.
    fn keys(&self) -> Arc<dyn KeySource>;

    /// The app's own offline engines and their model folders: a model its engine has loaded is
    /// known to be in use, and one downloaded is there for it at once.
    fn offline(&self) -> OfflineEngines;

    /// The search by meaning's embedders as they are now, the servers' among them.
    fn embedders(&self) -> Vec<Arc<dyn Embedder>>;

    /// The job database's protection the app holds: its copies, and the one turn in which a
    /// copy goes to the second place.
    fn protection(&self) -> Arc<Protection>;

    /// Told that the second place of the safety copies was chosen, with what became of the
    /// newest copy sent there (`sent`), or given up (`None`): the app keeps it for Settings,
    /// which would otherwise show what the launch found until the next one.
    fn second_place_changed(&self, sent: Option<Second>);

    /// The list of the files exports wrote, the one the app's window records in and asks: a
    /// table a handed command writes is recognised by the window's next export, and the other
    /// way round.
    fn exports(&self) -> Arc<ExportLedger>;

    /// Told what a command may have changed on the disk that the app holds a copy of, to read
    /// again: once it ended, or as it changes it when it goes on for long.
    fn changed(&self, changed: Changed);

    /// Restricts the temporary file at `path` that will become `kalamu-ipc.json` to the current
    /// user before the session token is written to it. On Unix `write_endpoint` sets mode
    /// `0o600` directly; on Windows the app sets a protected user-only DACL so a data folder
    /// moved onto a shared directory does not inherit read access for other local users.
    fn restrict_endpoint_file(&self, _path: &std::path::Path) -> std::io::Result<()> {
        Ok(())
    }
}

/// Why the servers were left as they were.
#[derive(Debug, thiserror::Error)]
pub enum ServersKept {
    /// The list changed in the app's window while the command ran.
    #[error(
        "your servers were changed in Kalamu's window while this command ran: nothing was \
         saved, run the command again"
    )]
    Changed,
    /// `servers.json` could not be written.
    #[error("the list of your servers could not be written: {0}")]
    Write(String),
}
