//! Linux: the `.deb` installs `kalamu-cli` in `/usr/bin`, beside `kalamu`, on the `PATH` from
//! the installation and removed with the package, so Kalamu changes nothing here. The AppImage
//! carries none: a program inside it cannot be called from a terminal.

use std::path::PathBuf;

use super::{CommandLine, CommandLineAbsent, CommandLineReach, PROGRAM, Refused};

/// The command line beside the app's executable, when this copy carries it.
fn program() -> Option<PathBuf> {
    let program = super::app_executable()?.parent()?.join(PROGRAM);
    program.is_file().then_some(program)
}

/// The command line in this copy, and whether its folder is on the `PATH` the app was started
/// with, as a terminal's would be.
pub fn state() -> CommandLine {
    // The AppImage's runtime sets `APPIMAGE` to the image's own path.
    if std::env::var_os("APPIMAGE").is_some() {
        return CommandLine::Absent {
            why: CommandLineAbsent::AppImage,
        };
    }
    let Some(program) = program() else {
        return CommandLine::Absent {
            why: CommandLineAbsent::Development,
        };
    };
    let on_path = program.parent().is_some_and(|folder| {
        std::env::var_os("PATH")
            .is_some_and(|path| std::env::split_paths(&path).any(|entry| entry == folder))
    });
    CommandLine::Here {
        program: program.display().to_string(),
        reach: if on_path {
            CommandLineReach::OnPath
        } else {
            CommandLineReach::Manual
        },
    }
}

/// Nothing to change: the package decides where the program goes.
pub fn put(_prompt: &str) -> Result<(), Refused> {
    Err(Refused::Unavailable)
}

/// Nothing to undo: removing the package removes the program.
pub fn take(_prompt: &str) -> Result<(), Refused> {
    Err(Refused::Unavailable)
}
