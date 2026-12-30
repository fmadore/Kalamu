//! Servers of the researcher's own (`servers`), as Settings › *Ollama and other servers* keeps
//! them in `servers.json`: listed; one found at its address, nothing tried or saved
//! (`servers find`); added, each model tried and only those that earned a task saved
//! (`servers add`); tried again, changed, its models added or taken off (`servers try`); removed
//! with its key and the consent given to it (`servers remove`). Each step goes through the code
//! the app's Settings runs (`kalamu_shell::servers`, the catalogue's checks, the providers' trial):
//! a model is offered for what its trial showed, never for what is declared
//! ([decision](../../../../docs/decisions/2026-11-26-a-server-of-the-researchers-own.md)).
//!
//! A trial lives only as long as the command, as Settings keeps one only until *Save*: finding,
//! trying and saving are one command here. A server's key is read as `keys save` reads one, from
//! the standard input or typed unseen, never an argument. Ctrl+C stops a trial, and nothing is
//! saved.

use std::collections::BTreeSet;

use clap::{Args, Subcommand};
use kalamu_catalog::{
    FoundServer, FoundServerModel, ModelDraft, ModelTrial, OwnModel, OwnServer, OwnServers,
    ServerDraft, TrialModel, TrialServer, Trials,
};
use kalamu_core::address::checked_address;
use kalamu_core::{ApiKey, EmbeddingLog, ProviderId, one_line};
use serde_json::{Value, json};

use crate::exit::{CliError, Code};
use crate::keys::KeyPlaces;
use crate::output::Out;
use crate::shell::Shell;
use kalamu_shell::keychain;
use kalamu_shell::servers::{self as shared, KeyStep, ServerRefused};

mod find;
mod save;
mod trial;

use find::find;
use save::{add, remove};
use trial::try_again;

#[derive(Subcommand)]
pub enum ServersAction {
    /// Ask the server at an address what it is and which models it has: nothing is tried or
    /// saved.
    Find(FindArgs),
    /// Add a server: found at its address, each model tried as Settings' Try and add tries it,
    /// and those that earned a task saved.
    Add(AddArgs),
    /// Try a saved server's models again, or new ones, and save what they did; its address,
    /// name, key and requests at the same time changed with it.
    Try(TryArgs),
    /// Remove a server, its key and the consent given to it; its jobs and results stay.
    Remove {
        /// The server, by its name (any case) or id.
        server: String,
        /// Do not ask for confirmation first.
        #[arg(long, short = 'y')]
        yes: bool,
    },
}

#[derive(Args)]
pub struct FindArgs {
    /// The server's address (http://192.168.1.20:11434, https://…).
    pub address: String,
    /// The server asks for a key: read from the standard input, or typed unseen.
    #[arg(long)]
    pub asks_key: bool,
}

#[derive(Args)]
pub struct AddArgs {
    /// The server's address (http://localhost:11434 for Ollama on this computer).
    pub address: String,
    /// Its name, as Kalamu shows it wherever a provider's name is.
    #[arg(long)]
    pub name: String,
    /// The models to try, by the server's name for them, repeated or separated by commas;
    /// every model it lists that may be tried otherwise.
    #[arg(long = "model", value_name = "MODEL", value_delimiter = ',')]
    pub models: Vec<String>,
    /// The server asks for a key: read from the standard input, or typed unseen, and saved in
    /// the system keychain.
    #[arg(long)]
    pub asks_key: bool,
    /// Requests sent to it at the same time, from 1 to 8.
    #[arg(long, default_value_t = 1)]
    pub at_once: u32,
    /// The address leads to another computer, for example through an SSH tunnel: the server
    /// counts as on the network.
    #[arg(long)]
    pub another_computer: bool,
    /// The server's memory, in GB, for a server on another computer: `ollama --server` suggests
    /// models for it.
    #[arg(long, value_name = "GB", requires = "another_computer")]
    pub memory: Option<u32>,
}

#[derive(Args)]
pub struct TryArgs {
    /// The server, by its name (any case) or id.
    pub server: String,
    /// The models to try: all of the server's by default; a name it does not have yet adds
    /// that model if it earns a task.
    #[arg(long = "model", value_name = "MODEL", value_delimiter = ',')]
    pub models: Vec<String>,
    /// Models to take off the server, repeated or separated by commas.
    #[arg(long = "drop", value_name = "MODEL", value_delimiter = ',')]
    pub drop: Vec<String>,
    /// A new address: every model is tried there, and the consent given to the server is
    /// asked again.
    #[arg(long)]
    pub address: Option<String>,
    /// A new name.
    #[arg(long)]
    pub name: Option<String>,
    /// Requests sent to it at the same time, from 1 to 8.
    #[arg(long)]
    pub at_once: Option<u32>,
    /// The server now asks for a key, read when none is saved for its address.
    #[arg(long, conflicts_with = "no_key")]
    pub asks_key: bool,
    /// Read a new key for it (the server asks for one), from the standard input or typed
    /// unseen.
    #[arg(long, conflicts_with = "no_key")]
    pub new_key: bool,
    /// The server no longer asks for a key: the one saved is removed.
    #[arg(long)]
    pub no_key: bool,
    /// The address leads to another computer, for example through an SSH tunnel: the consent
    /// given to the server is asked again.
    #[arg(long, conflicts_with = "this_computer")]
    pub another_computer: bool,
    /// The address leads to this computer: the consent given to the server is asked again.
    #[arg(long)]
    pub this_computer: bool,
    /// The server's memory, in GB, for a server on another computer.
    #[arg(long, value_name = "GB", conflicts_with_all = ["no_memory", "this_computer"])]
    pub memory: Option<u32>,
    /// Forget the server's memory.
    #[arg(long)]
    pub no_memory: bool,
}

#[cfg(test)]
impl FindArgs {
    pub fn new(address: &str) -> Self {
        Self {
            address: address.into(),
            asks_key: false,
        }
    }
}

#[cfg(test)]
impl AddArgs {
    pub fn new(address: &str, name: &str, asks_key: bool) -> Self {
        Self {
            address: address.into(),
            name: name.into(),
            models: Vec::new(),
            asks_key,
            at_once: 1,
            another_computer: false,
            memory: None,
        }
    }
}

#[cfg(test)]
impl TryArgs {
    pub fn new(server: &str) -> Self {
        Self {
            server: server.into(),
            models: Vec::new(),
            drop: Vec::new(),
            address: None,
            name: None,
            at_once: None,
            asks_key: false,
            new_key: false,
            no_key: false,
            another_computer: false,
            this_computer: false,
            memory: None,
            no_memory: false,
        }
    }
}

/// What the server commands are handed besides the shell: the keychain and the keys read, as
/// the key commands are; how a key is typed; the client the requests go through.
pub struct Reach<'a> {
    pub places: &'a KeyPlaces<'a>,
    pub typed: &'a (dyn Fn(&str) -> Result<String, CliError> + Sync),
    pub http: &'a reqwest::Client,
}

/// `servers` as `main` runs it: the system keychain (none with `--no-keychain`), the keys read
/// from the environment then the keychain, a key typed unseen or read from the standard input.
pub async fn wired(
    shell: &mut Shell,
    action: Option<ServersAction>,
    keychain: bool,
    out: Out,
) -> Result<Code, CliError> {
    let held = shell.key_places(keychain);
    let env = held.env();
    let places = held.places(&env);
    let http = kalamu_providers::client();
    let reach = Reach {
        places: &places,
        typed: &crate::keys::read_typed,
        http: &http,
    };
    dispatch(shell, action, &reach, out).await
}

/// `servers`, or one of its actions.
pub async fn dispatch(
    shell: &mut Shell,
    action: Option<ServersAction>,
    reach: &Reach<'_>,
    out: Out,
) -> Result<Code, CliError> {
    match action {
        None => list(shell, out),
        Some(ServersAction::Find(args)) => find(shell, args, reach, out).await,
        Some(ServersAction::Add(args)) => add(shell, args, reach, out).await,
        Some(ServersAction::Try(args)) => try_again(shell, args, reach, out).await,
        Some(ServersAction::Remove { server, yes }) => remove(shell, &server, yes, reach, out),
    }
}

/// What a server is asked, until Ctrl+C stops the wait. Said here because nothing else would stop
/// it: a command the open app runs is not ended by the terminal's Ctrl+C.
async fn unless_stopped<T>(asked: impl Future<Output = T>) -> Result<T, CliError> {
    tokio::select! {
        answered = asked => Ok(answered),
        () = crate::session::cancelled() => {
            Err(CliError::Interrupted("stopped: nothing is saved".into()))
        }
    }
}

/// The servers as they are now ([`Shell::servers`]).
fn servers(shell: &Shell) -> Result<OwnServers, CliError> {
    shell.servers()
}

/// A refusal of the shared code, as the command line says it.
fn refused(e: ServerRefused) -> CliError {
    match e {
        ServerRefused::Address(_) | ServerRefused::KeyEmpty | ServerRefused::KeyMissing { .. } => {
            CliError::Usage(e.to_string())
        }
        ServerRefused::Draft(kalamu_catalog::DraftError::NotFound { .. }) => {
            CliError::NotFound(e.to_string())
        }
        ServerRefused::Draft(_) => CliError::Usage(format!("not saved: {e}")),
        ServerRefused::Discover(_) | ServerRefused::InUse { .. } => CliError::Other(e.to_string()),
    }
}

fn list(shell: &Shell, out: Out) -> Result<Code, CliError> {
    let servers = servers(shell)?;
    if servers.servers.is_empty() {
        out.note(
            "No server of your own: add one with `kalamu-cli servers add <address> --name <name>`.",
        );
    }
    for server in &servers.servers {
        say_server(server, "server", out);
    }
    Ok(Code::Done)
}

/// What a model was found to do, in words: its trial's results.
struct Does {
    reads: bool,
    /// …and says where their text sits.
    places: bool,
    fills: bool,
    hears: bool,
    embeds: Option<u32>,
    /// Quick decisions: none, on texts, or on texts and pictures.
    decides: Option<bool>,
}

fn abilities(does_: Does) -> String {
    let Does {
        reads,
        places,
        fills,
        hears,
        embeds,
        decides,
    } = does_;
    let mut does = Vec::new();
    if reads && places {
        does.push(
            "reads pages and says where their text sits (ALTO, PAGE XML, searchable PDF)"
                .to_string(),
        );
    } else if reads {
        does.push("reads pages".to_string());
    }
    if fills {
        does.push("fills forms".to_string());
    }
    if hears {
        does.push("transcribes audio".to_string());
    }
    if let Some(length) = embeds {
        does.push(format!("embeds texts ({length} numbers)"));
    }
    match decides {
        Some(true) => does.push("answers quick decisions on texts, pictures and pages".into()),
        Some(false) => does.push("answers quick decisions on texts".into()),
        None => {}
    }
    if does.is_empty() {
        "does nothing Kalamu offers".into()
    } else {
        does.join(", ")
    }
}

/// Where a saved server is, in words: on this computer, on another computer through an address
/// on this one (with its memory, where typed), or on the network.
fn where_words(server: &OwnServer) -> String {
    if server.on_this_computer() {
        ", on this computer".into()
    } else if server.another_computer && kalamu_core::address::on_this_computer(&server.address) {
        match server.memory() {
            Some(gb) => format!(", on another computer with {gb} GB of memory"),
            None => ", on another computer".into(),
        }
    } else {
        ", on the network".into()
    }
}

fn say_server(server: &OwnServer, event: &str, out: Out) {
    let this_computer = server.on_this_computer();
    out.say(
        format!(
            "{}  {}  {} ({}{}{}, {} at once)",
            crate::output::short(server.id.as_str().trim_start_matches("own-")),
            server.name,
            server.address,
            match server.dialect {
                kalamu_core::Dialect::Ollama => "Ollama",
                kalamu_core::Dialect::OpenAi => "OpenAI-style",
            },
            where_words(server),
            if server.key { ", key saved" } else { "" },
            server.at_once
        ),
        json!({
            "event": event,
            "id": server.id,
            "name": server.name,
            "address": server.address,
            "dialect": server.dialect,
            "key": server.key,
            "at_once": server.at_once,
            "this_computer": this_computer,
            "another_computer": server.another_computer,
            "memory_gb": server.memory(),
            "models": server.models,
        }),
    );
    for model in &server.models {
        out.note(format!(
            "    {}: {}; reads up to {} tokens, answers up to {}{}",
            model.id,
            abilities(Does {
                reads: model.reads_pages,
                places: model.places_text,
                fills: model.fills_forms,
                hears: model.transcribes_audio,
                embeds: model.embeds,
                decides: model.decides.then_some(model.decides_pictures),
            }),
            model.context,
            model.max_output,
            model
                .tried_at
                .as_deref()
                .map_or_else(String::new, |d| format!("; tried {d}"))
        ));
    }
}

/// A saved server, by its id, the end of its id, or its name in any case.
pub(crate) fn saved<'a>(servers: &'a OwnServers, asked: &str) -> Result<&'a OwnServer, CliError> {
    let asked = asked.trim();
    let matches: Vec<&OwnServer> = servers
        .servers
        .iter()
        .filter(|s| {
            s.id.as_str() == asked
                || s.name.eq_ignore_ascii_case(asked)
                || (asked.len() >= 4 && s.id.as_str().trim_start_matches("own-").starts_with(asked))
        })
        .collect();
    match matches.as_slice() {
        [one] => Ok(one),
        [] => Err(CliError::NotFound(format!(
            "no server of yours is named {asked}: `kalamu-cli servers` lists them"
        ))),
        _ => Err(CliError::Usage(format!(
            "several servers answer to {asked}: give its id as `kalamu-cli servers` lists it"
        ))),
    }
}
