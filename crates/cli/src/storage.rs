//! The data folder (`storage`): what each part of it takes, as Settings › Storage measures it
//! (`kalamu_storage`); the answers no job uses any more cleared, counted first, as *Clear unused
//! results* clears them (the engine); the copies converted for listening cleared. Moving the
//! folder stays the app's: the command line never switches folders
//! ([decision](../../../docs/decisions/2026-12-12-a-command-line-beside-the-app.md)).

use std::io::{BufRead, IsTerminal, Write};

use clap::Subcommand;
use serde_json::json;

use crate::exit::{CliError, Code};
use crate::output::Out;
use crate::shell::Shell;

#[derive(Subcommand)]
pub enum StorageAction {
    /// Count the stored answers no job uses any more (those of deleted jobs), and the space
    /// they take.
    Unused,
    /// Remove the stored answers no job uses any more, and give their space back to the disk.
    /// Asking for those pages again would be paid for again.
    ClearUnused {
        /// Do not ask for confirmation first.
        #[arg(long, short = 'y')]
        yes: bool,
    },
    /// Remove the copies of recordings converted for listening: made again, on this computer
    /// and for nothing, the next time one is played.
    ClearListening,
}

/// `storage`, or one of its actions.
pub fn dispatch(shell: &Shell, action: Option<StorageAction>, out: Out) -> Result<Code, CliError> {
    match action {
        None => report(shell, out),
        Some(StorageAction::Unused) => {
            let unused = shell.store.unused_results()?;
            out.say(
                format!(
                    "{} unused {} ({})",
                    unused.results,
                    answers(unused.results),
                    size(unused.bytes)
                ),
                json!({ "event": "unused_results", "results": unused.results, "bytes": unused.bytes }),
            );
            Ok(Code::Done)
        }
        Some(StorageAction::ClearUnused { yes }) => clear_unused(shell, yes, out),
        Some(StorageAction::ClearListening) => {
            let freed =
                kalamu_storage::clear_listening(&shell.data.join("listening")).map_err(|e| {
                    CliError::Other(format!(
                        "the copies for listening could not be removed: {e}"
                    ))
                })?;
            tracing::info!(bytes = freed, "copies for listening cleared");
            out.say(
                format!("Copies for listening removed: {} freed", size(freed)),
                json!({ "event": "listening_cleared", "bytes": freed }),
            );
            Ok(Code::Done)
        }
    }
}

/// The folder, what its disk has free, each part largest first, and a move waiting or failed.
fn report(shell: &Shell, out: Out) -> Result<Code, CliError> {
    let data = &shell.data;
    let measured = kalamu_storage::measure(data, shell.logs.as_deref());
    let free = fs4::available_space(data).ok();
    out.say(
        format!(
            "Data folder: {} ({} in {} files{})",
            data.display(),
            size(measured.bytes),
            measured.files,
            free.map_or_else(String::new, |f| format!(", {} free on its disk", size(f)))
        ),
        json!({
            "event": "storage",
            "folder": data,
            "bytes": measured.bytes,
            "files": measured.files,
            "unreadable": measured.unreadable,
            "free": free,
        }),
    );
    for part in &measured.parts {
        let name = serde_json::to_value(part.part)
            .ok()
            .and_then(|v| v.as_str().map(str::to_string))
            .unwrap_or_default();
        out.say(
            format!("  {name:<14} {:>10}  {} files", size(part.bytes), part.files),
            json!({ "event": "storage_part", "part": part.part, "bytes": part.bytes, "files": part.files }),
        );
    }
    if measured.unreadable > 0 {
        out.note(format!(
            "{} folders or files could not be read and are not counted.",
            measured.unreadable
        ));
    }
    let pointer = kalamu_storage::pointer::read(&kalamu_storage::pointer::beside(data));
    if let Some(previous) = pointer.and_then(|p| p.previous).filter(|p| p.is_dir()) {
        out.say(
            format!(
                "The folder the data was moved from is still there: {}",
                previous.display()
            ),
            json!({ "event": "storage_previous", "folder": previous }),
        );
    }
    if let Some(request) = kalamu_storage::waiting(data) {
        out.say(
            format!(
                "A move to {} waits for Kalamu's next launch",
                request.to.display()
            ),
            json!({ "event": "storage_move_waiting", "to": request.to }),
        );
    }
    if let Some((to, reason)) = kalamu_storage::failed(data) {
        out.say(
            format!("The last move, to {}, failed: {reason}", to.display()),
            json!({ "event": "storage_move_failed", "to": to, "reason": reason }),
        );
    }
    Ok(Code::Done)
}

/// The unused answers counted, the researcher asked (or `--yes`), then removed by the engine.
fn clear_unused(shell: &Shell, yes: bool, out: Out) -> Result<Code, CliError> {
    let unused = shell.store.unused_results()?;
    if unused.results == 0 {
        out.say(
            "Nothing to remove: every stored answer belongs to a job you kept.",
            json!({ "event": "unused_cleared", "results": 0, "bytes": 0 }),
        );
        return Ok(Code::Done);
    }
    let question = format!(
        "Remove {} {} kept from deleted jobs (about {})? Asking for the same pages again would be \
         paid for again.",
        unused.results,
        answers(unused.results),
        size(unused.bytes)
    );
    if !yes && !asked(&question, out) {
        return Err(CliError::Usage(format!(
            "{question} Run again with --yes to remove them."
        )));
    }
    let pruned = shell.engine.prune_results()?;
    tracing::info!(
        results = pruned.results,
        bytes = pruned.bytes,
        "unused results cleared"
    );
    out.say(
        format!(
            "{} {} removed, {} freed",
            pruned.results,
            answers(pruned.results),
            size(pruned.bytes)
        ),
        json!({ "event": "unused_cleared", "results": pruned.results, "bytes": pruned.bytes }),
    );
    Ok(Code::Done)
}

/// Asks `question` at a terminal, never in a script nor with `--json`.
fn asked(question: &str, out: Out) -> bool {
    if out.json || !std::io::stdin().is_terminal() {
        return false;
    }
    eprint!("{question} [y/N] ");
    let _ = std::io::stderr().flush();
    let mut line = String::new();
    std::io::stdin().lock().read_line(&mut line).is_ok()
        && matches!(line.trim().to_ascii_lowercase().as_str(), "y" | "yes")
}

fn answers(n: u64) -> &'static str {
    if n == 1 { "answer" } else { "answers" }
}

/// A size as Settings writes it.
pub fn size(bytes: u64) -> String {
    #[allow(clippy::cast_precision_loss, reason = "a size shown, rounded")]
    let b = bytes as f64;
    if bytes >= 1_000_000_000 {
        format!("{:.1} GB", b / 1e9)
    } else if bytes > 0 && bytes < 500_000 {
        "less than 1 MB".into()
    } else {
        format!("{} MB", (b / 1e6).round())
    }
}
