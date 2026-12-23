//! Who uses the data folder now: the system's file lock on [`LOCK`], held by the Kalamu that uses
//! the folder for as long as it runs, and on [`COMMAND_LINE_LOCK`], held besides by `kalamu-cli`
//! ([decision](../../../docs/decisions/2026-12-12-a-command-line-beside-the-app.md)).
//!
//! The app holds [`LOCK`] from its launch, and a second launch of the app is ended by the app's
//! single-instance plugin, so the app never asked whether the lock was free except before a
//! switch. The command line is not ended by that plugin: it takes its own lock first and the
//! folder's lock second, and refuses to start when either is held; the app, at its launch, asks
//! whether the command line's lock is held, and refuses to start when it is. Whichever comes
//! second therefore stops before it opens the job database, and when both start at the same
//! instant both may stop, never both go on.
//!
//! Locks the system holds end with the process that took them, a crash included, so a lock is
//! never left behind.

use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};

use crate::LOCK;

/// Locked by `kalamu-cli` in the folder it uses, for as long as it runs, beside [`LOCK`]: the app
/// asks it at launch and refuses to open a folder the command line is using.
pub const COMMAND_LINE_LOCK: &str = "kalamu-cli.lock";

/// The folder's [`LOCK`], taken and held while the file returned is open; `None` when another
/// process holds it, or the file cannot be made. The folder is made first if needed.
pub fn hold(folder: &Path) -> Option<File> {
    // At a first launch the folder is not made yet; the launch would make it a moment later.
    let _ = std::fs::create_dir_all(folder);
    take(&folder.join(LOCK), true)
}

/// Whether a `kalamu-cli` uses `folder` now. Never makes the lock's file: a folder the command
/// line never used has none.
pub fn held_by_command_line(folder: &Path) -> bool {
    let path = folder.join(COMMAND_LINE_LOCK);
    if !path.is_file() {
        return false;
    }
    // Taken and let go at once: held, it is the command line's.
    match take(&path, false) {
        Some(file) => {
            let_go(&file);
            false
        }
        None => true,
    }
}

/// What `kalamu-cli` holds while it runs: both locks.
#[derive(Debug)]
pub struct Held {
    command_line: File,
    folder: File,
}

impl Drop for Held {
    fn drop(&mut self) {
        let_go(&self.folder);
        let_go(&self.command_line);
    }
}

/// Lets a lock go now, rather than when its file closes: a program started at the same instant
/// (FFmpeg, an offline engine) holds a copy of the open file until it runs, and with it the lock.
fn let_go(file: &File) {
    // Not let go here, it is when the file closes a moment later.
    let _ = file.unlock();
}

/// Why `kalamu-cli` cannot use the folder now.
#[derive(Debug, thiserror::Error)]
pub enum InUse {
    /// Another `kalamu-cli` uses it.
    #[error("another kalamu-cli is using the data folder {0}")]
    CommandLine(PathBuf),
    /// Kalamu (the app, or a command line taking its locks at this very moment) uses it.
    #[error("Kalamu is using the data folder {0}")]
    App(PathBuf),
    /// The lock's file cannot be made: a folder that does not allow writing.
    #[error("the data folder {0} cannot be locked: {1}")]
    Unlockable(PathBuf, std::io::Error),
}

/// Takes both locks for `kalamu-cli`: its own first, then the folder's, which is tried `tries`
/// times `wait` apart (an app quitting may take a moment to let go). Refused, nothing is held.
pub fn hold_for_command_line(
    folder: &Path,
    tries: u32,
    wait: std::time::Duration,
) -> Result<Held, InUse> {
    std::fs::create_dir_all(folder).map_err(|e| InUse::Unlockable(folder.to_path_buf(), e))?;
    let own = open(&folder.join(COMMAND_LINE_LOCK), true)
        .map_err(|e| InUse::Unlockable(folder.to_path_buf(), e))?;
    if own.try_lock().is_err() {
        return Err(InUse::CommandLine(folder.to_path_buf()));
    }
    let shared =
        open(&folder.join(LOCK), true).map_err(|e| InUse::Unlockable(folder.to_path_buf(), e))?;
    let taken = (0..tries.max(1)).any(|i| {
        if i > 0 {
            std::thread::sleep(wait);
        }
        shared.try_lock().is_ok()
    });
    if !taken {
        let_go(&own);
        return Err(InUse::App(folder.to_path_buf()));
    }
    Ok(Held {
        command_line: own,
        folder: shared,
    })
}

fn open(path: &Path, create: bool) -> std::io::Result<File> {
    OpenOptions::new()
        .create(create)
        .truncate(false)
        .write(true)
        .open(path)
}

/// The lock on `path`, taken; `None` when another process holds it or the file cannot be
/// opened.
fn take(path: &Path, create: bool) -> Option<File> {
    let file = open(path, create).ok()?;
    file.try_lock().ok()?;
    Some(file)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::time::Duration;

    use super::*;

    const NO_WAIT: Duration = Duration::from_millis(1);

    #[test]
    fn the_command_line_is_refused_while_the_app_holds_the_folder() {
        let dir = tempfile::tempdir().unwrap();
        let app = hold(dir.path()).unwrap();
        assert!(matches!(
            hold_for_command_line(dir.path(), 2, NO_WAIT),
            Err(InUse::App(_))
        ));
        // Refused, it holds nothing: the app is not told the command line uses the folder.
        assert!(!held_by_command_line(dir.path()));
        drop(app);
        assert!(hold_for_command_line(dir.path(), 1, NO_WAIT).is_ok());
    }

    #[test]
    fn the_app_and_a_second_command_line_see_one_running() {
        let dir = tempfile::tempdir().unwrap();
        assert!(!held_by_command_line(dir.path()));
        let held = hold_for_command_line(dir.path(), 1, NO_WAIT).unwrap();
        assert!(held_by_command_line(dir.path()));
        assert!(hold(dir.path()).is_none());
        assert!(matches!(
            hold_for_command_line(dir.path(), 1, NO_WAIT),
            Err(InUse::CommandLine(_))
        ));
        drop(held);
        assert!(!held_by_command_line(dir.path()));
        assert!(hold(dir.path()).is_some());
    }

    #[test]
    fn asking_never_makes_the_command_lines_file() {
        let dir = tempfile::tempdir().unwrap();
        assert!(!held_by_command_line(dir.path()));
        assert!(!dir.path().join(COMMAND_LINE_LOCK).exists());
    }
}
