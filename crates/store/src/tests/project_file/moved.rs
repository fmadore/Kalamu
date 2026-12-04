//! A data folder moved after a project file was opened in it: the originals the file carried and
//! the texts frozen for its jobs are named in the new folder, so the project is saved again
//! with its originals once the old folder is gone.

use super::*;

/// Every file under `from` copied under `to`, folders and all.
fn copy_tree(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

#[test]
fn a_project_opened_then_moved_with_the_data_folder_still_has_its_originals()
-> Result<(), ProjectFileError> {
    let f = fixture()?;
    let path = f.saved(true)?;
    let old = f.dir.path().join("there");
    let new = f.dir.path().join("moved");
    let opened = {
        std::fs::create_dir_all(&old).map_err(corrupt)?;
        let there = SqliteStore::open(&old.join("jobs.sqlite"))?;
        let opened = opened(&f, &there, &path, "there")?;
        assert_eq!(opened.originals, 1);
        opened
    };

    // The move: the files copied, the database copied whole and its paths pointed at the new
    // folder, as the switch at the next launch does; then the old folder is gone.
    copy_tree(&old.join("originals"), &new.join("originals")).map_err(corrupt)?;
    copy_tree(&old.join("snapshots"), &new.join("snapshots")).map_err(corrupt)?;
    crate::protect::copy_database(&old.join("jobs.sqlite"), &new.join("jobs.sqlite"))?;
    let changed = crate::relocate::relocate_paths(&new.join("jobs.sqlite"), &old, &new)?;
    assert!(changed > 0);
    std::fs::rename(&old, f.dir.path().join("there, removed")).map_err(corrupt)?;

    let moved = SqliteStore::open(&new.join("jobs.sqlite"))?;
    let links = moved.links(opened.project_id)?;
    assert!(!links.is_empty());
    for link in &links {
        for source in moved.job(link.job_id)?.sources {
            assert!(
                source.path.starts_with(&new.display().to_string()),
                "{}",
                source.path
            );
            assert!(Path::new(&source.path).is_file(), "{}", source.path);
        }
    }
    // Saved again with its originals, read from the new folder.
    let again = f.dir.path().join("Again.kalamu");
    moved.save_project_file(
        opened.project_id,
        &again,
        true,
        &places(f.dir.path(), "moved"),
        &|_| {},
    )?;
    let reopened = SqliteStore::in_memory()?;
    let opened_again = reopened.open_project_file(&again, &f.places("elsewhere"), &|_| {})?;
    assert_eq!(opened_again.originals, 1);
    Ok(())
}
