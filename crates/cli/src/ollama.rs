//! Ollama on this computer (`ollama`): whether it answers at its usual address and is already
//! among your servers, as Settings › *Ollama and other servers* asks as it opens, and the models
//! Kalamu suggests to download with it that it does not have yet; one of them downloaded by
//! Ollama (`ollama pull`), checked first as Settings checks it (`headless::ollama`), its
//! progress a line at a time, Ctrl+C stopping it (Ollama keeps what came down). The download is
//! Ollama's, from ollama.com: Kalamu sends Ollama nothing but the model's name.

use std::future::Future;
use std::time::{Duration, Instant};

use clap::Subcommand;
use kalamu_catalog::{SuggestedTask, ollama_suggested_without};
use kalamu_core::StopSignal;
use kalamu_core::pull::{PullEnd, PullProgress};
use kalamu_providers::own;
use serde_json::json;

use crate::exit::{CliError, Code};
use crate::headless::ollama::{PullRefused, checked_pull};
use crate::output::Out;
use crate::shell::Shell;
use crate::storage::size;

#[derive(Subcommand)]
pub enum OllamaAction {
    /// Ask Ollama on this computer to download a model Kalamu suggests, from ollama.com. Ctrl+C
    /// stops it; Ollama keeps what came down, and asking again goes on from there.
    Pull {
        /// The model, as `ollama` lists the suggestions (gemma4:e2b, embeddinggemma…).
        model: String,
    },
}

/// `ollama`, or `ollama pull`, at Ollama's usual address.
pub async fn wired(
    shell: &Shell,
    action: Option<OllamaAction>,
    out: Out,
) -> Result<Code, CliError> {
    let http = kalamu_providers::client();
    let home = home();
    dispatch(
        shell,
        action,
        &http,
        own::OLLAMA_HERE,
        home.as_deref(),
        interrupted(),
        out,
    )
    .await
}

/// The home folder, where Ollama keeps its models unless told otherwise.
fn home() -> Option<std::path::PathBuf> {
    std::env::home_dir()
}

async fn interrupted() {
    if tokio::signal::ctrl_c().await.is_err() {
        std::future::pending::<()>().await;
    }
}

/// `ollama` or `ollama pull` with Ollama at `here` (its usual address; a stand-in's in tests).
pub async fn dispatch(
    shell: &Shell,
    action: Option<OllamaAction>,
    http: &reqwest::Client,
    here: &str,
    home: Option<&std::path::Path>,
    stop: impl Future<Output = ()>,
    out: Out,
) -> Result<Code, CliError> {
    match action {
        None => status(shell, http, here, out).await,
        Some(OllamaAction::Pull { model }) => pull(http, here, &model, home, stop, out).await,
    }
}

async fn status(
    shell: &Shell,
    http: &reqwest::Client,
    here: &str,
    out: Out,
) -> Result<Code, CliError> {
    let servers = crate::headless::servers::load(&shell.data.join("servers.json"));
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
            if added {
                ", among your servers"
            } else {
                ": `kalamu-cli servers add` adds it"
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
    let present: Vec<String> = match crate::headless::servers::find(http, here, None).await {
        Ok(found) => found.models.into_iter().map(|m| m.id).collect(),
        Err(e) => {
            tracing::warn!(error = %e, "Ollama's models could not be listed");
            Vec::new()
        }
    };
    for model in ollama_suggested_without(&present) {
        let tasks: Vec<&str> = model
            .tasks
            .iter()
            .map(|t| match t {
                SuggestedTask::ReadPages => "reads pages",
                SuggestedTask::Analyse => "analyses",
                SuggestedTask::SearchByMeaning => "search by meaning",
            })
            .collect();
        out.say(
            format!(
                "  suggested: {:<28} {:>10}  {}{}",
                model.id,
                model.download_bytes.map_or_else(|| "–".into(), size),
                tasks.join(", "),
                model
                    .for_memory_gb
                    .map_or_else(String::new, |gb| format!("; for {gb} GB of memory or more"))
            ),
            json!({
                "event": "ollama_suggestion",
                "id": model.id,
                "tasks": model.tasks,
                "download_bytes": model.download_bytes,
                "for_memory_gb": model.for_memory_gb,
                "thinks": model.thinks,
            }),
        );
    }
    Ok(Code::Done)
}

/// `ollama pull`: checked, asked of Ollama, followed until it says the model is there, or
/// stopped.
async fn pull(
    http: &reqwest::Client,
    here: &str,
    model: &str,
    home: Option<&std::path::Path>,
    stop: impl Future<Output = ()>,
    out: Out,
) -> Result<Code, CliError> {
    let (address, suggested) = checked_pull(here, model, home).map_err(|e| match e {
        PullRefused::NotSuggested { .. } => {
            CliError::NotFound(format!("{e}: `kalamu-cli ollama` lists them"))
        }
        PullRefused::Room(_) | PullRefused::Pull(_) => CliError::Other(e.to_string()),
    })?;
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
            tracing::info!(model = %id, "a model pulled by Ollama here");
            out.say(
                format!("Ollama has {id}: `kalamu-cli servers try` (or `servers add`) tries it"),
                json!({ "event": "pull_done", "model": id }),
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
            Err(CliError::Other(e.to_string()))
        }
    }
}
