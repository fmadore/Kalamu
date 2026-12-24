//! The copy of a move, while Kalamu runs: every file but the databases copied into the new
//! folder, read back and compared with the original (size and SHA-256 fingerprint), then the
//! request for the switch written into the folder in use, last. Stopped or failed, the new
//! folder is removed and the folder in use is as it was.

use std::collections::HashMap;
use std::fs::Metadata;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::UNIX_EPOCH;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::lock::COMMAND_LINE_LOCK;
use crate::plan::{Plan, real};
use crate::walk::{from_parts, parts, top, walk};
use crate::{DATABASES, FAILED, LOCK, MARKER, MOVED_NOTE, MoveError, REQUEST, write_atomic};

/// Names at the top of the data folder never moved, whatever the shell adds: the logs (on
/// Windows, inside the data folder; Kalamu writes new ones in the new folder), working files
/// made again when needed, and the file through which `kalamu-cli` finds the open app, which
/// holds this launch's token.
const NEVER_MOVED: [&str; 5] = [
    "logs",
    "listening",
    "offline-scratch",
    "project-file-scratch",
    "kalamu-ipc.json",
];

/// How much is read and written at once.
const CHUNK: usize = 1 << 20;

/// What the database copies and checks: SQLite's `VACUUM INTO` and `quick_check`, in the
/// store. A stand-in in tests.
pub trait Databases {
    /// Writes a whole copy of the database at `from` to `to`, which does not exist.
    fn copy(&self, from: &Path, to: &Path) -> Result<(), String>;
    /// `Ok` when the database at `path` reads whole.
    fn check(&self, path: &Path) -> Result<(), String>;
    /// Points the paths the database `name` (one of [`crate::DATABASES`]), copied whole at
    /// `path`, keeps of files inside the data folder `from` at the same files inside `to`.
    fn relocate(&self, name: &str, path: &Path, from: &Path, to: &Path) -> Result<(), String>;
}

/// How far the copy has gone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Progress {
    pub bytes: u64,
    pub total: u64,
    pub files: u64,
    pub total_files: u64,
}

/// The request a finished copy leaves in the folder in use, read at the next launch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Request {
    /// The new data folder.
    pub to: PathBuf,
    /// Names at the top of the data folder not moved.
    pub left_behind: Vec<String>,
    /// Each file copied, as it was when copied.
    pub(crate) files: Vec<Copied>,
}

/// A file copied and checked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Copied {
    /// Its path in the data folder, part by part.
    pub(crate) path: Vec<String>,
    pub(crate) len: u64,
    /// When the original was last changed, in nanoseconds since 1970, when the system says.
    pub(crate) modified: Option<u64>,
    pub(crate) sha256: String,
}

/// What the new folder's marker says.
#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Marker {
    /// The folder it is a copy of.
    pub(crate) from: PathBuf,
}

/// Whether the file or folder `rel` of the data folder stays behind in a move: the logs and
/// working files, the names the shell adds, and the move's own files.
pub(crate) fn left_behind(rel: &Path, extra: &[String]) -> bool {
    let top = top(rel);
    let own = rel.components().count() == 1
        && ([REQUEST, MARKER, FAILED, MOVED_NOTE, LOCK, COMMAND_LINE_LOCK].contains(&top.as_str())
            || top.ends_with(".partial"));
    own || NEVER_MOVED.contains(&top.as_str()) || extra.contains(&top)
}

/// Whether `rel` is one of the databases, or its log, shared memory or journal: copied whole
/// by SQLite at the switch.
pub(crate) fn database(rel: &Path) -> bool {
    if rel.components().count() != 1 {
        return false;
    }
    let top = top(rel);
    DATABASES.iter().any(|db| {
        top == *db
            || top
                .strip_prefix(db)
                .is_some_and(|s| matches!(s, "-wal" | "-shm" | "-journal" | ".partial"))
    })
}

/// Copies the data folder as `plan` says, checking every file; then writes the request for the
/// next launch into the folder in use and returns it. `stop` is read between chunks: set, the
/// copy ends, the new folder is removed and nothing else changes. `progress` is told after each
/// chunk.
pub fn copy(
    plan: &Plan,
    stop: &AtomicBool,
    progress: &mut dyn FnMut(Progress),
) -> Result<Request, MoveError> {
    let _ = std::fs::remove_file(plan.from.join(FAILED));
    let existed = plan.to.exists();
    if existed && std::fs::read_dir(&plan.to).is_ok_and(|mut l| l.next().is_some()) {
        return Err(MoveError::NotOurs(plan.to.display().to_string()));
    }
    std::fs::create_dir_all(&plan.to).map_err(|e| MoveError::io(&plan.to, e))?;
    let copied = write_marker(plan).and_then(|()| copy_files(plan, stop, progress));
    let request = copied.and_then(|files| {
        let request = Request {
            to: plan.to.clone(),
            left_behind: plan.left_behind.clone(),
            files,
        };
        let bytes =
            serde_json::to_vec_pretty(&request).map_err(|e| MoveError::Request(e.to_string()))?;
        write_atomic(&plan.from.join(REQUEST), &bytes)?;
        Ok(request)
    });
    if request.is_err() {
        // Made by this copy, so removed whole; an empty folder chosen is left empty.
        let _ = std::fs::remove_dir_all(&plan.to);
        if existed {
            let _ = std::fs::create_dir_all(&plan.to);
        }
    }
    request
}

fn write_marker(plan: &Plan) -> Result<(), MoveError> {
    let marker = Marker {
        from: plan.from.clone(),
    };
    let bytes =
        serde_json::to_vec_pretty(&marker).map_err(|e| MoveError::Request(e.to_string()))?;
    write_atomic(&plan.to.join(MARKER), &bytes)
}

/// The files a move copies now, by their relative paths, with their metadata. Anything that
/// cannot be read stops the move: it would be left behind with nobody told.
pub(crate) fn to_copy(
    from: &Path,
    extra: &[String],
) -> Result<Vec<(PathBuf, Metadata)>, MoveError> {
    let mut files = Vec::new();
    let unread = walk(
        from,
        &|rel| left_behind(rel, extra) || database(rel),
        &mut |rel, meta| files.push((rel.to_path_buf(), meta.clone())),
    );
    match unread.into_iter().next() {
        Some(first) => Err(MoveError::io(&first.path, first.error)),
        None => Ok(files),
    }
}

fn copy_files(
    plan: &Plan,
    stop: &AtomicBool,
    progress: &mut dyn FnMut(Progress),
) -> Result<Vec<Copied>, MoveError> {
    let files = to_copy(&plan.from, &plan.left_behind)?;
    let mut done = Progress {
        bytes: 0,
        total: files.iter().map(|(_, m)| m.len()).sum(),
        files: 0,
        total_files: files.len() as u64,
    };
    progress(done);
    let mut copied = Vec::with_capacity(files.len());
    for (rel, meta) in files {
        let sha256 = copy_checked(&plan.from.join(&rel), &plan.to.join(&rel), stop, &mut |n| {
            done.bytes += n;
            progress(done);
        })?;
        done.files += 1;
        progress(done);
        copied.push(Copied {
            path: parts(&rel),
            len: meta.len(),
            modified: modified(&meta),
            sha256,
        });
    }
    Ok(copied)
}

/// When a file was last changed, in nanoseconds since 1970.
pub(crate) fn modified(meta: &Metadata) -> Option<u64> {
    let since = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    u64::try_from(since.as_nanos()).ok()
}

/// Copies `from` to `to`, flushed to the disk, then reads the copy back: its size and SHA-256
/// fingerprint must be the original's as it was read. Returns the fingerprint.
pub(crate) fn copy_checked(
    from: &Path,
    to: &Path,
    stop: &AtomicBool,
    copied: &mut dyn FnMut(u64),
) -> Result<String, MoveError> {
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent).map_err(|e| MoveError::io(parent, e))?;
    }
    let mut source = std::fs::File::open(from).map_err(|e| MoveError::io(from, e))?;
    let mut target = std::fs::File::create(to).map_err(|e| MoveError::io(to, e))?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; CHUNK];
    let mut len = 0u64;
    loop {
        if stop.load(Ordering::SeqCst) {
            return Err(MoveError::Stopped);
        }
        let n = source
            .read(&mut buffer)
            .map_err(|e| MoveError::io(from, e))?;
        if n == 0 {
            break;
        }
        hasher.update(&buffer[..n]);
        target
            .write_all(&buffer[..n])
            .map_err(|e| MoveError::io(to, e))?;
        len += n as u64;
        copied(n as u64);
    }
    target.sync_all().map_err(|e| MoveError::io(to, e))?;
    drop(target);
    let read = hex(&hasher.finalize());
    let (back_len, back) = fingerprint(to)?;
    if back_len != len || back != read {
        return Err(MoveError::Mismatch(from.display().to_string()));
    }
    Ok(read)
}

/// A file's size and SHA-256 fingerprint, read whole.
pub(crate) fn fingerprint(path: &Path) -> Result<(u64, String), MoveError> {
    let mut file = std::fs::File::open(path).map_err(|e| MoveError::io(path, e))?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; CHUNK];
    let mut len = 0u64;
    loop {
        let n = file.read(&mut buffer).map_err(|e| MoveError::io(path, e))?;
        if n == 0 {
            break;
        }
        hasher.update(&buffer[..n]);
        len += n as u64;
    }
    Ok((len, hex(&hasher.finalize())))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The request a finished copy left in `current`, waiting for the next launch.
pub fn waiting(current: &Path) -> Option<Request> {
    read_request(current).ok().flatten()
}

/// The request in `current`, if there is one; an error when it cannot be read.
pub(crate) fn read_request(current: &Path) -> Result<Option<Request>, MoveError> {
    let path = current.join(REQUEST);
    match std::fs::read(&path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|e| MoveError::Request(e.to_string())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(MoveError::io(&path, e)),
    }
}

/// Forgets a move waiting for the next launch, and removes its copy: only a folder whose
/// marker names `current`, which this move made.
pub fn cancel(current: &Path) -> Result<(), MoveError> {
    let request = read_request(current)?;
    let path = current.join(REQUEST);
    match std::fs::remove_file(&path) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(MoveError::io(&path, e)),
    }
    if let Some(request) = request
        && ours(&request.to, current)
    {
        std::fs::remove_dir_all(&request.to).map_err(|e| MoveError::io(&request.to, e))?;
    }
    Ok(())
}

/// Whether `to` is the copy of `from` a move made: its marker names `from`.
pub(crate) fn ours(to: &Path, from: &Path) -> bool {
    std::fs::read(to.join(MARKER))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Marker>(&bytes).ok())
        .is_some_and(|m| real(&m.from) == real(from))
}

/// The files of a request by their relative paths, those that could not be read as one left
/// out (copied again at the switch).
pub(crate) fn by_path(request: &Request) -> HashMap<PathBuf, &Copied> {
    request
        .files
        .iter()
        .filter_map(|c| from_parts(&c.path).map(|p| (p, c)))
        .collect()
}
