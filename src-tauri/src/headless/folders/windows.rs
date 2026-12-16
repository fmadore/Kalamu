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

/// Kalamu's logs: `logs` in the usual data folder, which the app hands Tauri as its root
/// (`platform::data_folder`), even when Settings › Storage moved the data elsewhere.
pub fn logs() -> Option<PathBuf> {
    usual().map(|usual| usual.data.join("logs"))
}

/// The system's name and version for the diagnostics file (`Windows 11 (10.0.26100.2314)`),
/// from what `ver` prints: the version Windows reports to programs that do not declare it is
/// not to be trusted, and `ver` is in every Windows. No window shows while it runs.
pub fn system_version() -> Option<String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let output = std::process::Command::new("cmd")
        .args(["/d", "/c", "ver"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    kalamu_diagnostics::windows_version(&String::from_utf8_lossy(&output.stdout))
}
