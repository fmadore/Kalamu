//! Linux: an inhibitor lock of systemd's.

use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, PoisonError};

/// Keeps the computer from going to sleep while `on` (a job runs at once), and lets it sleep
/// again when off, through a systemd inhibitor lock that names Kalamu (`systemd-inhibit --list`
/// lists it). The lock is held by `systemd-inhibit` running `cat` on a pipe from Kalamu: when
/// Kalamu closes the pipe, or ends however it ends, `cat` reads its end and exits, and
/// `systemd-inhibit` with it, so a crash never leaves the computer awake and stopping leaves no
/// process behind (killing `systemd-inhibit` would leave its child running). Without systemd,
/// the lock is refused, which is logged and changes nothing else.
pub fn keep_awake(on: bool) {
    static INHIBITOR: Mutex<Option<Child>> = Mutex::new(None);
    let mut held = INHIBITOR.lock().unwrap_or_else(PoisonError::into_inner);
    if on {
        if held.is_none() {
            match inhibit() {
                Ok(child) => *held = Some(child),
                Err(error) => tracing::warn!(%error, "the computer may sleep while a job runs"),
            }
        }
        return;
    }
    let released = held.take();
    drop(held);
    if let Some(mut child) = released {
        // Its input closed, `cat` ends and the lock goes; reaped on a thread of its own, so
        // the caller never waits for it.
        drop(child.stdin.take());
        std::thread::spawn(move || {
            let _ = child.wait();
        });
    }
}

/// A new inhibitor of idle and sleep, held until its input is closed or Kalamu ends. In a process
/// group of its own, or Ctrl+C in the terminal `kalamu-cli` runs in would end it too, while the
/// job it pauses still waits for the answers on their way.
fn inhibit() -> std::io::Result<Child> {
    Command::new("systemd-inhibit")
        .args([
            "--what=idle:sleep",
            "--who=Kalamu",
            "--why=Kalamu is running a job",
            "--mode=block",
            "cat",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
}
