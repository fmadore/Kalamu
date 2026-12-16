//! A separate program run to its end, unless the job it works for is paused or cancelled, or it
//! stops making progress: then it is ended and reaped, and nothing it wrote is kept.
//!
//! Both pipes are read on threads of their own while the program runs, so neither fills and
//! stalls it, and every read counts as a sign of life. FFmpeg's runs (`ffmpeg.rs`) and the
//! offline engines' llama.cpp programs (`offline/src/llama/`) both run here, each with the
//! limits its program's way of working allows ([`Limits`]).
//!
//! Every program Kalamu starts, here or by the speech helpers' own loop, is started with
//! [`spawn`] and waited for with [`try_reap`] or [`kill_and_reap`], so the shell's [`Keeper`]
//! can make sure none outlives the app (`src-tauri/src/platform/`) and never ends a process that
//! was given a reaped program's id: a program's id is released before the system may reuse it,
//! and the shell ends what is left inside [`holding_reaps`]. This crate never asks which system
//! it runs on: it calls what the shell gave it.

use std::io::Read;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use kalamu_core::StopSignal;

/// How often the stop signal and the watchdog are looked at: a pause ends the program within a
/// tenth of a second of being asked.
const POLL: Duration = Duration::from_millis(100);

/// What the shell does with every program started here so that none outlives the app, given
/// once at start-up, before the first program runs ([`keep_with`]). Without one, as in tests,
/// programs are simply started and reaped.
#[derive(Debug, Clone, Copy)]
pub struct Keeper {
    /// Told of each program just after it started.
    pub adopt: fn(&Child),
    /// Told of each program's process id once it was reaped, when the id may be reused.
    pub release: fn(u32),
}

static KEEPER: OnceLock<Keeper> = OnceLock::new();

/// Sets the [`Keeper`] for the rest of the process; a second call is ignored.
pub fn keep_with(keeper: Keeper) {
    let _ = KEEPER.set(keeper);
}

/// Starts `command` and hands the program to the [`Keeper`].
///
/// The program is adopted just after it starts: one that starts a program of its own in that
/// instant could leave it outside, which FFmpeg, llama.cpp and the Whisper helper never do.
pub fn spawn(command: &mut Command) -> std::io::Result<Child> {
    let child = command.spawn()?;
    if let Some(keeper) = KEEPER.get() {
        (keeper.adopt)(&child);
    }
    Ok(child)
}

/// Held while a program is reaped and its id released, and by the shell while it ends the
/// programs left ([`holding_reaps`]): an id the keeper still holds is never one the system has
/// given another process.
static REAPS: Mutex<()> = Mutex::new(());

/// Tells the [`Keeper`] that `child` was waited for, or is about to be once ended, so it no
/// longer answers for its process id. Prefer [`try_reap`] and [`kill_and_reap`], which call it
/// at the right moment.
pub fn reaped(child: &Child) {
    if let Some(keeper) = KEEPER.get() {
        (keeper.release)(child.id());
    }
}

/// `Child::try_wait`, with the program's id released from the [`Keeper`] in the same step as it
/// is reaped, so the shell ending what is left never sees the id once the system may reuse it.
/// Called again after it reported the program's end, it releases the id again: call it once.
pub fn try_reap(child: &mut Child) -> std::io::Result<Option<ExitStatus>> {
    let _reaps = REAPS.lock().unwrap_or_else(PoisonError::into_inner);
    let status = child.try_wait()?;
    if status.is_some() {
        reaped(child);
    }
    Ok(status)
}

/// Ends the program and waits for it, so it leaves no zombie behind. Its id is released from the
/// [`Keeper`] before it is reaped: killed, it ends without the shell's help, and once reaped
/// its id may name another process. It is reaped as [`try_reap`] reaps, never while the shell
/// ends the programs left ([`holding_reaps`]), which may already have taken its id.
pub fn kill_and_reap(child: &mut Child) -> std::io::Result<ExitStatus> {
    let _ = child.kill();
    let _reaps = REAPS.lock().unwrap_or_else(PoisonError::into_inner);
    reaped(child);
    child.wait()
}

/// Runs `f` with no program reaped meanwhile: for the shell, to end the programs its [`Keeper`]
/// still holds, each of which is then running or a zombie, never a reused id.
pub fn holding_reaps<R>(f: impl FnOnce() -> R) -> R {
    let _reaps = REAPS.lock().unwrap_or_else(PoisonError::into_inner);
    f()
}

/// What a program wrote, once it ended on its own.
#[derive(Debug)]
pub struct Finished {
    pub status: ExitStatus,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

/// What a run is allowed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// How long it may write nothing on either pipe.
    pub silence: Duration,
    /// How long it may run in all, `None` for no bound: for a program whose whole run is short
    /// and known (a version, a list of devices), never for one whose work has no fixed length.
    pub overall: Option<Duration>,
    /// The most of its standard error kept, from the end; its standard output is kept whole.
    pub stderr_kept: usize,
}

impl Limits {
    /// A silence limit alone, everything it writes kept.
    pub fn silence(silence: Duration) -> Self {
        Self {
            silence,
            overall: None,
            stderr_kept: usize::MAX,
        }
    }
}

/// A program that gave no result, with the end of what it wrote on its standard error before
/// it was ended (empty when it did not start), for the log.
#[derive(Debug)]
pub struct Unfinished {
    pub ended: Ended,
    pub stderr: Vec<u8>,
}

/// Why a program gave no result.
#[derive(Debug)]
pub enum Ended {
    /// It could not be started.
    NotStarted(std::io::Error),
    /// The stop signal was raised; the program was ended.
    Stopped,
    /// It wrote nothing on either pipe for this long; the program was ended.
    Silent(Duration),
    /// It ran for this long in all, its [`Limits::overall`]; the program was ended.
    TooLong(Duration),
    /// The system could not say whether it was still running; the program was ended.
    Lost(std::io::Error),
}

/// Runs `command` with no input until it ends, `stop` is raised, or it writes nothing on
/// either pipe for `silence`.
pub fn run(command: Command, stop: &StopSignal, silence: Duration) -> Result<Finished, Ended> {
    run_with(command, stop, Limits::silence(silence)).map_err(|unfinished| unfinished.ended)
}

/// [`run`] within `limits`, giving what the program wrote on its standard error when it is
/// ended without a result.
pub fn run_with(
    mut command: Command,
    stop: &StopSignal,
    limits: Limits,
) -> Result<Finished, Unfinished> {
    let started = Instant::now();
    let mut child = spawn(
        command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped()),
    )
    .map_err(|e| Unfinished {
        ended: Ended::NotStarted(e),
        stderr: Vec::new(),
    })?;
    // Milliseconds since `started` of the last read on either pipe.
    let heard = Arc::new(AtomicU64::new(0));
    let stdout = drain(child.stdout.take(), heard.clone(), started, usize::MAX);
    let stderr = drain(
        child.stderr.take(),
        heard.clone(),
        started,
        limits.stderr_kept,
    );
    let ended = |child: &mut Child, ended: Ended, stderr: JoinHandle<Vec<u8>>| {
        end(child);
        Err(Unfinished {
            ended,
            stderr: stderr.join().unwrap_or_default(),
        })
    };
    let poll = POLL.min(limits.silence);
    let status = loop {
        if stop.is_stopped() {
            return ended(&mut child, Ended::Stopped, stderr);
        }
        let quiet_for = started
            .elapsed()
            .saturating_sub(Duration::from_millis(heard.load(Ordering::Relaxed)));
        if quiet_for >= limits.silence {
            return ended(&mut child, Ended::Silent(limits.silence), stderr);
        }
        if let Some(overall) = limits.overall
            && started.elapsed() >= overall
        {
            return ended(&mut child, Ended::TooLong(overall), stderr);
        }
        match try_reap(&mut child) {
            Ok(Some(status)) => break status,
            Ok(None) => std::thread::sleep(poll),
            Err(e) => return ended(&mut child, Ended::Lost(e), stderr),
        }
    };
    Ok(Finished {
        status,
        stdout: stdout.join().unwrap_or_default(),
        stderr: stderr.join().unwrap_or_default(),
    })
}

/// Ends the program and waits for it, so it leaves no zombie behind. The pipes close with it,
/// which ends their threads.
fn end(child: &mut Child) {
    let _ = kill_and_reap(child);
}

/// Reads a pipe to its end on a thread of its own, noting when it last heard from it and
/// keeping at most the last `keep` bytes.
fn drain<R: Read + Send + 'static>(
    pipe: Option<R>,
    heard: Arc<AtomicU64>,
    started: Instant,
    keep: usize,
) -> JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut kept = Vec::new();
        let Some(mut pipe) = pipe else {
            return kept;
        };
        let mut buffer = [0u8; 8192];
        while let Ok(n) = pipe.read(&mut buffer) {
            if n == 0 {
                break;
            }
            let now = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
            heard.fetch_max(now, Ordering::Relaxed);
            kept.extend_from_slice(&buffer[..n]);
            if kept.len() > keep {
                kept.drain(..kept.len() - keep);
            }
        }
        kept
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// Set in the environment of this test program started again as a fake program: the
    /// test named below then behaves as the program, and the others are filtered out.
    const ROLE: &str = "KALAMU_FAKE_PROGRAM";

    /// Not a test of its own: the body of the fake program, run only when [`ROLE`] is set. It
    /// is this test executable started again, so it runs the same on Windows and macOS with
    /// nothing written to disk.
    #[test]
    fn fake_program() {
        match std::env::var(ROLE).as_deref() {
            // Writes a line every 50 ms for a minute: alive, and slow.
            Ok("slow") => {
                for _ in 0..1200 {
                    eprintln!("still working");
                    std::thread::sleep(Duration::from_millis(50));
                }
            }
            // Says nothing for a minute, as FFmpeg does reading from a share that went away.
            Ok("silent") => std::thread::sleep(Duration::from_secs(60)),
            Ok("quick") => println!("done"),
            // Fills its standard error with numbered lines, then fails.
            Ok("talkative") => {
                for i in 0..20_000 {
                    eprintln!("line {i}");
                }
                std::process::exit(3);
            }
            _ => {}
        }
    }

    fn fake(role: &str) -> Command {
        let mut command = Command::new(std::env::current_exe().unwrap());
        command
            .args(["--exact", "program::tests::fake_program", "--nocapture"])
            .args(["--test-threads", "1"])
            .env(ROLE, role);
        command
    }

    static ADOPTED: std::sync::Mutex<Vec<u32>> = std::sync::Mutex::new(Vec::new());
    static RELEASED: std::sync::Mutex<Vec<u32>> = std::sync::Mutex::new(Vec::new());

    /// The same keeper for every test that looks at it: the first given is kept.
    fn keep() {
        keep_with(Keeper {
            adopt: |child| ADOPTED.lock().unwrap().push(child.id()),
            release: |id| RELEASED.lock().unwrap().push(id),
        });
    }

    fn released(id: u32) -> bool {
        RELEASED.lock().unwrap().contains(&id)
    }

    fn quiet(role: &str) -> Command {
        let mut command = fake(role);
        command.stdout(Stdio::null()).stderr(Stdio::null());
        command
    }

    /// The keeper hears of a program when it starts and again once it was reaped, so it never
    /// answers for a process id the system may have given to another program.
    #[test]
    fn the_keeper_adopts_each_program_and_releases_it_once_reaped() {
        keep();
        let mut child = spawn(&mut quiet("quick")).unwrap();
        let id = child.id();
        assert!(ADOPTED.lock().unwrap().contains(&id));
        assert!(!released(id));
        loop {
            match try_reap(&mut child).unwrap() {
                Some(status) => {
                    assert!(status.success());
                    break;
                }
                None => assert!(!released(id), "released while it runs"),
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(released(id));
    }

    /// A program ended is released and reaped.
    #[test]
    fn a_program_killed_is_released_and_reaped() {
        keep();
        let mut child = spawn(&mut quiet("slow")).unwrap();
        let id = child.id();
        kill_and_reap(&mut child).unwrap();
        assert!(released(id));
        assert!(child.try_wait().unwrap().is_some());
    }

    /// While the shell ends the programs left, none is reaped: an id it holds is never one the
    /// system has given another process.
    #[test]
    fn no_program_is_reaped_while_the_shell_ends_those_left() {
        keep();
        let mut child = spawn(&mut quiet("quick")).unwrap();
        let id = child.id();
        let (done, reaped) = std::sync::mpsc::channel();
        let reaper = holding_reaps(|| {
            let reaper = std::thread::spawn(move || {
                while try_reap(&mut child).unwrap().is_none() {
                    std::thread::sleep(Duration::from_millis(10));
                }
                done.send(()).unwrap();
            });
            assert!(reaped.recv_timeout(Duration::from_millis(500)).is_err());
            assert!(!released(id));
            reaper
        });
        reaper.join().unwrap();
        assert!(released(id));
    }

    #[test]
    fn a_program_that_ends_gives_what_it_wrote() {
        let finished = run(
            fake("quick"),
            &StopSignal::default(),
            Duration::from_secs(30),
        )
        .unwrap();
        assert!(finished.status.success());
        assert!(String::from_utf8_lossy(&finished.stdout).contains("done"));
    }

    #[test]
    fn a_stop_ends_a_program_still_working_within_a_second() {
        let stop = StopSignal::default();
        let raise = stop.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(500));
            raise.stop();
        });
        let started = Instant::now();
        let ended = run(fake("slow"), &stop, Duration::from_secs(30));
        assert!(matches!(ended, Err(Ended::Stopped)), "{ended:?}");
        // Half a second before the stop, and at most a second after it.
        assert!(
            started.elapsed() < Duration::from_millis(1_500),
            "{:?}",
            started.elapsed()
        );
    }

    #[test]
    fn a_program_that_says_nothing_is_ended_by_the_watchdog() {
        let started = Instant::now();
        let ended = run(
            fake("silent"),
            &StopSignal::default(),
            Duration::from_secs(2),
        );
        assert!(matches!(ended, Err(Ended::Silent(_))), "{ended:?}");
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "{:?}",
            started.elapsed()
        );
    }

    #[test]
    fn a_program_that_keeps_writing_is_not_cut_short() {
        // Its lines come every 50 ms: a watchdog of a second never fires, however long it
        // runs; the stop ends it.
        let stop = StopSignal::default();
        let raise = stop.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(3));
            raise.stop();
        });
        let ended = run(fake("slow"), &stop, Duration::from_secs(1));
        assert!(matches!(ended, Err(Ended::Stopped)), "{ended:?}");
    }

    #[test]
    fn an_overall_limit_ends_a_program_that_keeps_writing() {
        let started = Instant::now();
        let ended = run_with(
            fake("slow"),
            &StopSignal::default(),
            Limits {
                silence: Duration::from_secs(30),
                overall: Some(Duration::from_secs(1)),
                stderr_kept: 1024,
            },
        )
        .unwrap_err();
        assert!(matches!(ended.ended, Ended::TooLong(_)), "{ended:?}");
        // What it wrote before it was ended, for the log, within the bound.
        let stderr = String::from_utf8_lossy(&ended.stderr);
        assert!(stderr.contains("still working"), "{stderr}");
        assert!(ended.stderr.len() <= 1024);
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "{:?}",
            started.elapsed()
        );
    }

    #[test]
    fn only_the_end_of_standard_error_is_kept() {
        let finished = run_with(
            fake("talkative"),
            &StopSignal::default(),
            Limits {
                stderr_kept: 4096,
                ..Limits::silence(Duration::from_secs(30))
            },
        )
        .unwrap();
        assert_eq!(finished.status.code(), Some(3));
        assert!(finished.stderr.len() <= 4096);
        let stderr = String::from_utf8_lossy(&finished.stderr);
        assert!(stderr.trim_end().ends_with("line 19999"), "{stderr}");
        assert!(!stderr.contains("line 0\n"));
    }
}
