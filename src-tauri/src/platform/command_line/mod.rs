//! Settings › General › *Command line*: where `kalamu-cli` is in this copy of Kalamu, whether a
//! terminal finds it by name, and the one change outside Kalamu's own folders that makes it so,
//! and undoes it (docs/decisions/2026-12-15-the-command-line-in-the-app.md). One file per system
//! with the same items (`state`, `put`, `take`), as in the rest of `platform/`; here what they
//! share, and the readings of a `PATH` and of a link, which are plain text and tested on every
//! system.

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

pub mod link;
pub mod path_list;

use serde::Serialize;
use ts_rs::TS;

/// The command line in this copy of Kalamu, as Settings shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum CommandLine {
    /// This copy carries none, and why.
    Absent { why: CommandLineAbsent },
    /// It is here, at `program` (the path a terminal can call it by); `reach` says whether a
    /// terminal finds it by name.
    Here {
        program: String,
        reach: CommandLineReach,
    },
}

/// Why a copy of Kalamu carries no command line.
// Each system finds only some: Linux has no store, Windows and macOS no AppImage.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum CommandLineAbsent {
    /// The Microsoft Store's package or the Mac App Store's build.
    Store,
    /// The AppImage, a file mounted at a new place each time it runs.
    AppImage,
    /// A build with no program beside it, such as one run from the source code.
    Development,
}

/// Whether a terminal finds the command line by its name, and what Kalamu may do about it.
// Each system shows only some: Linux only `OnPath` and `Manual`, Windows no `Elsewhere`.
#[allow(dead_code)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum CommandLineReach {
    /// Its folder is on the `PATH` by the package that installed it (the Microsoft Store's MSIX
    /// execution alias, or the Linux `.deb`): nothing for Kalamu to change or undo.
    OnPath,
    /// Kalamu made it reachable at `at` (the folder added to the `PATH`, or the link), and can
    /// undo it. `password`: macOS asks for an administrator's password to undo it.
    Added { at: String, password: bool },
    /// Not reachable by name; Kalamu can make it so at `at`. `password`: macOS will ask for an
    /// administrator's password first.
    Addable { at: String, password: bool },
    /// A link of Kalamu's is at `at`, but leads to another copy of Kalamu, or to one moved or
    /// deleted: Kalamu can make it lead here, or remove it.
    Elsewhere { at: String, password: bool },
    /// Something that is not Kalamu's holds the name at `at`: Kalamu changes nothing there.
    Taken { at: String },
    /// Not reachable by name, and Kalamu changes nothing on this system for it: the full path
    /// works, or the researcher adds its folder to the `PATH` themselves.
    Manual,
}

/// Why the change was not made.
// Each system makes only some of these: Linux none but `Unavailable`, Windows no `Cancelled`.
#[allow(dead_code)]
#[derive(Debug)]
pub enum Refused {
    /// The researcher closed the system's own request (macOS's password dialog): nothing to say.
    Cancelled,
    /// Nothing Kalamu may change here: a store's build, a name taken by another program, a
    /// system where the package decides.
    Unavailable,
    /// The system refused, with its own words.
    System(String),
}

/// The program's file name on this system.
pub const PROGRAM: &str = if cfg!(windows) {
    "kalamu-cli.exe"
} else {
    "kalamu-cli"
};

/// The running app's own executable, its links followed, as `kalamu_shell::folders` finds it.
fn app_executable() -> Option<std::path::PathBuf> {
    kalamu_shell::folders::running_program()
}
