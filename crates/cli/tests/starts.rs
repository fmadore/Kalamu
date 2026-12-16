//! The built program starts: `--version` and each command's `--help`, run as a researcher runs
//! them, on the stack the system gives a program. The unit tests call the commands' functions
//! and never read arguments on that stack, so a program that overflowed it at launch passed
//! them all (1.16's first wave of commands did, on Windows).

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::process::Command;

fn kalamu_cli(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_kalamu-cli"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn the_version_is_said() {
    let out = kalamu_cli(&["--version"]);
    assert!(out.status.success(), "{:?}", out.status);
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(said.contains(env!("CARGO_PKG_VERSION")), "said: {said}");
}

#[test]
fn every_command_explains_itself() {
    let out = kalamu_cli(&["--help"]);
    assert!(out.status.success(), "{:?}", out.status);
    let help = String::from_utf8_lossy(&out.stdout).into_owned();
    // The lines under "Commands:", each starting with a command's name.
    let commands: Vec<&str> = help
        .lines()
        .skip_while(|l| !l.starts_with("Commands:"))
        .skip(1)
        .take_while(|l| l.starts_with("  "))
        .filter_map(|l| l.split_whitespace().next())
        .filter(|c| *c != "help")
        .collect();
    assert!(commands.contains(&"run"), "commands read: {commands:?}");
    assert!(commands.len() >= 15, "commands read: {commands:?}");
    for command in commands {
        let out = kalamu_cli(&[command, "--help"]);
        assert!(out.status.success(), "{command} --help: {:?}", out.status);
    }
}

#[test]
fn a_command_not_understood_ends_with_2() {
    let out = kalamu_cli(&["no-such-command"]);
    assert_eq!(out.status.code(), Some(2));
}
