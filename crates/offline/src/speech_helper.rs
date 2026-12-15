//! Persistent speech helper programs (`helpers/whisper-vulkan`, `helpers/transcribe-helper`),
//! seen from `whisper` and `cohere`: started when a piece needs one, kept with its loaded model
//! while it is in use, and stopped on timeout, error or job cancellation. Ported from Live
//! Translation's `whisper/gpu.rs`.

use std::collections::VecDeque;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use kalamu_core::StopSignal;
use kalamu_media::{bundled, program};

use crate::diagnostics;
use crate::host::lock;
use crate::models::ModelLease;
use crate::speech_protocol::{self, Decode, Devices, RawSegment, Request, Response};

/// How long `whisper-vulkan` may take to list the graphics processors: a hanging driver must not
/// hold anything up.
const LIST_TIMEOUT: Duration = Duration::from_secs(30);
/// Timeouts and retry policy for one helper's requests.
#[derive(Debug, Clone, Copy)]
pub(crate) struct HelperTimeouts {
    /// Loading the model (and building compute pipelines on a first Vulkan run).
    pub load: Duration,
    /// Decoding one two-minute window.
    pub decode: Duration,
    /// Short control requests (`Tokenize`, `Detect`).
    pub short: Duration,
    /// Whether `Worker::decode` retries a `Response::Failed` once on the live helper before
    /// failing: true for Vulkan (a transient driver/VRAM hiccup should not condemn the rest of
    /// the session to the processor), false for CPU helpers.
    pub retry_failed_window: bool,
}

pub(crate) const WHISPER_TIMEOUTS: HelperTimeouts = HelperTimeouts {
    load: Duration::from_secs(180),
    decode: Duration::from_secs(600),
    short: Duration::from_secs(30),
    retry_failed_window: true,
};

pub(crate) const COHERE_TIMEOUTS: HelperTimeouts = HelperTimeouts {
    load: Duration::from_secs(180),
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
/// talkative driver or runtime never fills it and stalls the helper.
fn keep_last_lines<R: Read + Send + 'static>(pipe: R) -> Arc<Mutex<VecDeque<String>>> {
    let kept = Arc::new(Mutex::new(VecDeque::with_capacity(STDERR_LINES)));
    let lines = kept.clone();
    std::thread::spawn(move || {
        for line in BufReader::new(pipe).lines().map_while(Result::ok) {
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
fn log_stderr(program: &Path, during: &str, kept: &Mutex<VecDeque<String>>) {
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
    let _ = child.kill();
    let _ = child.wait();
    program::reaped(&child);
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

/// How long to wait for a dying helper whose pipes closed to report its exit status.
const SETTLE_TIMEOUT: Duration = Duration::from_millis(300);

/// One request on its way to the helper: its JSON frame, and a window's samples, which are
/// framed as they are written.
struct Outgoing {
    /// Which `ask` sent it, so an acknowledgement left over from an earlier one is not taken
    /// for this one's.
    serial: u64,
    request: Vec<u8>,
    samples: Option<Vec<u8>>,
}

pub(crate) struct Worker {
    /// The helper's process; `None` for the tests' helper, which talks over in-memory streams.
    child: Option<Child>,
    program: PathBuf,
    timeouts: HelperTimeouts,
    /// Requests for the thread that owns the helper's input. Writing there rather than in `ask`
    /// keeps every request's timeout and stop signal over the write too: a helper that is alive
    /// but not reading would otherwise block a two-minute window's ~7.7 MB in a pipe write,
    /// holding the transcription turn past `decode` timeout and past *Stop now*. `None` once
    /// stopped or dropped, which closes the helper's input.
    outgoing: Option<mpsc::Sender<Outgoing>>,
    /// What became of each write, by serial.
    written: Receiver<(u64, io::Result<()>)>,
    serial: u64,
    /// The last lines of its standard error, logged when it fails.
    stderr: Arc<Mutex<VecDeque<String>>>,
    /// What the helper answers, read on a thread of its own so every wait can time out.
    answers: Receiver<io::Result<Response>>,
    /// The device the helper loaded the model on (`"cpu"` or a graphics processor's name).
    pub device: String,
    /// The model's text context, for the prompt's budget (0 when the engine takes no prompt).
    pub text_context: i32,
}

impl Worker {
    /// Start `program` and load the leased model on `device` (a graphics processor's name, when
    /// the helper may use it), with Whisper's default timeouts.
    pub fn start(
        program: &Path,
        lease: &ModelLease,
        device: Option<&str>,
    ) -> Result<Self, Failure> {
        Self::start_with_timeouts(program, lease, WHISPER_TIMEOUTS, device)
    }

    /// Start `program` and load the leased model on `device`, using `timeouts` for loading and
    /// later calls. `device` is `None` for a helper that runs on the processor.
    pub fn start_with_timeouts(
        program: &Path,
        lease: &ModelLease,
        timeouts: HelperTimeouts,
        device: Option<&str>,
    ) -> Result<Self, Failure> {
        let mut child = program::spawn(&mut command(program))
            .map_err(|e| Failure::failed(format!("Could not start {}: {e}", program.display())))?;
        let pipes = (child.stdin.take(), child.stdout.take(), child.stderr.take());
        let (Some(stdin), Some(stdout), Some(stderr)) = pipes else {
            let _ = child.kill();
            let _ = child.wait();
            program::reaped(&child);
            return Err(Failure::failed("The helper started without its pipes"));
        };
        let mut worker = Self::attach(
            Some(child),
            program.to_path_buf(),
            timeouts,
            stdin,
            stdout,
            stderr,
        );
        let load = Request::Load {
            path: lease.path().to_path_buf(),
            bytes: lease.model.bytes,
            sha256: lease.model.sha256.to_owned(),
            device: device.map(str::to_owned),
        };
        let loaded = match worker.ask(&load, None, timeouts.load, None)? {
            Response::Loaded {
                device,
                text_context,
            } => {
                worker.device = device;
                worker.text_context = text_context;
                return Ok(worker);
            }
            Response::Failed { message } => Failure::Failed(message),
            other => Failure::failed(format!("Unexpected answer: {other:?}")),
        };
        Err(worker.logged(loaded))
    }

    /// A worker talking to a helper over these streams: its input, its answers and its log.
    fn attach(
        child: Option<Child>,
        program: PathBuf,
        timeouts: HelperTimeouts,
        mut stdin: impl Write + Send + 'static,
        stdout: impl Read + Send + 'static,
        stderr: impl Read + Send + 'static,
    ) -> Self {
        let (sender, answers) = mpsc::channel();
        std::thread::spawn(move || {
            let mut stdout = BufReader::new(stdout);
            loop {
                match speech_protocol::receive::<Response>(&mut stdout) {
                    Ok(Some(answer)) => {
                        if sender.send(Ok(answer)).is_err() {
                            return;
                        }
                    }
                    Ok(None) => return,
                    Err(error) => {
                        let _ = sender.send(Err(error));
                        return;
                    }
                }
            }
        });
        let (outgoing, requests) = mpsc::channel::<Outgoing>();
        let (acknowledge, written) = mpsc::channel();
        std::thread::spawn(move || {
            // Ends when the worker drops `outgoing`, closing the helper's input with it.
            for Outgoing {
                serial,
                request,
                samples,
            } in requests
            {
                let result = stdin.write_all(&request).and_then(|()| match &samples {
                    Some(samples) => speech_protocol::write_frame(&mut stdin, samples),
                    None => stdin.flush(),
                });
                let failed = result.is_err();
                if acknowledge.send((serial, result)).is_err() || failed {
                    return;
                }
            }
        });
        let stderr = keep_last_lines(stderr);
        Self {
            child,
            program,
            timeouts,
            outgoing: Some(outgoing),
            written,
            serial: 0,
            stderr,
            answers,
            device: String::new(),
            text_context: 0,
        }
    }

    /// `failure`, once the end of the helper's standard error is in the log when it failed, and
    /// enriched with the most specific cause from stderr when one is present.
    fn logged(&self, failure: Failure) -> Failure {
        match failure {
            Failure::Stopped => Failure::Stopped,
            Failure::Failed(message) => {
                log_stderr(&self.program, "a failed request", &self.stderr);
                let lines: Vec<String> = lock(&self.stderr).iter().cloned().collect();
                match cause(&lines) {
                    Some(reason) if !message.contains(reason) => {
                        Failure::Failed(format!("{message}: {reason}"))
                    }
                    _ => Failure::Failed(message),
                }
            }
        }
    }

    /// Send `request` (and `samples`) and wait for its answer. The timeout and `stop` run from
    /// the start of the write, not from its end. The helper is stopped when the wait times out,
    /// its answer is unreadable or `stop` fires, so it can never answer late; stopping it also
    /// ends a write it was not reading.
    fn ask(
        &mut self,
        request: &Request,
        samples: Option<&[f32]>,
        timeout: Duration,
        stop: Option<&StopSignal>,
    ) -> Result<Response, Failure> {
        let deadline = Instant::now() + timeout;
        let mut framed = Vec::new();
        if let Err(error) = speech_protocol::send(&mut framed, request) {
            return Err(self.logged(Failure::failed(error)));
        }
        self.serial += 1;
        let serial = self.serial;
        let queued = self.outgoing.as_ref().is_some_and(|outgoing| {
            outgoing
                .send(Outgoing {
                    serial,
                    request: framed,
                    samples: samples.map(speech_protocol::samples_to_bytes),
                })
                .is_ok()
        });
        if !queued {
            self.settle();
            let failure = Failure::failed(format!(
                "The helper stopped ({}): its input is closed",
                self.status()
            ));
            return Err(self.logged(failure));
        }
        loop {
            if stop.is_some_and(StopSignal::is_stopped) {
                self.stop();
                return Err(Failure::Stopped);
            }
            // A write that failed: the helper has closed its input, so no answer is coming.
            // An acknowledgement from an earlier request is not this one's.
            while let Ok((written, result)) = self.written.try_recv() {
                if let (true, Err(error)) = (written == serial, result) {
                    self.settle();
                    let failure =
                        Failure::failed(format!("The helper stopped ({}): {error}", self.status()));
                    return Err(self.logged(failure));
                }
            }
            match self.answers.recv_timeout(POLL) {
                Ok(Ok(answer)) => return Ok(answer),
                Ok(Err(error)) => {
                    // The stream is out of step: nothing it says after this can be trusted.
                    self.stop();
                    return Err(self.logged(Failure::failed(error)));
                }
                Err(RecvTimeoutError::Timeout) if Instant::now() < deadline => {}
                Err(RecvTimeoutError::Timeout) => {
                    self.stop();
                    return Err(self.logged(Failure::failed("The helper stopped answering")));
                }
                Err(RecvTimeoutError::Disconnected) => {
                    self.settle();
                    let failure =
                        Failure::failed(format!("The helper stopped ({})", self.status()));
                    return Err(self.logged(failure));
                }
            }
        }
    }

    /// Give a helper whose pipes have closed a brief moment to end so its exit status can be
    /// logged. On Windows a dying process closes its pipes slightly before its handle signals.
    fn settle(&mut self) {
        let Some(child) = self.child.as_mut() else {
            return;
        };
        let deadline = Instant::now() + SETTLE_TIMEOUT;
        while matches!(child.try_wait(), Ok(None)) && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// `text` as the model's tokens; `None` when the tokenizer refuses it or the helper fails.
    pub fn tokenize(&mut self, text: &str) -> Option<Vec<i32>> {
        let request = Request::Tokenize { text: text.into() };
        match self.ask(&request, None, self.timeouts.short, None) {
            Ok(Response::Tokens { tokens }) => tokens,
            _ => None,
        }
    }

    /// The language spoken in `samples`, as whisper.cpp's id.
    pub fn detect(
        &mut self,
        samples: &[f32],
        threads: i32,
        stop: &StopSignal,
    ) -> Result<Option<i32>, Failure> {
        let request = Request::Detect { threads };
        match self.ask(&request, Some(samples), self.timeouts.short, Some(stop))? {
            Response::Detected { language } => Ok(language),
            Response::Failed { message } => Err(self.logged(Failure::Failed(message))),
            other => Err(Failure::failed(format!("Unexpected answer: {other:?}"))),
        }
    }

    /// Decode one window. When `retry_failed_window` is set (Vulkan), a window the live helper
    /// answers with `Response::Failed` is tried once more so a transient graphics-memory hiccup
    /// does not move the rest of the session to the processor; a dead helper is never retried.
    pub fn decode(
        &mut self,
        decode: &Decode,
        samples: &[f32],
        stop: &StopSignal,
    ) -> Result<Vec<RawSegment>, Failure> {
        let first = match self.decode_once(decode, samples, stop)? {
            Ok(segments) => return Ok(segments),
            Err(message) => message,
        };
        if !self.timeouts.retry_failed_window {
            return Err(self.logged(Failure::Failed(first)));
        }
        if stop.is_stopped() {
            return Err(Failure::Stopped);
        }
        tracing::warn!(
            reason = %first,
            "the helper failed a window; trying it once more before falling back"
        );
        match self.decode_once(decode, samples, stop)? {
            Ok(segments) => Ok(segments),
            Err(again) => {
                Err(self.logged(Failure::Failed(format!("The window failed twice: {again}"))))
            }
        }
    }

    fn decode_once(
        &mut self,
        decode: &Decode,
        samples: &[f32],
        stop: &StopSignal,
    ) -> Result<Result<Vec<RawSegment>, String>, Failure> {
        let request = Request::Decode(decode.clone());
        match self.ask(&request, Some(samples), self.timeouts.decode, Some(stop))? {
            Response::Decoded { segments } => Ok(Ok(segments)),
            Response::Failed { message } => Ok(Err(message)),
            other => Err(Failure::failed(format!("Unexpected answer: {other:?}"))),
        }
    }

    fn stop(&mut self) {
        self.outgoing = None;
        if let Some(child) = self.child.as_mut() {
            let _ = child.kill();
            let _ = child.wait();
            program::reaped(child);
        }
    }

    /// How the helper ended, for the log, once it has; translates common Windows NTSTATUS exit
    /// codes (missing DLL, illegal instruction, access violation) into plain words.
    fn status(&mut self) -> String {
        match self.child.as_mut().map(Child::try_wait) {
            Some(Ok(Some(status))) => status
                .code()
                .and_then(windows_status)
                .unwrap_or_else(|| status.to_string()),
            _ => "still running".into(),
        }
    }
}

/// Longest stderr reason appended to a helper failure.
const MAX_REASON: usize = 240;

/// The most specific cause found in the helper's standard error, ported from Live Translation's
/// `whisper/gpu.rs`: Vulkan device/memory exceptions, ggml assertions, or the helper's own error
/// line, skipping warnings that the backend recovered from.
fn cause(lines: &[String]) -> Option<&str> {
    let found = specific(lines)
        .or_else(|| {
            lines
                .iter()
                .rev()
                .map(String::as_str)
                .find(|line| !is_recovered(line) && !is_load_echo(line) && is_abort(line))
        })
        .or_else(|| {
            lines
                .iter()
                .rev()
                .map(String::as_str)
                .find(|line| !is_recovered(line) && !is_load_echo(line) && has_error_word(line))
        })
        .or_else(|| {
            lines
                .iter()
                .rev()
                .map(String::as_str)
                .find(|line| is_load_echo(line))
        })?;
    let found = found.trim();
    Some(match found.char_indices().nth(MAX_REASON) {
        Some((at, _)) => &found[..at],
        None => found,
    })
}

fn specific(lines: &[String]) -> Option<&str> {
    const LOAD_EXCEPTION: &str = "exception during model load: ";
    const HELPERS: [&str; 2] = ["whisper-vulkan: ", "transcribe-helper: "];
    let find = |test: &dyn Fn(&str) -> Option<usize>| {
        lines
            .iter()
            .find_map(|line| test(line).map(|at| &line[at..]))
    };
    find(&|line| {
        line.find(LOAD_EXCEPTION)
            .map(|at| at + LOAD_EXCEPTION.len())
    })
    .or_else(|| {
        find(&|line| {
            line.find("ggml_vulkan: ")
                .filter(|_| line.contains("error Error"))
        })
    })
    .or_else(|| find(&|line| line.find("vk::").filter(|_| line.contains(": Error"))))
    .or_else(|| {
        find(&|line| {
            HELPERS.iter().find_map(|prefix| {
                line.starts_with(prefix)
                    .then_some(prefix.len())
                    .filter(|&at| !line[at..].trim().is_empty())
            })
        })
    })
}

fn has_error_word(line: &str) -> bool {
    line.split(|c: char| !c.is_ascii_alphabetic()).any(|word| {
        [
            "error",
            "failed",
            "failure",
            "exception",
            "abort",
            "aborted",
        ]
        .iter()
        .any(|w| word.eq_ignore_ascii_case(w))
    })
}

fn is_recovered(line: &str) -> bool {
    (line.contains("pinned memory") && !line.contains("non-pinned"))
        || line.starts_with("WARNING:")
        || line.contains("[Loader Message]")
        || line.contains("Failed getMemoryHostPointerPropertiesEXT")
        || line.contains("Failed ggml_vk_create_buffer")
}

fn is_load_echo(line: &str) -> bool {
    line.contains("failed to load model") || line.contains("failed to initialize whisper context")
}

fn is_abort(line: &str) -> bool {
    let line = line.strip_prefix("WHISPER_ASSERT: ").unwrap_or(line);
    let Some(first) = line.split_whitespace().next() else {
        return false;
    };
    let Some(rest) = first.strip_suffix(':') else {
        return false;
    };
    let Some((file, number)) = rest.rsplit_once(':') else {
        return false;
    };
    !number.is_empty()
        && number.bytes().all(|b| b.is_ascii_digit())
        && [".c", ".cpp", ".cu", ".cuh", ".h"]
            .iter()
            .any(|ext| file.ends_with(ext))
}

/// Plain-language cause for common Windows NTSTATUS exit codes a helper fails with.
fn windows_status(code: i32) -> Option<String> {
    #[allow(
        clippy::cast_sign_loss,
        reason = "an NTSTATUS is an unsigned 32-bit value that Windows hands back as an i32"
    )]
    let status = code as u32;
    let name = match status {
        0xC000_0135 => "a library it needs is missing (STATUS_DLL_NOT_FOUND)",
        0xC000_0139 => "a library it needs is too old (STATUS_ENTRYPOINT_NOT_FOUND)",
        0xC000_007B => "a library it needs is for another processor (STATUS_INVALID_IMAGE_FORMAT)",
        0xC000_0005 => "it crashed (STATUS_ACCESS_VIOLATION)",
        0xC000_001D => "the processor lacks an instruction it uses (STATUS_ILLEGAL_INSTRUCTION)",
        0xC000_0409 => "it stopped itself (STATUS_STACK_BUFFER_OVERRUN)",
        _ => return None,
    };
    Some(format!("{name}, exit code {status:#010x}"))
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// A writer that blocks until `release` is dropped: models a helper process that is alive
    /// but stopped reading its stdin pipe.
    struct BlockedWrite {
        release: Receiver<()>,
    }

    impl Write for BlockedWrite {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            let _ = self.release.recv();
            Ok(buf.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    /// A reader that blocks until `release` is dropped: keeps the worker's answer channel open.
    struct SilentRead {
        release: Receiver<()>,
    }

    impl Read for SilentRead {
        fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
            let _ = self.release.recv();
            Ok(0)
        }
    }

    struct BrokenWrite;

    impl Write for BrokenWrite {
        fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
            Err(io::Error::new(io::ErrorKind::BrokenPipe, "broken pipe"))
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_helper_that_stops_reading_times_out_during_the_write() {
        let (unblock_in, release_in) = mpsc::channel();
        let (unblock_out, release_out) = mpsc::channel();
        let mut worker = Worker::attach(
            None,
            PathBuf::from("whisper-vulkan"),
            WHISPER_TIMEOUTS,
            BlockedWrite {
                release: release_in,
            },
            SilentRead {
                release: release_out,
            },
            io::empty(),
        );
        let started = Instant::now();
        let result = worker.ask(
            &Request::Decode(Decode::default()),
            Some(&vec![0.0; 1024]),
            Duration::from_millis(250),
            None,
        );
        assert!(matches!(result, Err(Failure::Failed(msg)) if msg.contains("stopped answering")));
        assert!(started.elapsed() < Duration::from_secs(2));
        drop(unblock_in);
        drop(unblock_out);
    }

    #[test]
    fn a_helper_that_stops_reading_responds_to_stop_during_the_write() {
        let (unblock_in, release_in) = mpsc::channel();
        let (unblock_out, release_out) = mpsc::channel();
        let mut worker = Worker::attach(
            None,
            PathBuf::from("whisper-vulkan"),
            WHISPER_TIMEOUTS,
            BlockedWrite {
                release: release_in,
            },
            SilentRead {
                release: release_out,
            },
            io::empty(),
        );
        let stop = StopSignal::default();
        let trigger = stop.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(120));
            trigger.stop();
        });
        let started = Instant::now();
        let result = worker.ask(
            &Request::Decode(Decode::default()),
            Some(&vec![0.0; 1024]),
            Duration::from_secs(30),
            Some(&stop),
        );
        assert!(matches!(result, Err(Failure::Stopped)));
        assert!(started.elapsed() < Duration::from_secs(2));
        drop(unblock_in);
        drop(unblock_out);
    }

    #[test]
    fn a_write_failure_ends_the_request_without_waiting_for_timeout() {
        let (unblock_out, release_out) = mpsc::channel();
        let mut worker = Worker::attach(
            None,
            PathBuf::from("whisper-vulkan"),
            WHISPER_TIMEOUTS,
            BrokenWrite,
            SilentRead {
                release: release_out,
            },
            io::empty(),
        );
        let started = Instant::now();
        let result = worker.ask(
            &Request::Tokenize {
                text: "hello".into(),
            },
            None,
            Duration::from_secs(30),
            None,
        );
        assert!(matches!(result, Err(Failure::Failed(msg)) if msg.contains("broken pipe")));
        assert!(started.elapsed() < Duration::from_secs(2));
        drop(unblock_out);
    }

    #[test]
    fn vulkan_worker_retries_a_failed_window_once_on_a_live_helper() {
        let mut answers = Vec::new();
        speech_protocol::send(
            &mut answers,
            &Response::Failed {
                message: "transient vram hiccup".into(),
            },
        )
        .unwrap();
        speech_protocol::send(
            &mut answers,
            &Response::Decoded {
                segments: vec![RawSegment {
                    text: "Bonjour.".into(),
                    start_cs: 0,
                    end_cs: 100,
                    no_speech: 0.0,
                    mean_logprob: -0.2,
                }],
            },
        )
        .unwrap();
        let mut worker = Worker::attach(
            None,
            PathBuf::from("whisper-vulkan"),
            WHISPER_TIMEOUTS,
            io::sink(),
            io::Cursor::new(answers),
            io::empty(),
        );
        let decoded = worker
            .decode(&Decode::default(), &[0.0; 16], &StopSignal::default())
            .unwrap();
        assert_eq!(decoded.len(), 1);
        assert_eq!(decoded[0].text, "Bonjour.");
    }

    #[test]
    fn cause_picks_specific_vulkan_and_helper_errors_over_warnings() {
        let lines = |s: &str| s.lines().map(str::to_owned).collect::<Vec<_>>();
        assert_eq!(
            cause(&lines(concat!(
                "WARNING: failed to allocate pinned memory, falling back\n",
                "ggml_vulkan: error ErrorDeviceLost at ggml-vulkan.cpp:2209\n",
                "whisper_init_with_params_no_state: failed to load model\n",
            ))),
            Some("ggml_vulkan: error ErrorDeviceLost at ggml-vulkan.cpp:2209")
        );
        assert_eq!(
            cause(&lines(
                "whisper_init_with_params_no_state: exception during model load: vk::Device::createBuffer: ErrorOutOfDeviceMemory"
            )),
            Some("vk::Device::createBuffer: ErrorOutOfDeviceMemory")
        );
        assert_eq!(
            cause(&lines("transcribe-helper: a request without samples")),
            Some("a request without samples")
        );
        assert_eq!(cause(&lines("all is well\nloaded")), None);
        assert!(
            windows_status(0xC000_0135_u32 as i32)
                .unwrap()
                .contains("STATUS_DLL_NOT_FOUND")
        );
        assert!(
            windows_status(0xC000_001D_u32 as i32)
                .unwrap()
                .contains("STATUS_ILLEGAL_INSTRUCTION")
        );
        assert_eq!(windows_status(1), None);
    }
}
