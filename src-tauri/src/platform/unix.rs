//! What macOS and Linux share: neither has Windows' Job Object, so the programs the app
//! started are kept by process id and ended when the app quits.

use std::collections::BTreeSet;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// The programs the app started (FFmpeg and ffprobe, llama.cpp, the Whisper helper) are kept
/// by process id while they run, and ended when the app quits by any of its own ways
/// ([`end_children`], from each system's `on_run_event`): Quit, a second Quit, the window
/// closed while idle, logging out.
///
/// Nothing ends a child when its parent dies: after a crash or a `kill`, a program goes on
/// until it next writes to a pipe of the app's, which then ends it; one that is computing in
/// silence, or hung, runs to its end. A program's id is forgotten once it was reaped, so the
/// app never ends a later process that was given it.
pub fn keep_children() {
    kalamu_media::program::keep_with(kalamu_media::program::Keeper {
        adopt: |child| {
            running().insert(child.id());
        },
        release: |id| {
            running().remove(&id);
        },
    });
}

/// The process ids of the programs the app started and has not reaped yet.
static RUNNING: Mutex<BTreeSet<u32>> = Mutex::new(BTreeSet::new());

fn running() -> MutexGuard<'static, BTreeSet<u32>> {
    RUNNING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Ends every program the app started that still runs, as `Child::kill` does. No program is
/// reaped meanwhile (`holding_reaps`), and each is released before it is reaped, so every id
/// still held is a program running or ended but not yet reaped: never another process's.
// The crate denies unsafe code; `kill` is the exception, since every call to the C library is
// unsafe.
#[allow(unsafe_code)]
pub(super) fn end_children() {
    kalamu_media::program::holding_reaps(|| {
        for id in std::mem::take(&mut *running()) {
            if let Ok(pid) = libc::pid_t::try_from(id) {
                // SAFETY: `kill` takes plain numbers; the id is a child of this process not yet
                // reaped, and none is reaped until this ends, so it names no other process.
                unsafe { libc::kill(pid, libc::SIGKILL) };
            }
        }
    });
}

/// Restricts `path` to the current user (`0o600`), used before writing the local CLI channel's
/// session token (`kalamu-ipc.json`).
pub fn restrict_to_current_user(path: &std::path::Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
}
