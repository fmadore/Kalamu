//! The folders a project looks in and the files left out there (#589): what the researcher asks
//! stands over what a look finds, all of it is kept or none, it goes with the project, and it is
//! never in a project file.

use kalamu_core::new_files::{FolderFile, ProjectFolder};
use kalamu_core::{ArchivePlaces, Project, ProjectArchive, ProjectId, ProjectStore};

use super::*;

fn project(store: &SqliteStore) -> Result<ProjectId, StoreError> {
    let project = Project {
        id: ProjectId::new(),
        name: "Archives of Kayes".into(),
        description: String::new(),
        archived: false,
        source_defaults: Default::default(),
        kept_here: None,
        created_at: Timestamp(1),
        updated_at: Timestamp(1),
    };
    store.put_project(&project)?;
    Ok(project.id)
}

fn folder(path: &str, looked_at: Option<i64>) -> ProjectFolder {
    ProjectFolder {
        folder: path.into(),
        deep: true,
        followed: true,
        looked_at: looked_at.map(Timestamp),
    }
}

fn file(path: &str, sha256: Option<&str>, left_out: bool) -> FolderFile {
    FolderFile {
        path: path.into(),
        size_bytes: 9,
        modified_ms: Some(1_000),
        sha256: sha256.map(Into::into),
        left_out,
    }
}

#[test]
fn a_look_adds_to_what_was_kept_of_a_folder() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let (p, other) = (project(&store)?, project(&store)?);
    let added = folder("/Box 12", None);
    store.put_project_folder(p, &added)?;
    assert_eq!(store.project_folders(p)?, vec![added]);
    assert!(store.project_folders(other)?.is_empty());

    let looked = folder("/Box 12", Some(5));
    let left = file("/Box 12/notes.txt", None, true);
    let read = FolderFile {
        modified_ms: None,
        ..file("/Box 12/a.jpg", Some("aa"), false)
    };
    let met = [left.clone(), read.clone()];
    store.note_in_folders(p, std::slice::from_ref(&looked), &met)?;
    assert_eq!(store.project_folders(p)?, vec![looked.clone()]);
    assert_eq!(store.folder_files(p)?, vec![read, left]);
    // Looked through once, it keeps the day of the first look.
    store.note_in_folders(p, &[folder("/Box 12", Some(9))], &[])?;
    assert_eq!(store.project_folders(p)?, vec![looked]);

    // The project gone, nothing of it is left.
    store.delete_project(p)?;
    assert!(store.project_folders(p)?.is_empty());
    assert!(store.folder_files(p)?.is_empty());
    Ok(())
}

/// A folder stopped, or added with its sub-folders, while a look in it goes on stays as asked,
/// and a file left out meanwhile is not taken back.
#[test]
fn what_the_researcher_asks_during_a_look_stands() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let p = project(&store)?;
    let guessed = |path: &str| ProjectFolder {
        deep: false,
        ..folder(path, Some(5))
    };
    let stopped = ProjectFolder {
        followed: false,
        looked_at: None,
        ..guessed("/Desk")
    };
    let added = folder("/Box 12", None);
    store.put_project_folder(p, &stopped)?;
    store.put_project_folder(p, &added)?;
    store.note_in_folders(p, &[], &[file("/Box 12/a.jpg", None, true)])?;

    let looked = [guessed("/Desk"), guessed("/Box 12")];
    store.note_in_folders(p, &looked, &[file("/Box 12/a.jpg", Some("aa"), false)])?;
    assert_eq!(store.project_folders(p)?, vec![added, stopped]);
    assert_eq!(
        store.folder_files(p)?,
        vec![file("/Box 12/a.jpg", Some("aa"), true)]
    );
    Ok(())
}

/// A folder is never kept as looked through without the files it held: what is kept of a
/// project that is gone is refused whole.
#[test]
fn a_look_is_kept_whole_or_not_at_all() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let gone = ProjectId::new();
    let refused = store.note_in_folders(gone, &[folder("/Box", Some(5))], &[]);
    assert!(refused.is_err());
    assert!(store.project_folders(gone)?.is_empty());
    Ok(())
}

/// They are paths of this computer: the file another one opens does not name them.
#[test]
fn a_project_file_does_not_carry_them() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let store = SqliteStore::open(&dir.path().join("jobs.sqlite"))?;
    let p = project(&store)?;
    store.note_in_folders(
        p,
        &[folder("/Box", Some(5))],
        &[file("/Box/a.jpg", None, true)],
    )?;
    let places = ArchivePlaces {
        snapshots: dir.path().join("snapshots"),
        originals: dir.path().join("originals"),
        working: dir.path().join("working"),
        app_version: "0".into(),
    };
    let saved = dir.path().join("kayes.kalamu");
    store.save_project_file(p, &saved, false, &places, &|_| {})?;
    let file = rusqlite::Connection::open(&saved)?;
    for table in ["project_folders", "folder_files"] {
        let rows: i64 =
            file.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))?;
        assert_eq!(rows, 0, "{table}");
    }
    let opened = store
        .open_project_file(&saved, &places, &|_| {})?
        .project_id;
    assert!(store.project_folders(opened)?.is_empty());
    assert!(store.folder_files(opened)?.is_empty());
    Ok(())
}
