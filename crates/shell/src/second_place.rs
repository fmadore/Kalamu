//! The second place of the job database's safety copies, as both shells decide it: a folder
//! checked against the places this system knows (`folders::synced_folders`, `maybe_synced`,
//! `redirected`), the projects kept on this computer read, and the newest copy sent there only
//! while none is (#304, #282). The store does the copying; the app's Settings and
//! `kalamu-cli copies second-place` ask here.

use std::path::Path;

use kalamu_core::SourceDocuments;
use kalamu_storage::second_place::{SecondPlaces, SecondRefusal, SyncedBy};
use kalamu_store::protect::{Protection, Sending};

use super::folders;

/// What became of the newest copy, sent to the second place: what the store did, or the
/// projects kept on this computer that held it back.
#[derive(Debug, Clone, PartialEq)]
pub enum Second {
    Sending(Sending),
    KeptHere(Vec<String>),
}

/// `folder` checked as a second place against the places this system knows: who syncs it, or
/// why it is refused.
pub fn checked(data: &Path, folder: &Path) -> Result<SyncedBy, SecondRefusal> {
    let synced = folders::synced_folders();
    let maybe = folders::maybe_synced();
    let refused = folders::redirected();
    kalamu_storage::second_place::check(
        &SecondPlaces {
            data,
            synced: &synced,
            maybe_synced: &maybe,
            refused: &refused,
        },
        folder,
    )
}

/// Why a folder is refused, in a researcher's words.
pub fn refusal_words(refusal: &SecondRefusal) -> &'static str {
    match refusal {
        SecondRefusal::NotAbsolute => "give the folder's full path",
        SecondRefusal::Missing => "the folder is not there",
        SecondRefusal::InsideData => {
            "the folder is inside Kalamu's data folder, and would be lost with it"
        }
        SecondRefusal::Redirected => {
            "the system keeps this folder for the app, and removes it with the app"
        }
    }
}

/// The names of the projects kept on this computer (#282), which hold back a copy from the
/// second place: a copy holds every project. An error when they cannot be read, so that
/// nothing is sent.
pub fn kept_projects(projects: &impl SourceDocuments) -> Result<Vec<String>, String> {
    projects
        .kept_here()
        .map(|kept| kept.projects().iter().map(|p| p.name.clone()).collect())
        .map_err(|e| e.to_string())
}

/// Why no second place was chosen.
#[derive(Debug, Clone, PartialEq)]
pub enum NotChosen {
    /// The folder cannot be one.
    Refused(SecondRefusal),
    /// The projects kept on this computer, by name: a copy holds every project.
    KeptHere(Vec<String>),
    /// The projects could not be read, or the choice not written.
    Failed(String),
}

/// Keeps a copy in `folder` from now, unless the folder cannot be one or a project is kept on
/// this computer (`kept`, as [`kept_projects`] read them). The newest copy is still to send
/// ([`send`]).
pub fn choose(
    protection: &Protection,
    data: &Path,
    folder: &Path,
    kept: Result<Vec<String>, String>,
) -> Result<(), NotChosen> {
    checked(data, folder).map_err(NotChosen::Refused)?;
    let kept = kept.map_err(NotChosen::Failed)?;
    if !kept.is_empty() {
        return Err(NotChosen::KeptHere(kept));
    }
    protection
        .set_second_place(folder)
        .map_err(|e| NotChosen::Failed(e.to_string()))?;
    tracing::info!("a second place chosen for the copies");
    Ok(())
}

/// No second place any more; the copy there stays.
pub fn give_up(protection: &Protection) -> Result<(), String> {
    protection
        .forget_second_place()
        .map_err(|e| e.to_string())?;
    tracing::info!("no second place for the copies any more");
    Ok(())
}

/// Sends the newest daily copy to the second place, unless a project is kept on this
/// computer (`kept`, as [`kept_projects`] read them); what became of it is logged. Nothing when
/// no second place is chosen. Takes as long as the copy.
pub fn send(protection: &Protection, kept: Result<Vec<String>, String>) -> Option<Second> {
    protection.second_place()?;
    let second = match kept {
        Ok(kept) if kept.is_empty() => Second::Sending(protection.send_to_second_place()?),
        Ok(kept) => Second::KeptHere(kept),
        // Unread, a project may be kept: nothing is sent.
        Err(reason) => Second::Sending(Sending::Failed(reason)),
    };
    match &second {
        Second::Sending(Sending::Sent(sent)) => {
            tracing::info!(copy = %sent.name, bytes = sent.bytes, "job database copied to the second place");
        }
        Second::Sending(Sending::AlreadyThere | Sending::NoCopy) => {}
        Second::Sending(Sending::Skipped { needed, free }) => tracing::warn!(
            needed,
            free,
            "no copy sent to the second place: its disk would be too full"
        ),
        Second::Sending(Sending::Unreachable(reason)) => {
            tracing::warn!(%reason, "the second place for copies cannot be reached");
        }
        Second::Sending(Sending::Failed(reason)) => {
            tracing::warn!(%reason, "no copy sent to the second place");
        }
        Second::Sending(Sending::EarlierLeft(reason)) => {
            tracing::warn!(%reason, "an earlier copy is left in the second place");
        }
        Second::KeptHere(projects) => tracing::info!(
            projects = projects.len(),
            "no copy sent to the second place: a project is kept on this computer"
        ),
    }
    Some(second)
}
