//! `kalamu-cli watch` as a researcher leaves it running: the built program, which starts itself
//! again for each reading, with a stand-in for Ollama on 127.0.0.1.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use kalamu_storage::lock::{Held, hold_for_command_line};
use serde_json::Value;

mod stand_in;

use stand_in::{READER, ollama, says, soon};

fn kalamu_cli(folder: &Path, args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_kalamu-cli"));
    command
        .args(["--data-dir", "data", "--no-keychain"])
        .args(args)
        .current_dir(folder);
    command
}

fn done(folder: &Path, args: &[&str]) {
    let out = kalamu_cli(folder, args).output().unwrap();
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{args:?}: {said}");
}

/// A watch left running, and what it says.
struct Watch {
    program: Child,
    said: Arc<Mutex<Vec<String>>>,
}

impl Watch {
    fn of(folder: &Path, args: &[&str]) -> Self {
        Self::started(kalamu_cli(folder, args))
    }

    fn started(mut command: Command) -> Self {
        let mut program = command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let said = Arc::new(Mutex::new(Vec::new()));
        let (lines, heard) = (program.stdout.take().unwrap(), said.clone());
        std::thread::spawn(move || {
            for line in BufReader::new(lines).lines().map_while(Result::ok) {
                heard.lock().unwrap().push(line);
            }
        });
        Self { program, said }
    }

    fn says(&self, what: &str) -> bool {
        self.says_one_of(&[what])
    }

    fn says_one_of(&self, what: &[&str]) -> bool {
        let said = |line: &String| what.iter().any(|what| line.contains(what));
        soon(|| self.lines().iter().any(said))
    }

    fn lines(&self) -> Vec<String> {
        self.said.lock().unwrap().clone()
    }

    /// Ended as Ctrl+C ends it, and how; on Windows, where no other program can press it, as
    /// the Task Manager does.
    fn end(mut self) -> Vec<String> {
        #[cfg(unix)]
        {
            let id = self.program.id().to_string();
            let sent = Command::new("kill").args(["-INT", &id]).status().unwrap();
            assert!(sent.success());
            assert_eq!(self.program.wait().unwrap().code(), Some(130));
            assert!(self.says_one_of(&["has ended", "watch_ended"]));
        }
        #[cfg(windows)]
        {
            self.program.kill().unwrap();
            self.program.wait().unwrap();
        }
        self.lines()
    }
}

/// How many of `lines` tell of `event`.
fn told(lines: &[String], event: &str) -> usize {
    lines
        .iter()
        .map(|line| serde_json::from_str::<Value>(line).expect("a JSON line"))
        .filter(|line| line["event"] == event)
        .count()
}

/// The folder of scans under `folder`, and the pipeline *Scans*, which reads with the model of
/// the server at `address`.
fn scans_read_at(address: &str, folder: &Path) -> PathBuf {
    done(folder, &["servers", "add", address, "--name", "Here"]);
    let mut pipeline = vec!["pipelines", "new", "--name", "Scans"];
    pipeline.extend(["--task", "text_extraction", "--model", READER]);
    pipeline.extend(["--format", "txt"]);
    done(folder, &pipeline);
    let scans = folder.join("scans");
    std::fs::create_dir(&scans).unwrap();
    scans
}

/// A scan of so many pages: of as many as no other, so as not to be taken for it.
fn land(scans: &Path, name: &str, pages: usize) {
    let pdf = kalamu_media::sample_pdf(&vec![(595.0, 842.0); pages], false);
    std::fs::write(scans.join(name), pdf).unwrap();
}

/// The data folder as another `kalamu-cli` holds it: once the last reading of a watch that was
/// ended has let go of it, which on Windows it outlives.
fn taken(folder: &Path) -> Held {
    let held = std::cell::OnceCell::new();
    let take = || hold_for_command_line(&folder.join("data"), 1, Duration::ZERO);
    assert!(soon(|| take().is_ok_and(|taken| held.set(taken).is_ok())));
    held.into_inner().unwrap()
}

/// The stand-in answers on the runtime's own threads while the test waits for the program.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn each_file_that_lands_is_read_once() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path();
    let server = ollama(says()).await;
    let scans = scans_read_at(&server.uri(), folder);
    land(&scans, "old.pdf", 1);
    let asked = ["watch", "scans", "-p", "Scans", "--settle", "1"];
    let watch = Watch::of(folder, &asked);
    assert!(
        watch.says("1 file(s) are there already"),
        "{:#?}",
        watch.lines()
    );
    assert!(watch.says("Nothing leaves this computer"));
    land(&scans, "new.pdf", 2);
    assert!(
        soon(|| scans.join("new.txt").exists()),
        "{:#?}",
        watch.lines()
    );
    assert!(watch.says("2 of 2 pieces done"), "{:#?}", watch.lines());
    let said = watch.end().join("\n");
    assert!(!scans.join("old.txt").exists(), "{said}");
    #[cfg(unix)]
    assert!(
        said.contains("1 file(s) in 1 job(s), nothing to pay"),
        "{said}"
    );

    // What landed while no watch ran is read by the next, which leaves the other to its job. It
    // waits for another command to let go of the data folder.
    let other = taken(folder);
    let mut asked = asked.to_vec();
    asked.extend(["--json", "--existing"]);
    let watch = Watch::of(folder, &asked);
    assert!(watch.says("waiting_for_kalamu"), "{:#?}", watch.lines());
    drop(other);
    assert!(
        soon(|| scans.join("old.txt").exists()),
        "{:#?}",
        watch.lines()
    );
    assert!(watch.says("\"job_finished\""), "{:#?}", watch.lines());
    let said = watch.end();
    assert!(!said.join("\n").contains("run the command again"));
    assert_eq!(told(&said, "waiting_for_kalamu"), 1, "{said:#?}");
    assert_eq!(told(&said, "watching"), 1);
    assert_eq!(told(&said, "already_in_job"), 1, "{said:#?}");
    assert_eq!(told(&said, "job_created"), 1, "{said:#?}");
    let made = said
        .iter()
        .find(|line| line.contains("job_created"))
        .unwrap();
    assert!(made.contains("\"name\":\"old.pdf\""), "{made}");
}

/// Ctrl+C at a terminal reaches the watch and the program that reads for it: the job is paused,
/// what was read of it kept, and the watch says how to go on.
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn ctrl_c_pauses_the_job_that_is_read() {
    use std::os::unix::process::CommandExt;
    use std::sync::atomic::{AtomicU32, Ordering};

    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path();
    let asked = Arc::new(AtomicU32::new(0));
    let times = asked.clone();
    // The trial of the model, then a page every second.
    let server = ollama(move |_: &wiremock::Request| {
        times.fetch_add(1, Ordering::SeqCst);
        says().set_delay(Duration::from_secs(1))
    })
    .await;
    let scans = scans_read_at(&server.uri(), folder);
    land(&scans, "register.pdf", 30);
    let tried = asked.load(Ordering::SeqCst);

    let mut command = kalamu_cli(folder, &["watch", "scans", "-p", "Scans", "--existing"]);
    // A group of its own, as a terminal gives each command: Ctrl+C is sent to all of it.
    command.args(["--settle", "1"]).process_group(0);
    let mut watch = Watch::started(command);
    assert!(
        soon(|| asked.load(Ordering::SeqCst) > tried),
        "{:#?}",
        watch.lines()
    );
    let group = format!("-{}", watch.program.id());
    let sent = Command::new("kill").args(["-INT", "--", &group]).status();
    assert!(sent.unwrap().success());
    let code = watch.program.wait().unwrap().code();
    assert!(watch.says("The watch has ended"));
    let said = watch.lines().join("\n");
    assert_eq!(code, Some(130), "{said}");
    assert!(said.contains("paused"), "{said}");
    assert!(!scans.join("register.txt").exists(), "{said}");
}
