//! Where the data folder may be moved: the folder the researcher chose, checked before anything
//! is copied. A destination is refused when moving there would lose or damage something:
//! inside the folder in use, or holding it; in a folder a cloud service syncs, whose client
//! copying the job database mid-write gives a damaged file (#304's reason); in a place the
//! system keeps for the app itself (the Microsoft Store's package redirects those writes into
//! its own folder); a folder not empty, the folder the data was moved from said apart; or a
//! disk without room for the copy and a gigabyte more.

use std::path::{Component, Path, PathBuf};

use serde::Serialize;
use ts_rs::TS;

use crate::FreeSpace;
use crate::walk::walk;

/// What the shell knows of the places around the data folder.
pub struct Places<'a> {
    /// The data folder in use.
    pub current: &'a Path,
    /// The name a data folder made inside the chosen folder takes (`Kalamu Data`, `Kalamu`).
    pub folder_name: &'a str,
    /// Folders a cloud service is known to sync on this computer (OneDrive's, from the
    /// system), besides those told by their names.
    pub synced: &'a [PathBuf],
    /// Folders that may be synced without their path saying so (the Desktop and Documents,
    /// which iCloud may sync on a Mac), with the service's name: a warning, not a refusal.
    pub maybe_synced: &'a [(PathBuf, String)],
    /// Folders the data folder may not go into (the app data folders a store's package
    /// redirects).
    pub refused: &'a [PathBuf],
    /// Names at the top of the data folder that are not copied: the logs, working files, the
    /// window's own data.
    pub left_behind: &'a [String],
    pub free_space: FreeSpace,
}

/// A move checked and ready to copy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, rename = "MovePlan")]
pub struct Plan {
    /// The data folder in use.
    #[ts(type = "string")]
    pub from: PathBuf,
    /// The new data folder, made by the copy.
    #[ts(type = "string")]
    pub to: PathBuf,
    /// What will be copied, the databases included.
    #[ts(type = "number")]
    pub bytes: u64,
    #[ts(type = "number")]
    pub files: u64,
    /// What the new folder's disk has free now.
    #[ts(type = "number")]
    pub free: u64,
    /// A cloud service that may sync the new folder though its path does not say so.
    pub warning: Option<String>,
    /// Names at the top of the data folder that are not copied.
    #[ts(skip)]
    #[serde(skip)]
    pub left_behind: Vec<String>,
}

/// Why a destination is refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export, rename = "MoveRefusal")]
pub enum Refusal {
    /// A folder named by a relative path, which the shell never gives.
    NotAbsolute,
    /// It is the folder in use.
    Same,
    /// It is inside the folder in use, which would copy the copy into itself.
    InsideCurrent,
    /// It holds the folder in use.
    HoldsCurrent,
    /// A cloud service syncs it: the service's name, when its folder says which.
    Synced { service: Option<String> },
    /// A place the system keeps for the app.
    Redirected,
    /// The new data folder would be the folder Kalamu's data was moved from, left whole with
    /// its `MOVED.txt` (#382): copying over it would mix the two, and lose what was done there
    /// while the moved folder could not be found. Once the researcher renames it or moves it
    /// aside, the same place is accepted, and moving back is a move like any other.
    MovedFrom {
        #[ts(type = "string")]
        folder: PathBuf,
    },
    /// The new data folder would be a folder that already holds files.
    NotEmpty {
        #[ts(type = "string")]
        folder: PathBuf,
    },
    /// The disk lacks room for the copy and a gigabyte more.
    TooLittleRoom {
        #[ts(type = "number")]
        needed: u64,
        #[ts(type = "number")]
        free: u64,
    },
    /// Its disk could not be asked or reached.
    Unreachable { detail: String },
    /// Something in the folder in use cannot be read, and a move would leave it behind.
    Unreadable {
        #[ts(type = "string")]
        path: PathBuf,
        detail: String,
    },
}

/// Checks a move of the data folder into `chosen`: the new data folder is `chosen` itself when
/// it is an empty folder of the data folder's name, otherwise a folder of that name inside it.
pub fn plan(places: &Places<'_>, chosen: &Path) -> Result<Plan, Refusal> {
    if !chosen.is_absolute() {
        return Err(Refusal::NotAbsolute);
    }
    let to = if chosen.file_name().is_some_and(|n| n == places.folder_name) && empty(chosen) {
        chosen.to_path_buf()
    } else {
        chosen.join(places.folder_name)
    };
    let current = real(places.current);
    let target = real(&to);
    if target == current {
        return Err(Refusal::Same);
    }
    if target.starts_with(&current) {
        return Err(Refusal::InsideCurrent);
    }
    if current.starts_with(&target) {
        return Err(Refusal::HoldsCurrent);
    }
    if let Some(service) = synced_by(&target, places.synced) {
        return Err(Refusal::Synced { service });
    }
    if places.refused.iter().any(|r| target.starts_with(real(r))) {
        return Err(Refusal::Redirected);
    }
    // The old folder chosen as the place to go (its new folder would be inside it), or as the
    // folder itself.
    if let Some(old) = [chosen, to.as_path()]
        .into_iter()
        .find(|f| f.join(crate::MOVED_NOTE).is_file())
    {
        return Err(Refusal::MovedFrom {
            folder: old.to_path_buf(),
        });
    }
    if to.exists() && !empty(&to) {
        return Err(Refusal::NotEmpty { folder: to });
    }
    let (bytes, files) = copied(places.current, places.left_behind)?;
    let there = to
        .ancestors()
        .find(|p| p.exists())
        .ok_or_else(|| Refusal::Unreachable {
            detail: format!("{} is on no disk that is there", to.display()),
        })?;
    let free = (places.free_space)(there).map_err(|e| Refusal::Unreachable {
        detail: e.to_string(),
    })?;
    let needed = bytes.saturating_add(kalamu_core::disk::ROOM_TO_WORK);
    if free < needed {
        return Err(Refusal::TooLittleRoom { needed, free });
    }
    let warning = places
        .maybe_synced
        .iter()
        .find(|(folder, _)| target.starts_with(real(folder)))
        .map(|(_, service)| service.clone());
    Ok(Plan {
        from: places.current.to_path_buf(),
        to,
        bytes,
        files,
        free,
        warning,
        left_behind: places.left_behind.to_vec(),
    })
}

/// What a move copies of `data`: every file but those under the names left behind. Refused when
/// any of it cannot be read.
fn copied(data: &Path, left_behind: &[String]) -> Result<(u64, u64), Refusal> {
    let (mut bytes, mut files) = (0, 0);
    let unread = walk(
        data,
        &|rel| crate::copy::left_behind(rel, left_behind),
        &mut |_, meta| {
            bytes += meta.len();
            files += 1;
        },
    );
    match unread.into_iter().next() {
        Some(first) => Err(Refusal::Unreadable {
            path: first.path,
            detail: first.error.to_string(),
        }),
        None => Ok((bytes, files)),
    }
}

/// Whether `folder` is missing or holds nothing.
fn empty(folder: &Path) -> bool {
    std::fs::read_dir(folder).map_or(true, |mut l| l.next().is_none())
}

/// `path` as the system resolves it, as far as it exists (letter case, links), the rest added
/// as written: two names for one folder compare equal.
pub(crate) fn real(path: &Path) -> PathBuf {
    let mut rest: Vec<&std::ffi::OsStr> = Vec::new();
    for above in path.ancestors() {
        if let Ok(found) = std::fs::canonicalize(above) {
            let mut out = found;
            for part in rest.iter().rev() {
                out.push(part);
            }
            return out;
        }
        match above.file_name() {
            Some(name) => rest.push(name),
            None => break,
        }
    }
    path.to_path_buf()
}

/// The cloud service that syncs `path`: one of the folders the system names, or a folder
/// whose name is a service's own.
pub(crate) fn synced_by(path: &Path, known: &[PathBuf]) -> Option<Option<String>> {
    if known.iter().any(|k| path.starts_with(real(k))) {
        return Some(Some("OneDrive".into()));
    }
    path.components().find_map(|c| match c {
        Component::Normal(name) => service(&name.to_string_lossy()),
        _ => None,
    })
}

/// The service whose folder is named `name`, as each names the folder it syncs on Windows and
/// macOS: `OneDrive`, `OneDrive - University`, `Dropbox`, `Google Drive`, `My Drive`,
/// `iCloud Drive`, `Mobile Documents` and `CloudStorage` (where macOS keeps iCloud's and every
/// other service's), `Proton Drive`, `Box`, `pCloud Drive`, `Nextcloud`, `ownCloud`, `MEGA`,
/// `Tresorit`, `SynologyDrive`.
fn service(name: &str) -> Option<Option<String>> {
    let lower = name.to_lowercase();
    let named = |s: &str| Some(Some(s.to_string()));
    if lower == "onedrive" || lower.starts_with("onedrive -") || lower.starts_with("onedrive-") {
        return named("OneDrive");
    }
    if lower == "dropbox" || lower.starts_with("dropbox (") {
        return named("Dropbox");
    }
    match lower.as_str() {
        "google drive" | "googledrive" | "my drive" => named("Google Drive"),
        "icloud drive" | "iclouddrive" | "mobile documents" | "com~apple~clouddocs" => {
            named("iCloud Drive")
        }
        // Every service's folder on a Mac but iCloud's, the service named by a folder below.
        "cloudstorage" => Some(None),
        "proton drive" => named("Proton Drive"),
        "box" | "box sync" => named("Box"),
        "pcloud drive" | "pclouddrive" => named("pCloud"),
        "nextcloud" => named("Nextcloud"),
        "owncloud" => named("ownCloud"),
        "mega" | "megasync" => named("MEGA"),
        "tresorit" | "tresorit drive" => named("Tresorit"),
        "synologydrive" | "synology drive" => named("Synology Drive"),
        _ => None,
    }
}
