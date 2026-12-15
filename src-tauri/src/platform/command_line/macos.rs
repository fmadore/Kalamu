//! macOS: the disk image's app carries `kalamu-cli` beside its executable, in
//! `Contents/MacOS`, signed and notarised with it, and Settings makes one symbolic link to it,
//! `/usr/local/bin/kalamu-cli`, which every shell's `PATH` reaches. Where that folder is not the
//! researcher's to write, macOS asks for an administrator's password in its own dialog
//! (`osascript`'s `with administrator privileges`); Kalamu never sees the password. A name
//! there that is not Kalamu's is never replaced or removed.

use std::ffi::CString;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::link::{self, Found, LINK};
use super::{CommandLine, CommandLineAbsent, CommandLineReach, PROGRAM, Refused};

/// The command line beside the app's executable, when this copy carries it.
fn program() -> Option<PathBuf> {
    let program = super::app_executable()?.parent()?.join(PROGRAM);
    program.is_file().then_some(program)
}

/// What stands at the link's place for `program`.
fn found(program: &Path) -> Found {
    let at = Path::new(LINK);
    match std::fs::symlink_metadata(at) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Found::Nothing,
        Err(_) => Found::Taken,
        Ok(meta) if meta.file_type().is_symlink() => {
            let led = std::fs::read_link(at)
                .ok()
                .map(|read| link::target(at, &read));
            link::found(led.as_deref(), program)
        }
        Ok(_) => Found::Taken,
    }
}

/// Whether making or removing the link needs an administrator: `/usr/local/bin` (or, while it
/// does not exist, the nearest folder above it) is not the researcher's to write.
fn needs_password() -> bool {
    let folder = Path::new(LINK)
        .ancestors()
        .skip(1)
        .find(|dir| dir.exists())
        .unwrap_or(Path::new("/"));
    !writable(folder)
}

/// Whether this process may write in `folder`, as the system decides (its permissions and any
/// access list), asked with `access(2)`.
#[allow(unsafe_code)]
fn writable(folder: &Path) -> bool {
    let Ok(path) = CString::new(folder.as_os_str().as_bytes()) else {
        return false;
    };
    // SAFETY: `path` is a NUL-ended string alive for the call.
    unsafe { libc::access(path.as_ptr(), libc::W_OK) == 0 }
}

/// The command line in this copy, and whether the link leads to it.
pub fn state() -> CommandLine {
    // The Mac App Store's build carries none: its data folder is in the sandbox's container,
    // which a program outside the sandbox does not reach.
    if crate::platform::updated_by_store() {
        return CommandLine::Absent {
            why: CommandLineAbsent::Store,
        };
    }
    let Some(program) = program() else {
        return CommandLine::Absent {
            why: CommandLineAbsent::Development,
        };
    };
    let shown = program.display().to_string();
    // A build run from the source code is not linked: a link is recognised as Kalamu's by
    // leading into an app bundle, so one leading elsewhere could not be told apart later.
    if !link::bundled(&program) {
        return CommandLine::Here {
            program: shown,
            reach: CommandLineReach::Manual,
        };
    }
    let at = LINK.to_string();
    let password = needs_password();
    let reach = match found(&program) {
        Found::Nothing => CommandLineReach::Addable { at, password },
        Found::Here => CommandLineReach::Added { at, password },
        Found::Elsewhere => CommandLineReach::Elsewhere { at, password },
        Found::Taken => CommandLineReach::Taken { at },
    };
    CommandLine::Here {
        program: shown,
        reach,
    }
}

/// Makes the link lead to this copy's command line, replacing only a link of Kalamu's.
/// `prompt` is the sentence macOS's password dialog shows, in the interface's language.
pub fn put(prompt: &str) -> Result<(), Refused> {
    let program = program().ok_or(Refused::Unavailable)?;
    if crate::platform::updated_by_store() || !link::bundled(&program) {
        return Err(Refused::Unavailable);
    }
    let found = found(&program);
    match found {
        Found::Here => return Ok(()),
        Found::Taken => return Err(Refused::Unavailable),
        Found::Nothing | Found::Elsewhere => {}
    }
    tracing::info!("the command line linked into /usr/local/bin");
    if needs_password() {
        return as_administrator(
            prompt,
            r#"do shell script "/bin/mkdir -p /usr/local/bin && /bin/ln -sfn " & quoted form of (item 1 of argv) & " /usr/local/bin/kalamu-cli" with prompt (item 2 of argv) with administrator privileges"#,
            &program,
        );
    }
    let at = Path::new(LINK);
    if let Some(folder) = at.parent() {
        std::fs::create_dir_all(folder).map_err(system)?;
    }
    if found == Found::Elsewhere {
        std::fs::remove_file(at).map_err(system)?;
    }
    std::os::unix::fs::symlink(&program, at).map_err(system)
}

/// Removes the link when it is Kalamu's; anything else there is left alone.
pub fn take(prompt: &str) -> Result<(), Refused> {
    let program = program().ok_or(Refused::Unavailable)?;
    match found(&program) {
        Found::Nothing => return Ok(()),
        Found::Taken => return Err(Refused::Unavailable),
        Found::Here | Found::Elsewhere => {}
    }
    tracing::info!("the command line's link removed from /usr/local/bin");
    if needs_password() {
        // `-L`: removed only while it is still a link, never a file put there meanwhile.
        return as_administrator(
            prompt,
            r#"do shell script "[ -L /usr/local/bin/kalamu-cli ] && /bin/rm -f /usr/local/bin/kalamu-cli || true" with prompt (item 2 of argv) with administrator privileges"#,
            &program,
        );
    }
    std::fs::remove_file(LINK).map_err(system)
}

fn system(e: std::io::Error) -> Refused {
    Refused::System(e.to_string())
}

/// Runs `script` as an administrator through `osascript`, macOS asking for the password in its
/// own dialog with `prompt`. The program's path and the prompt are handed as arguments
/// (`item 1 of argv`, `item 2 of argv`), never written into the script, and quoted by
/// AppleScript's `quoted form of` where the shell reads them.
fn as_administrator(prompt: &str, script: &str, program: &Path) -> Result<(), Refused> {
    let output = Command::new("/usr/bin/osascript")
        .args(["-e", "on run argv", "-e", script, "-e", "end run"])
        .arg(program)
        .arg(prompt)
        .output()
        .map_err(system)?;
    if output.status.success() {
        return Ok(());
    }
    let said = String::from_utf8_lossy(&output.stderr).trim().to_string();
    // -128: the researcher pressed Cancel in macOS's dialog.
    if said.contains("(-128)") {
        return Err(Refused::Cancelled);
    }
    Err(Refused::System(said))
}
