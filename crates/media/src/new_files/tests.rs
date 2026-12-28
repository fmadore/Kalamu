#![allow(clippy::unwrap_used)]

use std::fs::FileTimes;
use std::path::PathBuf;
use std::time::{Duration, UNIX_EPOCH};

use kalamu_core::Timestamp;
use kalamu_core::fingerprint::sha256_hex;
use kalamu_core::new_files::{HeldFile, ProjectFolder, name_of};

use super::*;

const HOUR: i64 = 3_600_000;

/// A folder on the disk, and what a project holds of it.
struct Archive {
    dir: tempfile::TempDir,
    held: Vec<HeldFile>,
    stopped: Vec<ProjectFolder>,
    asked: bool,
    /// When its files were last changed: an hour ago.
    made: i64,
    /// When the project's were added: in an hour, since the disk says they were made now.
    added: i64,
}

impl Archive {
    fn new() -> Self {
        let now = Timestamp::now().0;
        Self {
            dir: tempfile::tempdir().unwrap(),
            held: Vec::new(),
            stopped: Vec::new(),
            asked: false,
            made: now - HOUR,
            added: now + HOUR,
        }
    }

    /// How long after the others a file must be changed to have come since.
    fn since(&self) -> i64 {
        self.added - self.made + 1_000
    }

    fn at(&self, name: &str) -> PathBuf {
        name.split('/')
            .fold(self.dir.path().into(), |p, n| p.join(n))
    }

    /// Writes a file last changed `after` milliseconds after the others.
    fn put(&self, name: &str, content: &str, after: i64) -> String {
        let path = self.at(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, content).unwrap();
        let date = UNIX_EPOCH + Duration::from_millis(u64::try_from(self.made + after).unwrap());
        let file = std::fs::File::options().write(true).open(&path).unwrap();
        file.set_times(FileTimes::new().set_modified(date)).unwrap();
        path.display().to_string()
    }

    /// Writes a file and gives it to the project.
    fn hold(&mut self, name: &str, content: &str) -> String {
        let path = self.put(name, content, 0);
        self.held.push(HeldFile {
            file_name: name_of(&path),
            path: path.clone(),
            sha256: sha256_hex(content.as_bytes()),
            size_bytes: content.len() as u64,
            modified_ms: Some(self.made),
            added_at: Timestamp(self.added),
        });
        path
    }

    fn look(&self, deep: bool, look: Look, seen: Vec<FolderFile>) -> LookedIn {
        self.look_as(deep, look, seen, Bounds::default())
    }

    fn look_within(&self, bounds: Bounds, look: Look) -> LookedIn {
        self.look_as(true, look, Vec::new(), bounds)
    }

    fn look_as(&self, deep: bool, look: Look, seen: Vec<FolderFile>, bounds: Bounds) -> LookedIn {
        let look = LookIn {
            folder: self.dir.path().display().to_string(),
            deep,
            look,
            added_at: self.held.iter().map(|h| h.added_at).max(),
        };
        let folders = ProjectFolders {
            stopped: self.stopped.clone(),
            ..ProjectFolders::default()
        };
        let ours = |path: &Path, names: &HashSet<&str>| {
            let stem = path.file_stem().unwrap().to_str().unwrap();
            names.contains(format!("{stem}.provenance.json").as_str())
        };
        let shared = Looking {
            folders: &folders,
            known: &Known::of(&self.held, seen),
            asked: self.asked,
            ours: &ours,
            data: &self.at("Kalamu Data"),
            bounds,
            stop: &StopSignal::default(),
        };
        look_in(&look, &shared, &mut |_| {}).unwrap()
    }
}

/// Where each file is, from the folder looked in, whatever the system.
fn names(files: &[NewFile]) -> Vec<String> {
    let name = |f: &NewFile| match f.within.as_str() {
        "" => f.file_name.clone(),
        within => format!("{}/{}", within.replace('\\', "/"), f.file_name),
    };
    files.iter().map(name).collect()
}

fn noted(looked: &LookedIn) -> Vec<(String, bool, bool)> {
    let note = |f: &FolderFile| (name_of(&f.path), f.sha256.is_some(), f.left_out);
    looked.noted.iter().map(note).collect()
}

#[test]
fn files_come_since_are_new_and_those_the_project_holds_are_not() {
    let mut archive = Archive::new();
    archive.hold("page 1.jpg", "the first page");
    archive.hold("page 2.jpg", "the second");
    archive.put("page 3.jpg", "the third page, longer", 0);
    archive.put("day 2/page 4.jpg", "the fourth, longer still", 0);
    // Of no kind Kalamu reads, a program's, and one a scanner is about to fill.
    archive.put("notes.xyz", "x", 0);
    archive.put(".page 5.jpg", "half", 0);
    archive.put("~$letter.docx", "Word's", 0);
    archive.put(".sync/page 6.jpg", "a program's copy", 0);
    archive.put("page 7.jpg", "", 0);

    let looked = archive.look(true, Look::Again, Vec::new());
    assert_eq!(names(&looked.new), ["page 3.jpg", "day 2/page 4.jpg"]);
    assert!(looked.left_out.is_empty() && looked.noted.is_empty());
    assert_eq!(looked.new[0].kind, InputKind::Image);
    assert_eq!(looked.new[0].modified_ms, Some(archive.made));
    // Known only from the documents it gave: its own files alone.
    let looked = archive.look(false, Look::Again, Vec::new());
    assert_eq!(names(&looked.new), ["page 3.jpg"]);
}

#[test]
fn a_file_renamed_or_moved_is_not_new() {
    let mut archive = Archive::new();
    archive.hold("page 1.jpg", "the first page");
    archive.hold("page 2.jpg", "the second");
    std::fs::create_dir(archive.at("sorted")).unwrap();
    std::fs::rename(archive.at("page 1.jpg"), archive.at("sorted/page 1.jpg")).unwrap();
    std::fs::rename(archive.at("page 2.jpg"), archive.at("Lettre.jpg")).unwrap();
    // As large as the first page, and another.
    archive.put("other.jpg", "another page..", 0);

    let looked = archive.look(true, Look::Again, Vec::new());
    assert_eq!(names(&looked.new), ["other.jpg"]);
    // Moved, it is known by its name, size and date; only the others were read.
    let read = [
        ("Lettre.jpg".to_string(), true, false),
        ("other.jpg".to_string(), true, false),
    ];
    assert_eq!(noted(&looked), read);
    // Kept, neither is read again.
    let again = archive.look(true, Look::Again, looked.noted);
    assert_eq!(names(&again.new), ["other.jpg"]);
    assert!(again.noted.is_empty());
}

#[test]
fn what_was_there_at_the_first_look_is_left_out() {
    let mut archive = Archive::new();
    archive.hold("page 1.jpg", "the first page");
    archive.hold("page 2.jpg", "the second");
    archive.put("blurred.jpg", "not taken", 1_000);
    archive.put("page 3.jpg", "come after the others", archive.since());
    let looked = archive.look(false, Look::Guessed, Vec::new());
    assert_eq!(names(&looked.new), ["page 3.jpg"]);
    assert_eq!(noted(&looked), [("blurred.jpg".to_string(), false, true)]);
    assert!(looked.left_out.is_empty());

    // It stays out once changed, renamed or moved, and is shown when asked for.
    let seen = looked.noted;
    let blurred = archive.at("blurred.jpg");
    std::fs::rename(&blurred, archive.at("IMG_0007.jpg")).unwrap();
    let looked = archive.look(false, Look::Again, seen.clone());
    assert_eq!(names(&looked.new), ["page 3.jpg"]);
    archive.asked = true;
    let looked = archive.look(false, Look::Again, seen);
    assert_eq!(names(&looked.left_out), ["IMG_0007.jpg"]);
}

/// Shown when asked for, what was left out is read when it could be a file the project holds:
/// one renamed before Kalamu ever looked.
#[test]
fn a_file_left_out_is_not_shown_when_the_project_holds_it() {
    let mut archive = Archive::new();
    archive.asked = true;
    archive.hold("page 1.jpg", "the first page");
    archive.hold("page 2.jpg", "the second");
    archive.put("copy.jpg", "the first page", 5);
    archive.put("blurred.jpg", "not taken", 5);
    let looked = archive.look(false, Look::Guessed, Vec::new());
    assert!(looked.new.is_empty());
    assert_eq!(names(&looked.left_out), ["blurred.jpg"]);
    let kept = [
        ("blurred.jpg".to_string(), false, true),
        ("copy.jpg".to_string(), true, true),
    ];
    assert_eq!(noted(&looked), kept);
}

#[test]
fn a_folder_of_which_the_project_holds_little_is_not_its_own() {
    let mut archive = Archive::new();
    archive.hold("page 1.jpg", "the first page");
    archive.hold("page 2.jpg", "the second");
    for n in 0..3 {
        archive.put(&format!("invoice {n}.pdf"), "x", 0);
    }
    let looked = archive.look(false, Look::Guessed, Vec::new());
    assert!(looked.not_the_projects);
    assert!(looked.new.is_empty() && looked.noted.is_empty());
    // What came since does not count against it, nor what Kalamu wrote.
    let mut archive = Archive::new();
    archive.hold("page 1.jpg", "the first page");
    archive.hold("page 2.jpg", "the second");
    for n in 0..3 {
        let name = format!("page {}.jpg", n + 3);
        archive.put(&name, "come since then", archive.since());
        archive.put(&format!("result {n}.txt"), "written", 0);
        archive.put(&format!("result {n}.provenance.json"), "{}", 0);
    }
    let looked = archive.look(false, Look::Guessed, Vec::new());
    assert!(!looked.not_the_projects);
    assert_eq!(looked.new.len(), 3);
    // What Kalamu wrote is left out for good, and not asked about again.
    let written = ["result 0.txt", "result 1.txt", "result 2.txt"];
    assert_eq!(
        noted(&looked),
        written.map(|name| (name.into(), false, true))
    );
    for n in 0..3 {
        std::fs::remove_file(archive.at(&format!("result {n}.provenance.json"))).unwrap();
    }
    let looked = archive.look(false, Look::Again, looked.noted);
    assert_eq!(looked.new.len(), 3);
    assert!(looked.noted.is_empty());
}

/// A copy keeps the date its original was last changed: where the system says when a file was
/// made, photographs copied into the folder after the project's are new all the same.
#[test]
fn a_file_copied_in_since_is_new_whatever_its_date() {
    let mut archive = Archive::new();
    archive.added = archive.made + HOUR / 2;
    archive.hold("page 1.jpg", "the first page");
    archive.hold("page 2.jpg", "the second");
    let copy = archive.put("page 3.jpg", "taken before, copied after", 0);
    let made = std::fs::metadata(copy).unwrap().created().ok();
    let said = made
        .and_then(crate::since_1970)
        .is_some_and(|m| m > archive.added);
    let looked = archive.look(false, Look::Guessed, Vec::new());
    assert_eq!(looked.new.len(), usize::from(said));
    assert_eq!(looked.noted.len(), usize::from(!said));
}

#[test]
fn a_folder_stopped_and_kalamu_s_own_are_not_gone_into() {
    let mut archive = Archive::new();
    archive.hold("page 1.jpg", "the first page");
    archive.put("receipts/taxi.pdf", "x", 0);
    archive.put("Kalamu Data/originals/scan.jpg", "x", 0);
    archive.put("day 2/page 2.jpg", "x", 0);
    archive.stopped.push(ProjectFolder {
        folder: archive.at("Receipts").display().to_string(),
        deep: true,
        followed: false,
        looked_at: None,
    });
    let looked = archive.look(true, Look::Again, Vec::new());
    assert_eq!(names(&looked.new), ["day 2/page 2.jpg"]);
}

#[test]
fn a_folder_too_large_is_looked_through_in_part_and_says_so() {
    let mut archive = Archive::new();
    archive.hold("page 1.jpg", "the first page");
    for n in 2..6 {
        archive.put(&format!("page {n}.jpg"), "another page", 0);
    }
    let looked = archive.look_within(
        Bounds {
            depth: 12,
            files: 3,
        },
        Look::Again,
    );
    assert_eq!(names(&looked.new), ["page 2.jpg", "page 3.jpg"]);
    assert!(looked.cut_short && !looked.stopped);
    let looked = archive.look_within(
        Bounds {
            depth: 12,
            files: 5,
        },
        Look::Again,
    );
    assert!(looked.new.len() == 4 && !looked.cut_short);
}

/// Linux keeps names as bytes; Kalamu keeps every path as text.
#[cfg(target_os = "linux")]
#[test]
fn a_name_that_is_not_utf_8_is_passed_over() {
    use std::os::unix::ffi::OsStrExt;
    let archive = Archive::new();
    let name = std::ffi::OsStr::from_bytes(b"lettre \xe9crite.pdf");
    std::fs::write(archive.dir.path().join(name), "page").unwrap();
    assert!(archive.look(true, Look::Again, Vec::new()).new.is_empty());
}

#[test]
fn a_look_stopped_while_reading_says_so() {
    let mut archive = Archive::new();
    archive.hold("page 1.jpg", "the first page");
    archive.put("other.jpg", "another page..", 0);
    let stop = StopSignal::default();
    let look = LookIn {
        folder: archive.dir.path().display().to_string(),
        deep: true,
        look: Look::Again,
        added_at: None,
    };
    let shared = Looking {
        folders: &ProjectFolders::default(),
        known: &Known::of(&archive.held, Vec::new()),
        asked: false,
        ours: &|_, _| false,
        data: Path::new("elsewhere"),
        bounds: Bounds::default(),
        stop: &stop,
    };
    // Raised once the folder is listed, before its files are read.
    let looked = look_in(&look, &shared, &mut |_| stop.stop()).unwrap();
    assert!(looked.stopped && looked.new.is_empty());
}
