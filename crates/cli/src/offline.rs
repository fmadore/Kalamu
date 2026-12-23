//! The offline engines' models (`offline`), as Settings › *Offline* lists them: each engine's
//! files, downloaded or not, with what an unfinished download kept; one downloaded
//! (`offline download`) from its pinned source, its size and SHA-256 checked before it is
//! installed, by the app's own code (`kalamu_offline`'s `ModelManager`, the engine found by
//! `kalamu_shell::offline`); one removed (`offline remove`). A machine without a screen can make
//! its offline engines ready this way. Ctrl+C stops a download, and what came down is kept for
//! the next one to continue. The decision model for quick decisions is not under a free licence:
//! its licence is named, linked and said in plain words wherever it is listed or downloaded, as
//! Settings says it beside its Download button.

use std::future::Future;
use std::time::{Duration, Instant};

use clap::Subcommand;
use kalamu_offline::{ModelManager, OfflineError, UsabilityLevel, UsabilityReason};
use serde_json::json;

use crate::exit::{CliError, Code};
use crate::output::Out;
use crate::shell::Shell;
use crate::storage::size;
use kalamu_shell::offline::{engines, hardware_and_usability, manager};
use kalamu_shell::providers::Offline;

#[derive(Subcommand)]
pub enum OfflineAction {
    /// Download a model from its pinned source, checked against its size and SHA-256 before it
    /// is used. Ctrl+C stops it; what came down is kept, and the next download goes on from
    /// there.
    Download {
        /// The model, as `offline` lists it (whisper-large-v3-turbo, fra, gemma-4-12b, d1-2b, …).
        model: String,
        /// Download even when the model is larger than this computer's memory.
        #[arg(long, short = 'y')]
        yes: bool,
    },
    /// Remove a downloaded model, and what an unfinished download of it kept.
    Remove {
        /// The model, as `offline` lists it.
        model: String,
        /// Do not ask for confirmation first.
        #[arg(long, short = 'y')]
        yes: bool,
    },
}

/// `offline`, or one of its actions.
pub async fn dispatch(
    shell: &Shell,
    action: Option<OfflineAction>,
    out: Out,
) -> Result<Code, CliError> {
    // Inside the open app, the app's own engines: a model its engine has loaded is not removed
    // under it, and one downloaded is there for it at once.
    let offline = shell.offline();
    match action {
        None => status(&offline, out),
        Some(OfflineAction::Download { model, yes }) => {
            download(&offline, &model, yes, interrupted(), out).await
        }
        Some(OfflineAction::Remove { model, yes }) => remove(&offline, &model, yes, out),
    }
}

/// Ctrl+C pressed (or IPC cancel); never, where the signal cannot be listened to.
async fn interrupted() {
    let mut cancel = crate::session::cancel_handle();
    if !cancel.next().await {
        std::future::pending::<()>().await;
    }
}

/// Plain-language tag for a model's traffic-light usability on this computer.
fn usability_tag(level: UsabilityLevel) -> &'static str {
    match level {
        UsabilityLevel::Good => "green: comfortable",
        UsabilityLevel::Tight => "yellow: slow or tight",
        UsabilityLevel::Unlikely => "red: too large for this computer",
    }
}

fn usability_reason_text(reason: UsabilityReason) -> &'static str {
    match reason {
        UsabilityReason::FitsUnifiedMemory => "fits in unified memory (Metal)",
        UsabilityReason::FitsGraphicsMemory => "fits in graphics memory",
        UsabilityReason::FitsProcessor => "fits in memory on the processor",
        UsabilityReason::PartialGraphicsOffload => {
            "exceeds graphics memory (partial offload, slower)"
        }
        UsabilityReason::ProcessorOnly => "no graphics processor active (runs on CPU, slower)",
        UsabilityReason::TightMemory => "tight on memory — close other apps while running",
        UsabilityReason::NotEnoughMemory => "exceeds this computer's memory",
        UsabilityReason::UnknownHardware => "system memory could not be detected",
    }
}

/// Each engine's files, as Settings › Offline lists them, and whether this copy of Kalamu
/// carries the program each runs with.
pub fn status(offline: &Offline, out: Out) -> Result<Code, CliError> {
    let (hardware, usability) = hardware_and_usability(offline);
    if hardware.system_memory_bytes > 0 {
        let ram_gb =
            (hardware.system_memory_bytes as f64 / (1024.0 * 1024.0 * 1024.0)).round() as u64;
        let gpu_label = match (
            &hardware.graphics_name,
            hardware.graphics_memory_bytes,
            hardware.unified_memory,
        ) {
            (Some(name), _, true) => name.clone(),
            (Some(name), Some(vram), false) if hardware.graphics_active => {
                format!(
                    "{name} ({} GB VRAM)",
                    (vram as f64 / (1024.0 * 1024.0 * 1024.0)).round() as u64
                )
            }
            (Some(name), None, false) if hardware.graphics_active => name.clone(),
            _ => "processor only".to_owned(),
        };
        out.say(
            format!("This computer: {ram_gb} GB memory · {gpu_label}"),
            json!({
                "event": "offline_hardware",
                "system_memory_bytes": hardware.system_memory_bytes,
                "graphics_name": hardware.graphics_name,
                "graphics_memory_bytes": hardware.graphics_memory_bytes,
                "unified_memory": hardware.unified_memory,
                "graphics_active": hardware.graphics_active,
            }),
        );
    }
    let programs = [
        ("cohere", offline.cohere.available()),
        ("gigaam", offline.gigaam.available()),
        ("ocr", offline.vision.available()),
        ("language", offline.llm.available()),
        ("decision", offline.llm.decides()),
        ("embedding", offline.embedder.available()),
    ];
    for (engine, models) in engines(offline) {
        let program = programs.iter().find(|(e, _)| *e == engine).map(|(_, a)| *a);
        if program == Some(false) {
            out.say(
                format!("{engine}: this copy of Kalamu does not carry the program it runs with"),
                json!({ "event": "offline_engine", "engine": engine, "available": false }),
            );
        }
        for model in models.list() {
            let state = if model.installed {
                "downloaded".to_string()
            } else if model.downloaded_bytes > 0 {
                format!("not downloaded ({} kept)", size(model.downloaded_bytes))
            } else {
                "not downloaded".to_string()
            };
            let fit = usability.get(&model.id);
            let fit_text = fit.map_or_else(String::new, |u| {
                format!(
                    "  [{} · {} GB+ · {}]",
                    usability_tag(u.level),
                    u.recommended_memory_gb,
                    usability_reason_text(u.reason),
                )
            });
            out.say(
                format!(
                    "{engine:<12} {:<32} {:>10}  {state}{}{fit_text}",
                    model.id,
                    size(model.bytes),
                    if model.languages.is_empty() {
                        String::new()
                    } else {
                        format!("  ({})", model.languages.join(", "))
                    }
                ),
                json!({
                    "event": "offline_model",
                    "engine": engine,
                    "id": model.id,
                    "bytes": model.bytes,
                    "installed": model.installed,
                    "downloaded_bytes": model.downloaded_bytes,
                    "languages": model.languages,
                    "usability": fit.map(|u| u.level),
                    "usability_reason": fit.map(|u| u.reason),
                    "recommended_memory_gb": fit.map(|u| u.recommended_memory_gb),
                }),
            );
        }
        if engine == LANGUAGE {
            llm_licence(out);
        }
        if engine == DECISION {
            licence(out);
        }
    }
    let missing = kalamu_offline::missing_features();
    if !missing.is_empty() {
        out.say(
            format!(
                "This processor lacks {}: Whisper cannot run here",
                missing.join(", ")
            ),
            json!({ "event": "offline_processor", "missing": missing }),
        );
    }
    Ok(Code::Done)
}

/// The offline language models' engine, as `offline` names it.
const LANGUAGE: &str = "language";
/// The decision models' engine, as `offline` names it.
const DECISION: &str = "decision";

/// Mistral 5 Nano's licence, named, linked and said in plain words: not a free licence, so each
/// researcher reads its limit before downloading.
fn llm_licence(out: Out) {
    let name = kalamu_offline::LLM_LICENCE;
    let url = kalamu_offline::LLM_LICENCE_URL;
    out.say(
        format!(
            "language models: Mistral 5 Nano (NemoChonk-Nano-95B-A7B-Preview) is under the \
             {name} ({url}), which is not a free licence. Anyone may use it for research, \
             teaching or other work, except that a commercial licence from Mistral is required \
             for a Model-as-a-Service business or an organisation (with its affiliates) whose \
             aggregate revenue exceeds 1 billion US dollars over any 12 months. Kalamu does not \
             distribute the model: it is downloaded from Hugging Face (ggml-org) under that \
             licence. Gemma 4 and Qwen 4 are under Apache 2.0."
        ),
        json!({
            "event": "offline_licence",
            "engine": LANGUAGE,
            "licence": name,
            "url": url,
            "free": false,
            "commercial_revenue_limit_usd": 1_000_000_000u64,
        }),
    );
}

/// The decision models' licence, named, linked and said in plain words: not a free licence, so
/// each researcher reads its limit before downloading, not only that Kalamu is non-profit.
fn licence(out: Out) {
    let name = kalamu_offline::DECISION_LICENCE;
    let url = kalamu_offline::DECISION_LICENCE_URL;
    out.say(
        format!(
            "decision models: Liquid AI's d1-2B and d1-Omni-2B are under the {name} ({url}), which is not a free \
             licence. Anyone may use them for research, teaching or other non-commercial work. Use \
             for commercial advantage or payment is licensed only to a person or organisation \
             (with its affiliates) whose annual revenue is under 10 million US dollars; a \
             registered non-profit's non-commercial or research use is never limited by its \
             revenue. Kalamu does not distribute the models: they are downloaded from Liquid AI's own \
             repositories, under that licence. NVIDIA's Nemotron 3.5 Decision 8B is under the \
             permissive OpenMDW-1.1 licence."
        ),
        json!({
            "event": "offline_licence",
            "engine": DECISION,
            "licence": name,
            "url": url,
            "free": false,
            "commercial_revenue_limit_usd": 10_000_000,
        }),
    );
}

/// The engine's files `id` is one of, or not found.
fn engine_of<'a>(offline: &'a Offline, id: &str) -> Result<&'a ModelManager, CliError> {
    let models = manager(offline, id.trim());
    if models.find(id.trim()).is_none() {
        return Err(CliError::NotFound(format!(
            "no offline model is named {id}: `kalamu-cli offline` lists them"
        )));
    }
    Ok(models)
}

/// `offline download`: from the pinned source, followed to its end or until `stop`.
pub async fn download(
    offline: &Offline,
    id: &str,
    yes: bool,
    stop: impl Future<Output = ()>,
    out: Out,
) -> Result<Code, CliError> {
    let id = id.trim();
    let models = engine_of(offline, id)?.clone();
    if kalamu_offline::llm_has_non_free_licence(id) {
        llm_licence(out);
    }
    if kalamu_offline::decision_has_non_free_licence(id) {
        licence(out);
    }
    if models.list().iter().any(|m| m.id == id && m.installed) {
        out.say(
            format!("{id} is already downloaded"),
            json!({ "event": "model_downloaded", "model": id, "already": true }),
        );
        return Ok(Code::Done);
    }
    let (_, usability) = hardware_and_usability(offline);
    if let Some(fit) = usability.get(id)
        && fit.level == UsabilityLevel::Unlikely
        && !yes
        && !crate::commands::confirmed(
            out,
            &format!(
                "{id} needs about {} GB of memory and exceeds this computer's memory (red: likely to run out of memory). Download anyway? [y/N] ",
                fit.recommended_memory_gb
            ),
        )
    {
        return Err(CliError::Usage(format!(
            "{id} not downloaded: pass --yes to download a model larger than this computer's memory"
        )));
    }
    let running = models.clone();
    let asked = id.to_string();
    follow(
        &models,
        id,
        async move { running.download(&asked).await },
        stop,
        out,
    )
    .await
}

/// A download followed: its progress a line at a time, Ctrl+C (`stop`) stopping it cleanly,
/// what came down kept.
pub async fn follow(
    models: &ModelManager,
    id: &str,
    download: impl Future<Output = Result<(), OfflineError>>,
    stop: impl Future<Output = ()>,
    out: Out,
) -> Result<Code, CliError> {
    tokio::pin!(download);
    tokio::pin!(stop);
    let mut tick = tokio::time::interval(Duration::from_millis(500));
    let mut stopping = false;
    let mut said: Option<(u64, Instant)> = None;
    let ended = loop {
        tokio::select! {
            ended = &mut download => break ended,
            () = &mut stop, if !stopping => {
                stopping = true;
                out.note("Stopping the download: what came down is kept…");
                models.cancel_download();
            }
            _ = tick.tick() => {
                // A stop that came while the download was still being set up.
                if stopping {
                    models.cancel_download();
                }
                progress(models, id, &mut said, out);
            }
        }
    };
    match ended {
        Ok(()) => {
            tracing::info!(model = id, "an offline model downloaded");
            out.say(
                format!("{id} downloaded and checked"),
                json!({ "event": "model_downloaded", "model": id, "already": false }),
            );
            Ok(Code::Done)
        }
        Err(OfflineError::Cancelled) => {
            let kept = models
                .list()
                .into_iter()
                .find(|m| m.id == id)
                .map_or(0, |m| m.downloaded_bytes);
            out.say(
                format!(
                    "Download of {id} stopped, {} kept: `kalamu-cli offline download {id}` goes \
                     on from there",
                    size(kept)
                ),
                json!({ "event": "download_stopped", "model": id, "kept_bytes": kept }),
            );
            Ok(Code::Interrupted)
        }
        Err(e) => Err(CliError::Other(format!("{id} was not downloaded: {e}"))),
    }
}

/// The bytes come so far, said at most once a second and when they change.
fn progress(models: &ModelManager, id: &str, said: &mut Option<(u64, Instant)>, out: Out) {
    let Some(status) = models.list().into_iter().find(|m| m.id == id) else {
        return;
    };
    let bytes = status.downloaded_bytes;
    if said.is_some_and(|(b, at)| b == bytes || at.elapsed() < Duration::from_secs(1)) {
        return;
    }
    *said = Some((bytes, Instant::now()));
    let percent = bytes
        .saturating_mul(100)
        .checked_div(status.bytes)
        .unwrap_or(0);
    out.say(
        format!(
            "  {id}: {} of {} ({percent} %)",
            size(bytes),
            size(status.bytes)
        ),
        json!({ "event": "download_progress", "model": id, "bytes": bytes, "total": status.bytes }),
    );
}

/// `offline remove`: asked at a terminal, `--yes` in a script.
pub fn remove(offline: &Offline, id: &str, yes: bool, out: Out) -> Result<Code, CliError> {
    let id = id.trim();
    let models = engine_of(offline, id)?;
    if !yes
        && !crate::commands::confirmed(
            out,
            &format!("Remove {id}? It can be downloaded again. [y/N] "),
        )
    {
        return Err(CliError::Usage(format!(
            "{id} not removed: run again with --yes to remove it"
        )));
    }
    models.remove(id).map_err(|e| match e {
        OfflineError::UnknownModel(_) => CliError::NotFound(e.to_string()),
        e => CliError::Other(format!("{id} could not be removed: {e}")),
    })?;
    tracing::info!(model = id, "an offline model removed");
    out.say(
        format!("Removed {id}"),
        json!({ "event": "model_removed", "model": id }),
    );
    Ok(Code::Done)
}
