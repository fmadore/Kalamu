//! Kalamu's own `llama-server`, started for an offline model and kept while requests need it.
//!
//! It listens on `127.0.0.1` alone, on a port the system chooses (`--port 0`), which it names in
//! its diagnostics (`listening on http://127.0.0.1:…` or `listening on http://localhost:…`) once
//! the model is loaded; every request
//! carries a key made for this start (passed through `LLAMA_API_KEY` rather than on the command
//! line so process listings never expose it), so another program on this computer that
//! finds the port cannot ask it anything. `--offline` keeps it from reaching the network, and
//! `--no-webui` from serving its chat page.
//!
//! It is started as a router's child (`LLAMA_SERVER_ROUTER_PORT` set), the one way llama.cpp's
//! server watches the program that started it: from the moment its model is loaded it reads its
//! standard input, and ends when that closes, as it does when Kalamu ends, however it ends. A
//! router's child also refuses any request a browser sends. Its standard output then carries
//! only its state for the router, which is read and dropped. Kalamu ends it by closing that
//! input, and kills it if it has not ended a few seconds later; the shell's keeper
//! (`kalamu_media::program`) ends it too if the app itself goes first.

use std::collections::VecDeque;
use std::io::Read;
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use kalamu_core::StopSignal;
use kalamu_media::program;

use super::http::{self, Reply, Wait};
use crate::host::lock;
use crate::llama::{RunError, last_error, out_of_memory};
use crate::speech_helper::{keep_last_lines_watching, log_stderr};

/// What makes llama.cpp's server a router's child, watching its standard input.
const ROUTER_PORT: &str = "LLAMA_SERVER_ROUTER_PORT";
/// The per-start bearer secret read by llama.cpp's server from its environment.
const API_KEY: &str = "LLAMA_API_KEY";
/// The prefixes the server writes once it listens on loopback, before its port: llama.cpp v1.2.0
/// printed `127.0.0.1`, while b13598 prints `localhost` even when bound to `127.0.0.1`.
const LISTENING: [&str; 2] = [
    "listening on http://127.0.0.1:",
    "listening on http://localhost:",
];
/// How often a start looks at the stop signal and the server.
const POLL: Duration = Duration::from_millis(100);
/// How long the server is given to end on its own once its input is closed.
const ENDING: Duration = Duration::from_secs(5);
/// How long `/health` may take once the server listens.
const HEALTH: Duration = Duration::from_secs(30);

/// A server running, with its model loaded.
pub(crate) struct Server {
    child: Child,
    /// Closed to end it.
    input: Option<ChildStdin>,
    port: u16,
    key: String,
    program: PathBuf,
    label: &'static str,
    stderr: Arc<Mutex<VecDeque<String>>>,
    /// When it last answered, for the idle sweep.
    pub last_used: Instant,
    ended: bool,
}

impl Server {
    /// Starts `command` (the server, its arguments given but the address's) and waits until its
    /// model is loaded and it answers `/health`, at most `limit`; ended at once when `stop` is
    /// raised. `label` names the engine in user-facing error messages (for example `"offline
    /// decision model's engine"`), and `model` the model it loads in the log.
    pub fn start(
        program: PathBuf,
        mut command: Command,
        model: &'static str,
        label: &'static str,
        stop: &StopSignal,
        limit: Duration,
    ) -> Result<Self, RunError> {
        let key = key();
        command
            .args(["--host", "127.0.0.1", "--port", "0"])
            .env(API_KEY, &key)
            .env(ROUTER_PORT, "0")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = program::spawn(&mut command)
            .map_err(|e| RunError::Failed(format!("The {label} could not start: {e}")))?;
        let (port_found, port_told) = mpsc::channel();
        let stderr = match child.stderr.take() {
            Some(pipe) => keep_last_lines_watching(pipe, move |line| {
                if let Some(port) = listening_port(line) {
                    let _ = port_found.send(port);
                }
            }),
            None => Arc::default(),
        };
        // Its state for the router, read so the pipe never fills, and dropped.
        if let Some(mut out) = child.stdout.take() {
            std::thread::spawn(move || {
                let mut sink = [0u8; 4096];
                while out.read(&mut sink).is_ok_and(|n| n > 0) {}
            });
        }
        let mut server = Self {
            input: child.stdin.take(),
            child,
            port: 0,
            key,
            program,
            label,
            stderr,
            last_used: Instant::now(),
            ended: false,
        };
        let started = Instant::now();
        let port = loop {
            if let Ok(port) = port_told.recv_timeout(POLL) {
                break port;
            }
            server.going_on(stop)?;
            if started.elapsed() > limit {
                server.failed_during("loading its model");
                server.end();
                return Err(RunError::Hung(limit));
            }
        };
        server.port = port;
        let health = server.exchange("/health", None, stop, Wait::Answer(HEALTH))?;
        if health.status != 200 {
            server.end();
            return Err(RunError::Failed(format!(
                "The {label} did not start ({})",
                health.status
            )));
        }
        tracing::info!(model, engine = label, "local llama-server started");
        Ok(server)
    }

    /// Sends a `GET` request to `path`, at most `limit`.
    pub fn get(
        &mut self,
        path: &str,
        stop: &StopSignal,
        limit: Duration,
    ) -> Result<Reply, RunError> {
        let reply = self.exchange(path, None, stop, Wait::Answer(limit))?;
        self.last_used = Instant::now();
        Ok(reply)
    }

    /// Sends a JSON `POST` request to `path`, at most `limit`.
    pub fn post(
        &mut self,
        path: &str,
        body: &[u8],
        stop: &StopSignal,
        limit: Duration,
    ) -> Result<Reply, RunError> {
        let reply = self.exchange(path, Some(body), stop, Wait::Answer(limit))?;
        self.last_used = Instant::now();
        Ok(reply)
    }

    /// Asks for a chat completion with a `body` that has it streamed (`chat::streamed`), given
    /// up after `silence` without a word of it, however long it takes in all.
    pub fn chat(
        &mut self,
        body: &[u8],
        stop: &StopSignal,
        silence: Duration,
    ) -> Result<Reply, RunError> {
        let wait = Wait::Silence(silence);
        let reply = self.exchange("/v1/chat/completions", Some(body), stop, wait)?;
        self.last_used = Instant::now();
        Ok(reply)
    }

    /// Asks `/v1/systemone` with `body`, at most `limit`.
    pub fn ask(
        &mut self,
        body: &[u8],
        stop: &StopSignal,
        limit: Duration,
    ) -> Result<Reply, RunError> {
        self.post("/v1/systemone", body, stop, limit)
    }

    fn exchange(
        &mut self,
        path: &str,
        body: Option<&[u8]>,
        stop: &StopSignal,
        wait: Wait,
    ) -> Result<Reply, RunError> {
        let (label, port, key) = (self.label, self.port, self.key.clone());
        let result = http::exchange(label, port, path, &key, body, wait, &mut || {
            self.going_on(stop)
        });
        if let Err(RunError::Hung(_) | RunError::Failed(_)) = &result
            && !self.ended
        {
            // A server that stopped answering, or ended, is not asked again; one that ended
            // says why.
            self.going_on(stop)?;
            self.failed_during("a request");
            self.end();
        }
        result
    }

    /// Whether to go on waiting: not when `stop` was raised, when the server is ended at once,
    /// nor when it ended on its own, with why.
    fn going_on(&mut self, stop: &StopSignal) -> Result<(), RunError> {
        if stop.is_stopped() {
            self.end();
            return Err(RunError::Stopped);
        }
        if self.ended {
            return Err(RunError::Failed(format!("The {} was stopped", self.label)));
        }
        match program::try_reap(&mut self.child) {
            Ok(None) => Ok(()),
            Ok(Some(_)) | Err(_) => {
                self.ended = true;
                self.failed_during("a run");
                let kept = self.diagnostics();
                if let Some(line) = out_of_memory(&kept) {
                    return Err(RunError::OutOfMemory(line));
                }
                Err(RunError::Failed(format!(
                    "The {} failed: {}",
                    self.label,
                    last_error(&kept)
                )))
            }
        }
    }

    /// What it wrote last, a line each.
    pub fn diagnostics(&self) -> String {
        lock(&self.stderr)
            .iter()
            .fold(String::new(), |mut text, line| {
                text.push_str(line);
                text.push('\n');
                text
            })
    }

    fn failed_during(&self, during: &str) {
        log_stderr(&self.program, during, &self.stderr);
    }

    /// Ends it: its input closed, which it ends on once its model is loaded, then killed if it
    /// is still there a few seconds later (or at once while it loads, when it does not watch its
    /// input yet). Waited for, so it leaves nothing behind.
    pub fn end(&mut self) {
        if self.ended {
            return;
        }
        self.ended = true;
        drop(self.input.take());
        let asked = Instant::now();
        while asked.elapsed() < ENDING {
            match program::try_reap(&mut self.child) {
                Ok(None) => std::thread::sleep(POLL),
                Ok(Some(_)) | Err(_) => return,
            }
        }
        let _ = program::kill_and_reap(&mut self.child);
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.end();
    }
}

/// The port in the server's line saying it listens, `None` for any other line.
fn listening_port(line: &str) -> Option<u16> {
    let at = LISTENING
        .iter()
        .find_map(|prefix| line.find(prefix).map(|pos| pos + prefix.len()))?;
    let digits: String = line[at..]
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    digits.parse().ok().filter(|port| *port != 0)
}

/// A key for one start of the server, from the system's randomness as the standard library
/// seeds its hash maps with it (128 bits of it, spread over 64 hexadecimal digits). Never written
/// anywhere: it lives as long as the server.
fn key() -> String {
    use std::hash::{BuildHasher, Hasher};
    (0..4)
        .map(|i| {
            let mut hasher = std::collections::hash_map::RandomState::new().build_hasher();
            hasher.write_usize(i);
            hasher.write_u128(
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0, |d| d.as_nanos()),
            );
            format!("{:016x}", hasher.finish())
        })
        .collect()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn the_port_is_read_from_the_line_that_names_it() {
        assert_eq!(
            listening_port("0.00.512.001 I srv  server_on_li: listening on http://127.0.0.1:53127"),
            Some(53127)
        );
        assert_eq!(
            listening_port("0.11.641.360 I srv  server_on_li: listening on http://localhost:18199"),
            Some(18199)
        );
        assert_eq!(listening_port("listening on http://127.0.0.1:0"), None);
        assert_eq!(listening_port("listening on http://localhost:0"), None);
        assert_eq!(listening_port("listening on http://0.0.0.0:8080"), None);
        assert_eq!(listening_port("loading model"), None);
    }

    #[test]
    fn each_start_has_a_key_of_its_own() {
        let (a, b) = (key(), key());
        assert_eq!(a.len(), 64);
        assert_ne!(a, b);
    }
}
