//! A second place for the job database's safety copies (#304): the folder the researcher chose,
//! checked before anything is written there, and the cloud service that syncs it, as its path
//! says, named for the question the interface asks
//! ([decision](../../../docs/decisions/2026-12-02-safety-copies-second-place.md)).
//!
//! Unlike the data folder (see [`crate::plan`]), a folder a service syncs is what a second place
//! is for: only finished copies go there, never a database being written.

use std::path::{Path, PathBuf};

use serde::Serialize;
use ts_rs::TS;

use crate::plan::{real, synced_by};

/// What the shell knows of the places around the data folder.
pub struct SecondPlaces<'a> {
    /// The data folder in use: a second place inside it is lost with it.
    pub data: &'a Path,
    /// Folders a cloud service is known to sync on this computer (OneDrive's, from the system),
    /// besides those told by their names.
    pub synced: &'a [PathBuf],
    /// Folders that may be synced without their path saying so (the Desktop and Documents,
    /// which iCloud may sync on a Mac), with the service's name.
    pub maybe_synced: &'a [(PathBuf, String)],
    /// Folders the system keeps for the app (the Microsoft Store's package redirects what is
    /// written there into its own folder).
    pub refused: &'a [PathBuf],
}

/// Who syncs a folder, as far as its path tells.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum SyncedBy {
    /// The service its path names.
    Service { name: String },
    /// A service's folder whose name does not say which (`CloudStorage` on a Mac).
    Unnamed,
    /// A service that syncs it when the researcher turned that on (iCloud's Desktop and
    /// Documents on a Mac).
    Maybe { name: String },
    /// Nothing in its path says: a USB disk, a network folder, or a folder on this computer.
    Unknown,
}

/// Why a folder is refused as a second place.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum SecondRefusal {
    /// A folder named by a relative path, which the shell never gives.
    NotAbsolute,
    /// It is not there.
    Missing,
    /// It is inside the data folder, lost with it.
    InsideData,
    /// A place the system keeps for the app.
    Redirected,
}

/// Checks `chosen` as a second place for the copies: who syncs it, or why it is refused.
pub fn check(places: &SecondPlaces<'_>, chosen: &Path) -> Result<SyncedBy, SecondRefusal> {
    if !chosen.is_absolute() {
        return Err(SecondRefusal::NotAbsolute);
    }
    if !chosen.is_dir() {
        return Err(SecondRefusal::Missing);
    }
    let target = real(chosen);
    if target.starts_with(real(places.data)) {
        return Err(SecondRefusal::InsideData);
    }
    if places.refused.iter().any(|r| target.starts_with(real(r))) {
        return Err(SecondRefusal::Redirected);
    }
    if let Some(service) = synced_by(&target, places.synced) {
        return Ok(service.map_or(SyncedBy::Unnamed, |name| SyncedBy::Service { name }));
    }
    Ok(places
        .maybe_synced
        .iter()
        .find(|(folder, _)| target.starts_with(real(folder)))
        .map_or(SyncedBy::Unknown, |(_, name)| SyncedBy::Maybe {
            name: name.clone(),
        }))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn places<'a>(
        data: &'a Path,
        synced: &'a [PathBuf],
        maybe: &'a [(PathBuf, String)],
        refused: &'a [PathBuf],
    ) -> SecondPlaces<'a> {
        SecondPlaces {
            data,
            synced,
            maybe_synced: maybe,
            refused,
        }
    }

    #[test]
    fn a_synced_folder_is_welcome_and_named() {
        let root = tempfile::tempdir().unwrap();
        let data = root.path().join("Kalamu Data");
        let business = root.path().join("Work");
        let mut folders = vec![
            (root.path().join("OneDrive - University"), "OneDrive"),
            (root.path().join("Dropbox").join("Research"), "Dropbox"),
            (root.path().join("Proton Drive").join("me"), "Proton Drive"),
            (
                root.path().join("Google Drive").join("My Drive"),
                "Google Drive",
            ),
        ];
        folders.push((business.join("Thesis"), "OneDrive"));
        for (folder, _) in &folders {
            std::fs::create_dir_all(folder).unwrap();
        }
        std::fs::create_dir_all(&data).unwrap();
        let synced = [business];
        let p = places(&data, &synced, &[], &[]);
        for (folder, service) in &folders {
            assert_eq!(
                check(&p, folder),
                Ok(SyncedBy::Service {
                    name: (*service).into()
                }),
                "{}",
                folder.display()
            );
        }
        let unnamed = root.path().join("CloudStorage").join("Box-Box");
        std::fs::create_dir_all(&unnamed).unwrap();
        assert_eq!(check(&p, &unnamed), Ok(SyncedBy::Unnamed));
    }

    #[test]
    fn a_folder_nothing_names_is_said_so_and_one_that_may_be_synced_too() {
        let root = tempfile::tempdir().unwrap();
        let data = root.path().join("Kalamu Data");
        let usb = root.path().join("USB").join("Copies");
        let documents = root.path().join("Documents").join("Kalamu");
        std::fs::create_dir_all(&usb).unwrap();
        std::fs::create_dir_all(&documents).unwrap();
        let maybe = [(root.path().join("Documents"), "iCloud Drive".to_string())];
        let p = places(&data, &[], &maybe, &[]);
        assert_eq!(check(&p, &usb), Ok(SyncedBy::Unknown));
        assert_eq!(
            check(&p, &documents),
            Ok(SyncedBy::Maybe {
                name: "iCloud Drive".into()
            })
        );
    }

    #[test]
    fn folders_that_would_not_survive_the_computer_or_are_not_there_are_refused() {
        let root = tempfile::tempdir().unwrap();
        let data = root.path().join("Kalamu Data");
        let backups = data.join("backups");
        let local = root.path().join("AppData").join("Local").join("Copies");
        std::fs::create_dir_all(&backups).unwrap();
        std::fs::create_dir_all(&local).unwrap();
        let refused = [root.path().join("AppData").join("Local")];
        let p = places(&data, &[], &[], &refused);
        assert_eq!(check(&p, &backups), Err(SecondRefusal::InsideData));
        assert_eq!(check(&p, &data), Err(SecondRefusal::InsideData));
        assert_eq!(check(&p, &local), Err(SecondRefusal::Redirected));
        assert_eq!(
            check(&p, &root.path().join("Unplugged")),
            Err(SecondRefusal::Missing)
        );
        assert_eq!(
            check(&p, Path::new("relative")),
            Err(SecondRefusal::NotAbsolute)
        );
    }
}
