//! The job database's safety copies (`copies`): listed, with the second place the newest also
//! goes to, as Settings › Storage › *Safety copies* lists them; and a copy brought in from
//! another folder (`copies bring-in`), checked before it is listed, through the store's
//! protection as the app brings one in. Opening a copy in place of the database stays the
//! app's, which restarts on it; choosing or checking a second place is not here yet.

use std::path::{Path, PathBuf};

use clap::Subcommand;
use kalamu_store::protect::{Brought, Copy, CopyKind, Protection};
use serde_json::{Value, json};

use crate::exit::{CliError, Code};
use crate::output::Out;
use crate::shell::Shell;
use crate::storage::size;

#[derive(Subcommand)]
pub enum CopiesAction {
    /// Bring in a copy from another folder (a second place, after a loss): copied into the
    /// copies folder and checked; the app then offers to open it.
    BringIn {
        /// The copy, a jobs-….sqlite file.
        file: PathBuf,
    },
}

/// The copies folder, as the app names it.
fn protection(data: &Path) -> Protection {
    Protection::new(data.join("jobs.sqlite"), data.join("backups"))
}

/// `copies`, or `copies bring-in`.
pub fn dispatch(shell: &Shell, action: Option<CopiesAction>, out: Out) -> Result<Code, CliError> {
    let protection = protection(&shell.data);
    match action {
        None => {
            out.note(format!(
                "Safety copies of the job database, in {}:",
                protection.folder().display()
            ));
            for copy in protection.copies() {
                say(protection.folder(), &copy, "copy", out);
            }
            if let Some(place) = protection.second_place() {
                let sent = place.sent.as_ref();
                out.say(
                    format!(
                        "Second place: {}{}",
                        place.folder.display(),
                        sent.map_or_else(
                            || ", no copy there yet".to_string(),
                            |s| format!(", holding {} ({})", s.name, size(s.bytes))
                        )
                    ),
                    json!({
                        "event": "second_place",
                        "folder": place.folder,
                        "there": sent.map(|s| json!({ "name": s.name, "made": s.made, "bytes": s.bytes })),
                    }),
                );
            }
            Ok(Code::Done)
        }
        Some(CopiesAction::BringIn { file }) => {
            let refused = |why: String| Err(CliError::Usage(why));
            match protection
                .bring_in(&file)
                .map_err(|e| CliError::Other(format!("the copy could not be brought in: {e}")))?
            {
                Brought::Ready(copy) => {
                    tracing::info!(copy = %copy.name, bytes = copy.bytes, "a copy of the job database brought in");
                    say(protection.folder(), &copy, "copy_brought_in", out);
                    out.note("Open Kalamu, Settings › Storage, to open it in place of your job database.");
                    Ok(Code::Done)
                }
                Brought::NotKalamu(detail) => refused(format!(
                    "this file is not a job database of Kalamu's: {detail}"
                )),
                Brought::Newer { .. } => refused(
                    "this copy was made by a newer version of Kalamu: update Kalamu first".into(),
                ),
                Brought::Damaged(detail) => refused(format!(
                    "this copy is damaged (half synced, maybe): {detail}"
                )),
                Brought::Skipped { needed, free } => Err(CliError::Other(format!(
                    "not copied: the disk would be left too full ({} needed, {} free)",
                    size(needed),
                    size(free)
                ))),
            }
        }
    }
}

fn say(folder: &Path, copy: &Copy, event: &str, out: Out) {
    let kind = match copy.kind {
        CopyKind::Daily => "daily",
        CopyKind::BeforeUpdate => "before_update",
        CopyKind::SetAside => "set_aside",
        CopyKind::BroughtIn => "brought_in",
    };
    let made = serde_json::to_value(copy.made).unwrap_or(Value::Null);
    out.say(
        format!(
            "  {:<44} {:<14} {:>10}  {}",
            copy.name,
            kind,
            size(copy.bytes),
            made.as_str().unwrap_or_default()
        ),
        json!({
            "event": event,
            "name": copy.name,
            "kind": kind,
            "made": made,
            "bytes": copy.bytes,
            "path": folder.join(&copy.name),
        }),
    );
}
