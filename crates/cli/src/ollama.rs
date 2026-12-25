//! Ollama on this computer (`ollama`): whether it answers at its usual address and is already
//! among your servers, as Settings › *Ollama and other servers* asks as it opens, and the models
//! Kalamu suggests to download with it that it does not have yet; one of them downloaded by
//! Ollama (`ollama pull`), checked first as Settings checks it (`kalamu_shell::ollama`), its
//! progress a line at a time, Ctrl+C stopping it (Ollama keeps what came down). The download is
//! Ollama's, from ollama.com: Kalamu sends Ollama nothing but the model's name.
//!
//! With `--server`, the same for a server of yours whose address is on this computer, such as
//! an SSH tunnel's end: for one marked as another computer (`servers add --another-computer`),
//! the suggestions are chosen for the memory you gave it, or none is recommended, and the model
//! goes to the server's own disk, whose room Kalamu cannot see (#502).

use std::future::Future;
use std::time::{Duration, Instant};

use clap::Subcommand;
use kalamu_catalog::{OwnServer, SuggestedTask};
use kalamu_core::StopSignal;
use kalamu_core::pull::{PullEnd, PullProgress};
use kalamu_providers::own::{self, PullError};
use serde_json::json;

use crate::exit::{CliError, Code};
use crate::output::Out;
use crate::shell::Shell;
use crate::storage::size;
use kalamu_shell::ollama::{PullRefused, checked_pull};

#[derive(Subcommand)]
pub enum OllamaAction {
    /// Ask Ollama on this computer to download a model Kalamu suggests, from ollama.com. Ctrl+C
    /// stops it; Ollama keeps what came down, and asking again goes on from there.
    Pull {
        /// The model, as `ollama` lists the suggestions (gemma4:e2b, embeddinggemma-2:270m…).
        model: String,
    },
}

/// `ollama`, or `ollama pull`, at Ollama's usual address, or at the saved server `server` names.
pub async fn wired(
    shell: &Shell,
    action: Option<OllamaAction>,
    server: Option<&str>,
    out: Out,
) -> Result<Code, CliError> {
    let http = kalamu_providers::client();
    let home = home();
    dispatch(
        shell,
        action,
        server,
        &http,
        own::OLLAMA_HERE,
        home.as_deref(),
        interrupted(),
        out,
    )
    .await
}

/// Where the models go: Ollama at its usual address, or a saved server.
struct Target {
    address: String,
    /// The saved server asked for, if any.
    server: Option<OwnServer>,
}

impl Target {
    fn another_computer(&self) -> bool {
        self.server.as_ref().is_some_and(|s| s.another_computer)
    }
}

/// The saved server `asked` names, which must be an Ollama whose address is this computer's:
/// a server on the network is someone else's disk, and Kalamu downloads nothing to it.
fn target(shell: &Shell, asked: Option<&str>, here: &str) -> Result<Target, CliError> {
    let Some(asked) = asked else {
        return Ok(Target {
            address: here.to_string(),
            server: None,
        });
    };
    let servers = shell.servers()?;
    let server = crate::servers::saved(&servers, asked)?.clone();
    if server.dialect != kalamu_core::Dialect::Ollama {
        return Err(CliError::Usage(format!(
            "“{}” is not an Ollama server: Kalamu downloads models only with Ollama",
            server.name
        )));
    }
    if !kalamu_core::address::on_this_computer(&server.address) {
        return Err(CliError::Usage(format!(
            "“{}” is on the network: Kalamu downloads a model only to Ollama on this computer, \
             or to a server marked as another computer through an address on this one",
            server.name
        )));
    }
    Ok(Target {
        address: server.address.clone(),
        server: Some(server),
    })
}

/// The home folder, where Ollama keeps its models unless told otherwise.
fn home() -> Option<std::path::PathBuf> {
    std::env::home_dir()
}

async fn interrupted() {
    let mut cancel = crate::session::cancel_handle();
    if !cancel.next().await {
        std::future::pending::<()>().await;
    }
}

/// `ollama` or `ollama pull` with Ollama at `here` (its usual address; a stand-in's in tests),
/// or at the saved server `server` names.
#[allow(clippy::too_many_arguments)]
pub async fn dispatch(
    shell: &Shell,
    action: Option<OllamaAction>,
    server: Option<&str>,
    http: &reqwest::Client,
    here: &str,
    home: Option<&std::path::Path>,
    stop: impl Future<Output = ()>,
    out: Out,
) -> Result<Code, CliError> {
    let target = target(shell, server, here)?;
    match action {
        None => status(shell, http, &target, out).await,
        Some(OllamaAction::Pull { model }) => pull(http, &target, &model, home, stop, out).await,
    }
}

async fn status(
    shell: &Shell,
    http: &reqwest::Client,
    target: &Target,
    out: Out,
) -> Result<Code, CliError> {
    let here = target.address.as_str();
    let servers = shell.servers()?;
    let Some(version) = own::ollama_version_at(http, here).await else {
        out.say(
            format!("Ollama does not answer at {here}"),
            json!({ "event": "ollama_here", "address": here, "answers": false }),
        );
        return Ok(Code::Done);
    };
    let added = servers.ollama_here(here, Some(version.clone())).is_none();
    out.say(
        format!(
            "Ollama {version} answers at {here}{}",
            match &target.server {
                Some(server) if server.another_computer => {
                    format!(": “{}”, on another computer", server.name)
                }
                Some(server) => format!(": “{}”", server.name),
                None if added => ", among your servers".into(),
                None => ": `kalamu-cli servers add` adds it".into(),
            }
        ),
        json!({
            "event": "ollama_here",
            "address": here,
            "answers": true,
            "version": version,
            "added": added,
        }),
    );
    // The models it has, for the suggestions it does not have yet.
    let listed =
        kalamu_shell::servers::find(http, here, None, false, own::Patience::IN_PASSING).await;
    let present: Vec<String> = match listed {
        Ok(found) => found.models.into_iter().map(|m| m.id).collect(),
        Err(e) => {
            tracing::warn!(error = %e, "Ollama's models could not be listed");
            Vec::new()
        }
    };
    let suggestions = match &target.server {
        Some(server) => kalamu_shell::ollama::suggestions_for(server, &present),
        None => kalamu_shell::ollama::suggestions(&present, false, None),
    };
    if suggestions.another_computer {
        let name = target.server.as_ref().map_or("", |s| s.name.as_str());
        out.say(
            match suggestions.memory_gb {
                Some(gb) => format!(
                    "The server's memory, as you gave it: {gb} GB; the models are chosen for it. \
                     A model downloaded goes to the server's own disk."
                ),
                None => format!(
                    "Ollama does not say how much memory the server has, so no model is \
                     recommended: `kalamu-cli servers try \"{name}\" --memory <GB>` gives it. A \
                     model downloaded goes to the server's own disk."
                ),
            },
            json!({
                "event": "ollama_memory",
                "another_computer": true,
                "memory_gb": suggestions.memory_gb,
            }),
        );
    }
    for suggestion in suggestions.models {
        let model = suggestion.model;
        let tasks: Vec<&str> = model
            .tasks
            .iter()
            .map(|t| match t {
                SuggestedTask::ReadPages => "reads pages",
                SuggestedTask::Analyse => "analyses",
                SuggestedTask::SearchByMeaning => "search by meaning",
                SuggestedTask::QuickDecision => "quick decisions",
            })
            .collect();
        out.say(
            format!(
                "  suggested: {:<28} {:>10}  {}{}{}",
                model.id,
                model.download_bytes.map_or_else(|| "–".into(), size),
                tasks.join(", "),
                model
                    .for_memory_gb
                    .map_or_else(String::new, |gb| format!("; for {gb} GB of memory or more")),
                match suggestion.fits {
                    Some(true) => "; fits the server's memory",
                    Some(false) => "; needs more memory than the server has",
                    None => "",
                }
            ),
            json!({
                "event": "ollama_suggestion",
                "id": model.id,
                "tasks": model.tasks,
                "download_bytes": model.download_bytes,
                "for_memory_gb": model.for_memory_gb,
                "fits": suggestion.fits,
                "thinks": model.thinks,
            }),
        );
    }
    Ok(Code::Done)
}

/// A download that failed, in words: Ollama unable to reach ollama.com is said to be on the
/// side of the computer it runs on, the server's for a server on another computer; Ollama's own
/// words follow.
fn pull_failed(e: &PullError, another_computer: bool) -> CliError {
    let words = e.words().unwrap_or_default();
    let said = match (e, another_computer) {
        (PullError::RegistryLookup { .. }, true) => {
            "The server could not reach ollama.com: its name lookup failed. This is on the \
             server's side."
        }
        (PullError::RegistryUnreachable { .. }, true) => {
            "The server could not reach ollama.com. This is on the server's side."
        }
        (PullError::RegistryLookup { .. }, false) => {
            "This computer could not reach ollama.com: its name lookup failed. Check its \
             connection to the internet."
        }
        (PullError::RegistryUnreachable { .. }, false) => {
            "This computer could not reach ollama.com. Check its connection to the internet."
        }
        _ => return CliError::Other(e.to_string()),
    };
    CliError::Other(format!("{said} Ollama said: {words}"))
}

/// `ollama pull`: checked, asked of Ollama, followed until it says the model is there, or
/// stopped.
async fn pull(
    http: &reqwest::Client,
    target: &Target,
    model: &str,
    home: Option<&std::path::Path>,
    stop: impl Future<Output = ()>,
    out: Out,
) -> Result<Code, CliError> {
    let another_computer = target.another_computer();
    let (address, suggested) = checked_pull(&target.address, model, home, another_computer)
        .map_err(|e| match e {
            PullRefused::NotSuggested { .. } => {
                CliError::NotFound(format!("{e}: `kalamu-cli ollama` lists them"))
            }
            PullRefused::Pull(e) => pull_failed(&e, another_computer),
            PullRefused::Room(_) => CliError::Other(e.to_string()),
        })?;
    if another_computer {
        out.note(
            "The server's Ollama downloads the model from ollama.com to the server's own disk; \
             Kalamu cannot see how much room is left there.",
        );
    }
    let signal = StopSignal::default();
    let watcher = signal.clone();
    let mut said: Option<(u64, Instant)> = None;
    let id = suggested.id.clone();
    let pulling = own::pull(
        http,
        &address,
        &suggested.id,
        &signal,
        move |p: PullProgress| {
            let changed = said
                .is_none_or(|(c, at)| c != p.completed && at.elapsed() >= Duration::from_secs(1));
            if changed {
                said = Some((p.completed, Instant::now()));
                out.say(
                    format!(
                        "  {}: {:?}, {} of {}",
                        p.model,
                        p.stage,
                        size(p.completed),
                        size(p.total)
                    )
                    .to_lowercase(),
                    json!({
                        "event": "pull_progress",
                        "model": p.model,
                        "stage": p.stage,
                        "completed": p.completed,
                        "total": p.total,
                    }),
                );
            }
        },
    );
    tokio::pin!(pulling);
    tokio::pin!(stop);
    let mut stopping = false;
    let ended = loop {
        tokio::select! {
            ended = &mut pulling => break ended,
            () = &mut stop, if !stopping => {
                stopping = true;
                out.note("Stopping: Ollama keeps what came down…");
                watcher.stop();
            }
        }
    };
    match ended {
        Ok(PullEnd::Done) => {
            tracing::info!(model = %id, "a model pulled by Ollama");
            out.say(
                if another_computer {
                    format!(
                        "The server has {id}, kept on its own disk: `kalamu-cli servers try` \
                         tries it"
                    )
                } else {
                    format!("Ollama has {id}: `kalamu-cli servers try` (or `servers add`) tries it")
                },
                json!({ "event": "pull_done", "model": id, "another_computer": another_computer }),
            );
            Ok(Code::Done)
        }
        Ok(PullEnd::Stopped) => {
            out.say(
                format!("Download of {id} stopped: asking again goes on from where it stopped"),
                json!({ "event": "pull_stopped", "model": id }),
            );
            Ok(Code::Interrupted)
        }
        Err(e) => {
            tracing::warn!(model = %id, error = %e, "a model not pulled");
            Err(pull_failed(&e, another_computer))
        }
    }
}
