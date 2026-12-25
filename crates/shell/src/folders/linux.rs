//! Linux: the data folder in `$XDG_DATA_HOME`; the bundled programs in Kalamu's own
//! `lib/Kalamu/bin`.

use std::path::{Path, PathBuf};

use super::Usual;

/// The data folder's name in `$XDG_DATA_HOME`, and the logs' in `$XDG_STATE_HOME`: lower case,
/// as Linux programs name theirs.
pub const FOLDER: &str = "kalamu";

/// An XDG base directory: `var` when it is set to an absolute path, else `fallback` in the home
/// folder; `None` when neither is known.
pub fn xdg(var: &str, fallback: &str) -> Option<PathBuf> {
    std::env::var_os(var)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| {
            std::env::var_os("HOME")
                .map(PathBuf::from)
                .map(|h| h.join(fallback))
        })
}

/// `$XDG_DATA_HOME/kalamu` (by default `~/.local/share/kalamu`). No earlier folder to move:
/// Kalamu was never built for Linux before.
pub fn usual() -> Option<Usual> {
    Some(Usual {
        data: xdg("XDG_DATA_HOME", ".local/share")?.join(FOLDER),
        earlier: Vec::new(),
    })
}

/// Where the bundled programs (FFmpeg, llama.cpp) are, relative to the app's own folder: in
/// Kalamu's own `lib/Kalamu/bin`, shipped as resources (`tauri.ffmpeg.linux.conf.json`), since
/// beside the app is `/usr/bin`, where the distribution's own `ffmpeg` or `llama-server`
/// may already be. The same place in the AppImage (`$APPDIR/usr/lib/Kalamu/bin`). Beside the
/// app last, for a development build, as on the other systems.
pub const PROGRAM_FOLDERS: &[&str] = &["../lib/Kalamu/bin", "."];

/// The running program, as Linux names it (`/proc/self/exe`, any link already followed).
pub fn running_program() -> Option<PathBuf> {
    std::env::current_exe().ok()
}

/// Kalamu's logs, `$XDG_STATE_HOME/kalamu` (by default `~/.local/state/kalamu`), where the app
/// has Tauri keep them (`platform::data_folder`), wherever the data folder is.
pub fn logs(_data: &Path) -> Option<PathBuf> {
    xdg("XDG_STATE_HOME", ".local/state").map(|state| state.join(FOLDER))
}

/// The distribution and kernel for the diagnostics file (`Ubuntu 24.04.1 LTS (Linux 6.8.0)`).
pub fn system_version() -> Option<String> {
    let os_release = std::fs::read_to_string("/etc/os-release")
        .or_else(|_| std::fs::read_to_string("/usr/lib/os-release"))
        .ok()?;
    let kernel = std::fs::read_to_string("/proc/sys/kernel/osrelease").ok();
    kalamu_diagnostics::linux_version(&os_release, kernel.as_deref())
}

/// Folders a cloud service syncs, known for certain: none.
pub fn synced_folders() -> Vec<PathBuf> {
    Vec::new()
}

/// Folders a cloud service may sync though their path does not say so: none known.
pub fn maybe_synced() -> Vec<(PathBuf, String)> {
    Vec::new()
}

/// No store keeps the Linux packages up to date.
pub fn updated_by_store() -> bool {
    false
}

/// Folders the data folder may not be moved into, nor the safety copies sent to: none.
pub fn redirected() -> Vec<PathBuf> {
    Vec::new()
}
