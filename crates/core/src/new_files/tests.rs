use super::*;

/// A path as this system writes one.
fn on_disk(path: &str) -> String {
    if cfg!(windows) {
        format!("C:{}", path.replace('/', "\\"))
    } else {
        path.into()
    }
}

fn held(path: &str, sha256: &str, size: u64, added: i64) -> HeldFile {
    let path = on_disk(path);
    HeldFile {
        file_name: name_of(&path),
        path,
        sha256: sha256.into(),
        size_bytes: size,
        modified_ms: Some(1_000),
        added_at: Timestamp(added),
    }
}

fn said(folder: &str, deep: bool, followed: bool, looked_at: Option<i64>) -> ProjectFolder {
    ProjectFolder {
        folder: on_disk(folder),
        deep,
        followed,
        looked_at: looked_at.map(Timestamp),
    }
}

/// The folders looked in, with their sub-folders or not, and for the first time or not.
fn looks(held: &[HeldFile], known: &[ProjectFolder]) -> Vec<(String, bool, Look)> {
    let folders = folders_of(held, known).looks;
    let look = |l: LookIn| (l.folder, l.deep, l.look);
    folders.into_iter().map(look).collect()
}

#[test]
fn a_folder_counts_once_it_gave_two_files() {
    let files = [
        held("/Archives/Box 12/a.jpg", "a", 1, 10),
        held("/Archives/Box 12/b.jpg", "b", 1, 20),
        held("/Archives/Box 13/c.jpg", "c", 1, 10),
        // One page of a document of images added twice is one file.
        held("/Archives/Box 14/d.jpg", "d", 1, 10),
        held("/Archives/Box 14/D.JPG", "d", 1, 10),
    ];
    let folders = folders_of(&files, &[]);
    assert_eq!(folders.looks.len(), 1);
    let look = &folders.looks[0];
    assert_eq!(look.folder, on_disk("/Archives/Box 12"));
    assert_eq!((look.deep, look.look), (false, Look::Guessed));
    assert_eq!(look.added_at, Some(Timestamp(20)));
}

/// A path typed through the folder above, as an earlier version kept it, names the same place.
#[test]
fn a_folder_is_one_however_its_path_is_written() {
    let files = [
        held("/Archives/scripts/../Box 12/a.jpg", "a", 1, 10),
        held("/Archives/Box 12/b.jpg", "b", 1, 20),
    ];
    assert_eq!(folders_of(&files, &[]).looks.len(), 1);
    let known = Known::of(&files, Vec::new());
    assert!(known.holds_place(&on_disk("/Archives/Box 12/a.jpg")));
    let same = |a: &str, b: &str| same_place(&on_disk(a), &on_disk(b));
    assert!(same("/Archives/Box 12/..", "/archives/"));
    assert!(!same("/Archives/..", "/Archives"));
}

/// What a document names on another system, or a text Kalamu made, is no folder of this one.
#[test]
fn a_path_of_another_system_names_no_folder() {
    let other = if cfg!(windows) {
        ["/Users/ama/Scans/a.jpg", "/Users/ama/Scans/b.jpg"]
    } else {
        [r"C:\Scans\a.jpg", r"C:\Scans\b.jpg"]
    };
    let files = other.map(|path| HeldFile {
        path: path.into(),
        ..held("/a.jpg", "a", 1, 1)
    });
    assert_eq!(folders_of(&files, &[]), ProjectFolders::default());
}

#[test]
fn a_folder_added_is_looked_through_and_covers_those_inside() {
    let files = [
        held("/Kayes/day 1/a.jpg", "a", 1, 10),
        held("/Kayes/day 1/b.jpg", "b", 1, 30),
        held("/Desktop/c.jpg", "c", 1, 10),
        held("/Desktop/d.jpg", "d", 1, 10),
    ];
    let known = [said("/Kayes", true, true, None)];
    assert_eq!(
        looks(&files, &known),
        [
            (on_disk("/Desktop"), false, Look::Guessed),
            (on_disk("/Kayes"), true, Look::First),
        ]
    );
    assert_eq!(
        folders_of(&files, &known).looks[1].added_at,
        Some(Timestamp(30))
    );
    // One inside another is not looked through twice, whatever its case.
    let nested = [
        said("/Kayes", true, true, Some(5)),
        said("/KAYES/day 1", true, true, Some(5)),
    ];
    let kayes = (on_disk("/Kayes"), true, Look::Again);
    assert_eq!(looks(&files[..2], &nested), [kayes]);
}

#[test]
fn a_folder_stopped_is_left_alone_until_asked_again() {
    let files = [
        held("/Kayes/day 1/a.jpg", "a", 1, 10),
        held("/Kayes/day 1/b.jpg", "b", 1, 10),
        held("/Desktop/c.jpg", "c", 1, 10),
        held("/Desktop/d.jpg", "d", 1, 10),
        held("/Desktop/Letters/e.jpg", "e", 1, 10),
        held("/Desktop/Letters/f.jpg", "f", 1, 10),
    ];
    // *Desktop* itself, not the folders on it; *Kayes* with all it holds.
    let known = [
        said("/Desktop", false, false, None),
        said("/Kayes", true, false, Some(5)),
    ];
    let folders = folders_of(&files, &known);
    let letters = (on_disk("/Desktop/Letters"), false, Look::Guessed);
    assert_eq!(looks(&files, &known), [letters]);
    let stopped: Vec<_> = folders.stopped.iter().map(|s| s.folder.clone()).collect();
    assert_eq!(stopped, [on_disk("/Desktop"), on_disk("/Kayes")]);
    assert!(!folders.enters(&on_disk("/kayes")));
    assert!(folders.enters(&on_disk("/Kayes/day 1")));
    // One inside, chosen since, is looked through.
    let mut chosen = known.to_vec();
    chosen.push(said("/Kayes/day 2", true, true, Some(9)));
    let day2 = (on_disk("/Kayes/day 2"), true, Look::Again);
    assert!(looks(&files, &chosen).contains(&day2));
    // A folder that gives the project nothing any more is not named.
    assert!(folders_of(&[], &known[..1]).stopped.is_empty());
    // But one inside a folder looked through is, whatever it gave: it would be looked in.
    let inside = [
        said("/Kayes", true, true, Some(5)),
        said("/Kayes/day 3", false, false, None),
    ];
    let folders = folders_of(&files, &inside);
    assert!(!folders.enters(&on_disk("/Kayes/day 3")));
    assert!(folders.enters(&on_disk("/Kayes/day 1")));
    assert!(looks(&files, &inside).contains(&(on_disk("/Kayes"), true, Look::Again)));
}

#[test]
fn a_folder_looked_in_before_is_looked_in_again() {
    let files = [
        held("/Box/a.jpg", "a", 1, 10),
        held("/Box/b.jpg", "b", 1, 10),
    ];
    let known = [said("/Box", false, true, Some(50))];
    let folders = folders_of(&files, &known);
    assert_eq!(folders.looks[0].look, Look::Again);
    // Nothing found from now on was there before.
    assert!(!folders.looks[0].was_there(Some(1)));
}

#[test]
fn at_a_first_look_only_what_came_after_the_last_file_added_is_new() {
    let first = LookIn {
        folder: on_disk("/Box"),
        deep: false,
        look: Look::Guessed,
        added_at: Some(Timestamp(100)),
    };
    assert!(first.was_there(Some(100)));
    assert!(!first.was_there(Some(101)));
    // Nothing says when: it was there.
    assert!(first.was_there(None));
    let never = LookIn {
        added_at: None,
        ..first
    };
    assert!(never.was_there(Some(101)));
}

#[test]
fn a_folder_is_the_projects_when_it_holds_most_of_it() {
    assert!(mostly_held(40, 0));
    assert!(mostly_held(2, 2));
    assert!(!mostly_held(2, 58));
    assert!(!mostly_held(1, 0));
}

#[test]
fn a_file_the_project_holds_is_known_wherever_it_is_moved() {
    let known = Known::of(&[held("/Box/Lettre é.jpg", "AA", 500, 10)], Vec::new());
    assert!(known.holds_place(&on_disk("/box/LETTRE e\u{301}.jpg")));
    assert!(known.holds_moved("lettre é.jpg", 500, Some(1_000)));
    assert!(!known.holds_moved("lettre é.jpg", 500, Some(2_000)));
    assert!(!known.holds_moved("lettre é.jpg", 500, None));
    // Renamed: only its content tells.
    assert!(known.may_hold(500, Some(2_000)));
    assert!(!known.may_hold(501, Some(1_000)));
    assert!(known.holds_content("aa"));
    assert!(!known.holds_content("bb"));
}

#[test]
fn a_place_is_inside_a_folder_however_it_is_written() {
    assert!(is_inside(
        &on_disk("/Box/Été/a.jpg"),
        &on_disk("/box/e\u{301}te\u{301}")
    ));
    assert!(is_inside(&on_disk("/Box"), &on_disk("/Box")));
    assert!(!is_inside(&on_disk("/Box 12/a.jpg"), &on_disk("/Box")));
}

/// Scans saved without compression are all one size: only one of the date of a file held may be
/// that file renamed.
#[test]
fn a_size_many_files_share_tells_nothing_by_itself() {
    let scans: Vec<HeldFile> = (0..4)
        .map(|n| HeldFile {
            modified_ms: Some(1_000 + n),
            ..held(&format!("/Box/{n}.tif"), "aa", 500, 10)
        })
        .collect();
    assert!(Known::of(&scans[..3], Vec::new()).may_hold(500, None));
    let known = Known::of(&scans, Vec::new());
    assert!(known.may_hold(500, Some(1_003)));
    assert!(!known.may_hold(500, Some(9_000)));
    assert!(!known.may_hold(500, None));
}

#[test]
fn a_file_left_out_stays_so_changed_renamed_or_moved() {
    let file = |path: &str, sha256: Option<&str>, left_out| FolderFile {
        path: on_disk(path),
        size_bytes: 7,
        modified_ms: Some(1_000),
        sha256: sha256.map(Into::into),
        left_out,
    };
    let seen = vec![
        file("/Box/notes.docx", None, true),
        file("/Box/copy.jpg", Some("aa"), false),
    ];
    let known = Known::of(&[], seen);
    assert!(known.left_out(&on_disk("/Box/notes.docx"), 90, Some(5_000)));
    assert!(known.left_out(&on_disk("/Box/old/my notes.docx"), 7, Some(1_000)));
    assert!(!known.left_out(&on_disk("/Box/other.docx"), 7, Some(2_000)));
    assert!(!known.left_out(&on_disk("/Box/other.docx"), 7, None));
    // One only read to its fingerprint was not left out, and is not read again as it is.
    let copy = on_disk("/Box/copy.jpg");
    assert!(
        !Known::of(&[], vec![file("/Box/copy.jpg", Some("aa"), false)]).left_out(
            &copy,
            7,
            Some(1_000)
        )
    );
    assert_eq!(known.read_before(&copy, 7, Some(1_000)), Some("aa"));
    assert_eq!(known.read_before(&copy, 8, Some(1_000)), None);
    assert_eq!(known.read_before(&copy, 7, None), None);
}

#[test]
fn the_page_is_told_of_the_folders_that_hold_something_new() {
    let new = NewFile {
        path: on_disk("/Box 12/a.jpg"),
        file_name: "a.jpg".into(),
        within: String::new(),
        kind: InputKind::Image,
        size_bytes: 1,
        modified_ms: None,
    };
    let folder = |name: &str, new: Vec<NewFile>| NewInFolder {
        folder: on_disk(&format!("/{name}")),
        name: name.into(),
        new,
        ..NewInFolder::default()
    };
    let found = NewFiles {
        folders: vec![
            folder("Box 12", vec![new.clone(), new]),
            folder("Box 13", Vec::new()),
        ],
        ..NewFiles::default()
    };
    let counts: Vec<_> = found
        .counts()
        .into_iter()
        .map(|c| (c.name, c.files))
        .collect();
    assert_eq!(counts, [("Box 12".to_string(), 2)]);
}

#[test]
fn a_drive_is_named_by_its_path() {
    assert_eq!(name_of(&on_disk("/Archives/Box 12")), "Box 12");
    assert_eq!(name_of(&on_disk("/")), on_disk("/"));
}
