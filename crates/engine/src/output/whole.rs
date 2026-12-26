//! A file written whole or not at all: into one of Kalamu's own beside it, then renamed over it.

use std::fs::{File, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::EngineError;

/// [`write_whole`] for the engine's own files, whose folder is made when it is missing, not
/// asked after for every file: on Windows that question cost a quarter of a millisecond a file.
pub(crate) fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), EngineError> {
    let written = match write_whole(path, bytes) {
        Err(e) if e.kind() == ErrorKind::NotFound => path
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| write_whole(path, bytes)),
        written => written,
    };
    written.map_err(|e| EngineError::written(path, e))
}

/// Writes `bytes` at `path` through a temporary file in the same folder, renamed at the end: a
/// failure or a crash leaves whatever stood there whole, and a failure leaves nothing else.
///
/// The temporary file is this write's alone ([`beside`]), so it never takes the place of a file
/// already in the folder, nor of another write's. It is flushed to the disk (`sync_all`) before
/// the rename: otherwise a power cut soon after can leave the new name on a file whose contents
/// never reached the disk, empty or cut short, in place of the old one that was whole.
pub fn write_whole(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let (mut file, temporary) = beside(path)?;
    let flushed = file.write_all(bytes).and_then(|()| file.sync_all());
    // Closed before it is renamed or removed, as Windows asks.
    drop(file);
    let written = flushed.and_then(|()| std::fs::rename(&temporary, path));
    if written.is_err() {
        let _ = std::fs::remove_file(&temporary);
    }
    written
}

/// A new file in `path`'s folder, for its contents until they are whole, and where it is.
///
/// Its name is short, whatever `path`'s: a name of 250 letters is one a system accepts, and with
/// `.pending` after it is not. The file is made only where none stands: the number that follows
/// this process's own goes up until one is free, past what a crash, or another computer sharing
/// the folder, left there.
fn beside(path: &Path) -> io::Result<(File, PathBuf)> {
    static WRITES: AtomicU64 = AtomicU64::new(0);
    loop {
        let n = WRITES.fetch_add(1, Ordering::Relaxed);
        let temporary = path.with_file_name(format!(".kalamu-{}-{n}.pending", std::process::id()));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)
        {
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
            made => return made.map(|file| (file, temporary)),
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// The files in `folder`, each with its text, in the order of their names.
    fn files(folder: &Path) -> Vec<(String, String)> {
        let mut files: Vec<(String, String)> = std::fs::read_dir(folder)
            .unwrap()
            .map(|e| e.unwrap())
            .map(|e| {
                let text = std::fs::read_to_string(e.path()).unwrap_or_default();
                (e.file_name().to_string_lossy().into_owned(), text)
            })
            .collect();
        files.sort();
        files
    }

    fn file(name: &str, text: &str) -> (String, String) {
        (name.into(), text.into())
    }

    #[test]
    fn a_file_is_written_over_the_one_there_and_no_other() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("table.csv");
        // The name a file's temporary one had before, and those of the next ones made here, as a
        // crash of a process of this number would leave them.
        let mut kept = vec![file("table.csv.pending", "mine")];
        let left = |n| format!(".kalamu-{}-{n}.pending", std::process::id());
        kept.extend((0..50).map(|n| file(&left(n), "half")));
        for (name, text) in &kept {
            std::fs::write(dir.path().join(name), text).unwrap();
        }
        for text in ["first", "second"] {
            write_whole(&path, text.as_bytes()).unwrap();
            let mut there = kept.clone();
            there.push(file("table.csv", text));
            there.sort();
            assert_eq!(files(dir.path()), there);
        }
    }

    /// The longest name a system accepts is one a file can be written under.
    #[test]
    fn a_name_as_long_as_a_name_can_be_is_written() {
        let dir = tempfile::tempdir().unwrap();
        let name = format!("{}.csv", "n".repeat(251));
        write_whole(&dir.path().join(&name), b"a,b").unwrap();
        assert_eq!(files(dir.path()), [file(&name, "a,b")]);
    }

    /// A write that fails, as it is made or as it is put in place, leaves what stood there and
    /// no file of its own.
    #[test]
    fn a_failed_write_leaves_the_folder_as_it_was() {
        let dir = tempfile::tempdir().unwrap();
        let taken = dir.path().join("table.csv");
        std::fs::create_dir(&taken).unwrap();
        std::fs::write(taken.join("inside"), "kept").unwrap();
        assert!(write_whole(&taken, b"a,b").is_err());
        assert_eq!(files(dir.path()), [file("table.csv", "")]);
        assert_eq!(files(&taken), [file("inside", "kept")]);

        let inside_a_file = taken.join("inside").join("table.csv");
        assert!(write_whole(&inside_a_file, b"a,b").is_err());
        let refused = write_atomic(&inside_a_file, b"a,b").unwrap_err();
        assert!(refused.to_string().contains("table.csv"), "{refused}");
        assert_eq!(files(&taken), [file("inside", "kept")]);
    }

    #[test]
    fn a_missing_folder_is_made_for_the_engines_files() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a/b/table.csv");
        assert!(write_whole(&path, b"a,b").is_err());
        assert!(!dir.path().join("a").exists());
        write_atomic(&path, b"a,b").unwrap();
        assert_eq!(files(&dir.path().join("a/b")), [file("table.csv", "a,b")]);
    }

    /// Several writes of one file at once leave one of them, whole.
    #[test]
    fn writes_at_once_never_mix() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("table.csv");
        let texts: Vec<String> = (0..8).map(|n| n.to_string().repeat(50_000)).collect();
        std::thread::scope(|scope| {
            for text in &texts {
                scope.spawn(|| {
                    // On Windows a rename over a file being replaced that instant is refused.
                    let _ = write_whole(&path, text.as_bytes());
                });
            }
        });
        let left = files(dir.path());
        assert_eq!(
            left.len(),
            1,
            "{:?}",
            left.iter().map(|f| &f.0).collect::<Vec<_>>()
        );
        assert!(texts.contains(&left[0].1));
    }

    /// The file is as open to others as one written straight is: an export into a shared folder
    /// is for those who share it.
    #[cfg(unix)]
    #[test]
    fn a_file_is_as_readable_as_any_other() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let (whole, straight) = (dir.path().join("whole"), dir.path().join("straight"));
        write_whole(&whole, b"a").unwrap();
        std::fs::write(&straight, b"a").unwrap();
        let mode = |path: &Path| path.metadata().unwrap().permissions().mode();
        assert_eq!(mode(&whole), mode(&straight));
    }
}
