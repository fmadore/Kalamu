//! macOS: the data folder in `~/Library/Application Support`; the bundled programs beside the
//! executable.

use std::path::PathBuf;

use super::Usual;

/// The data folder's name in `~/Library/Application Support`, and the logs' in `~/Library/Logs`,
/// named as Mac apps name theirs.
pub const FOLDER: &str = "Kalamu";
/// Their earlier name, the bundle identifier, which Tauri names them after unless told
/// otherwise (1.1.2). Kalamu was never built for macOS under its first name.
pub const EARLIER_FOLDER: &str = "io.github.fmadore.kalamu";

/// `~/Library/Application Support/Kalamu`, with its earlier name; `None` when `$HOME` is not set.
pub fn usual() -> Option<Usual> {
    let support = std::env::var_os("HOME")
        .map(PathBuf::from)?
        .join("Library/Application Support");
    Some(Usual {
        data: support.join(FOLDER),
        earlier: vec![support.join(EARLIER_FOLDER)],
    })
}

/// The bundled programs (FFmpeg, llama.cpp) are beside the executable, in the app bundle's
/// `Contents/MacOS`.
pub const PROGRAM_FOLDERS: &[&str] = &["."];

/// The running program, through the link a terminal may have started it by
/// (`/usr/local/bin/kalamu-cli`): macOS names the link, whose folder holds none of the bundled
/// programs.
pub fn running_program() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    Some(std::fs::canonicalize(&exe).unwrap_or(exe))
}

/// Kalamu's logs, `~/Library/Logs/Kalamu`, where the app has Tauri keep them
/// (`platform::data_folder`); `None` when `$HOME` is not set.
pub fn logs() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .map(|home| home.join("Library/Logs").join(FOLDER))
}

/// The system's name and version for the diagnostics file (`macOS 15.2 (24C101)`), read from
/// the file every Mac keeps it in, which the App Sandbox lets the app read.
pub fn system_version() -> Option<String> {
    let plist = std::fs::read_to_string("/System/Library/CoreServices/SystemVersion.plist").ok()?;
    kalamu_diagnostics::macos_version(&plist)
}
