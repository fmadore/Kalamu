//! Settings › General › *Command line*: where `kalamu-cli` is in this copy, and its folder put
//! on the researcher's `PATH` (Windows) or a link made to it (macOS), and undone
//! (docs/decisions/2026-12-15-the-command-line-in-the-app.md). What each system does is
//! `platform::command_line`'s; these read and change the system's own settings off the window's
//! thread, and answer with what the section shows next.

use crate::errors::{AppError, CmdResult, id};
use crate::platform::command_line::{self, CommandLine, Refused};

/// The command line in this copy, and whether a terminal reaches it by name.
#[tauri::command]
pub async fn command_line() -> CmdResult<CommandLine> {
    super::off_thread(|| Ok(command_line::state())).await
}

/// Makes the command line reachable by name: its folder added to the `PATH`, or the link made.
/// `prompt` is the sentence macOS's password dialog shows, in the interface's language.
#[tauri::command]
pub async fn put_command_line_on_path(prompt: String) -> CmdResult<CommandLine> {
    super::off_thread(move || changed(command_line::put(&prompt))).await
}

/// Undoes it: the folder taken out of the `PATH`, or the link removed.
#[tauri::command]
pub async fn take_command_line_off_path(prompt: String) -> CmdResult<CommandLine> {
    super::off_thread(move || changed(command_line::take(&prompt))).await
}

/// What the section shows after a change, or why it was refused; a dialog the researcher
/// closed changes nothing and says nothing.
fn changed(done: Result<(), Refused>) -> CmdResult<CommandLine> {
    match done {
        Ok(()) | Err(Refused::Cancelled) => Ok(command_line::state()),
        Err(Refused::Unavailable) => Err(AppError::with(id::COMMAND_LINE_UNAVAILABLE, [])),
        Err(Refused::System(said)) => {
            tracing::warn!(%said, "the system refused to change the command line's reach");
            Err(AppError::new(id::COMMAND_LINE_REFUSED, said))
        }
    }
}
