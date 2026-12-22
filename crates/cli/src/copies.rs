//! The job database's safety copies (`copies`): listed, with the second place the newest also
//! goes to, as Settings › Storage › *Safety copies* lists them; and a copy brought in from
//! another folder (`copies bring-in`), checked before it is listed, through the store's
//! protection as the app brings one in; a second place checked and chosen, or given up
//! (`copies second-place`), through `kalamu_shell::second_place` as Settings does, never while a
//! project is kept on this computer. Opening a copy in place of the database stays the app's,
//! which restarts on it.

use std::path::{Path, PathBuf};

use clap::Subcommand;
use kalamu_storage::second_place::{SecondRefusal, SyncedBy};
use kalamu_store::protect::{Brought, Copy, CopyKind, Protection, Sending};
use serde_json::{Value, json};

use crate::exit::{CliError, Code};
use crate::output::Out;
use crate::shell::Shell;
use crate::storage::size;
use kalamu_shell::second_place::{self, NotChosen, Second};

#[derive(Subcommand)]
pub enum CopiesAction {
    /// Bring in a copy from another folder (a second place, after a loss): copied into the
    /// copies folder and checked; the app then offers to open it.
    BringIn {
        /// The copy, a jobs-….sqlite file.
        file: PathBuf,
    },
    /// Check a folder as a second place for the copies (a USB disk, a network folder, a folder
    /// a cloud service syncs), then keep the newest copy there from now, sent at once; or give
    /// it up with --none (the copy there stays). Refused while a project is kept on this
    /// computer.
    SecondPlace {
        /// The folder; Kalamu keeps its copy in a folder of its own inside it.
        #[arg(required_unless_present = "none", conflicts_with = "none")]
        folder: Option<PathBuf>,
        /// Only check the folder: nothing is written.
        #[arg(long, conflicts_with = "none")]
        check: bool,
        /// No second place any more.
        #[arg(long)]
        none: bool,
        /// Do not ask for confirmation first.
        #[arg(long, short = 'y')]
        yes: bool,
    },
}

/// `copies`, or `copies bring-in`.
pub fn dispatch(shell: &Shell, action: Option<CopiesAction>, out: Out) -> Result<Code, CliError> {
    // Inside the open app, the app's own: one turn for a copy sent to the second place.
    let protection = shell.protection();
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
            let file = crate::session::resolve(&file);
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
        Some(CopiesAction::SecondPlace {
            folder,
            check,
            none,
            yes,
        }) => match folder {
            Some(folder) if !none => second(shell, &protection, &folder, check, yes, out),
            _ => {
                second_place::give_up(&protection).map_err(CliError::Other)?;
                if let Some(host) = &shell.host {
                    host.second_place_changed(None);
                }
                out.say(
                    "No second place for the copies any more: the copy there stays",
                    json!({ "event": "second_place_given_up" }),
                );
                Ok(Code::Done)
            }
        },
    }
}

/// `copies second-place FOLDER`: checked as Settings checks it, then, unless only checked,
/// chosen and the newest copy sent there.
fn second(
    shell: &Shell,
    protection: &Protection,
    folder: &Path,
    check: bool,
    yes: bool,
    out: Out,
) -> Result<Code, CliError> {
    let chosen = crate::session::resolve(folder);
    let synced = second_place::checked(&shell.data, &chosen).map_err(|r| not_a_place(&r))?;
    let projects = kalamu_projects::Projects::new(shell.store.clone(), shell.store.clone());
    let kept = second_place::kept_projects(&projects).map_err(CliError::Other)?;
    let goes_to = kalamu_store::protect::copies_folder(&chosen);
    let by = match &synced {
        SyncedBy::Service { name } => format!("{name} syncs it"),
        SyncedBy::Unnamed => "a cloud service syncs it".to_string(),
        SyncedBy::Maybe { name } => format!("{name} may sync it"),
        SyncedBy::Unknown => "nothing in its path says who syncs it".to_string(),
    };
    out.say(
        format!("The copies would go to {}: {by}", goes_to.display()),
        json!({
            "event": "second_place_checked",
            "folder": goes_to,
            "synced": synced,
            "kept_here": kept,
        }),
    );
    if !kept.is_empty() {
        let refused = kept_refusal(&kept);
        return if check {
            out.note(refused);
            Ok(Code::Done)
        } else {
            Err(CliError::KeptHere(refused))
        };
    }
    if check {
        return Ok(Code::Done);
    }
    if !yes
        && !crate::commands::confirmed(
            out,
            "Keep a copy of the job database, every project in it, there from now? [y/N] ",
        )
    {
        return Err(CliError::Usage(
            "no second place chosen: run again with --yes to choose it".into(),
        ));
    }
    // Asked again: the answer may have taken a while.
    let kept = second_place::kept_projects(&projects);
    second_place::choose(protection, &shell.data, &chosen, kept).map_err(|why| match why {
        NotChosen::Refused(refusal) => not_a_place(&refusal),
        NotChosen::KeptHere(kept) => CliError::KeptHere(kept_refusal(&kept)),
        NotChosen::Failed(reason) => CliError::Other(reason),
    })?;
    // Read again just before sending, as the app does.
    let kept = second_place::kept_projects(&projects);
    let sent = second_place::send(protection, kept);
    // The open app's Settings shows what became of the copy, whatever it is.
    if let Some(host) = &shell.host {
        host.second_place_changed(sent.clone());
    }
    match sent {
        Some(Second::Sending(Sending::Sent(sent))) => out.say(
            format!("Second place chosen; {} sent there ({})", sent.name, size(sent.bytes)),
            json!({ "event": "second_place_set", "sent": sent.name, "bytes": sent.bytes }),
        ),
        Some(Second::Sending(Sending::NoCopy)) => out.say(
            "Second place chosen; no daily copy is made yet: the app sends the first after it makes it",
            json!({ "event": "second_place_set", "sent": null }),
        ),
        Some(Second::Sending(Sending::AlreadyThere | Sending::EarlierLeft(_))) | None => out.say(
            "Second place chosen; the newest copy is already there",
            json!({ "event": "second_place_set", "sent": null }),
        ),
        Some(Second::KeptHere(_)) => {
            return Err(CliError::KeptHere(
                "a project is now kept on this computer: no copy was sent".into(),
            ));
        }
        Some(Second::Sending(
            Sending::Skipped { .. } | Sending::Unreachable(_) | Sending::Failed(_),
        )) => {
            return Err(CliError::Other(
                "the second place is chosen, but no copy could be sent there now: see the log"
                    .into(),
            ));
        }
    }
    Ok(Code::Done)
}

fn not_a_place(refusal: &SecondRefusal) -> CliError {
    CliError::Usage(format!(
        "not a second place: {}",
        second_place::refusal_words(refusal)
    ))
}

fn kept_refusal(kept: &[String]) -> String {
    format!(
        "{} is kept on this computer: no copy of the job database leaves it while a project is",
        kept.join(", ")
    )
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
