//! The command line's shell, made as the app's `setup.rs` makes the app's: the data folder the
//! app uses (or `--data-dir`), held against the app and another command line, the job database
//! opened through the store's protection, the researcher's settings, libraries and servers, the
//! providers and the engine, each from the same code the app runs (`kalamu-shell`). Nothing the app
//! does only for its window is done here: no tray, no day's copy of the database, no workflow
//! run resumed, no batch collected at launch. The search index and the vectors are opened only
//! by the commands that search (`projects/search.rs`), through the same `kalamu-shell` code.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use kalamu_catalog::Catalog;
use kalamu_core::{Embedder, Provider, ProviderId};
use kalamu_engine::{Engine, KeySource};
use kalamu_prompts::{PipelineLibrary, PromptLibrary};
use kalamu_storage::lock::{Held, InUse};
use kalamu_store::SqliteStore;
use kalamu_store::protect::{Choice, Protection};

use crate::exit::CliError;
use kalamu_shell::exports::ExportLedger;
use kalamu_shell::launch;
use kalamu_shell::settings::Settings;

/// How often, and how far apart, the folder's lock is tried: an app quitting may take a moment
/// to let go of it.
const LOCK_TRIES: u32 = 8;
const LOCK_WAIT: Duration = Duration::from_millis(250);

/// How a refusal ends when the folder may be free later. A watch, which tries again by itself,
/// leaves it out.
pub const RUN_AGAIN: &str = ", then run the command again";

/// What provenance says wrote the files: not the app's window.
pub const INTERFACE: &str = "command line";

/// Everything a command needs, held until it ends: the folder's locks with it.
pub struct Shell {
    pub engine: Arc<Engine>,
    /// The job database, for the tests' projects; the commands reach it through the engine.
    #[cfg_attr(not(test), allow(dead_code))]
    pub store: Arc<SqliteStore>,
    pub settings: Settings,
    pub pipelines: PipelineLibrary,
    /// The data folder in use, for the commands that read or write its files.
    pub data: PathBuf,
    /// The app's logs, when the data folder is the app's (not `--data-dir`); `None` in tests.
    pub logs: Option<PathBuf>,
    /// The search by meaning's embedders: the cloud providers', Kalamu's own, then the
    /// servers'; none in tests, which give their stand-ins.
    pub embedders: Vec<Arc<dyn Embedder>>,
    /// Shared search index when running inside the open app over IPC; `None` standalone.
    pub search: Option<Arc<kalamu_search::Search>>,
    /// Shared search-by-meaning runner when running inside the open app over IPC; `None`
    /// standalone.
    pub meaning: Option<Arc<kalamu_engine::Meaning>>,
    /// The list of the files exports wrote: the open app's own when running inside it, else
    /// read from `exports.json` once, this command line being the folder's only user.
    pub exports: Arc<ExportLedger>,
    /// The open app's own state when running inside it over IPC ([`crate::host`]); `None`
    /// standalone, where the disk and the keychain are the only copies.
    pub host: Option<Arc<dyn crate::host::Host>>,
    /// The settings as the engine asks them for the researcher's consent
    /// ([`kalamu_shell::consent::Agreed`]), kept equal to `settings` by
    /// [`Shell::change_settings`]; `None` inside the open app, whose engine asks the app's own.
    consents: Option<Arc<Mutex<Settings>>>,
    /// Consent given for this run alone (`--allow-send`, a yes at a terminal), held until the
    /// command ends and never written: to send files ([`Shell::agree_for_now`]), and a project's
    /// text for its search by meaning ([`Shell::agree_to_meaning_for_now`]).
    agreed_for_now: Mutex<Vec<kalamu_engine::AgreedForNow>>,
    agreed_to_meaning: Mutex<Vec<kalamu_engine::MeaningAgreedForNow>>,
    /// Kept for as long as the command runs; `None` in tests or when running inside the open app.
    _held: Option<Held>,
}

/// What the command line was asked about where things are.
pub struct Choices {
    /// `--data-dir`: this folder rather than the app's.
    pub data_dir: Option<PathBuf>,
    /// Off with `--no-keychain`: keys come from the environment only.
    pub keychain: bool,
}

/// The providers and keys a shell is made with: the app's, or a test's stand-ins.
pub struct Wiring {
    pub providers: Option<Vec<Arc<dyn Provider>>>,
    pub keys: Arc<dyn KeySource>,
}

/// Result of opening the data folder for `kalamu-cli`: either the CLI acquired the locks and
/// built its own standalone [`Shell`], or the desktop app holds `kalamu.lock` on the returned
/// data folder so the CLI can delegate over the local IPC channel (#345).
pub enum OpenedShell {
    Local(Box<Shell>),
    AppRunning(PathBuf),
}

impl Shell {
    /// Opens a standalone shell, or reports that the desktop app currently holds `kalamu.lock`
    /// on this data folder so the caller can hand the command to it over [`crate::ipc`].
    pub fn open_or_delegate(choices: &Choices) -> Result<OpenedShell, CliError> {
        let data = data_folder(choices.data_dir.as_deref())?;
        // When `kalamu-ipc.json` is already present, check the lock once with zero wait so
        // delegating to the open app starts immediately instead of waiting 2 s.
        let (tries, wait) = if crate::ipc::read_endpoint(&data).is_some() {
            (1, Duration::ZERO)
        } else {
            (LOCK_TRIES, LOCK_WAIT)
        };
        let held = match kalamu_storage::lock::hold_for_command_line(&data, tries, wait) {
            Ok(held) => held,
            Err(InUse::App(folder)) => return Ok(OpenedShell::AppRunning(folder)),
            Err(other) => return Err(in_use(other)),
        };
        // No desktop app holds the lock: remove any stale IPC file a crash may have left.
        crate::ipc::remove_endpoint(&data);
        let keys = Arc::new(crate::keys::CliKeys::new(choices.keychain));
        let mut shell = Self::assemble(
            data,
            Some(held),
            Wiring {
                providers: None,
                keys,
            },
        )?;
        if choices.data_dir.is_none() {
            shell.logs = kalamu_shell::folders::logs(&shell.data);
        }
        // The app keeps the computer awake for what it runs; alone, the command line does. Only
        // within a runtime, without which nothing runs.
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            runtime.spawn(kalamu_shell::awake::follow(&shell.engine));
        }
        Ok(OpenedShell::Local(Box::new(shell)))
    }

    /// The shell on the folder asked for, or the app's: refused while Kalamu or another
    /// `kalamu-cli` uses it.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn open(choices: &Choices) -> Result<Self, CliError> {
        match Self::open_or_delegate(choices)? {
            OpenedShell::Local(shell) => Ok(*shell),
            OpenedShell::AppRunning(folder) => Err(in_use(InUse::App(folder))),
        }
    }

    /// The shell on `data`, its locks already held (or none, in tests).
    pub fn assemble(data: PathBuf, held: Option<Held>, wiring: Wiring) -> Result<Self, CliError> {
        // The job database, copied before an update changes it. One that cannot be read is
        // left as it is: the app offers its newest copy, which a command line does not choose.
        let protection = Protection::new(data.join("jobs.sqlite"), data.join("backups"));
        let opened = protection.open(|_| Choice::Quit).map_err(|e| {
            CliError::Other(format!(
                "the job database cannot be opened ({e}); open Kalamu, which offers its newest \
                 copy when the file is damaged"
            ))
        })?;
        let store = Arc::new(opened.store);
        // The usual settings in place of ones that cannot be read would drop the spending limits
        // and what was agreed to be sent, with nobody told: the app, which can say so, sets the
        // file aside.
        let settings = Settings::read(&data.join("settings.json")).map_err(|e| {
            CliError::Other(format!(
                "the settings (settings.json in the data folder) cannot be read ({e}), so the \
                 spending limits in them are not known: open Kalamu, which sets the file aside \
                 and starts from the usual settings, or put the file right"
            ))
        })?;
        let library = |e: kalamu_prompts::PromptError| {
            CliError::Other(format!(
                "the saved prompts or pipelines cannot be opened: {e}"
            ))
        };
        let prompts = PromptLibrary::open(&data.join("presets")).map_err(library)?;
        let pipelines = PipelineLibrary::open(&data.join("pipelines")).map_err(library)?;
        // The model list in use, kept current by the app and by `models --refresh`.
        let servers = own_servers(&data)?;
        let kept = std::fs::read_to_string(data.join("catalog.json")).ok();
        let catalog = Catalog::newest(kept.as_deref()).with_servers(&servers);
        let programs = kalamu_shell::folders::program_folders();
        let ffmpeg = kalamu_media::Ffmpeg::locate(&programs);
        // The providers, the embedders and the engine as the app makes them at launch
        // (`kalamu_shell::launch`); a test gives its stand-ins and has no embedder.
        let (providers, embedders) = match wiring.providers {
            Some(providers) => (providers, Vec::new()),
            None => {
                let made = launch::providers(
                    &data,
                    &settings,
                    &servers,
                    &programs,
                    &kalamu_providers::Addresses::default(),
                );
                let mut embedders = made.fixed_embedders;
                embedders.extend(kalamu_shell::servers::embedders(&made.http, &servers));
                (made.providers, embedders)
            }
        };
        let consents = Arc::new(Mutex::new(settings.clone()));
        let engine = launch::engine(
            &data,
            &settings,
            launch::Parts {
                settings_now: consents.clone(),
                store: store.clone(),
                providers,
                catalog,
                prompts,
                keys: wiring.keys,
                ffmpeg,
                playback: kalamu_media::Playback::default(),
                free_space,
                interface: Some(INTERFACE.into()),
            },
        );
        // No other Kalamu uses the folder (its lock is held), so a job left running is one a
        // crash or a closed terminal cut short: resumable, as at the app's launch.
        engine.recover()?;
        Ok(Self {
            engine,
            store,
            settings,
            pipelines,
            logs: None,
            embedders,
            search: None,
            meaning: None,
            exports: Arc::new(ExportLedger::open(data.join("exports.json"))),
            host: None,
            data,
            consents: Some(consents),
            agreed_for_now: Mutex::default(),
            agreed_to_meaning: Mutex::default(),
            _held: held,
        })
    }

    /// A shell attached to the already-open desktop app's engine, store, search and meaning
    /// indices (#345); takes no folder lock because the app holds `kalamu.lock`. The settings
    /// are the app's own as it holds them now, not the file's.
    pub fn from_live(live: &crate::ipc::LiveApp) -> Result<Self, CliError> {
        let settings = live.host.settings();
        let pipelines = PipelineLibrary::open(&live.data.join("pipelines"))
            .map_err(|e| CliError::Other(format!("the saved pipelines cannot be opened: {e}")))?;
        Ok(Self {
            engine: live.engine.clone(),
            store: live.store.clone(),
            settings,
            pipelines,
            data: live.data.clone(),
            logs: Some(live.logs.clone()),
            embedders: live.host.embedders(),
            search: Some(live.search.clone()),
            meaning: Some(live.meaning.clone()),
            exports: live.host.exports(),
            host: Some(live.host.clone()),
            consents: None,
            agreed_for_now: Mutex::default(),
            agreed_to_meaning: Mutex::default(),
            _held: None,
        })
    }

    /// Tells the open app's window, if this runs inside it, that the list of projects is no longer
    /// the one it shows.
    pub fn projects_changed(&self) {
        if let Some(host) = &self.host {
            host.changed(crate::ipc::Changed {
                projects: true,
                ..Default::default()
            });
        }
    }

    /// THE ONE WAY the command line changes the settings. `change` is handed the settings as
    /// they are and answers what to save. Standing alone they are saved to `settings.json`;
    /// inside the open app they are changed in the app's own turn, under its lock, saved and
    /// made what runs by the app ([`crate::host::Host::change_settings`]), so that a save from
    /// the window never brings back what this changed. Nothing is saved when `change` refuses.
    pub fn change_settings(
        &mut self,
        change: impl FnOnce(&Settings) -> Result<Settings, CliError>,
    ) -> Result<(), CliError> {
        let not_saved = |e: &dyn std::fmt::Display| {
            CliError::Other(format!("the settings could not be saved: {e}"))
        };
        let Some(host) = self.host.clone() else {
            let next = change(&self.settings)?;
            next.save(&self.data.join("settings.json"))
                .map_err(|e| not_saved(&e))?;
            // What the engine asks for consent follows at once: consent withdrawn here (a
            // server's address changed) refuses the next request.
            if let Some(consents) = &self.consents {
                *consents.lock().unwrap_or_else(PoisonError::into_inner) = next.clone();
            }
            self.settings = next;
            return Ok(());
        };
        let mut change = Some(change);
        let mut refused = None;
        let saved = host.change_settings(&mut |now| {
            let change = change.take().ok_or("asked twice")?;
            change(now).map_err(|e| {
                let said = e.to_string();
                refused = Some(e);
                said
            })
        });
        if let Some(refused) = refused {
            return Err(refused);
        }
        self.settings = saved.map_err(|e| not_saved(&e))?;
        Ok(())
    }

    /// Agrees to send files to `providers` for this run alone: held by the engine's checks
    /// until this shell, and so the command, ends; never written, and never the app's consent.
    pub fn agree_for_now(&self, providers: &[ProviderId]) {
        let agreed = self.engine.consent_for_now(providers);
        self.agreed_for_now
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(agreed);
    }

    /// Agrees to send `project`'s text, and then its questions, to the provider of its search
    /// by meaning's model for this run alone, as [`Shell::agree_for_now`] agrees to send files:
    /// `meaning` may be the open app's own, which outlives the command.
    pub fn agree_to_meaning_for_now(
        &self,
        meaning: &Arc<kalamu_engine::Meaning>,
        project: kalamu_core::ProjectId,
    ) -> Result<(), kalamu_engine::MeaningError> {
        let agreed = meaning.consent_for_now(project)?;
        self.agreed_to_meaning
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(agreed);
        Ok(())
    }

    /// The researcher's servers: as the open app holds them, or as `servers.json` does.
    pub fn servers(&self) -> Result<kalamu_catalog::OwnServers, CliError> {
        match &self.host {
            Some(host) => Ok(host.servers()),
            None => own_servers(&self.data),
        }
    }

    /// Makes `next` the researcher's servers, `from` being the list the command started from:
    /// written to `servers.json`, or, inside the open app, published by the app in its own
    /// turn and handed to its engine ([`crate::host::Host::publish_servers`]).
    pub fn publish_servers(
        &self,
        from: &kalamu_catalog::OwnServers,
        next: &kalamu_catalog::OwnServers,
    ) -> Result<(), CliError> {
        match &self.host {
            Some(host) => host
                .publish_servers(from, next)
                .map_err(|e| CliError::Other(e.to_string())),
            None => {
                kalamu_shell::servers::write(&self.data.join("servers.json"), next).map_err(|e| {
                    CliError::Other(format!(
                        "the list of your servers could not be written: {e}"
                    ))
                })
            }
        }
    }

    /// The offline engines and their model folders: the open app's own, or ones made for this
    /// command as the app makes its own at launch.
    pub fn offline(&self) -> kalamu_shell::providers::Offline {
        match &self.host {
            Some(host) => host.offline(),
            None => kalamu_shell::providers::offline(
                &self.data,
                &kalamu_shell::folders::program_folders(),
                self.settings.ocr_graphics_processor,
                self.settings.graphics_processor.clone(),
            ),
        }
    }

    /// The job database's protection: the open app's own, or one on this folder.
    pub fn protection(&self) -> Arc<Protection> {
        match &self.host {
            Some(host) => host.protection(),
            None => Arc::new(Protection::new(
                self.data.join("jobs.sqlite"),
                self.data.join("backups"),
            )),
        }
    }

    /// Where the key commands read and write, and the keys they test with: the open app's
    /// keychain and its engine's keys, the environment unread; or, standing alone, the system
    /// keychain (none with `--no-keychain`) and the environment's variables then the keychain.
    pub fn key_places(&self, keychain: bool) -> KeysHeld {
        match &self.host {
            Some(host) => KeysHeld {
                keychain: Some(host.keychain()),
                keys: host.keys(),
                environment: false,
            },
            None => KeysHeld {
                keychain: keychain.then(|| {
                    Arc::new(crate::keys::SystemKeychain) as Arc<dyn crate::keys::Keychain>
                }),
                keys: Arc::new(crate::keys::CliKeys::new(keychain)),
                environment: true,
            },
        }
    }
}

/// What [`Shell::key_places`] answers, held while a key command borrows it
/// ([`KeysHeld::places`]).
pub struct KeysHeld {
    keychain: Option<Arc<dyn crate::keys::Keychain>>,
    keys: Arc<dyn KeySource>,
    /// Whether this process's environment is where keys are read first: not inside the open
    /// app, whose engine reads none.
    environment: bool,
}

impl KeysHeld {
    /// The environment as the key commands read it.
    pub fn env(&self) -> impl Fn(&str) -> Option<String> + Sync + use<> {
        let read = self.environment;
        move |name: &str| read.then(|| std::env::var(name).ok()).flatten()
    }

    pub fn places<'a>(
        &'a self,
        env: &'a (dyn Fn(&str) -> Option<String> + Sync),
    ) -> crate::keys::KeyPlaces<'a> {
        crate::keys::KeyPlaces {
            keychain: self.keychain.as_deref(),
            env,
            keys: self.keys.as_ref(),
        }
    }
}

/// The free space on the disk that holds `path`, as the system says it.
fn free_space(path: &Path) -> std::io::Result<u64> {
    fs4::available_space(path)
}

/// The data folder: `asked`, else the app's, found as the app finds it at launch (the usual
/// folder, an earlier one moved into it once, or the one Settings › Storage moved it to). A
/// move waiting for the app's next launch, or a moved folder whose disk is not connected, is
/// refused: the command line never switches folders.
pub fn data_folder(asked: Option<&Path>) -> Result<PathBuf, CliError> {
    if let Some(folder) = asked {
        std::fs::create_dir_all(folder).map_err(|e| {
            CliError::Other(format!(
                "the data folder {} cannot be made: {e}",
                folder.display()
            ))
        })?;
        // Frozen workflow inputs must survive a resume from another working directory.
        return std::path::absolute(folder).map_err(|e| {
            CliError::Other(format!(
                "the data folder {} cannot be resolved: {e}",
                folder.display()
            ))
        });
    }
    let usual = kalamu_shell::folders::usual().ok_or_else(|| {
        CliError::InUse(
            "Kalamu's data folder cannot be found (the home folder is not known): give one with \
             --data-dir"
                .into(),
        )
    })?;
    let (folder, _) = kalamu_shell::folders::settle(usual.data, &usual.earlier);
    let pointer = kalamu_storage::pointer::beside(&folder);
    let (current, _) = kalamu_storage::in_use(&folder, &pointer).map_err(|missing| {
        CliError::InUse(format!(
            "the data folder was moved to {}, which cannot be found: connect its disk, or open \
             Kalamu",
            missing.display()
        ))
    })?;
    if kalamu_storage::waiting(&current).is_some() {
        return Err(CliError::InUse(format!(
            "a move of the data folder waits for Kalamu's next launch: open Kalamu once{RUN_AGAIN}"
        )));
    }
    Ok(current)
}

/// The researcher's servers as `servers.json` in the data folder holds them. One that cannot be
/// read stops the command and stays where it is: the app, which can say so, sets it aside.
fn own_servers(data: &Path) -> Result<kalamu_catalog::OwnServers, CliError> {
    kalamu_shell::servers::read(&data.join("servers.json")).map_err(|e| {
        CliError::Other(format!(
            "the list of your servers (servers.json in the data folder) cannot be read ({e}): \
             open Kalamu, which sets the file aside and starts without them, or put the file \
             right, or move it elsewhere to go on without your servers"
        ))
    })
}

fn in_use(refused: InUse) -> CliError {
    match refused {
        InUse::App(folder) => CliError::InUse(format!(
            "Kalamu is using the data folder {}: close the app (or let the other kalamu-cli \
             finish){RUN_AGAIN}",
            folder.display()
        )),
        InUse::CommandLine(folder) => CliError::InUse(format!(
            "another kalamu-cli is using the data folder {}: let it finish{RUN_AGAIN}",
            folder.display()
        )),
        InUse::Unlockable(folder, e) => CliError::InUse(format!(
            "the data folder {} cannot be locked: {e}",
            folder.display()
        )),
    }
}
