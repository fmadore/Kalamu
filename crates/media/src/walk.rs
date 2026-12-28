//! A folder gone through for the searches in it (a project's originals, what is new): its files
//! handed over one folder at a time, each folder's by name and a folder's own before those of
//! its sub-folders, down to [`MAX_DEPTH`] folders and up to [`MAX_FILES`] files. Links are not
//! followed, so a folder that links back to itself is not gone through for ever. The signal
//! stops it between files.

use std::fs::DirEntry;
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};

use kalamu_core::StopSignal;
use kalamu_core::originals::{MAX_DEPTH, MAX_FILES};

use crate::MediaError;

/// How far a search may go: [`MAX_DEPTH`] and [`MAX_FILES`], smaller in tests.
#[derive(Debug, Clone, Copy)]
pub struct Bounds {
    pub depth: usize,
    pub files: u32,
}

impl Default for Bounds {
    fn default() -> Self {
        Self {
            depth: MAX_DEPTH,
            files: MAX_FILES,
        }
    }
}

/// A file met on the way.
pub(crate) struct Met {
    entry: DirEntry,
    pub file_name: String,
}

impl Met {
    pub fn path(&self) -> PathBuf {
        self.entry.path()
    }

    /// Its size and dates; `None` when it is gone since.
    pub fn stamp(&self) -> Option<Stamp> {
        let metadata = self.entry.metadata().ok()?;
        let modified_ms = crate::modified_ms(&metadata);
        let made_ms = metadata.created().ok().and_then(crate::since_1970);
        Some(Stamp {
            size: metadata.len(),
            modified_ms,
            came_ms: modified_ms.max(made_ms),
        })
    }
}

/// What a folder says of one of its files.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Stamp {
    pub size: u64,
    pub modified_ms: Option<i64>,
    /// When it was made there or last changed, whichever is later: a copy keeps the date its
    /// original was last changed, and where the system says when a file was made, a copy's is
    /// the day it was copied.
    pub came_ms: Option<i64>,
}

/// How a folder was gone through.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Walked {
    /// Stopped before its end.
    pub stopped: bool,
    /// More folders deep, or more files, than the bounds: some were not handed over.
    pub cut_short: bool,
}

/// Goes through `folder`, handing each folder's files to `each`, which may break off, and going
/// into the sub-folders `enters` accepts. A folder that cannot be read below the one given is
/// passed over; the one given must be readable.
pub(crate) fn walk(
    folder: &Path,
    bounds: Bounds,
    stop: &StopSignal,
    enters: &dyn Fn(&Path) -> bool,
    each: &mut dyn FnMut(&Path, &[Met]) -> ControlFlow<()>,
) -> Result<Walked, MediaError> {
    let mut walked = Walked::default();
    let mut left = bounds.files;
    let mut folders: Vec<(PathBuf, usize)> = vec![(folder.to_path_buf(), 0)];
    while let Some((dir, depth)) = folders.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) if depth == 0 => {
                return Err(MediaError::Read {
                    path: dir.display().to_string(),
                    message: e.to_string(),
                });
            }
            Err(_) => continue,
        };
        let mut entries: Vec<_> = entries.flatten().collect();
        entries.sort_by_key(|e| e.file_name());
        let mut files = Vec::new();
        let mut below = Vec::new();
        let mut full = false;
        for entry in entries {
            if stop.is_stopped() {
                walked.stopped = true;
                return Ok(walked);
            }
            // A link is neither a file nor a folder here.
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() {
                let path = entry.path();
                if !enters(&path) {
                    continue;
                }
                if depth < bounds.depth {
                    below.push((path, depth + 1));
                } else {
                    walked.cut_short = true;
                }
            } else if kind.is_file() {
                if left == 0 {
                    full = true;
                    break;
                }
                left -= 1;
                let file_name = entry.file_name().to_string_lossy().into_owned();
                files.push(Met { entry, file_name });
            }
        }
        if each(&dir, &files).is_break() {
            walked.stopped = true;
            return Ok(walked);
        }
        if full {
            walked.cut_short = true;
            return Ok(walked);
        }
        // Reversed, so the first by name is gone through first.
        folders.extend(below.into_iter().rev());
    }
    Ok(walked)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn write(path: PathBuf) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, b"x").unwrap();
    }

    /// The files handed over, by their paths from `root`, and how it ended.
    fn through(root: &Path, bounds: Bounds, stop: &StopSignal) -> (Vec<String>, Walked) {
        let mut met = Vec::new();
        let enters = |path: &Path| !path.ends_with("left alone");
        let walked = walk(root, bounds, stop, &enters, &mut |dir, files| {
            for file in files {
                assert_eq!(file.path().parent(), Some(dir));
                let path = file.path().strip_prefix(root).unwrap().to_path_buf();
                met.push(path.display().to_string().replace('\\', "/"));
            }
            ControlFlow::Continue(())
        });
        (met, walked.unwrap())
    }

    #[test]
    fn a_folder_s_own_files_come_first_then_its_sub_folders_by_name() {
        let dir = tempfile::tempdir().unwrap();
        for file in ["b/2.jpg", "b/1.jpg", "a/3.jpg", "z.jpg", "left alone/4.jpg"] {
            write(dir.path().join(file));
        }
        let (met, walked) = through(dir.path(), Bounds::default(), &StopSignal::default());
        assert_eq!(met, ["z.jpg", "a/3.jpg", "b/1.jpg", "b/2.jpg"]);
        assert_eq!(walked, Walked::default());
    }

    #[test]
    fn it_stops_when_asked_and_at_its_bounds() {
        let dir = tempfile::tempdir().unwrap();
        for file in ["1.jpg", "2.jpg", "3.jpg", "a/b/deep.jpg"] {
            write(dir.path().join(file));
        }
        let go_on = StopSignal::default();
        let of = |depth, files| Bounds { depth, files };
        let (met, walked) = through(dir.path(), of(12, 2), &go_on);
        assert_eq!(met, ["1.jpg", "2.jpg"]);
        assert!(walked.cut_short && !walked.stopped);
        let (met, walked) = through(dir.path(), of(1, 100), &go_on);
        assert_eq!(met.len(), 3);
        assert!(walked.cut_short, "a folder too deep is said");
        // As many files as it may look at, and no more: nothing was left.
        assert!(!through(dir.path(), of(12, 4), &go_on).1.cut_short);

        let stop = StopSignal::default();
        stop.stop();
        let (met, walked) = through(dir.path(), Bounds::default(), &stop);
        assert!(met.is_empty() && walked.stopped);
    }

    #[test]
    fn a_folder_that_cannot_be_read_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let none = dir.path().join("not there");
        let mut each = |_: &Path, _: &[Met]| ControlFlow::Continue(());
        let go_on = StopSignal::default();
        assert!(walk(&none, Bounds::default(), &go_on, &|_| true, &mut each).is_err());
    }
}
