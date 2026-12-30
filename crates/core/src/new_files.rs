//! What is new in a project's folders (#589): the files of a kind Kalamu reads that came, since
//! the last look, into the folders its documents came from, and that it does not hold.
//!
//! Two kinds of folders are looked in. One the researcher added to the project, or chose, is
//! looked through with its sub-folders. One known only from its documents is looked in for its
//! own files, not its sub-folders', when it gave the project [`GAVE`] files or more and the
//! project holds most of what it held ([`mostly_held`]): a folder such as *Downloads*, where
//! two files among sixty are the project's, is left alone unless asked.
//!
//! What was there at the first look and is not in the project was left out by whoever added the
//! rest, so it is not new; nor is a file left out since, wherever it is moved, nor one Kalamu
//! wrote. A file the project holds is known by its place, by its name, size and date, or by its
//! content.
//!
//! The folders are read by `media`, what the project holds comes from `projects`, and what was
//! left out is kept by the store. Nothing here reads a file, and nothing is ever sent.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::file_names::{folded, place_of};
use crate::{InputKind, JobId, Task, Timestamp};

/// How many of its files a folder gives a project before it is taken for one of the project's.
pub const GAVE: usize = 2;
/// How many of a project's files may be of one size for the size alone to be worth reading
/// another file of it. Scans saved without compression are all one size, and reading every new
/// one to its fingerprint would take as long as adding it.
const FEW: u32 = 3;

/// A folder the project looks in, or was asked not to look in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectFolder {
    pub folder: String,
    /// With its sub-folders: one the researcher added or chose. Of one known from the project's
    /// documents, only its own files are looked at.
    pub deep: bool,
    /// `false` once the researcher asked Kalamu not to look there.
    pub followed: bool,
    /// When it was first looked through: what it held then and the project did not take is not
    /// new. `None` until that look is whole.
    pub looked_at: Option<Timestamp>,
}

/// A file met in one of these folders and not in the project under that path: kept so that it
/// is not said new again, nor read to its fingerprint again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderFile {
    pub path: String,
    pub size_bytes: u64,
    pub modified_ms: Option<i64>,
    /// Its fingerprint, when it might have been a file of the project's, renamed.
    pub sha256: Option<String>,
    /// Not new: there at the first look, left out by the researcher, or written by Kalamu.
    pub left_out: bool,
}

/// A file of the project's documents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldFile {
    pub path: String,
    pub file_name: String,
    pub sha256: String,
    pub size_bytes: u64,
    pub modified_ms: Option<i64>,
    /// When its document was added.
    pub added_at: Timestamp,
}

/// Whether a folder is looked in for the first time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    /// The first, of a folder known only from the project's documents: whether it is the
    /// project's at all is found by looking ([`mostly_held`]).
    Guessed,
    /// The first, of a folder the researcher added.
    First,
    Again,
}

/// A folder to look in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LookIn {
    pub folder: String,
    pub deep: bool,
    pub look: Look,
    /// When a file of it was last added to the project.
    pub added_at: Option<Timestamp>,
}

impl LookIn {
    /// Whether a file made or last changed then was there when the project last took one from
    /// this folder, at a first look.
    pub fn was_there(&self, came_ms: Option<i64>) -> bool {
        self.look != Look::Again
            && match (came_ms, self.added_at) {
                (Some(came), Some(added)) => came <= added.0,
                _ => true,
            }
    }
}

/// The folders a project looks in, and those it was asked not to.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProjectFolders {
    /// By path, none inside another but for the reason it is looked in.
    pub looks: Vec<LookIn>,
    /// Those the researcher asked Kalamu not to look in, by path.
    pub stopped: Vec<ProjectFolder>,
}

/// A path as it is set against another ([`place_of`]): without case and its accents written one
/// way, as in [`folded`].
fn place(path: &str) -> PathBuf {
    place_of(&folded(path))
}

/// Whether two paths name the same place, however each is written.
pub fn same_place(a: &str, b: &str) -> bool {
    place(a) == place(b)
}

/// Whether `path` is `folder` or is inside it, however each is written.
pub fn is_inside(path: &str, folder: &str) -> bool {
    place(path).starts_with(place(folder))
}

/// What a folder gave the project itself, its sub-folders aside.
struct Gave {
    folder: String,
    files: HashSet<PathBuf>,
    last: Timestamp,
}

/// The folders to look in for a project that holds `held`, `known` being what was said of some.
/// A path written on another system names no folder here.
pub fn folders_of(held: &[HeldFile], known: &[ProjectFolder]) -> ProjectFolders {
    let known: BTreeMap<PathBuf, &ProjectFolder> =
        known.iter().map(|k| (place(&k.folder), k)).collect();
    let mut gave: BTreeMap<PathBuf, Gave> = BTreeMap::new();
    for file in held {
        let Some(folder) = Path::new(&file.path)
            .parent()
            .filter(|folder| folder.is_absolute())
        else {
            continue;
        };
        let folder = folder.display().to_string();
        let gave = gave.entry(place(&folder)).or_insert_with(|| Gave {
            folder,
            files: HashSet::new(),
            last: file.added_at,
        });
        gave.files.insert(place(&file.path));
        gave.last = gave.last.max(file.added_at);
    }
    // What was said of the nearest folder above that is looked through with its sub-folders,
    // or was until the researcher stopped it.
    let above = |at: &Path| {
        at.ancestors()
            .skip(1)
            .find_map(|a| known.get(a).filter(|k| k.deep))
            .map(|k| k.followed)
    };
    let mut looks: BTreeMap<&Path, LookIn> = BTreeMap::new();
    let mut stopped = Vec::new();
    for (at, folder) in &known {
        if !folder.followed {
            let gave = gave.get(at).is_some_and(|g| g.files.len() >= GAVE);
            // Or it would have been looked in with the folder it is in.
            if folder.deep || gave || above(at) == Some(true) {
                stopped.push((*folder).clone());
            }
        } else if folder.deep && above(at) != Some(true) {
            let within = gave.iter().filter(|(of, _)| of.starts_with(at));
            let look = LookIn {
                folder: folder.folder.clone(),
                deep: true,
                look: folder.looked_at.map_or(Look::First, |_| Look::Again),
                added_at: within.map(|(_, g)| g.last).max(),
            };
            looks.insert(at, look);
        }
    }
    for (at, g) in gave.iter().filter(|(_, g)| g.files.len() >= GAVE) {
        let said = known.get(at);
        if above(at).is_some() || said.is_some_and(|k| k.deep || !k.followed) {
            continue;
        }
        let look = LookIn {
            folder: g.folder.clone(),
            deep: false,
            look: match said {
                Some(k) if k.looked_at.is_some() => Look::Again,
                Some(_) => Look::First,
                None => Look::Guessed,
            },
            added_at: Some(g.last),
        };
        looks.insert(at, look);
    }
    ProjectFolders {
        looks: looks.into_values().collect(),
        stopped,
    }
}

impl ProjectFolders {
    /// Whether a look goes into the sub-folder at `path`: not one the researcher stopped.
    pub fn enters(&self, path: &str) -> bool {
        self.stopped.is_empty() || {
            let at = place(path);
            !self.stopped.iter().any(|s| place(&s.folder) == at)
        }
    }
}

/// Whether a folder that held `there` files the project does not hold, beside the `held` it
/// does, is one of the project's own: it holds half of them or more.
pub fn mostly_held(held: usize, there: usize) -> bool {
    held >= GAVE && held >= there
}

/// What tells a file of a folder from one the project holds or left out.
#[derive(Debug, Default)]
pub struct Known {
    places: HashSet<PathBuf>,
    /// Name, size and date: a file moved into another folder.
    same: HashSet<(String, u64, i64)>,
    /// How many files of each size the project holds.
    sizes: HashMap<u64, u32>,
    dated: HashSet<(u64, i64)>,
    contents: HashSet<String>,
    seen: HashMap<PathBuf, FolderFile>,
    /// Size and date of what was left out: renaming a file, or moving it, changes neither.
    left: HashSet<(u64, i64)>,
}

impl Known {
    pub fn of(held: &[HeldFile], seen: Vec<FolderFile>) -> Self {
        let mut known = Self::default();
        for file in held {
            known.places.insert(place(&file.path));
            if !file.sha256.is_empty() {
                known.contents.insert(file.sha256.to_lowercase());
                *known.sizes.entry(file.size_bytes).or_default() += 1;
            }
            if let Some(modified) = file.modified_ms {
                let same = (folded(&file.file_name), file.size_bytes, modified);
                known.same.insert(same);
                known.dated.insert((file.size_bytes, modified));
            }
        }
        for file in seen {
            if let (true, Some(modified)) = (file.left_out, file.modified_ms) {
                known.left.insert((file.size_bytes, modified));
            }
            known.seen.insert(place(&file.path), file);
        }
        known
    }

    /// Whether the project holds the file at `path` itself.
    pub fn holds_place(&self, path: &str) -> bool {
        self.places.contains(&place(path))
    }

    /// Whether the project holds this file, moved: the same name, size and date.
    pub fn holds_moved(&self, file_name: &str, size: u64, modified_ms: Option<i64>) -> bool {
        modified_ms.is_some_and(|m| self.same.contains(&(folded(file_name), size, m)))
    }

    /// Whether this file may be one the project holds, renamed, which only its content tells:
    /// it has the size and date of one, or the size of a few.
    pub fn may_hold(&self, size: u64, modified_ms: Option<i64>) -> bool {
        modified_ms.is_some_and(|m| self.dated.contains(&(size, m)))
            || self.sizes.get(&size).is_some_and(|held| *held <= FEW)
    }

    pub fn holds_content(&self, sha256: &str) -> bool {
        self.contents.contains(&sha256.to_lowercase())
    }

    /// The fingerprint read before of the file at `path`, unchanged since.
    pub fn read_before(&self, path: &str, size: u64, modified_ms: Option<i64>) -> Option<&str> {
        let seen = self.seen.get(&place(path))?;
        (seen.size_bytes == size && seen.modified_ms == modified_ms && modified_ms.is_some())
            .then_some(seen.sha256.as_deref())?
    }

    /// Whether the researcher left the file out: this one, whatever it holds now, or one that
    /// was renamed or moved here.
    pub fn left_out(&self, path: &str, size: u64, modified_ms: Option<i64>) -> bool {
        self.seen.get(&place(path)).is_some_and(|s| s.left_out)
            || modified_ms.is_some_and(|m| self.left.contains(&(size, m)))
    }
}

/// A file of a kind Kalamu reads that the project does not hold.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NewFile {
    pub path: String,
    pub file_name: String,
    /// The sub-folder it is in, from the folder looked in; empty for one of its own files.
    pub within: String,
    pub kind: InputKind,
    #[ts(type = "number")]
    pub size_bytes: u64,
    #[ts(type = "number | null")]
    pub modified_ms: Option<i64>,
}

impl NewFile {
    /// What is kept of it once the researcher leaves it out.
    pub fn left_out(&self) -> FolderFile {
        FolderFile {
            path: self.path.clone(),
            size_bytes: self.size_bytes,
            modified_ms: self.modified_ms,
            sha256: None,
            left_out: true,
        }
    }
}

/// What one of the project's folders holds that the project does not.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NewInFolder {
    pub folder: String,
    /// Its own name, as the notice gives it.
    pub name: String,
    /// Looked through with its sub-folders.
    pub deep: bool,
    /// Come since the last look, in the order they are met.
    pub new: Vec<NewFile>,
    /// There at the first look, or left out since.
    pub left_out: Vec<NewFile>,
    /// Not looked in: it is not there, or may not be read.
    pub away: bool,
    /// Looked through in part: more files or folders than a look goes through.
    pub cut_short: bool,
}

/// What a look in the project's folders found.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NewFiles {
    pub folders: Vec<NewInFolder>,
    /// Folders that gave the project files and are not looked in.
    pub not_looked_in: Vec<NotLookedIn>,
    /// The jobs that read files of the new ones' kinds as the project's were, one a kind.
    pub like: Vec<ReadLike>,
    /// Stopped by the researcher before every folder was looked through.
    pub stopped: bool,
}

/// A folder that gave the project files and is not looked in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NotLookedIn {
    pub folder: String,
    pub name: String,
    /// The researcher asked so; else most of what it holds is not the project's.
    pub stopped: bool,
}

/// The project's last job that read a file of a kind: its set-up reads the new ones as those
/// were.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReadLike {
    pub kind: InputKind,
    pub job_id: JobId,
    pub name: String,
    pub task: Task,
}

/// How many files came into one of the project's folders: what the project's page says as it
/// opens.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NewCount {
    pub folder: String,
    pub name: String,
    pub files: u32,
}

impl NewFiles {
    /// How many came into each folder, those with none left out.
    pub fn counts(&self) -> Vec<NewCount> {
        self.folders
            .iter()
            .filter(|f| !f.new.is_empty())
            .map(|f| NewCount {
                folder: f.folder.clone(),
                name: f.name.clone(),
                files: u32::try_from(f.new.len()).unwrap_or(u32::MAX),
            })
            .collect()
    }
}

/// A folder's own name, or its path when it has none (a drive).
pub fn name_of(folder: &str) -> String {
    Path::new(folder).file_name().map_or_else(
        || folder.to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

#[cfg(test)]
mod tests;
