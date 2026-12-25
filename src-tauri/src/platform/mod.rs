//! What differs between the operating systems Kalamu ships for, in one place: each OS has its
//! own file with the same items, and the rest of the shell uses them without asking which OS
//! it runs on. The crates below the shell receive these facts as values (the player's formats
//! go to the engine through its config), so none of them matches on the OS.
//!
//! Adding an operating system is one more file here with the same items.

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

/// Settings' *Command line*: where `kalamu-cli` is and how a terminal reaches it, one file per
/// system in a folder of its own.
pub mod command_line;

/// What macOS and Linux share, which Windows does with a Job Object.
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod unix;

#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
compile_error!(
    "Kalamu ships for Windows, macOS and Linux: add src-tauri/src/platform/<os>.rs first."
);

use std::path::PathBuf;

// Where the data folder and the bundled programs are, shared with `kalamu-cli` (`kalamu-shell`).
use kalamu_shell::folders::settle;
pub use kalamu_shell::folders::{Moved, program_folders};

use tauri::utils::config::AppDirectoriesOverride;

/// The logs folder of the folders each system's `data_folder` gives, as Tauri resolves it
/// (`logs` in a single root), for a launch that fails before Tauri can be asked. `None` when it
/// names a folder only Tauri can resolve (`$LOCALDATA`…, when the home folder is not known).
pub fn log_folder(folders: &AppDirectoriesOverride) -> Option<PathBuf> {
    let log = match folders {
        AppDirectoriesOverride::Root(root) => root.join("logs"),
        AppDirectoriesOverride::Directories(dirs) => dirs.log.clone()?,
    };
    let unresolved = log
        .components()
        .next()
        .and_then(|c| c.as_os_str().to_str())
        .is_some_and(|first| first.starts_with('$'));
    (!unresolved).then_some(log)
}

/// The data folder of the folders each system's `data_folder` gives; `None` when it names a
/// folder only Tauri can resolve (`$LOCALDATA`…, when the home folder is not known).
pub fn data_of(folders: &AppDirectoriesOverride) -> Option<PathBuf> {
    let data = match folders {
        AppDirectoriesOverride::Root(root) => root.clone(),
        AppDirectoriesOverride::Directories(dirs) => dirs.local_data.clone()?,
    };
    let unresolved = data
        .components()
        .next()
        .and_then(|c| c.as_os_str().to_str())
        .is_some_and(|first| first.starts_with('$'));
    (!unresolved).then_some(data)
}

/// The same folders with the data folder moved to `data` (`storage.rs`). A single root moves
/// whole, the logs in it too (Windows); otherwise the logs keep their own place (macOS).
pub fn with_data(
    folders: AppDirectoriesOverride,
    data: &std::path::Path,
) -> AppDirectoriesOverride {
    match folders {
        AppDirectoriesOverride::Root(_) => AppDirectoriesOverride::Root(data.to_path_buf()),
        AppDirectoriesOverride::Directories(dirs) => {
            AppDirectoriesOverride::Directories(tauri::utils::config::AppDirectoryOverrides {
                config: Some(data.to_path_buf()),
                data: Some(data.to_path_buf()),
                local_data: Some(data.to_path_buf()),
                cache: dirs.cache,
                log: dirs.log,
            })
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use tauri::utils::config::AppDirectoryOverrides;

    use super::*;

    /// `kalamu-cli diagnostics` reads the logs where the app writes them once Settings › Storage
    /// moved the data folder: moved with it on Windows, in a place of their own elsewhere.
    #[test]
    fn the_command_line_finds_the_logs_of_a_moved_data_folder() {
        use kalamu_shell::folders::{logs, usual};
        let usual = usual().unwrap().data;
        let log = logs(&usual).unwrap();
        // As each system's `data_folder` gives them, without what it moves: one root when the
        // logs are in the data folder.
        let folders = if log.starts_with(&usual) {
            AppDirectoriesOverride::Root(usual)
        } else {
            AppDirectoriesOverride::Directories(AppDirectoryOverrides {
                config: None,
                data: None,
                local_data: None,
                cache: None,
                log: Some(log),
            })
        };
        let moved = std::env::temp_dir().join("Kalamu Data, moved");
        assert_eq!(log_folder(&with_data(folders, &moved)), logs(&moved));
    }
}
