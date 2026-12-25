//! The computer is kept awake while the command line runs a job by itself, as the app keeps it for
//! its own: the built program, with a stand-in for `systemd-inhibit` first on its `PATH` and one for
//! Ollama on 127.0.0.1. On Linux, where a program found by its name is what keeps it awake.

#![cfg(target_os = "linux")]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use serde_json::json;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

const READER: &str = "glm-ocr:latest";

/// Whether `done` came within a time no test should need.
fn soon(done: impl Fn() -> bool) -> bool {
    let start = Instant::now();
    while !done() {
        if start.elapsed() > Duration::from_secs(20) {
            return false;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    true
}

/// Reads a page once the computer is kept awake, which `held` says; anyway after a while.
struct OnceHeld(PathBuf);

impl Respond for OnceHeld {
    fn respond(&self, _: &Request) -> ResponseTemplate {
        soon(|| self.0.exists());
        says()
    }
}

/// What the trial's picture holds, as Ollama streams an answer.
fn says() -> ResponseTemplate {
    let line = json!({
        "model": READER, "done": false,
        "message": { "role": "assistant", "content": "4729\nKALAMU" },
    });
    let last = json!({
        "model": READER, "done": true, "done_reason": "stop",
        "message": { "role": "assistant", "content": "" },
        "prompt_eval_count": 40, "eval_count": 5,
    });
    ResponseTemplate::new(200).set_body_raw(format!("{line}\n{last}\n"), "application/x-ndjson")
}

async fn answers(mock: &MockServer, verb: &str, at: &str, body: serde_json::Value) {
    Mock::given(method(verb))
        .and(path(at))
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .mount(mock)
        .await;
}

/// Ollama with one model that reads pictures, its questions answered by `chat`.
async fn ollama(chat: impl Respond + 'static) -> MockServer {
    let mock = MockServer::start().await;
    answers(
        &mock,
        "GET",
        "/api/version",
        json!({ "version": "0.40.21" }),
    )
    .await;
    let model = json!({
        "name": READER, "model": READER, "size": 2_200_000_000_u64,
        "digest": "68ceab7e468a31c988b44d5a4984a0e21f58c4f7158c6ce29c1804babac38df7",
        "details": { "family": "glm", "parameter_size": "1.1B", "quantization_level": "Q8_0" },
        "capabilities": ["completion", "vision"],
    });
    answers(&mock, "GET", "/api/tags", json!({ "models": [model] })).await;
    let shown = json!({
        "capabilities": ["completion", "vision"],
        "model_info": { "general.architecture": "glm", "glm.context_length": 16_384 },
    });
    answers(&mock, "POST", "/api/show", shown).await;
    Mock::given(method("POST"))
        .and(path("/api/chat"))
        .respond_with(chat)
        .mount(&mock)
        .await;
    mock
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
