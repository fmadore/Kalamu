//! The diagnostics file (`diagnostics`, `diagnostics save`): the zip Settings › About › *Save a
//! diagnostics file…* saves, gathered by the code the app gathers it with
//! (`headless::diagnostics`) and cut down by `kalamu_diagnostics`, so every log line loses the
//! same paths, keys, texts, addresses and user name. It holds the app's logs (the command line
//! writes none of its own: what it says goes to the standard error), `panic.log`, the versions
//! and the settings. What only the window knows (its webview, the offline engines it found, what
//! the servers hold in memory) is not in it. Nothing is sent: the file is written where asked.

use std::path::{Path, PathBuf};

use clap::Subcommand;
use serde_json::json;

use crate::exit::{CliError, Code};
use crate::headless::{self, diagnostics::Gathered};
use crate::output::Out;
use crate::shell::Shell;

#[derive(Subcommand)]
pub enum DiagnosticsAction {
    /// Write the file, a zip to attach to a bug report.
    Save {
        /// Where to write it; kalamu-diagnostics.zip in the current folder by default.
        #[arg(value_name = "FILE", default_value = "kalamu-diagnostics.zip")]
        file: PathBuf,
        /// Replace the file when one is already there.
        #[arg(long)]
        replace: bool,
    },
}

/// The app's logs folder: the one this data folder's app keeps, else where the app keeps them
/// on this system.
pub fn app_logs(shell: &Shell) -> PathBuf {
    shell
        .logs
        .clone()
        .or_else(headless::folders::logs)
        .unwrap_or_else(|| shell.data.join("logs"))
}

/// `diagnostics` lists what the file would hold; `diagnostics save` writes it.
pub fn dispatch(
    shell: &Shell,
    action: Option<DiagnosticsAction>,
    logs: &Path,
    out: Out,
) -> Result<Code, CliError> {
    let inputs = gathered(shell, logs).inputs(|about| {
        about.insert(
            "ffmpeg".into(),
            shell.engine.ffmpeg().and_then(|f| f.version()).into(),
        );
    });
    let entries = match action {
        None => kalamu_diagnostics::prepare(&inputs).entries(),
        Some(DiagnosticsAction::Save { file, replace }) => {
            let file = crate::session::resolve(&file);
            if file.exists() && !replace {
                return Err(CliError::Usage(format!(
                    "{} is already there: run again with --replace to replace it",
                    file.display()
                )));
            }
            let entries = headless::diagnostics::save(&inputs, &file).map_err(|e| {
                CliError::Other(format!("the diagnostics file could not be written: {e}"))
            })?;
            tracing::info!("diagnostics file saved");
            out.say(
                format!(
                    "Saved {}: attach it to your report on GitHub. Kalamu sends nothing.",
                    file.display()
                ),
                json!({ "event": "written", "path": file }),
            );
            entries
        }
    };
    let total: u64 = entries.iter().map(|e| e.bytes).sum();
    for entry in &entries {
        out.say(
            format!("  {:<40} {:>9} bytes", entry.name, entry.bytes),
            json!({ "event": "diagnostics_entry", "entry": entry }),
        );
    }
    out.note(format!(
        "{} files, {total} bytes. Never in the file: your documents or any text read from them, \
         your prompts and the answers, your API keys, your user name, or the names and \
         addresses of your own servers.",
        entries.len()
    ));
    Ok(Code::Done)
}

/// What both shells gather, with what the command line adds: that it made the file.
fn gathered(shell: &Shell, logs: &Path) -> Gathered {
    let servers = headless::servers::load(&shell.data.join("servers.json"));
    let home = std::env::home_dir();
    let mut gathered = Gathered::new(
        logs.to_path_buf(),
        &shell.settings,
        &servers,
        home.as_deref(),
    );
    gathered.put("copy", "command line".into());
    gathered
}
