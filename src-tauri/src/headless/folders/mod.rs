//! Where Kalamu keeps its data and its logs on each system, where its bundled programs are, and
//! the system's version for the diagnostics file: one file per system with the same items, as in
//! `platform/`, but without Tauri, so that `kalamu-cli` finds the very folders the app uses.

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::*;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::*;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::*;

#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
compile_error!(
    "Kalamu ships for Windows, macOS and Linux: add src-tauri/src/headless/folders/<os>.rs first."
);

use std::path::{Path, PathBuf};

/// The usual data folder, before any move the researcher made in Settings › Storage, and the
/// earlier folders an older version kept the data in.
pub struct Usual {
    pub data: PathBuf,
    /// Newest first; the first that exists is moved into `data` once, while `data` does not
    /// exist yet.
    pub earlier: Vec<PathBuf>,
}

/// The folders the bundled programs are looked for in, in order: each system's
/// `PROGRAM_FOLDERS`, relative to the folder of the running executable (each system's
/// `running_program`, through any link it was started by).
pub fn program_folders() -> Vec<PathBuf> {
    let Some(exe_dir) = running_program().and_then(|exe| exe.parent().map(Path::to_path_buf))
    else {
        return Vec::new();
    };
    PROGRAM_FOLDERS
        .iter()
        .map(|relative| match *relative {
            "." => exe_dir.clone(),
            relative => exe_dir.join(relative),
        })
        .collect()
}

/// What became of an earlier data folder at this start.
pub enum Moved {
    /// There was none, or the data folder already exists.
    Nothing,
    /// It was moved into the data folder.
    From(PathBuf),
    /// It could not be moved, so it stays where it is and is used there.
    Failed(PathBuf, std::io::Error),
}

/// The folder to keep data in: `folder`, into which the first of `earlier` that exists is
/// moved, once, while `folder` does not exist yet. Every stored path is relative to the data
/// folder, so it moves whole. If the move fails, the earlier folder is left as it was and used,
/// so nothing seems lost.
pub fn settle(folder: PathBuf, earlier: &[PathBuf]) -> (PathBuf, Moved) {
    if folder.exists() {
        return (folder, Moved::Nothing);
    }
    let Some(old) = earlier.iter().find(|p| p.is_dir()) else {
        return (folder, Moved::Nothing);
    };
    match std::fs::rename(old, &folder) {
        Ok(()) => (folder, Moved::From(old.clone())),
        Err(e) => (old.clone(), Moved::Failed(old.clone(), e)),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::{Moved, settle};

    #[test]
    fn the_newest_earlier_data_folder_moves_once() {
        let root = tempfile::tempdir().unwrap();
        let kalamu = root.path().join("io.github.fmadore.kalamu");
        let scriptorium = root.path().join("io.github.fmadore.scriptorium");
        let data = root.path().join("Kalamu Data");
        std::fs::create_dir_all(kalamu.join("presets")).unwrap();
        std::fs::write(kalamu.join("jobs.sqlite"), b"jobs").unwrap();
        std::fs::create_dir_all(&scriptorium).unwrap();
        let earlier = [kalamu.clone(), scriptorium.clone()];

        let (used, moved) = settle(data.clone(), &earlier);
        assert_eq!(used, data);
        assert!(matches!(moved, Moved::From(ref old) if *old == kalamu));
        assert_eq!(std::fs::read(data.join("jobs.sqlite")).unwrap(), b"jobs");
        assert!(data.join("presets").is_dir());
        assert!(!kalamu.exists());

        // An earlier folder left behind never replaces the data folder.
        let (used, moved) = settle(data.clone(), &earlier);
        assert_eq!(used, data);
        assert!(matches!(moved, Moved::Nothing));
        assert!(scriptorium.exists());
    }

    #[test]
    fn a_folder_that_cannot_move_stays_in_use() {
        let root = tempfile::tempdir().unwrap();
        let old = root.path().join("io.github.fmadore.kalamu");
        std::fs::create_dir_all(&old).unwrap();
        // A parent that does not exist makes the move fail.
        let data = root.path().join("missing").join("Kalamu Data");

        let (used, moved) = settle(data.clone(), std::slice::from_ref(&old));
        assert_eq!(used, old);
        assert!(matches!(moved, Moved::Failed(..)));
        assert!(!data.exists());
    }
}
