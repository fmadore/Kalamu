//! An answer a project asks a model for outside any job (a theme's synthesis, the next
//! interview's brief, an answer from the passages found): how the terminal waits for it, and how
//! it says who wrote it.

use std::future::Future;
use std::time::Duration;

use kalamu_core::WrittenBy;
use kalamu_engine::Engine;

use super::search::wait;
use crate::exit::CliError;
use crate::output::Out;
use crate::session::CancelHandle;
use crate::shell::Shell;

/// Waits for an answer asked of a model until `Ctrl+C`, which `stop` tells the engine: nothing
/// more is sent. An answer already asked for is paid for, so the program ends once it is there
/// and kept, or at once when `Ctrl+C` is pressed again; in the open app, which keeps it all the
/// same, it ends at once.
pub(super) fn wait_for_answer<F: Future>(
    shell: &Shell,
    work: F,
    stop: impl FnOnce(),
    out: Out,
) -> Result<F::Output, CliError> {
    wait(async {
        let mut cancel = crate::session::cancel_handle();
        tokio::select! {
            answer = work => return Ok(answer),
            // A terminal that closed ends it as `Ctrl+C` does.
            _ = cancel.next() => stop(),
        }
        if crate::session::current().is_none() {
            keep_what_was_asked(&shell.engine, cancel, out).await;
        }
        Err(CliError::Interrupted(
            "stopped: if the answer came, it is kept, and asking again costs nothing".into(),
        ))
    })
}

/// Waits for the answers already asked for to be kept, or for `cancel` once more.
pub(crate) async fn keep_what_was_asked(engine: &Engine, mut cancel: CancelHandle, out: Out) {
    if engine.answers_awaited() == 0 {
        return;
    }
    out.note("Waiting for the answer already asked for, to keep it. Ctrl+C again ends now…");
    tokio::select! {
        _ = cancel.next() => {}
        () = async {
            while engine.answers_awaited() > 0 {
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        } => {}
    }
}

/// Who wrote an answer, and when: `Written by Gemini 3.8 Flash (gemini-3.8-flash-001), 2026-12-30`.
pub(super) fn written_by(shell: &Shell, by: &WrittenBy) -> String {
    let catalog = shell.engine.catalog();
    let model = catalog.model_name(&by.provider, &by.model);
    let version = (by.short_version()).map_or_else(String::new, |v| format!(" ({v})"));
    format!("Written by {model}{version}, {}", by.written_at.utc_date())
}
