//! The data folder measured, and moved: copied, checked, switched at the next launch; and every
//! way a move can be cut short leaving the old folder in use (#288).

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use crate::pointer;
use crate::*;

/// The databases copied as plain files, and a check that fails when asked to; what each was
/// asked to relocate, in order.
struct Plain {
    broken: AtomicBool,
    relocated: std::sync::Mutex<Vec<(String, PathBuf, PathBuf)>>,
}

impl Plain {
    fn new() -> Self {
        Self {
            broken: AtomicBool::new(false),
            relocated: std::sync::Mutex::new(Vec::new()),
        }
    }
}

impl Databases for Plain {
    fn copy(&self, from: &Path, to: &Path) -> Result<(), String> {
        std::fs::copy(from, to)
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
    fn check(&self, _path: &Path) -> Result<(), String> {
        if self.broken.load(Ordering::SeqCst) {
            Err("database disk image is malformed".into())
        } else {
            Ok(())
        }
    }
    fn relocate(&self, name: &str, path: &Path, from: &Path, to: &Path) -> Result<(), String> {
        // Asked of the copy, never of the database in use.
        assert!(path.starts_with(to), "{path:?}");
        self.relocated.lock().unwrap().push((
            name.to_string(),
            from.to_path_buf(),
            to.to_path_buf(),
        ));
        Ok(())
    }
}

static FREE: AtomicU64 = AtomicU64::new(u64::MAX);

fn free(_: &Path) -> std::io::Result<u64> {
    Ok(FREE.load(Ordering::SeqCst))
}

/// A computer's places: the usual data folder with a few of each part, the pointer beside it,
/// and another disk to move to.
struct Computer {
    _root: tempfile::TempDir,
    default: PathBuf,
    pointer: PathBuf,
    elsewhere: PathBuf,
}

fn write(path: &Path, bytes: &[u8]) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, bytes).unwrap();
}

impl Computer {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let local = root.path().join("AppData").join("Local");
        let default = local.join("Kalamu Data");
        write(&default.join("jobs.sqlite"), b"SQLite format 3\0jobs");
        write(&default.join("jobs.sqlite-wal"), b"log");
        write(&default.join("search.sqlite"), b"SQLite format 3\0search");
        write(&default.join("settings.json"), b"{\"theme\":\"dark\"}");
        write(&default.join("presets").join("letters.json"), b"{}");
        write(
            &default.join("ocr-models").join("model.gguf"),
            &vec![7u8; 3 << 20],
        );
        write(
            &default.join("originals").join("p1").join("scan.tif"),
            &vec![1u8; 70_000],
        );
        write(&default.join("snapshots").join("abc.txt"), b"frozen text");
        write(
            &default
                .join("libraries")
                .join("5be1c0d2a9e3f417")
                .join("0001.jpg"),
            &vec![2u8; 9_000],
        );
        write(
            &default
                .join("backups")
                .join("jobs-daily-2026-11-27-101010.sqlite"),
            b"copy",
        );
        write(&default.join("logs").join("kalamu.log"), b"a log line");
        write(&default.join("listening").join("piece.ogg"), b"sound");
        write(&default.join("kalamu-ipc.json"), b"{\"token\":\"secret\"}");
        write(&default.join(LOCK), b"");
        write(
            &default.join("EBWebView").join("Default").join("Cookies"),
            b"webview",
        );
        let elsewhere = root.path().join("D");
        std::fs::create_dir_all(&elsewhere).unwrap();
        Self {
            pointer: pointer::beside(&default),
            default,
            elsewhere,
            _root: root,
        }
    }

    fn places<'a>(&'a self, current: &'a Path, left: &'a [String]) -> Places<'a> {
        Places {
            current,
            folder_name: "Kalamu Data",
            synced: &[],
            maybe_synced: &[],
            refused: &[],
            left_behind: left,
            free_space: free,
        }
    }

    fn launch(&self, databases: &Plain) -> Settled {
        at_launch(&self.default, &self.pointer, databases, &mut |_| true)
    }
}

fn webview() -> Vec<String> {
    vec!["EBWebView".to_string()]
}

fn plan_to(c: &Computer, chosen: &Path) -> Plan {
    let left = webview();
    plan(&c.places(&c.default, &left), chosen).unwrap()
}

fn copied_all(plan: &Plan) -> Request {
    copy(plan, &AtomicBool::new(false), &mut |_| {}).unwrap()
}

#[test]
fn every_part_is_measured_from_the_folders_listings() {
    let c = Computer::new();
    // Tens of thousands of files are the measure's case: a few thousand here, in many folders.
    for folder in 0..40 {
        for file in 0..100 {
            write(
                &c.default
                    .join("snapshots")
                    .join(format!("{folder}"))
                    .join(format!("{file}.txt")),
                b"12345",
            );
        }
    }
    let outside_logs = c.elsewhere.join("Logs");
    write(&outside_logs.join("kalamu.log"), b"0123456789");
    let measured = measure(&c.default, Some(&outside_logs));
    let of = |part: Part| {
        measured
            .parts
            .iter()
            .find(|p| p.part == part)
            .cloned()
            .unwrap()
    };
    assert_eq!(of(Part::Models).bytes, 3 << 20);
    assert_eq!(of(Part::Frozen).files, 4_001);
    assert_eq!(of(Part::Frozen).bytes, 4_000 * 5 + 11);
    assert_eq!(of(Part::JobDatabase).files, 2, "the database and its log");
    assert_eq!(of(Part::SearchIndex).files, 1);
    assert_eq!(of(Part::Logs).files, 2, "inside the folder and apart");
    assert_eq!(of(Part::Working).bytes, 5);
    assert_eq!(of(Part::SafetyCopies).files, 1);
    assert_eq!(of(Part::Originals).bytes, 70_000);
    assert_eq!(of(Part::Libraries).bytes, 9_000);
    assert_eq!(
        of(Part::Other).files,
        5,
        "the settings, a prompt, the open app's two files and the window's"
    );
    assert_eq!(measured.parts[0].part, Part::Models, "largest first");
    assert_eq!(
        measured.bytes,
        measured.parts.iter().map(|p| p.bytes).sum::<u64>()
    );
    assert_eq!(measured.unreadable, 0);
}

/// The measure of a folder as large as a researcher's can grow: 30,000 files in 300 folders.
/// Run by hand (`cargo test -p kalamu-storage -- --ignored`); the decision records the time.
#[test]
#[ignore]
fn tens_of_thousands_of_files_are_measured_in_a_moment() {
    let c = Computer::new();
    for folder in 0..300 {
        let dir = c.default.join("originals").join(format!("p{folder}"));
        std::fs::create_dir_all(&dir).unwrap();
        for file in 0..100 {
            std::fs::write(dir.join(format!("{file}.tif")), b"0123456789").unwrap();
        }
    }
    let started = std::time::Instant::now();
    let measured = measure(&c.default, None);
    let took = started.elapsed();
    eprintln!("measured {} files in {took:?}", measured.files);
    assert!(measured.files > 30_000);
    assert!(took < std::time::Duration::from_secs(10), "{took:?}");
}

#[test]
fn a_move_is_copied_checked_and_switched_at_the_next_launch() {
    let c = Computer::new();
    let plan = plan_to(&c, &c.elsewhere);
    let to = c.elsewhere.join("Kalamu Data");
    assert_eq!(plan.to, to);
    let request = copied_all(&plan);
    assert_eq!(waiting(&c.default), Some(request));
    // Copied and checked, but not in use until the next launch; the databases not yet copied.
    assert!(to.join("ocr-models").join("model.gguf").is_file());
    assert!(!to.join("jobs.sqlite").exists());
    assert!(!c.pointer.exists());

    let databases = Plain::new();
    let settled = c.launch(&databases);
    assert_eq!(
        settled.switch,
        Switch::Moved {
            from: c.default.clone(),
            to: to.clone()
        }
    );
    assert_eq!(settled.folder, to);
    assert_eq!(settled.previous.as_deref(), Some(c.default.as_path()));
    // Each database copied had the paths it keeps of the old folder pointed at the new one.
    let relocated = databases.relocated.lock().unwrap().clone();
    assert!(
        relocated
            .iter()
            .any(|(name, from, into)| name == "jobs.sqlite" && from == &c.default && into == &to),
        "{relocated:?}"
    );
    for rel in [
        "jobs.sqlite",
        "search.sqlite",
        "settings.json",
        "presets/letters.json",
        "originals/p1/scan.tif",
        "snapshots/abc.txt",
        "backups/jobs-daily-2026-11-27-101010.sqlite",
    ] {
        assert_eq!(
            std::fs::read(to.join(rel)).unwrap(),
            std::fs::read(c.default.join(rel)).unwrap(),
            "{rel}"
        );
    }
    // Left behind: the logs, working files, the window's own data, a database's log (in the
    // copy SQLite made).
    for rel in [
        "logs",
        "listening",
        "EBWebView",
        "jobs.sqlite-wal",
        "kalamu-ipc.json",
        REQUEST,
        LOCK,
    ] {
        assert!(!to.join(rel).exists(), "{rel}");
    }
    // The old folder is left whole, saying it is no longer used.
    assert!(c.default.join("jobs.sqlite").is_file());
    assert!(c.default.join(MOVED_NOTE).is_file());
    assert!(!c.default.join(REQUEST).exists());

    // Every later launch reads the pointer.
    let again = c.launch(&databases);
    assert_eq!(again.folder, to);
    assert_eq!(again.switch, Switch::None);
}

#[test]
fn a_copy_stopped_half_way_leaves_the_old_folder_in_use() {
    let c = Computer::new();
    let plan = plan_to(&c, &c.elsewhere);
    let stop = AtomicBool::new(false);
    let stopped = copy(&plan, &stop, &mut |p| {
        if p.bytes > (1 << 20) {
            stop.store(true, Ordering::SeqCst);
        }
    });
    assert!(matches!(stopped, Err(MoveError::Stopped)), "{stopped:?}");
    assert!(!plan.to.exists(), "the half copy is removed");
    assert_eq!(waiting(&c.default), None);
    let settled = c.launch(&Plain::new());
    assert_eq!(settled.folder, c.default);
    assert_eq!(settled.switch, Switch::None);
}

#[test]
fn a_switch_that_fails_half_way_leaves_the_old_folder_in_use() {
    let c = Computer::new();
    let plan = plan_to(&c, &c.elsewhere);
    copied_all(&plan);
    let databases = Plain::new();
    databases.broken.store(true, Ordering::SeqCst);

    let settled = c.launch(&databases);
    assert_eq!(settled.folder, c.default);
    assert!(
        matches!(&settled.switch, Switch::Failed { to, reason } if *to == plan.to && reason.contains("malformed")),
        "{:?}",
        settled.switch
    );
    assert!(!c.pointer.exists(), "the pointer is written last, so never");
    assert!(!plan.to.exists(), "the copy, not in use, is removed");
    assert_eq!(
        failed(&c.default).map(|(to, _)| to),
        Some(plan.to.clone()),
        "Settings is told why"
    );
    // Tried once: the next launch uses the old folder, as before the move.
    databases.broken.store(false, Ordering::SeqCst);
    let next = c.launch(&databases);
    assert_eq!(next.folder, c.default);
    assert_eq!(next.switch, Switch::None);
}

#[test]
fn a_second_launch_while_kalamu_runs_switches_nothing() {
    let c = Computer::new();
    let plan = plan_to(&c, &c.elsewhere);
    copied_all(&plan);
    // Another Kalamu holds the folder in use: the request waits, the old folder stays in use.
    let mut asked = Vec::new();
    let settled = at_launch(&c.default, &c.pointer, &Plain::new(), &mut |folder| {
        asked.push(folder.to_path_buf());
        false
    });
    assert_eq!(asked, vec![c.default.clone()]);
    assert_eq!(settled.folder, c.default);
    assert_eq!(settled.switch, Switch::None);
    assert!(waiting(&c.default).is_some(), "kept for a later launch");
    assert!(!c.pointer.exists());
    // Alone at the next launch: the switch is made.
    assert!(matches!(
        c.launch(&Plain::new()).switch,
        Switch::Moved { .. }
    ));
}

#[test]
fn a_pointer_cut_short_is_never_read() {
    let c = Computer::new();
    let to = c.elsewhere.join("Kalamu Data");
    std::fs::create_dir_all(&to).unwrap();
    write(&to.join(MARKER), b"{\"from\":\"x\"}");
    // A power cut while the pointer was written: its partial file only.
    let mut partial = c.pointer.as_os_str().to_owned();
    partial.push(".partial");
    std::fs::write(PathBuf::from(partial), b"{\"folder\":").unwrap();
    assert_eq!(c.launch(&Plain::new()).folder, c.default);
    // A pointer that cannot be read is no pointer.
    std::fs::write(&c.pointer, b"not json").unwrap();
    assert_eq!(c.launch(&Plain::new()).folder, c.default);
}

#[test]
fn what_changed_after_the_copy_is_brought_in_line_at_the_switch() {
    let c = Computer::new();
    let plan = plan_to(&c, &c.elsewhere);
    copied_all(&plan);
    // Kalamu ran on meanwhile: a setting changed, a text frozen, a project's original deleted.
    std::thread::sleep(std::time::Duration::from_millis(20));
    write(
        &c.default.join("settings.json"),
        b"{\"theme\":\"light\",\"more\":1}",
    );
    write(
        &c.default.join("snapshots").join("def.txt"),
        b"frozen later",
    );
    std::fs::remove_file(c.default.join("originals").join("p1").join("scan.tif")).unwrap();

    let settled = c.launch(&Plain::new());
    assert!(matches!(settled.switch, Switch::Moved { .. }));
    assert_eq!(
        std::fs::read(plan.to.join("settings.json")).unwrap(),
        b"{\"theme\":\"light\",\"more\":1}"
    );
    assert!(plan.to.join("snapshots").join("def.txt").is_file());
    assert!(
        !plan
            .to
            .join("originals")
            .join("p1")
            .join("scan.tif")
            .exists()
    );
}

#[test]
fn a_moved_folder_not_there_is_asked_about() {
    let c = Computer::new();
    let plan = plan_to(&c, &c.elsewhere);
    copied_all(&plan);
    c.launch(&Plain::new());
    // The disk unplugged.
    std::fs::remove_dir_all(&plan.to).unwrap();
    let settled = c.launch(&Plain::new());
    assert_eq!(settled.folder, c.default);
    assert_eq!(settled.switch, Switch::Missing { folder: plan.to });
}

#[test]
fn moving_back_to_the_usual_folder_removes_the_pointer() {
    let c = Computer::new();
    let plan = plan_to(&c, &c.elsewhere);
    copied_all(&plan);
    c.launch(&Plain::new());
    assert!(c.pointer.exists());
    // The researcher removed the old folder, then moves back.
    std::fs::remove_dir_all(&c.default).unwrap();
    let left = webview();
    let back = crate::plan(&c.places(&plan.to, &left), c.default.parent().unwrap()).unwrap();
    assert_eq!(back.to, c.default);
    copied_all(&back);
    let settled = c.launch(&Plain::new());
    assert_eq!(settled.folder, c.default);
    assert_eq!(settled.previous, None);
    assert!(!c.pointer.exists());
    assert!(c.default.join("jobs.sqlite").is_file());
}

#[test]
fn the_folder_moved_from_is_refused_with_the_way_back_and_kept() {
    let c = Computer::new();
    let plan = plan_to(&c, &c.elsewhere);
    copied_all(&plan);
    c.launch(&Plain::new());
    assert!(c.default.join(MOVED_NOTE).is_file());
    // Back to the usual place while the old folder is there, left whole: refused, said apart
    // from any folder that holds files (#382).
    let left = webview();
    let usual = c.default.parent().unwrap();
    assert_eq!(
        crate::plan(&c.places(&plan.to, &left), usual),
        Err(Refusal::MovedFrom {
            folder: c.default.clone()
        })
    );
    // The old folder itself chosen, which would put the new folder inside it: the same.
    assert_eq!(
        crate::plan(&c.places(&plan.to, &left), &c.default),
        Err(Refusal::MovedFrom {
            folder: c.default.clone()
        })
    );
    // Renamed aside, as the refusal says: the same place is accepted, and the move goes back.
    let aside = usual.join("Kalamu Data (before the move)");
    std::fs::rename(&c.default, &aside).unwrap();
    let back = crate::plan(&c.places(&plan.to, &left), usual).unwrap();
    assert_eq!(back.to, c.default);
    copied_all(&back);
    let settled = c.launch(&Plain::new());
    assert_eq!(settled.folder, c.default);
    assert!(!c.pointer.exists());
    assert!(c.default.join("jobs.sqlite").is_file());
    // The folder set aside is never touched.
    assert!(aside.join(MOVED_NOTE).is_file());
    assert!(aside.join("jobs.sqlite").is_file());
}

#[test]
fn a_move_waiting_for_the_launch_can_be_cancelled() {
    let c = Computer::new();
    let plan = plan_to(&c, &c.elsewhere);
    copied_all(&plan);
    cancel(&c.default).unwrap();
    assert_eq!(waiting(&c.default), None);
    assert!(!plan.to.exists());
    assert_eq!(c.launch(&Plain::new()).folder, c.default);
}

#[test]
fn destinations_that_would_lose_or_damage_data_are_refused() {
    let c = Computer::new();
    let left = webview();
    let places = c.places(&c.default, &left);
    let refused = |chosen: &Path| plan(&places, chosen).unwrap_err();

    assert_eq!(refused(Path::new("relative")), Refusal::NotAbsolute);
    assert_eq!(refused(c.default.parent().unwrap()), Refusal::Same);
    assert_eq!(refused(&c.default.join("presets")), Refusal::InsideCurrent);
    let synced = |chosen: PathBuf| match refused(&chosen) {
        Refusal::Synced { service } => service,
        other => panic!("{other:?}"),
    };
    assert_eq!(
        synced(c.elsewhere.join("OneDrive - Université")),
        Some("OneDrive".into())
    );
    assert_eq!(
        synced(c.elsewhere.join("Dropbox").join("Thèse")),
        Some("Dropbox".into())
    );
    assert_eq!(
        synced(
            c.elsewhere
                .join("Library")
                .join("CloudStorage")
                .join("GoogleDrive-a")
        ),
        None
    );
    assert_eq!(
        synced(c.elsewhere.join("Library").join("Mobile Documents")),
        Some("iCloud Drive".into())
    );
    write(
        &c.elsewhere.join("Kalamu Data").join("other.txt"),
        b"someone's",
    );
    assert!(matches!(refused(&c.elsewhere), Refusal::NotEmpty { .. }));

    // A folder the system names as synced, one the store's package redirects, and one iCloud
    // may sync, which is said but allowed.
    let known = [c.elsewhere.join("Work")];
    let redirected = [c.elsewhere.join("Roaming")];
    let maybe = [(c.elsewhere.join("Documents"), "iCloud Drive".to_string())];
    let wider = Places {
        synced: &known,
        refused: &redirected,
        maybe_synced: &maybe,
        ..c.places(&c.default, &left)
    };
    assert!(matches!(
        plan(&wider, &c.elsewhere.join("Work")),
        Err(Refusal::Synced { .. })
    ));
    assert_eq!(
        plan(&wider, &c.elsewhere.join("Roaming")),
        Err(Refusal::Redirected)
    );
    let warned = plan(&wider, &c.elsewhere.join("Documents")).unwrap();
    assert_eq!(warned.warning.as_deref(), Some("iCloud Drive"));
}

#[test]
fn a_disk_without_room_for_the_copy_and_a_gigabyte_is_refused() {
    let c = Computer::new();
    let left = webview();
    let tight = |_: &Path| Ok(1u64 << 30);
    let places = Places {
        free_space: tight,
        ..c.places(&c.default, &left)
    };
    match plan(&places, &c.elsewhere) {
        Err(Refusal::TooLittleRoom { needed, free }) => {
            assert_eq!(free, 1 << 30);
            assert!(needed > 1 << 30);
        }
        other => panic!("{other:?}"),
    }
}

/// A folder of the data folder that cannot be listed is never left behind in silence: the move
/// is refused before it is asked about, during the copy and at the switch, each naming it.
#[cfg(unix)]
#[test]
fn a_folder_that_cannot_be_listed_stops_a_move() {
    use std::os::unix::fs::PermissionsExt;
    let c = Computer::new();
    let closed = c.default.join("originals").join("p1");
    let bits = |mode| {
        std::fs::set_permissions(&closed, std::fs::Permissions::from_mode(mode)).unwrap();
    };
    let ready = plan_to(&c, &c.elsewhere);
    let go = AtomicBool::new(false);

    bits(0o000);
    // The system's administrator lists every folder: a folder that is not there stands for it.
    let everything = std::fs::read_dir(&closed).is_ok();
    if everything {
        bits(0o755);
        let gone = c.elsewhere.join("gone");
        let left = webview();
        let refused = plan(&c.places(&gone, &left), &c.elsewhere);
        assert!(
            matches!(&refused, Err(Refusal::Unreadable { path, .. }) if *path == gone),
            "{refused:?}"
        );
        let missing = Plan {
            from: gone.clone(),
            ..ready
        };
        assert!(copy(&missing, &go, &mut |_| {}).is_err());
        return;
    }
    let left = webview();
    let refused = plan(&c.places(&c.default, &left), &c.elsewhere);
    assert!(
        matches!(&refused, Err(Refusal::Unreadable { path, .. }) if *path == closed),
        "{refused:?}"
    );
    let failed = copy(&ready, &go, &mut |_| {}).unwrap_err();
    assert!(failed.to_string().contains("p1"), "{failed}");
    assert!(!ready.to.exists());

    // Closed once the copy was made: the switch fails and the folder in use stays.
    bits(0o755);
    copy(&ready, &go, &mut |_| {}).unwrap();
    bits(0o000);
    let launched = c.launch(&Plain::new()).switch;
    bits(0o755);
    assert!(
        matches!(&launched, Switch::Failed { reason, .. } if reason.contains("p1")),
        "{launched:?}"
    );
}

#[test]
fn a_full_disk_during_the_copy_is_told_by_its_kind() {
    let full = MoveError::io(
        Path::new("x"),
        std::io::Error::from(std::io::ErrorKind::StorageFull),
    );
    assert!(matches!(full, MoveError::DiskFull));
}

/// The copies for listening are removed with what they took, and nothing else; a second clear
/// finds nothing.
#[test]
fn the_copies_for_listening_are_cleared_alone() {
    let root = tempfile::tempdir().unwrap();
    let listening = root.path().join("listening");
    write(&listening.join("job").join("piece.wav"), &[0; 300]);
    write(&root.path().join("jobs.sqlite"), b"db");
    assert_eq!(clear_listening(&listening).unwrap(), 300);
    assert!(!listening.exists());
    assert!(root.path().join("jobs.sqlite").exists());
    assert_eq!(clear_listening(&listening).unwrap(), 0);
}
