//! What landed in the watched folder: looked at again and again, since the system's own notices
//! do not come from every network drive, and a file is there well before it is whole. One is
//! ready once it has stayed as it is for a while, and is never handed over twice as it is.

use std::collections::HashMap;
use std::fs::Metadata;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use kalamu_core::Task;

/// How long a file that is empty, or that the program writing it holds open, is given: its
/// reading then says what is wrong with it.
const PATIENCE: Duration = Duration::from_secs(60);

/// The watched folder, as it was last looked at.
pub(crate) struct Folder {
    root: PathBuf,
    /// Where results go, when that is inside the folder: never read.
    results: Option<PathBuf>,
    task: Task,
    settle: Duration,
    known: HashMap<String, Known>,
}

struct Known {
    stamp: Stamp,
    /// When it was first seen so.
    since: Instant,
    /// Handed over, or left as it is, so.
    taken: bool,
}

/// A file's size and date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Stamp {
    size: u64,
    modified_ms: Option<i64>,
}

impl Stamp {
    fn of(metadata: &Metadata) -> Self {
        Self {
            size: metadata.len(),
            modified_ms: kalamu_media::modified_ms(metadata),
        }
    }

    /// The same file as before, though its date reads a little otherwise: a USB drive's FAT
    /// keeps every other second, and local time, an hour away once the clocks change.
    fn still(self, other: Self) -> bool {
        const HOUR: u64 = 3_600_000;
        self.size == other.size
            && match (self.modified_ms, other.modified_ms) {
                (Some(a), Some(b)) => {
                    let apart = a.abs_diff(b);
                    apart <= 2_000 || apart.abs_diff(HOUR) <= 2_000
                }
                (a, b) => a == b,
            }
    }
}

/// What a look at the folder found.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Landed {
    /// The files ready to be read, the oldest change first.
    pub ready: Vec<String>,
    /// The names no job can keep, as they are not UTF-8: each told once.
    pub unnamed: Vec<String>,
}

impl Folder {
    /// The folder at `root`, for the files a `task` job reads, each once it has stayed as it is
    /// for `settle`. `results` is where every result goes, when it is one folder.
    pub fn new(root: &Path, results: Option<&Path>, task: Task, settle: Duration) -> Self {
        let inside = results.and_then(|results| {
            let (root, results) = (real(root), real(results));
            let inside = results.strip_prefix(root).ok()?;
            (!inside.as_os_str().is_empty()).then(|| inside.to_path_buf())
        });
        Self {
            root: root.to_path_buf(),
            results: inside.map(|inside| root.join(inside)),
            task,
            settle,
            known: HashMap::new(),
        }
    }

    /// Looks at the folder as it is `now`; an error when it cannot be read at all, what is
    /// known of it kept: a drive that comes back brings no new file.
    pub fn look(&mut self, now: Instant) -> io::Result<Landed> {
        std::fs::read_dir(&self.root)?;
        let root = self.root.display().to_string();
        let mut landed = Landed::default();
        let mut ready = Vec::new();
        for path in kalamu_media::expand(vec![root], self.task).paths {
            if self.is_left_out(Path::new(&path)) {
                continue;
            }
            let Ok(metadata) = std::fs::metadata(&path) else {
                // Gone since it was listed, or listed with its name's bytes replaced.
                if path.contains(char::REPLACEMENT_CHARACTER) && !self.known.contains_key(&path) {
                    self.know(path.clone(), None, now);
                    landed.unnamed.push(path);
                }
                continue;
            };
            let stamp = Stamp::of(&metadata);
            let Some(known) = self.known.get_mut(&path) else {
                self.know(path, Some(stamp), now);
                continue;
            };
            let as_before = if known.taken {
                stamp.still(known.stamp)
            } else {
                stamp == known.stamp
            };
            if !as_before {
                self.know(path, Some(stamp), now);
                continue;
            }
            let stood = now.saturating_duration_since(known.since);
            if known.taken || stood < self.settle || (stood < PATIENCE && !is_whole(&path, stamp)) {
                continue;
            }
            ready.push((stamp.modified_ms, path));
        }
        ready.sort();
        landed.ready = ready.into_iter().map(|(_, path)| path).collect();
        Ok(landed)
    }

    /// Hands `paths` over, or leaves them: not ready again unless they change.
    pub fn take<'a>(&mut self, paths: impl IntoIterator<Item = &'a String>) {
        for path in paths {
            if let Some(known) = self.known.get_mut(path) {
                known.taken = true;
            }
        }
    }

    /// Leaves every file there now, and says how many.
    pub fn leave_all(&mut self) -> usize {
        self.known.values_mut().for_each(|known| known.taken = true);
        self.known.len()
    }

    /// How many files stand there that were neither handed over nor left.
    pub fn waiting(&self) -> usize {
        self.known
            .iter()
            .filter(|(path, known)| !known.taken && Path::new(path).exists())
            .count()
    }

    fn know(&mut self, path: String, stamp: Option<Stamp>, since: Instant) {
        let known = Known {
            stamp: stamp.unwrap_or(Stamp {
                size: 0,
                modified_ms: None,
            }),
            since,
            taken: stamp.is_none(),
        };
        self.known.insert(path, known);
    }

    /// Whether the file at `path` is none of the researcher's: hidden, or in a hidden folder,
    /// as a program's half-written files are; Word's own beside a document open in it; a result
    /// in the folder of its own.
    fn is_left_out(&self, path: &Path) -> bool {
        let inside = path.strip_prefix(&self.root).unwrap_or(path);
        inside.components().any(|part| {
            let part = part.as_os_str().to_string_lossy();
            part.starts_with('.') || part.starts_with("~$")
        }) || self.results.as_ref().is_some_and(|r| path.starts_with(r))
    }
}

/// Whether a file holds something and can be opened for reading with no writer holding it open.
///
/// On Windows, `std::fs::File::open` shares write access by default (`FILE_SHARE_WRITE`), so it
/// succeeds even while Explorer, a scanner driver or another program is still writing the file.
/// Asking for `FILE_SHARE_READ` alone (`1`) fails with a sharing violation while any writer holds
/// the file open, while still letting other readers read it.
fn is_whole(path: &str, stamp: Stamp) -> bool {
    if stamp.size == 0 {
        return false;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_SHARE_READ: u32 = 1;
        std::fs::OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ)
            .open(path)
            .is_ok()
    }
    #[cfg(not(windows))]
    {
        std::fs::File::open(path).is_ok()
    }
}

/// `path` with its links followed, as far as it exists.
fn real(path: &Path) -> PathBuf {
    if let Ok(real) = path.canonicalize() {
        return real;
    }
    match (path.parent(), path.file_name()) {
        (Some(parent), Some(name)) => real(parent).join(name),
        _ => path.to_path_buf(),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::fs::FileTimes;
    use std::time::SystemTime;

    use super::*;

    const SETTLE: Duration = Duration::from_secs(5);
    const SECOND: Duration = Duration::from_secs(1);

    struct Drive {
        dir: tempfile::TempDir,
        now: Instant,
    }

    impl Drive {
        fn new() -> Self {
            Self {
                dir: tempfile::tempdir().unwrap(),
                now: Instant::now(),
            }
        }

        fn folder(&self) -> Folder {
            Folder::new(self.dir.path(), None, Task::TextExtraction, SETTLE)
        }

        fn write(&self, name: &str, content: &str) -> PathBuf {
            let path = self.dir.path().join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, content).unwrap();
            path
        }

        fn date(&self, path: &Path, date: SystemTime) {
            let file = std::fs::File::options().write(true).open(path).unwrap();
            file.set_times(FileTimes::new().set_modified(date)).unwrap();
        }

        /// The names ready `after` the last look, handed over.
        fn ready(&mut self, folder: &mut Folder, after: Duration) -> Vec<String> {
            self.now += after;
            let landed = folder.look(self.now).unwrap();
            folder.take(&landed.ready);
            let name = |path: &String| {
                let path = Path::new(path).strip_prefix(self.dir.path()).unwrap();
                path.display().to_string().replace('\\', "/")
            };
            landed.ready.iter().map(name).collect()
        }
    }

    #[test]
    fn a_file_is_ready_once_and_only_when_it_has_stayed_as_it_is() {
        let mut drive = Drive::new();
        let mut folder = drive.folder();
        drive.write("scan.pdf", "half");
        assert!(drive.ready(&mut folder, SECOND).is_empty());
        // Still being written.
        drive.write("scan.pdf", "half, and half");
        assert!(drive.ready(&mut folder, SETTLE).is_empty());
        assert!(drive.ready(&mut folder, SETTLE - SECOND).is_empty());
        assert_eq!(folder.waiting(), 1);
        assert_eq!(drive.ready(&mut folder, SECOND), ["scan.pdf"]);
        assert!(drive.ready(&mut folder, SETTLE).is_empty());
        assert_eq!(folder.waiting(), 0);
        // Scanned again under the same name.
        drive.write("scan.pdf", "another page");
        assert!(drive.ready(&mut folder, SECOND).is_empty());
        assert_eq!(drive.ready(&mut folder, SETTLE), ["scan.pdf"]);
    }

    #[test]
    fn what_was_there_is_left_until_it_changes() {
        let mut drive = Drive::new();
        let mut folder = drive.folder();
        let old = drive.write("old.pdf", "old");
        drive.write("box 2/older.pdf", "older");
        folder.look(drive.now).unwrap();
        assert_eq!(folder.leave_all(), 2);
        drive.write("new.pdf", "new");
        assert!(drive.ready(&mut folder, SECOND).is_empty());
        assert_eq!(drive.ready(&mut folder, SETTLE), ["new.pdf"]);
        // A USB drive gives its date otherwise, after the clocks changed or to the second.
        let date = std::fs::metadata(&old).unwrap().modified().unwrap();
        for apart in [SECOND, SECOND * 3601] {
            drive.date(&old, date - apart);
            assert!(drive.ready(&mut folder, SETTLE).is_empty(), "{apart:?}");
            assert_eq!(folder.waiting(), 0, "{apart:?}");
        }
        drive.date(&old, date - SECOND * 60);
        drive.ready(&mut folder, SECOND);
        assert_eq!(drive.ready(&mut folder, SETTLE), ["old.pdf"]);
    }

    /// Scans of a pile are read in the order they were made, whatever their names.
    #[test]
    fn the_oldest_change_comes_first() {
        let mut drive = Drive::new();
        let mut folder = drive.folder();
        let made = SystemTime::now() - Duration::from_secs(600);
        for (n, name) in ["c.pdf", "a.pdf", "b.pdf"].iter().enumerate() {
            let path = drive.write(name, "page");
            drive.date(&path, made + SECOND * 10 * u32::try_from(n).unwrap());
        }
        drive.ready(&mut folder, SECOND);
        let ready = drive.ready(&mut folder, SETTLE);
        assert_eq!(ready, ["c.pdf", "a.pdf", "b.pdf"]);
    }

    #[test]
    fn what_is_not_the_researchers_is_left_out() {
        let mut drive = Drive::new();
        let results = drive.dir.path().join("read").join("box 1");
        let mut folder = Folder::new(
            drive.dir.path(),
            Some(&results),
            Task::Translation,
            Duration::ZERO,
        );
        for name in [
            "letter.docx",
            "~$letter.docx",
            ".letter.docx",
            ".sync/letter.docx",
            "read/box 1/letter.translated.fr.docx",
            "read/letter.docx",
            "photo.jpg",
        ] {
            drive.write(name, "text");
        }
        drive.ready(&mut folder, SECOND);
        let mut ready = drive.ready(&mut folder, SECOND);
        ready.sort();
        assert_eq!(ready, ["letter.docx", "read/letter.docx"]);
        // Results beside what they are written from, or in the folder itself: nothing to leave
        // out by its place.
        let same = Folder::new(
            drive.dir.path(),
            Some(drive.dir.path()),
            Task::Translation,
            SETTLE,
        );
        assert_eq!(same.results, None);
    }

    /// An empty file is one a scanner is about to fill; left empty, its reading says so.
    #[test]
    fn an_empty_file_is_given_a_minute() {
        let mut drive = Drive::new();
        let mut folder = drive.folder();
        drive.write("scan.pdf", "");
        assert!(drive.ready(&mut folder, SECOND).is_empty());
        assert!(drive.ready(&mut folder, SETTLE * 2).is_empty());
        assert_eq!(drive.ready(&mut folder, PATIENCE), ["scan.pdf"]);
    }

    /// A drive taken out and put back brings back the files it had, and no new one.
    #[test]
    fn a_folder_that_goes_and_comes_back_holds_nothing_new() {
        let mut drive = Drive::new();
        let mut folder = drive.folder();
        drive.write("scan.pdf", "page");
        drive.ready(&mut folder, SECOND);
        assert_eq!(drive.ready(&mut folder, SETTLE), ["scan.pdf"]);
        let (at, away) = (
            drive.dir.path().to_path_buf(),
            drive.dir.path().with_extension("away"),
        );
        std::fs::rename(&at, &away).unwrap();
        assert!(folder.look(drive.now + SETTLE).is_err());
        std::fs::rename(&away, &at).unwrap();
        assert!(drive.ready(&mut folder, SETTLE * 2).is_empty());
        assert_eq!(folder.waiting(), 0);
    }

    /// Linux keeps names as bytes; Kalamu keeps every path as text.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_name_that_is_not_utf_8_is_told_once() {
        use std::os::unix::ffi::OsStrExt;
        let drive = Drive::new();
        let mut folder = drive.folder();
        let name = std::ffi::OsStr::from_bytes(b"lettre \xe9crite.pdf");
        std::fs::write(drive.dir.path().join(name), "page").unwrap();
        let landed = folder.look(drive.now).unwrap();
        assert_eq!(landed.unnamed.len(), 1);
        assert_eq!(folder.look(drive.now).unwrap(), Landed::default());
        assert_eq!(folder.waiting(), 0);
    }

    /// On Windows, a file held open for writing with `FILE_SHARE_READ` (as Explorer copies and
    /// scanner drivers do) is still waited on rather than read half-written.
    #[cfg(windows)]
    #[test]
    fn a_file_still_open_for_writing_on_windows_waits_until_closed() {
        use std::io::Write;
        use std::os::windows::fs::OpenOptionsExt;

        const FILE_SHARE_READ: u32 = 1;
        let mut drive = Drive::new();
        let mut folder = drive.folder();
        let path = drive.dir.path().join("scan.pdf");
        let mut writer = std::fs::OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .share_mode(FILE_SHARE_READ)
            .open(&path)
            .unwrap();
        writer.write_all(b"partial page").unwrap();
        writer.flush().unwrap();

        assert!(drive.ready(&mut folder, SECOND).is_empty());
        assert!(drive.ready(&mut folder, SETTLE * 2).is_empty());
        drop(writer);
        assert_eq!(drive.ready(&mut folder, SECOND), ["scan.pdf"]);
    }
}
