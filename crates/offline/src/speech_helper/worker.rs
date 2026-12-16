//! One running helper: its process, the threads that write its requests and read its answers,
//! and each request's timeout and stop signal.

use std::collections::VecDeque;
use std::io::{self, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ExitStatus};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use kalamu_core::StopSignal;
use kalamu_media::program;

use super::cause::{cause, windows_status};
use super::{
    Failure, HelperTimeouts, POLL, WHISPER_TIMEOUTS, command, keep_last_lines, log_stderr,
};
use crate::host::lock;
use crate::models::ModelLease;
use crate::speech_protocol::{self, Decode, RawSegment, Request, Response};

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
    /// How it ended, once it was reaped: it is reaped, and its id released, once only.
    exited: Option<ExitStatus>,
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
        stop: Option<&StopSignal>,
    ) -> Result<Self, Failure> {
        Self::start_with_timeouts(program, lease, WHISPER_TIMEOUTS, device, stop)
    }

    /// Start `program` and load the leased model on `device`, using `timeouts` for loading and
    /// later calls. `device` is `None` for a helper that runs on the processor.
    pub fn start_with_timeouts(
        program: &Path,
        lease: &ModelLease,
        timeouts: HelperTimeouts,
        device: Option<&str>,
        stop: Option<&StopSignal>,
    ) -> Result<Self, Failure> {
        if stop.is_some_and(StopSignal::is_stopped) {
            return Err(Failure::Stopped);
        }
        let mut child = program::spawn(&mut command(program))
            .map_err(|e| Failure::failed(format!("Could not start {}: {e}", program.display())))?;
        let pipes = (child.stdin.take(), child.stdout.take(), child.stderr.take());
        let (Some(stdin), Some(stdout), Some(stderr)) = pipes else {
            let _ = program::kill_and_reap(&mut child);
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
        let loaded = match worker.ask(&load, None, timeouts.load, stop)? {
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
            exited: None,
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
                    let status = self.status();
                    self.stop();
                    let failure = Failure::failed(format!("The helper stopped ({status})"));
                    return Err(self.logged(failure));
                }
            }
        }
    }

    /// Give a helper whose pipes have closed a brief moment to end so its exit status can be
    /// logged. On Windows a dying process closes its pipes slightly before its handle signals.
    fn settle(&mut self) {
        if self.child.is_none() {
            return;
        }
        let deadline = Instant::now() + SETTLE_TIMEOUT;
        while self.reap().is_none() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// How the helper ended, when it has: reaped and its id released from the shell's keeper the
    /// first time it is seen, remembered after.
    fn reap(&mut self) -> Option<ExitStatus> {
        if self.exited.is_none()
            && let Some(child) = self.child.as_mut()
        {
            self.exited = program::try_reap(child).ok().flatten();
        }
        self.exited
    }

    /// `text` as the model's tokens; `Ok(None)` when the tokenizer refuses it, `Err` when the
    /// helper crashes, times out or is stopped.
    pub fn tokenize(&mut self, text: &str, stop: &StopSignal) -> Result<Option<Vec<i32>>, Failure> {
        let request = Request::Tokenize { text: text.into() };
        match self.ask(&request, None, self.timeouts.short, Some(stop))? {
            Response::Tokens { tokens } => Ok(tokens),
            Response::Failed { message } => Err(self.logged(Failure::Failed(message))),
            other => Err(Failure::failed(format!("Unexpected answer: {other:?}"))),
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
        match self.ask(&request, Some(samples), self.timeouts.detect, Some(stop))? {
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
        if self.exited.is_none()
            && let Some(child) = self.child.as_mut()
        {
            self.exited = program::kill_and_reap(child).ok();
        }
    }

    /// How the helper ended, for the log, once it has; translates common Windows NTSTATUS exit
    /// codes (missing DLL, illegal instruction, access violation) into plain words.
    fn status(&mut self) -> String {
        match self.reap() {
            Some(status) => status
                .code()
                .and_then(windows_status)
                .unwrap_or_else(|| status.to_string()),
            None => "still running".into(),
        }
    }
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
}
