//! Persistent speech helper programs (`helpers/whisper-vulkan`, `helpers/transcribe-helper`),
//! seen from `whisper` and `transcribe_cpp`: started when a piece needs one, kept with its loaded model
//! while it is in use, and stopped on timeout, error or job cancellation. Ported from Live
//! Translation's `whisper/gpu.rs`.
use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Read};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use kalamu_media::{bundled, program};

use crate::diagnostics;
use crate::host::lock;
use crate::speech_protocol::Devices;

mod cause;
mod worker;

pub(crate) use worker::Worker;

/// How long `whisper-vulkan` may take to list the graphics processors: a hanging driver must not
/// hold anything up.
const LIST_TIMEOUT: Duration = Duration::from_secs(30);
/// Timeouts and retry policy for one helper's requests.
#[derive(Debug, Clone, Copy)]
pub(crate) struct HelperTimeouts {
    /// Loading the model (and building compute pipelines on a first Vulkan run).
    pub load: Duration,
    /// Detecting the spoken language (a full 30-second encoder pass on Vulkan).
    pub detect: Duration,
    /// Decoding one two-minute window.
    pub decode: Duration,
    /// Short control requests (`Tokenize`).
    pub short: Duration,
    /// Whether `Worker::decode` retries a `Response::Failed` once on the live helper before
    /// failing: true for Vulkan (a transient driver/VRAM hiccup should not condemn the rest of
    /// the session to the processor), false for CPU helpers.
    pub retry_failed_window: bool,
}

pub(crate) const WHISPER_TIMEOUTS: HelperTimeouts = HelperTimeouts {
    load: Duration::from_secs(180),
    detect: Duration::from_secs(120),
    decode: Duration::from_secs(600),
    short: Duration::from_secs(30),
    retry_failed_window: true,
};

pub(crate) const TRANSCRIBE_TIMEOUTS: HelperTimeouts = HelperTimeouts {
    load: Duration::from_secs(180),
    detect: Duration::from_secs(120),
    decode: Duration::from_secs(600),
    short: Duration::from_secs(30),
    retry_failed_window: false,
};

/// How often a wait for an answer looks at the job's stop signal.
const POLL: Duration = Duration::from_millis(100);
/// The most lines of the helper's standard error kept, from the end, for the log when it fails;
/// `diagnostics` keeps the last of those that read as diagnostics.
const STDERR_LINES: usize = 200;

/// Why the helper did not answer.
#[derive(Debug)]
pub(crate) enum Failure {
    /// The job was paused or cancelled: the helper was stopped for it.
    Stopped,
    /// The helper failed.
    Failed(String),
}

impl Failure {
    fn failed(message: impl std::fmt::Display) -> Self {
        Self::Failed(message.to_string())
    }
}

fn command(program: &Path) -> Command {
    let mut command = Command::new(program);
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // The helper is a console program; no console may flash up.
    bundled::quiet(&mut command);
    command
}

/// The last [`STDERR_LINES`] lines of a pipe, read to its end on a thread of its own, so a
/// talkative driver or runtime never fills it and stalls the helper. Read as bytes: a line that
/// is not UTF-8 (a driver's message in the system's own code page, a path) is kept with its
/// unreadable bytes replaced, and the lines after it still are.
fn keep_last_lines<R: Read + Send + 'static>(pipe: R) -> Arc<Mutex<VecDeque<String>>> {
    keep_last_lines_watching(pipe, |_| {})
}

/// [`keep_last_lines`], with each line shown to `watch` as it is read: the offline decision
/// model's server (`decide/`) learns its port so.
pub(crate) fn keep_last_lines_watching<R: Read + Send + 'static>(
    pipe: R,
    mut watch: impl FnMut(&str) + Send + 'static,
) -> Arc<Mutex<VecDeque<String>>> {
    let kept = Arc::new(Mutex::new(VecDeque::with_capacity(STDERR_LINES)));
    let lines = kept.clone();
    std::thread::spawn(move || {
        let mut pipe = BufReader::new(pipe);
        let mut bytes = Vec::new();
        loop {
            bytes.clear();
            match pipe.read_until(b'\n', &mut bytes) {
                Ok(0) | Err(_) => return,
                Ok(_) => {}
            }
            let line = bytes.strip_suffix(b"\n").unwrap_or(&bytes);
            let line = line.strip_suffix(b"\r").unwrap_or(line);
            let line = String::from_utf8_lossy(line).into_owned();
            watch(&line);
            let mut lines = lock(&lines);
            if lines.len() == STDERR_LINES {
                lines.pop_front();
            }
            lines.push_back(line);
        }
    });
    kept
}

/// Logs the end of the helper's standard error after it failed.
pub(crate) fn log_stderr(program: &Path, during: &str, kept: &Mutex<VecDeque<String>>) {
    let text = lock(kept).iter().fold(String::new(), |mut text, line| {
        text.push_str(line);
        text.push('\n');
        text
    });
    diagnostics::warn(program, during, text.as_bytes());
}

/// The graphics processors the Vulkan helper may use, best first, and the one it would use
/// unless asked for another, asked with `--list-devices`; `None` when it cannot start, finds
/// none it can use, or does not answer within [`LIST_TIMEOUT`]. Its first line is the answer:
/// it is ended once that is read, whether or not it would have exited.
pub(crate) fn find_device(program: &Path) -> Option<Devices> {
    // No input, and its standard error read as it comes: a full pipe would stall it before
    // its answer, and Whisper would stay on the processor all session.
    let mut child =
        program::spawn(command(program).arg("--list-devices").stdin(Stdio::null())).ok()?;
    let stderr = child.stderr.take().map(keep_last_lines);
    let stdout = child.stdout.take()?;
    let (sender, answer) = mpsc::channel();
    std::thread::spawn(move || {
        let mut line = String::new();
        let _ = BufReader::new(stdout).read_line(&mut line);
        let _ = sender.send(line);
    });
    let line = answer.recv_timeout(LIST_TIMEOUT).ok();
    let _ = program::kill_and_reap(&mut child);
    let found = line
        .as_deref()
        .and_then(|line| serde_json::from_str::<Devices>(line.trim()).ok());
    let Some(found) = found else {
        if let Some(stderr) = &stderr {
            log_stderr(program, "listing its devices", stderr);
        }
        return None;
    };
    tracing::info!(
        devices = ?found.devices,
        usable = ?found.usable,
        chosen = ?found.chosen,
        "graphics processors for Whisper"
    );
    found.chosen.is_some().then_some(found)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::time::Instant;

    use super::*;

    /// A line in another code page does not end the reading: it is kept, its unreadable bytes
    /// replaced, and so are the lines after it.
    #[test]
    fn stderr_that_is_not_utf8_is_kept_and_read_past() {
        let pipe: &'static [u8] = b"first\r\nP\xe9riph\xe9rique introuvable\nlast line\nno newline";
        let kept = keep_last_lines(pipe);
        let deadline = Instant::now() + Duration::from_secs(5);
        while lock(&kept).len() < 4 && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(
            *lock(&kept),
            [
                "first",
                "P\u{FFFD}riph\u{FFFD}rique introuvable",
                "last line",
                "no newline"
            ]
        );
    }
}
