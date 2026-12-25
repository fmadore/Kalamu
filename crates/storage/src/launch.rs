//! At each launch, before anything opens a file in the data folder: which folder is in use,
//! and the switch of a move whose copy is waiting. Every step before the pointer is written can
//! fail or be cut short and leave the old folder in use.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use serde::Serialize;

use crate::copy::{
    Request, by_path, copy_checked, database, left_behind, modified, ours, read_request, to_copy,
};
use crate::plan::real;
use crate::pointer::{self, Pointer};
use crate::walk::walk;
use crate::{DATABASES, Databases, FAILED, MARKER, MOVED_NOTE, MoveError, REQUEST, write_atomic};

/// The data folder this launch uses, and what became of a move.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settled {
    pub folder: PathBuf,
    /// The folder the data was moved from, while the pointer names it.
    pub previous: Option<PathBuf>,
    pub switch: Switch,
}

/// What this launch did about a move.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Switch {
    /// Nothing waited.
    None,
    /// The data folder was moved: `to` is in use, `from` left as it was.
    Moved { from: PathBuf, to: PathBuf },
    /// The switch failed, and why: the old folder stays in use, and says so in `move-failed.json`.
    Failed { to: PathBuf, reason: String },
    /// The pointer names a folder that is not there (a disk not connected): the usual folder is
    /// offered in its place, and the shell asks first.
    Missing { folder: PathBuf },
}

/// What `move-failed.json` holds.
#[derive(Debug, Serialize, serde::Deserialize)]
pub(crate) struct Failure {
    pub(crate) to: PathBuf,
    pub(crate) reason: String,
}

/// Settles the data folder for this launch: the usual folder `default`, or the one the pointer
/// at `pointer_file` names; and, when a copy waits in that folder, the switch: files changed
/// since brought in line, the databases copied whole by `databases` and checked, then the
/// pointer written. The request is forgotten first, so a switch is tried once.
///
/// `alone` is asked, with the folder in use, only when a copy waits: whether no other Kalamu
/// uses that folder now (a second launch while one runs, or the one that asked for the restart
/// not yet gone). When it says no, nothing is switched and the request waits for a later launch:
/// the running app would go on writing to the old folder after the switch.
pub fn at_launch(
    default: &Path,
    pointer_file: &Path,
    databases: &dyn Databases,
    alone: &mut dyn FnMut(&Path) -> bool,
) -> Settled {
    let (current, previous) = match in_use(default, pointer_file) {
        Ok(found) => found,
        Err(missing) => {
            return Settled {
                folder: default.to_path_buf(),
                previous: None,
                switch: Switch::Missing { folder: missing },
            };
        }
    };
    let unchanged = |switch| Settled {
        folder: current.clone(),
        previous: previous.clone(),
        switch,
    };
    let request = match read_request(&current) {
        Ok(None) => return unchanged(Switch::None),
        Ok(Some(_)) | Err(_) if !alone(&current) => return unchanged(Switch::None),
        Ok(Some(request)) => Ok(request),
        Err(e) => Err(e),
    };
    let asked_to = request.as_ref().ok().map(|r| r.to.clone());
    // Forgotten first: a launch cut short in the switch is not tried again at every launch.
    let _ = std::fs::remove_file(current.join(REQUEST));
    let switched = request.and_then(|request| {
        switch(&current, &request, databases)?;
        let back_home = real(&request.to) == real(default);
        if back_home {
            pointer::remove(pointer_file)?;
        } else {
            pointer::write(
                pointer_file,
                &Pointer {
                    folder: request.to.clone(),
                    previous: Some(current.clone()),
                },
            )?;
        }
        Ok((request.to, back_home))
    });
    match switched {
        Ok((to, back_home)) => {
            let _ = write_atomic(&current.join(MOVED_NOTE), moved_note(&to).as_bytes());
            Settled {
                folder: to.clone(),
                previous: (!back_home).then(|| current.clone()),
                switch: Switch::Moved { from: current, to },
            }
        }
        Err(e) => {
            let to = asked_to.unwrap_or_default();
            // Not in use, and this move's own: its gigabytes are not left behind.
            if !to.as_os_str().is_empty() && ours(&to, &current) {
                let _ = std::fs::remove_dir_all(&to);
            }
            let reason = e.to_string();
            let failure = Failure {
                to: to.clone(),
                reason: reason.clone(),
            };
            if let Ok(bytes) = serde_json::to_vec_pretty(&failure) {
                let _ = write_atomic(&current.join(FAILED), &bytes);
            }
            unchanged(Switch::Failed { to, reason })
        }
    }
}

/// The data folder in use, read only: the usual folder `default`, or the one the pointer at
/// `pointer_file` names, with the folder it was moved from; or, as the error, the folder the
/// pointer names when it is not there (a disk not connected). Nothing is switched: a copy
/// waiting stays for the app's next launch.
pub fn in_use(default: &Path, pointer_file: &Path) -> Result<(PathBuf, Option<PathBuf>), PathBuf> {
    match pointer::read(pointer_file) {
        None => Ok((default.to_path_buf(), None)),
        Some(p) if p.folder.join(MARKER).is_file() => Ok((p.folder, p.previous)),
        Some(p) => Err(p.folder),
    }
}

/// The switch: the new folder brought in line with the folder in use, then the databases
/// copied whole and checked.
fn switch(from: &Path, request: &Request, databases: &dyn Databases) -> Result<(), MoveError> {
    let to = &request.to;
    if !ours(to, from) {
        return Err(MoveError::NotOurs(to.display().to_string()));
    }
    let copied = by_path(request);
    let never = AtomicBool::new(false);
    let mut seen: HashSet<PathBuf> = HashSet::new();
    for (rel, meta) in to_copy(from, &request.left_behind)? {
        let target = to.join(&rel);
        let same = copied.get(&rel).is_some_and(|c| {
            c.len == meta.len() && c.modified.is_some() && c.modified == modified(&meta)
        }) && target.metadata().is_ok_and(|m| m.len() == meta.len());
        if !same {
            copy_checked(&from.join(&rel), &target, &never, &mut |_| {})?;
        }
        seen.insert(rel);
    }
    // Removed from the folder in use since the copy (an original deleted with its project):
    // removed from the copy too.
    let mut gone = Vec::new();
    walk(
        to,
        &|rel| left_behind(rel, &request.left_behind) || database(rel),
        &mut |rel, _| {
            if !seen.contains(rel) {
                gone.push(rel.to_path_buf());
            }
        },
    );
    for rel in gone {
        let path = to.join(rel);
        std::fs::remove_file(&path).map_err(|e| MoveError::io(&path, e))?;
    }
    for name in DATABASES {
        let source = from.join(name);
        if !source.is_file() {
            continue;
        }
        let partial = to.join(format!("{name}.partial"));
        let target = to.join(name);
        for stale in [
            partial.clone(),
            target.clone(),
            to.join(format!("{name}-wal")),
            to.join(format!("{name}-shm")),
        ] {
            let _ = std::fs::remove_file(stale);
        }
        let failed = |reason: String| MoveError::Database {
            name: name.to_string(),
            reason,
        };
        databases.copy(&source, &partial).map_err(failed)?;
        // What the database keeps of files in the folder in use names them in the new one,
        // before it is checked and named.
        databases
            .relocate(name, &partial, from, &request.to)
            .map_err(failed)?;
        databases.check(&partial).map_err(failed)?;
        std::fs::rename(&partial, &target).map_err(|e| MoveError::io(&target, e))?;
    }
    Ok(())
}

/// The few lines left in the old folder, in English and French, for a researcher who opens it.
fn moved_note(to: &Path) -> String {
    format!(
        "Kalamu's data was moved to {0}.\nThis folder is no longer used: you may remove it once \
         you are sure everything is in the new folder.\n\nLes données de Kalamu ont été \
         déplacées dans {0}.\nCe dossier n'est plus utilisé : vous pouvez le supprimer une fois \
         sûr que tout est dans le nouveau dossier.\n",
        to.display()
    )
}

/// Why the last switch failed, when it did, from the folder in use.
pub fn failed(current: &Path) -> Option<(PathBuf, String)> {
    let bytes = std::fs::read(current.join(FAILED)).ok()?;
    let failure: Failure = serde_json::from_slice(&bytes).ok()?;
    Some((failure.to, failure.reason))
}
