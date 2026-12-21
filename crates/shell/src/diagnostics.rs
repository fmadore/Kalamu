//! The diagnostics file as both shells gather it (#289): the app's Settings › About › *Save a
//! diagnostics file…* and `kalamu-cli diagnostics save`. What goes in and how every line is cut
//! down are `kalamu_diagnostics`'s; this gathers what both shells know alike (the versions, the
//! settings, what each server of the researcher's own does, never its name or address, the
//! logs read from their end and `panic.log`) and the words taken out wherever a line still
//! holds them (the user name, the home folder's name, each server's name and address). Each
//! shell adds what only it knows: the app its webview, its offline engines and what the
//! servers hold in memory.

use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use kalamu_catalog::OwnServers;
use kalamu_diagnostics::{Inputs, NamedText, ServerRunning};
use serde_json::{Map, Value};

use super::settings::Settings;

/// What the file is made from, gathered quickly; the logs are read from disk, and the system
/// asked its version, by [`Gathered::inputs`].
pub struct Gathered {
    pub logs: PathBuf,
    pub about: Map<String, Value>,
    pub settings: Value,
    pub private: Vec<String>,
    /// What the saved servers said they hold in memory, when a shell asked them.
    pub servers: Vec<ServerRunning>,
}

impl Gathered {
    /// What both shells put in, from the logs folder, the settings, the servers and the home
    /// folder.
    pub fn new(
        logs: PathBuf,
        settings: &Settings,
        servers: &OwnServers,
        home: Option<&Path>,
    ) -> Self {
        // The user name, as the system and the home folder give it, and each server's name and
        // address: taken out wherever a line still holds them.
        let mut private: Vec<String> = ["USERNAME", "USER"]
            .iter()
            .filter_map(|name| std::env::var(name).ok())
            .collect();
        if let Some(home) = home.and_then(|home| home.file_name()) {
            private.push(home.to_string_lossy().into_owned());
        }
        for server in &servers.servers {
            private.push(server.name.clone());
            private.push(server.address.clone());
            private.push(kalamu_core::address::host_of(&server.address));
        }
        let mut about = Map::new();
        about.insert(
            "created".into(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or_default()
                .into(),
        );
        about.insert("app".into(), env!("CARGO_PKG_VERSION").into());
        about.insert("build".into(), std::env::consts::ARCH.into());
        about.insert(
            "graphics_processor_chosen".into(),
            settings.graphics_processor.clone().into(),
        );
        about.insert("own_servers".into(), own_servers(servers));
        Self {
            logs,
            about,
            settings: serde_json::to_value(settings).unwrap_or_default(),
            private,
            servers: Vec::new(),
        }
    }

    /// Adds `key` to what the file says about this copy.
    pub fn put(&mut self, key: &str, value: Value) {
        self.about.insert(key.to_owned(), value);
    }

    /// Everything the file is made from: the system asked its version, the logs read from
    /// disk, and `slow`, what the shell adds that takes a moment (a program asked its version).
    /// Off the window's thread in the app.
    pub fn inputs(&self, slow: impl FnOnce(&mut Map<String, Value>)) -> Inputs {
        let mut about = self.about.clone();
        // Windows runs `ver` for it.
        about.insert("system".into(), super::folders::system_version().into());
        slow(&mut about);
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
            about: Value::Object(about),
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

/// How many servers of the researcher's own there are and what each does, never their names
/// or addresses.
fn own_servers(servers: &OwnServers) -> Value {
    servers
        .servers
        .iter()
        .map(|server| {
            let this_computer = server.on_this_computer();
            let reading_pages = server.models.iter().filter(|m| m.reads_pages).count();
            let filling_forms = server.models.iter().filter(|m| m.fills_forms).count();
            let transcribing_audio = server.models.iter().filter(|m| m.transcribes_audio).count();
            serde_json::json!({
                "dialect": server.dialect,
                "this_computer": this_computer,
                "another_computer": server.another_computer,
                "key": server.key,
                "at_once": server.at_once,
                "models": server.models.len(),
                "models_reading_pages": reading_pages,
                "models_filling_forms": filling_forms,
                "models_transcribing_audio": transcribing_audio,
            })
        })
        .collect::<Vec<_>>()
        .into()
}

/// The end of a log, [`kalamu_diagnostics::LOG_BYTES`] at most; `None` when it cannot be read.
fn read_end(path: &Path) -> Option<String> {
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

/// The file prepared from `inputs` written at `path`, straight to the file chosen (the Mac App
/// Store's build may write that file alone, not a temporary one beside it); what it holds.
pub fn save(
    inputs: &Inputs,
    path: &Path,
) -> Result<Vec<kalamu_diagnostics::DiagnosticsEntry>, String> {
    let prepared = kalamu_diagnostics::prepare(inputs);
    let mut zip = std::io::Cursor::new(Vec::new());
    prepared.write(&mut zip).map_err(|e| e.to_string())?;
    std::fs::write(path, zip.into_inner()).map_err(|e| e.to_string())?;
    Ok(prepared.entries())
}
