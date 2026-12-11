//! Linux: WebKitGTK draws the window and plays the review's recordings through GStreamer, the
//! desktop's own associations open files, and the window closes as on Windows. Data, settings
//! and logs follow the XDG base directories. A tray icon is shown where the desktop has one
//! (KDE, most others; GNOME only with an extension), so nothing may rely on it.

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, PoisonError};

use kalamu_media::Playback;
use tauri::image::Image;
use tauri::utils::config::{AppDirectoriesOverride, AppDirectoryOverrides};
use tauri::{App, AppHandle, RunEvent};

use super::Moved;
use crate::grants::Access;
use crate::start_failure::Webview;

/// JSON files open in whatever the desktop associates with them: there is no editor every
/// distribution has.
pub const JSON_APP: Option<&str> = None;

/// Closing the window ends the app when no job runs, as on Windows: a desktop without a tray
/// would otherwise leave a hidden window no one can bring back.
pub const CLOSE_HIDES_WINDOW: bool = false;

/// Tray icons on Linux (StatusNotifierItem, through libayatana-appindicator) always open their
/// menu on a click: the app is never told of the click itself.
pub const TRAY_MENU_ON_LEFT_CLICK: bool = true;

/// The tray shows icons in colour: the bundle icon, as on Windows.
pub const TRAY_TEMPLATE: Option<Image<'static>> = None;

/// What the review view's player (WebKitGTK, through GStreamer) plays: what GStreamer's base
/// and good plugins decode, which the AppImage carries (`scripts/appimage-gstreamer.sh`) and
/// the `.deb` depends on. AAC is converted by Kalamu's FFmpeg.
pub const PLAYBACK: Playback = Playback::WEBKITGTK;

/// What draws the window, named when it cannot be made: WebKitGTK.
pub const WEBVIEW: Webview = Webview::WebKitGtk;

/// Why the window cannot be made, asked before Tauri is: never known in advance, since the
/// package depends on WebKitGTK and the program would not start without its libraries.
pub fn webview_missing() -> Option<String> {
    None
}

/// The data folder's name in `$XDG_DATA_HOME`, and the logs' in `$XDG_STATE_HOME`: lower case,
/// as Linux programs name theirs.
const FOLDER: &str = "kalamu";

/// Where Tauri keeps the app's data (`$XDG_DATA_HOME/kalamu`, by default
/// `~/.local/share/kalamu`) and its logs (`$XDG_STATE_HOME/kalamu`, by default
/// `~/.local/state/kalamu`). No earlier folder to move: Kalamu was never built for Linux before.
pub fn data_folder() -> (AppDirectoriesOverride, Moved) {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let xdg = |var: &str, fallback: &str| {
        std::env::var_os(var)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| home.as_ref().map(|h| h.join(fallback)))
    };
    match (
        xdg("XDG_DATA_HOME", ".local/share"),
        xdg("XDG_STATE_HOME", ".local/state"),
    ) {
        (Some(data), Some(state)) => {
            let (data, moved) = super::settle(data.join(FOLDER), &[]);
            (folders(data, state.join(FOLDER)), moved)
        }
        _ => (
            folders(
                PathBuf::from("$DATA").join(FOLDER),
                PathBuf::from("$DATA").join(FOLDER).join("logs"),
            ),
            Moved::Nothing,
        ),
    }
}

/// The data, settings and logs folders; the cache keeps Tauri's place, which the app never uses.
fn folders(data: PathBuf, log: PathBuf) -> AppDirectoriesOverride {
    AppDirectoriesOverride::Directories(AppDirectoryOverrides {
        config: Some(data.clone()),
        data: Some(data.clone()),
        local_data: Some(data),
        cache: None,
        log: Some(log),
    })
}

/// A folder of the app's as the file manager finds it: where the app keeps it.
pub fn shown_path(path: &Path) -> PathBuf {
    path.to_path_buf()
}

/// Nothing to add: Linux apps have no application menu of the system's.
pub fn init(_app: &mut App) -> tauri::Result<()> {
    Ok(())
}

/// When the app quits, the programs it started end with it ([`keep_children`]).
pub fn on_run_event(_app: &AppHandle, event: RunEvent) {
    if let RunEvent::Exit = event {
        super::unix::end_children();
        keep_awake(false);
    }
}

/// The programs the app started end when it quits ([`super::unix::keep_children`]).
pub use super::unix::keep_children;

/// Whether a keychain error means there is no keyring to keep keys in: the Secret Service
/// could not be reached, or holds no collection (a session that logged in without a password
/// never made one), or its keyring stays locked. Seen on Ubuntu 24.04 with automatic login:
/// *result not returned from SS API*; and, where no session bus answers at all (the AppImage
/// in a container on Fedora 45), the store could not be made: `NoDefaultStore`.
pub fn keychain_missing(error: &keyring::Error) -> bool {
    matches!(
        error,
        keyring::Error::NoStorageAccess(_)
            | keyring::Error::PlatformFailure(_)
            | keyring::Error::NoDefaultStore
    )
}

/// Where the bundled programs (FFmpeg, llama.cpp) are, relative to the app's own folder: in
/// Kalamu's own `lib/Kalamu/bin`, shipped as resources (`tauri.ffmpeg.linux.conf.json`), since
/// beside the app is `/usr/bin`, where the distribution's own `ffmpeg` or `llama-completion`
/// may already be. The same place in the AppImage (`$APPDIR/usr/lib/Kalamu/bin`). Beside the
/// app last, for a development build, as on the other systems.
pub const PROGRAM_FOLDERS: &[&str] = &["../lib/Kalamu/bin", "."];

/// Nothing beyond the window itself to bring back.
pub fn show_app(_app: &AppHandle) {}

/// The entries in the data folder that are the window's own data, left behind when it is
/// moved: WebKitGTK's, which Tauri points at the data folder and which it holds open while the
/// window exists (seen with WebKitGTK 2.52 on Ubuntu 24.04). The interface's conveniences kept
/// there (panes, sorting) start afresh in the new folder.
pub const WEBVIEW_DATA: &[&str] = &[
    "CacheStorage",
    "WebKitCache",
    "hsts-storage.sqlite",
    "localstorage",
    "mediakeys",
    "storage",
];

/// Folders a cloud service may sync though their path does not say so: none known.
pub fn maybe_synced() -> Vec<(PathBuf, String)> {
    Vec::new()
}

/// Folders the data folder may not be moved into: none.
pub fn redirected() -> Vec<PathBuf> {
    Vec::new()
}

/// No sandbox: every path stays reachable, so nothing is kept.
pub fn access() -> Access {
    Access {
        sandboxed: false,
        bookmark: |_| None,
        open: |_| None,
    }
}

/// No store keeps the packages up to date: the app is told of a new release.
pub fn updated_by_store() -> bool {
    false
}

/// Where this copy came from, in the bug form's words, for the diagnostics file: an AppImage
/// (whose runtime sets `APPIMAGE`) or a `.deb` package.
pub fn copy_source() -> &'static str {
    if std::env::var_os("APPIMAGE").is_some() {
        "AppImage"
    } else {
        "deb package"
    }
}

/// The distribution and kernel for the diagnostics file (`Ubuntu 24.04.1 LTS (Linux 6.8.0)`).
pub fn system_version() -> Option<String> {
    let os_release = std::fs::read_to_string("/etc/os-release")
        .or_else(|_| std::fs::read_to_string("/usr/lib/os-release"))
        .ok()?;
    let kernel = std::fs::read_to_string("/proc/sys/kernel/osrelease").ok();
    kalamu_diagnostics::linux_version(&os_release, kernel.as_deref())
}

/// Keeps the computer from going to sleep while `on` (a job runs at once), and lets it sleep
/// again when off, through a systemd inhibitor lock that names Kalamu (`systemd-inhibit --list`
/// lists it). The lock is held by `systemd-inhibit` running `tail --pid`, which ends with the
/// app however it ends, so a crash never leaves the computer awake. Without systemd, the lock
/// is refused, which is logged and changes nothing else.
pub fn keep_awake(on: bool) {
    static INHIBITOR: Mutex<Option<Child>> = Mutex::new(None);
    let mut held = INHIBITOR.lock().unwrap_or_else(PoisonError::into_inner);
    if on && held.is_none() {
        match inhibit() {
            Ok(child) => *held = Some(child),
            Err(error) => tracing::warn!(%error, "the computer may sleep while a job runs"),
        }
    } else if !on && let Some(mut child) = held.take() {
        let _ = child.kill();
        let _ = child.wait();
    }
}

/// A new inhibitor of idle and sleep, held until its program is ended or the app ends.
fn inhibit() -> std::io::Result<Child> {
    Command::new("systemd-inhibit")
        .args([
            "--what=idle:sleep",
            "--who=Kalamu",
            "--why=Kalamu is running a job",
            "--mode=block",
            "tail",
            &format!("--pid={}", std::process::id()),
            "-f",
            "/dev/null",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
}
