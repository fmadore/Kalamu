//! Servers of the researcher's own (`servers`), as Settings › *Ollama and other servers* keeps
//! them in `servers.json`: listed; one found at its address, nothing tried or saved
//! (`servers find`); added, each model tried and only those that earned a task saved
//! (`servers add`); tried again, changed, its models added or taken off (`servers try`); removed
//! with its key and the consent given to it (`servers remove`). Each step goes through the code
//! the app's Settings runs (`kalamu_shell::servers`, the catalogue's checks, the providers' trial):
//! a model is offered for what its trial showed, never for what is declared
//! ([decision](../../../docs/decisions/2026-11-26-a-server-of-the-researchers-own.md)).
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
use kalamu_core::{ApiKey, EmbeddingLog, ProviderId};
use serde_json::{Value, json};

use crate::exit::{CliError, Code};
use crate::keys::KeyPlaces;
use crate::output::Out;
use crate::shell::Shell;
use kalamu_shell::keychain;
use kalamu_shell::servers::{self as shared, KeyStep, ServerRefused};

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

/// The servers as they are now ([`Shell::servers`]).
fn servers(shell: &Shell) -> OwnServers {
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
    let servers = servers(shell);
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
    fills: bool,
    hears: bool,
    embeds: Option<u32>,
    /// Quick decisions: none, on texts, or on texts and pictures.
    decides: Option<bool>,
}

fn abilities(does_: Does) -> String {
    let Does {
        reads,
        fills,
        hears,
        embeds,
        decides,
    } = does_;
    let mut does = Vec::new();
    if reads {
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

/// The key typed for a server, checked as Settings checks one; never said back.
fn read_key(reach: &Reach<'_>, name: &str) -> Result<String, CliError> {
    let typed = (reach.typed)(name)?;
    let key = keychain::checked(&typed)
        .map_err(|refused| CliError::Usage(format!("the key is refused: {refused}")))?;
    Ok(key.to_string())
}

/// The server at `address`, the models already added marked, with the key it was given, said
/// on another computer when `another_computer`.
async fn found_at(
    servers: &OwnServers,
    editing: Option<&ProviderId>,
    address: &str,
    key: Option<&ApiKey>,
    another_computer: bool,
    reach: &Reach<'_>,
) -> Result<FoundServer, CliError> {
    let found = shared::find(reach.http, address, key, another_computer)
        .await
        .map_err(refused)?;
    Ok(servers.found(editing, found))
}

fn say_found(found: &FoundServer, out: Out) {
    out.say(
        format!(
            "{} at {}{}{}",
            match found.dialect {
                kalamu_core::Dialect::Ollama => "Ollama",
                kalamu_core::Dialect::OpenAi => "An OpenAI-style server",
            },
            found.address,
            found
                .version
                .as_deref()
                .map_or_else(String::new, |v| format!(" (version {v})")),
            if found.this_computer {
                ", on this computer"
            } else if found.another_computer && found.address_here {
                ", on another computer"
            } else {
                ""
            }
        ),
        json!({
            "event": "server_found",
            "dialect": found.dialect,
            "address": found.address,
            "version": found.version,
            "host": found.host,
            "this_computer": found.this_computer,
            "another_computer": found.another_computer,
        }),
    );
    for model in &found.models {
        let mut words = Vec::new();
        if model.embeds {
            words.push("embeds texts".to_string());
        }
        if model.vision == Some(true) {
            words.push("says it reads pictures".to_string());
        }
        if model.decides {
            words.push("says it is a decision model".to_string());
        }
        if let Some(apart) = model.apart {
            words.push(format!("cannot be tried ({apart:?})").to_lowercase());
        }
        if let Some(elsewhere) = &model.elsewhere {
            words.push(format!("runs at {elsewhere}, cannot be tried"));
        }
        if model.added {
            words.push("already added".into());
        }
        let mut line = json!({ "event": "found_model" });
        if let (Some(line), Ok(Value::Object(model))) =
            (line.as_object_mut(), serde_json::to_value(model))
        {
            line.extend(model);
        }
        out.say(
            format!(
                "  {}{}",
                model.id,
                if words.is_empty() {
                    String::new()
                } else {
                    format!(": {}", words.join(", "))
                }
            ),
            line,
        );
    }
}

/// `servers find`: what the server says, nothing tried, nothing saved.
async fn find(
    shell: &Shell,
    args: FindArgs,
    reach: &Reach<'_>,
    out: Out,
) -> Result<Code, CliError> {
    let servers = servers(shell);
    let address = checked_address(&args.address).map_err(|e| refused(e.into()))?;
    // A server saved at this address with its key is asked with it.
    let editing = servers
        .servers
        .iter()
        .find(|s| s.address == address)
        .map(|s| s.id.clone());
    let typed = if args.asks_key
        && !editing
            .as_ref()
            .is_some_and(|id| servers.saved_key_goes_to(id, &address))
    {
        Some(read_key(reach, "server")?)
    } else {
        None
    };
    let key = shared::key_for(
        &servers,
        args.asks_key,
        typed.as_deref(),
        editing.as_ref(),
        &address,
        |p| reach.places.keys.key(p),
    )
    .map_err(refused)?;
    // Where a server saved at this address leads, as its box says.
    let another_computer = editing
        .as_ref()
        .and_then(|id| servers.server(id))
        .is_some_and(|s| s.another_computer);
    let found = found_at(
        &servers,
        editing.as_ref(),
        &address,
        key.as_ref(),
        another_computer,
        reach,
    )
    .await?;
    say_found(&found, out);
    Ok(Code::Done)
}

/// What a trial is handed of a model found.
fn trial_model(model: &FoundServerModel) -> TrialModel {
    TrialModel {
        id: model.id.clone(),
        vision: model.vision,
        audio: model.audio,
        digest: model.digest.clone(),
        think: model.think,
        embeds: model.embeds,
        vector_length: model.vector_length,
        context: Some(model.context),
        think_values: model.think_values.clone(),
        decides: model.decides,
    }
}

/// Whether a model may be tried: one that writes answers, embeds or decides, run on this
/// server.
fn triable(model: &FoundServerModel) -> bool {
    model.apart.is_none() && model.elsewhere.is_none()
}

/// Tries each of `models` in turn, saying what each did; the trials are kept in `trials`.
async fn try_each(
    server: &TrialServer,
    models: &[&FoundServerModel],
    key: Option<&ApiKey>,
    trials: &mut Trials,
    reach: &Reach<'_>,
    out: Out,
) {
    let config = shared::trial_config(server, &server.address, key.is_some());
    for model in models {
        out.note(format!(
            "Trying {} (this may take minutes while the server loads it)…",
            model.id
        ));
        let asked = trial_model(model);
        let tried = shared::run_trial(
            reach.http.clone(),
            config.clone(),
            asked.clone(),
            key.cloned(),
        )
        .await;
        let trial = shared::trial_outcome(trials, &server.address, &asked, tried);
        say_trial(&model.id, &trial, out);
    }
}

fn say_trial(model: &str, trial: &ModelTrial, out: Out) {
    let human = match (&trial.failure, &trial.words) {
        (Some(code), words) => format!(
            "  {model}: did not answer ({code}{})",
            words
                .as_deref()
                .map_or_else(String::new, |w| format!(": {w}"))
        ),
        (None, _) => {
            let reasons: Vec<String> = trial
                .reasons
                .iter()
                .map(|r| match &r.words {
                    Some(w) => format!("{}: {w}", r.code),
                    None => r.code.clone(),
                })
                .collect();
            format!(
                "  {model}: {}{}",
                abilities(Does {
                    reads: trial.reads_pages,
                    fills: trial.fills_forms,
                    hears: trial.transcribes_audio,
                    embeds: trial.embeds,
                    decides: trial.decides.then_some(trial.decides_pictures),
                }),
                if reasons.is_empty() {
                    String::new()
                } else {
                    format!(" ({})", reasons.join("; "))
                }
            )
        }
    };
    let mut line = json!({ "event": "model_tried", "model": model });
    if let (Some(line), Ok(Value::Object(trial))) =
        (line.as_object_mut(), serde_json::to_value(trial))
    {
        line.extend(trial);
    }
    out.say(human, line);
}

/// Whether what a trial kept (this run's or the one stored) earns the model a task.
fn earned(trials: &Trials, address: &str, id: &str, stored: Option<&OwnModel>) -> bool {
    match trials.get(address, id) {
        Some(t) => {
            t.reads_pages || t.fills_forms || t.transcribes_audio || t.embeds.is_some() || t.decides
        }
        None => stored.is_some_and(|m| {
            m.tried_at.is_some()
                && (m.reads_pages
                    || m.fills_forms
                    || m.transcribes_audio
                    || m.embeds.is_some()
                    || m.decides)
        }),
    }
}

fn draft_of_found(model: &FoundServerModel) -> ModelDraft {
    ModelDraft {
        id: model.id.clone(),
        context: model.context,
        max_output: model.max_output,
        input_per_mtok: None,
        output_per_mtok: None,
        image_max_side: Some(model.image_max_side),
    }
}

fn draft_of_saved(model: &OwnModel) -> ModelDraft {
    ModelDraft {
        id: model.id.clone(),
        context: model.context,
        max_output: model.max_output,
        input_per_mtok: model.input_per_mtok,
        output_per_mtok: model.output_per_mtok,
        image_max_side: Some(model.image_max_side),
    }
}

/// `servers add`: found, each model tried, the server saved with those that earned a task.
async fn add(
    shell: &mut Shell,
    args: AddArgs,
    reach: &Reach<'_>,
    out: Out,
) -> Result<Code, CliError> {
    let servers = servers(shell);
    let address = checked_address(&args.address).map_err(|e| refused(e.into()))?;
    if args.asks_key && reach.places.keychain.is_none() {
        return Err(CliError::Usage(
            "--no-keychain never touches the system keychain, where a server's key is saved: \
             run servers add without it"
                .into(),
        ));
    }
    let typed = if args.asks_key {
        Some(read_key(reach, &args.name)?)
    } else {
        None
    };
    let key = shared::key_for(
        &servers,
        args.asks_key,
        typed.as_deref(),
        None,
        &address,
        |_| None,
    )
    .map_err(refused)?;
    let found = found_at(
        &servers,
        None,
        &address,
        key.as_ref(),
        args.another_computer,
        reach,
    )
    .await?;
    say_found(&found, out);
    let chosen = chosen(&found, &args.models)?;
    let server = TrialServer {
        id: None,
        name: args.name.trim().to_string(),
        address: found.address.clone(),
        dialect: found.dialect,
        asks_key: args.asks_key,
    };
    let mut trials = Trials::default();
    try_each(&server, &chosen, key.as_ref(), &mut trials, reach, out).await;
    let models: Vec<ModelDraft> = chosen
        .iter()
        .filter(|m| earned(&trials, &found.address, &m.id, None))
        .map(|m| draft_of_found(m))
        .collect();
    if models.is_empty() {
        return Err(CliError::Other(
            "no model earned a task in its trial: nothing is saved".into(),
        ));
    }
    let draft = ServerDraft {
        id: None,
        name: args.name,
        address: found.address.clone(),
        dialect: found.dialect,
        asks_key: args.asks_key,
        at_once: args.at_once,
        models,
        another_computer: args.another_computer,
        memory_gb: args.memory,
    };
    save(shell, &servers, draft, typed, &trials, reach, out)
}

/// The models of `found` to try: those named, each on the server and triable, or every
/// triable one.
fn chosen<'a>(
    found: &'a FoundServer,
    named: &[String],
) -> Result<Vec<&'a FoundServerModel>, CliError> {
    if named.is_empty() {
        let all: Vec<&FoundServerModel> = found.models.iter().filter(|m| triable(m)).collect();
        if all.is_empty() {
            return Err(CliError::Other(
                "the server lists no model Kalamu can try: nothing is saved".into(),
            ));
        }
        return Ok(all);
    }
    named
        .iter()
        .map(|name| {
            let model = found
                .models
                .iter()
                .find(|m| m.id == name.trim())
                .ok_or_else(|| {
                    CliError::NotFound(format!(
                        "the server has no model named {name}: `kalamu-cli servers find` lists \
                         them"
                    ))
                })?;
            if triable(model) {
                Ok(model)
            } else {
                Err(CliError::Usage(format!(
                    "{} writes no answer Kalamu can use and embeds no text: it cannot be tried",
                    model.id
                )))
            }
        })
        .collect()
}

/// `servers try`: the server found again (at its new address, if one is given), the models
/// asked tried, and the server saved with every model whose trial, this one or the one
/// stored, earned it a task.
async fn try_again(
    shell: &mut Shell,
    args: TryArgs,
    reach: &Reach<'_>,
    out: Out,
) -> Result<Code, CliError> {
    let servers = servers(shell);
    let current = saved(&servers, &args.server)?.clone();
    let address = match &args.address {
        Some(a) => checked_address(a).map_err(|e| refused(e.into()))?,
        None => current.address.clone(),
    };
    let asks_key = !args.no_key && (args.asks_key || args.new_key || current.key);
    let must_type = asks_key && (args.new_key || !servers.saved_key_goes_to(&current.id, &address));
    if must_type && reach.places.keychain.is_none() {
        return Err(CliError::Usage(
            "--no-keychain never touches the system keychain, where a server's key is saved: \
             run servers try without it"
                .into(),
        ));
    }
    let typed = if must_type {
        Some(read_key(reach, &current.name)?)
    } else {
        None
    };
    let key = shared::key_for(
        &servers,
        asks_key,
        typed.as_deref(),
        Some(&current.id),
        &address,
        |p| reach.places.keys.key(p),
    )
    .map_err(refused)?;
    let another_computer = if args.another_computer {
        true
    } else if args.this_computer {
        false
    } else {
        current.another_computer
    };
    let memory_gb = if args.no_memory {
        None
    } else {
        args.memory.or(current.memory_gb)
    };
    if args.memory.is_some() && !another_computer {
        return Err(CliError::Usage(
            "--memory is the memory of a server on another computer: add --another-computer".into(),
        ));
    }
    let found = found_at(
        &servers,
        Some(&current.id),
        &address,
        key.as_ref(),
        another_computer,
        reach,
    )
    .await?;
    say_found(&found, out);
    let dropped: BTreeSet<&str> = args.drop.iter().map(|m| m.trim()).collect();
    let kept: Vec<&OwnModel> = current
        .models
        .iter()
        .filter(|m| !dropped.contains(m.id.as_str()))
        .collect();
    let same_place = found.address == current.address && found.dialect == current.dialect;
    // Every model kept is tried at a new address, its stored trial being another place's.
    let mut asked: Vec<String> = args.models.iter().map(|m| m.trim().to_string()).collect();
    if asked.is_empty() || !same_place {
        for model in &kept {
            if !asked.contains(&model.id) {
                asked.push(model.id.clone());
            }
        }
    }
    let mut to_try = Vec::new();
    for name in &asked {
        match found.models.iter().find(|m| &m.id == name) {
            Some(model) if triable(model) => to_try.push(model),
            Some(model) => {
                return Err(CliError::Usage(format!(
                    "{} writes no answer Kalamu can use and embeds no text: it cannot be tried",
                    model.id
                )));
            }
            None if kept.iter().any(|m| &m.id == name) => out.say(
                format!("  {name}: no longer on the server, taken off"),
                json!({ "event": "model_gone", "model": name }),
            ),
            None => {
                return Err(CliError::NotFound(format!(
                    "the server has no model named {name}: `kalamu-cli servers find` lists them"
                )));
            }
        }
    }
    let name = args.name.unwrap_or_else(|| current.name.clone());
    let server = TrialServer {
        id: Some(current.id.clone()),
        name: name.clone(),
        address: found.address.clone(),
        dialect: found.dialect,
        asks_key,
    };
    let mut trials = Trials::default();
    try_each(&server, &to_try, key.as_ref(), &mut trials, reach, out).await;
    let stored = |id: &str| {
        same_place
            .then(|| kept.iter().find(|m| m.id == id).copied())
            .flatten()
    };
    let mut models = Vec::new();
    for model in &kept {
        if found.models.iter().any(|m| m.id == model.id)
            && earned(&trials, &found.address, &model.id, stored(&model.id))
        {
            models.push(draft_of_saved(model));
        } else if found.models.iter().any(|m| m.id == model.id) {
            out.say(
                format!("  {}: earned no task in its trial, taken off", model.id),
                json!({ "event": "model_left_out", "model": model.id }),
            );
        }
    }
    for model in &to_try {
        if !kept.iter().any(|m| m.id == model.id)
            && earned(&trials, &found.address, &model.id, None)
        {
            models.push(draft_of_found(model));
        }
    }
    if models.is_empty() {
        return Err(CliError::Other(
            "no model would be left on the server: nothing is saved (`kalamu-cli servers \
             remove` removes it)"
                .into(),
        ));
    }
    let draft = ServerDraft {
        id: Some(current.id.clone()),
        name,
        address: found.address.clone(),
        dialect: found.dialect,
        asks_key,
        at_once: args.at_once.unwrap_or(current.at_once),
        models,
        another_computer,
        memory_gb,
    };
    save(shell, &servers, draft, typed, &trials, reach, out)
}

/// The models of `provider` work running now sends to: a job's or a workflow run's, and a
/// preparation for the search by meaning embedding with one. Standing alone, the command line
/// runs no job while it changes a server, so this is nothing; handed to the open app, it is
/// what the app's engine and its search by meaning run, as the app's own *Save* asks.
fn in_use(shell: &Shell, provider: &ProviderId) -> Result<Vec<String>, CliError> {
    let mut models = shell.engine.models_in_use(provider)?;
    if let Some(meaning) = &shell.meaning {
        models.extend(meaning.models_in_use(provider));
    }
    Ok(models)
}

/// Withdraw any lapsed consent before saving the key and publishing the change in `servers.json`.
fn save(
    shell: &mut Shell,
    current: &OwnServers,
    draft: ServerDraft,
    typed: Option<String>,
    trials: &Trials,
    reach: &Reach<'_>,
    out: Out,
) -> Result<Code, CliError> {
    let mut busy = Ok(Vec::new());
    let prepared = shared::prepare_save(current, draft, typed, trials, |id| {
        busy = in_use(shell, id);
        busy.as_ref().cloned().unwrap_or_default()
    });
    busy?;
    let prepared = prepared.map_err(refused)?;
    let provider = prepared.saved.server.id.clone();
    // The shell is borrowed twice, in turn: by the consent withdrawn, then by the list written.
    let shell = std::cell::RefCell::new(shell);
    let keys = || {
        reach.places.keychain.ok_or_else(|| {
            CliError::Usage(
                "--no-keychain never touches the system keychain, where a server's key is saved"
                    .into(),
            )
        })
    };
    let failed = |e: String| {
        CliError::Other(format!(
            "the server's keychain entry could not be updated: {e}"
        ))
    };
    prepared.publish(
        || forget_consent(&mut shell.borrow_mut(), &provider),
        || keys()?.read(&provider).map_err(failed),
        || keys()?.remove(&provider).map_err(failed),
        |key| keys()?.save(&provider, key).map_err(failed),
        |next| shell.borrow().publish_servers(current, next),
    )?;
    if prepared.key == KeyStep::Clear {
        clear_key(&provider, reach, out);
    }
    if prepared.saved.consent_lapses() {
        out.note(if prepared.saved.address_changed() {
            "The address changed: Kalamu asks again before sending anything there."
        } else {
            "Where the address leads changed: Kalamu asks again before sending anything there."
        });
    }
    tracing::info!(server = %provider, "a server of the researcher's own saved");
    say_server(&prepared.saved.server, "server_saved", out);
    Ok(Code::Done)
}

/// A server's key removed from the keychain; one that cannot be is said, not fatal.
fn clear_key(provider: &ProviderId, reach: &Reach<'_>, out: Out) {
    let cleared = match reach.places.keychain {
        Some(keychain) => keychain.remove(provider),
        None => Err("--no-keychain".into()),
    };
    if let Err(e) = cleared {
        tracing::warn!(server = %provider, error = %e, "a server key was left in the keychain");
        out.note(format!(
            "Its key could not be removed from the system keychain ({e}): remove it there."
        ));
    }
}

/// The consent given to send to `provider` withdrawn, files and the search by meaning's text.
fn forget_consent(shell: &mut Shell, provider: &ProviderId) -> Result<(), CliError> {
    // The search by meaning's first, as `kalamu_shell::servers::forget_consent` orders them.
    shell.store.withdraw_consent(provider)?;
    // Inside the open app the settings in hand may already be behind the app's: asked of the
    // settings as they are in its turn. Standing alone, nothing is written for nothing.
    if shell.host.is_none() && !shell.settings.ai_consent.contains(provider) {
        return Ok(());
    }
    shell.change_settings(|now| {
        let mut next = now.clone();
        next.ai_consent.retain(|p| p != provider);
        Ok(next)
    })
}

/// `servers remove`: asked at a terminal, `--yes` in a script.
fn remove(
    shell: &mut Shell,
    asked: &str,
    yes: bool,
    reach: &Reach<'_>,
    out: Out,
) -> Result<Code, CliError> {
    let servers = servers(shell);
    let server = saved(&servers, asked)?.clone();
    if !yes
        && !crate::commands::confirmed(
            out,
            &format!(
                "Remove “{}”, its key and the consent given to it? Its jobs and results stay. \
                 [y/N] ",
                server.name
            ),
        )
    {
        return Err(CliError::Usage(format!(
            "“{}” not removed: run again with --yes to remove it",
            server.name
        )));
    }
    let mut busy = Ok(Vec::new());
    let removed = shared::prepare_remove(&servers, &server.id, |id| {
        busy = in_use(shell, id);
        busy.as_ref().cloned().unwrap_or_default()
    });
    busy?;
    let to_remove = removed.map_err(refused)?;
    let removed = &to_remove.removed;
    {
        let shell = std::cell::RefCell::new(&mut *shell);
        to_remove.publish(
            || forget_consent(&mut shell.borrow_mut(), &removed.id),
            |next| shell.borrow().publish_servers(&servers, next),
        )?;
    }
    if removed.key {
        clear_key(&removed.id, reach, out);
    }
    tracing::info!(server = %removed.id, "a server of the researcher's own removed");
    out.say(
        format!("Removed “{}”; its jobs and results stay", removed.name),
        json!({ "event": "server_removed", "id": removed.id, "name": removed.name }),
    );
    Ok(Code::Done)
}
