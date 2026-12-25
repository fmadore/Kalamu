//! The computer is kept awake while the command line runs a job by itself, as the app keeps it for
//! its own: the built program, with a stand-in for `systemd-inhibit` first on its `PATH` and one for
//! Ollama on 127.0.0.1. On Linux, where a program found by its name is what keeps it awake.

#![cfg(target_os = "linux")]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use wiremock::{Request, Respond, ResponseTemplate};

mod stand_in;

use stand_in::{READER, ollama, says, soon};

/// Reads a page once the computer is kept awake, which `held` says; anyway after a while.
struct OnceHeld(PathBuf);

impl Respond for OnceHeld {
    fn respond(&self, _: &Request) -> ResponseTemplate {
        soon(|| self.0.exists());
        says()
    }
}

/// The built program run to its end in `folder`, on a data folder there.
fn kalamu_cli(folder: &Path, args: &[&str]) {
    let mut folders = vec![folder.join("bin")];
    folders.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap()));
    let out = Command::new(env!("CARGO_BIN_EXE_kalamu-cli"))
        .args(["--data-dir", "data", "--no-keychain"])
        .args(args)
        .current_dir(folder)
        .env("PATH", std::env::join_paths(folders).unwrap())
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{args:?}: {said}");
}

/// The stand-in for Ollama answers on the runtime's own threads while the test waits for the
/// program.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_computer_is_kept_awake_while_a_job_runs_and_no_longer() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path();
    let held = folder.join("held");
    // Holds its input as the real one's `cat` does, and says how it was called, then let go.
    let inhibit = folder.join("bin").join("systemd-inhibit");
    std::fs::create_dir_all(inhibit.parent().unwrap()).unwrap();
    let script = format!(
        "#!/bin/sh\necho \"$@\" > '{0}'\ncat\necho let go >> '{0}'\n",
        held.display()
    );
    std::fs::write(&inhibit, script).unwrap();
    std::fs::set_permissions(&inhibit, std::fs::Permissions::from_mode(0o755)).unwrap();
    let pdf = kalamu_media::sample_pdf(&[(595.0, 842.0)], false);
    std::fs::write(folder.join("letter.pdf"), pdf).unwrap();

    let server = ollama(OnceHeld(held.clone())).await;
    // A server tried is no job: nothing to stay awake for.
    std::fs::write(&held, "").unwrap();
    kalamu_cli(folder, &["servers", "add", &server.uri(), "--name", "Here"]);
    assert_eq!(std::fs::read_to_string(&held).unwrap(), "");
    std::fs::remove_file(&held).unwrap();

    let run = [
        "run",
        "letter.pdf",
        "--task",
        "text_extraction",
        "--model",
        READER,
        "--out",
        "out",
    ];
    kalamu_cli(folder, &run);
    let said = || std::fs::read_to_string(&held).unwrap_or_default();
    assert!(said().contains("--what=idle:sleep"), "{:?}", said());
    assert!(said().contains("Kalamu is running a job"), "{:?}", said());
    assert!(soon(|| said().ends_with("let go\n")), "{:?}", said());
}
