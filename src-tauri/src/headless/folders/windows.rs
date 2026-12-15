//! Windows: the data folder in `%LOCALAPPDATA%`; the bundled programs beside the executable.

use std::path::PathBuf;

use super::Usual;

/// The app's data folder in `%LOCALAPPDATA%`, named for the people who open it. Not `Kalamu`,
/// which the per-user installer takes for the program itself and its uninstaller removes.
pub const DATA_FOLDER: &str = "Kalamu Data";
/// Its earlier names, newest first: the bundle identifier, which Tauri names it after unless
/// told otherwise (1.0 to 1.1), and Scriptorium's (0.1 and 0.2).
pub const EARLIER_FOLDERS: [&str; 2] =
    ["io.github.fmadore.kalamu", "io.github.fmadore.scriptorium"];

/// `%LOCALAPPDATA%\Kalamu Data`, with its earlier names; `None` when `%LOCALAPPDATA%` is not set.
pub fn usual() -> Option<Usual> {
    let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from)?;
    Some(Usual {
        data: local.join(DATA_FOLDER),
        earlier: EARLIER_FOLDERS.map(|name| local.join(name)).to_vec(),
    })
}

/// The bundled programs (FFmpeg, llama.cpp, the Whisper helper) are beside the executable, as
/// Tauri places its sidecars; for the command line, which the installer puts in a folder of its
/// own (`cli`) so that only it goes on the `PATH`, in the folder above
/// (docs/decisions/2026-12-15-the-command-line-in-the-app.md).
pub const PROGRAM_FOLDERS: &[&str] = &[".", ".."];

/// The running program, as Windows names it.
pub fn running_program() -> Option<PathBuf> {
    std::env::current_exe().ok()
}
