//! What a project file may bring in: files of the kinds Kalamu reads, frozen texts named by
//! their content, and paths of this computer or of the one it was opened from. Here a file saved
//! by Kalamu is changed behind its back, as only a file made by hand would be.

use kalamu_core::{FoundOriginal, OutputDestination};
use rusqlite::types::ValueRef;

use super::paths::written_elsewhere;
use super::*;

fn edit(path: &Path, sql: &str, args: &[&str]) -> Result<(), StoreError> {
    let file = rusqlite::Connection::open(path).map_err(db)?;
    file.execute(sql, rusqlite::params_from_iter(args))
        .map(|_| ())
        .map_err(db)
}

/// Every text of every cell of the store.
fn texts(store: &SqliteStore) -> Result<Vec<String>, StoreError> {
    let conn = store.conn();
    let mut out = Vec::new();
    for table in crate::project_file::tables() {
        let mut stmt = conn
            .prepare(&format!("SELECT * FROM \"{table}\""))
            .map_err(db)?;
        let columns = stmt.column_count();
        let mut rows = stmt.query([]).map_err(db)?;
        while let Some(row) = rows.next().map_err(db)? {
            for i in 0..columns {
                if let ValueRef::Text(text) = row.get_ref(i).map_err(db)? {
                    out.push(String::from_utf8_lossy(text).into_owned());
                }
            }
        }
    }
    Ok(out)
}

/// The letter saved with its original as `written` on the other computer, then opened and
/// checked: whether both refuse it, nothing written or created.
fn refused(written: &str, file_name: Option<&str>) -> Result<bool, ProjectFileError> {
    let f = fixture()?;
    let path = f.saved(true)?;
    written_elsewhere(&path, &f.letter.display().to_string(), written)?;
    if let Some(name) = file_name {
        edit(
            &path,
            "UPDATE kalamu_files SET file_name = ?1 WHERE role = 'original'",
            &[name],
        )?;
    }
    let there = SqliteStore::in_memory()?;
    let places = f.places("there");
    let opened = opened(&f, &there, &path, "there");
    let checked = there.check_project_file(&path, &places, &|_| {});
    if opened.is_ok() && checked.is_ok() {
        return Ok(false);
    }
    // Both name the file refused, not the name the other list gives it.
    let name = file_name.unwrap_or_else(|| kalamu_core::project_file::last_part(written));
    let name = name.trim_end_matches(['.', ' ']);
    assert!(matches!(opened, Err(ProjectFileError::Foreign(n)) if n == name));
    assert!(matches!(checked, Err(ProjectFileError::Foreign(n)) if n == name));
    assert!(there.projects()?.is_empty());
    let left = std::fs::read_dir(&places.originals)
        .into_iter()
        .flatten()
        .count();
    assert_eq!(left, 0, "nothing written");
    Ok(true)
}

#[test]
fn a_file_carrying_another_kind_than_kalamu_reads_is_refused() -> Result<(), ProjectFileError> {
    for name in [
        "letter.hta",
        "letter.pdf.exe",
        "letter.PDF.Js ",
        "letter.lnk.",
        "letter",
    ] {
        let written = format!(r"C:\Users\Ama\Archives\{name}");
        assert!(refused(&written, None)?, "{name}");
    }
    // The name beside the path, taken when the path gives none.
    assert!(refused(r"C:\Users\Ama\Archives\..", Some("letter.exe"))?);
    assert!(!refused(r"C:\Users\Ama\Archives\letter.PDF", None)?);
    Ok(())
}

#[test]
fn an_original_with_a_devices_name_keeps_its_kind() -> Result<(), ProjectFileError> {
    let f = fixture()?;
    let path = f.saved(true)?;
    // A name Windows keeps for a device, which a Mac takes.
    written_elsewhere(
        &path,
        &f.letter.display().to_string(),
        "/Users/ama/Archives/aux.pdf",
    )?;
    edit(
        &path,
        "UPDATE kalamu_files SET file_name = 'aux.pdf' WHERE role = 'original'",
        &[],
    )?;
    let there = SqliteStore::in_memory()?;
    let opened = opened(&f, &there, &path, "there")?;
    let doc = &there.documents(opened.project_id)?[0];
    let here = Path::new(&doc.source.path);
    assert!(here.is_file());
    assert_eq!(InputKind::from_path(here), Some(InputKind::Pdf));
    Ok(())
}

#[test]
fn a_path_on_another_computer_is_not_kept() -> Result<(), ProjectFileError> {
    for server in [
        r"\\nas.example\archives",
        "//nas.example/archives",
        r"\\?\UNC\nas.example\archives",
        r"\??\UNC\nas.example\archives",
        r"\\.\nas.example\archives",
    ] {
        let f = fixture()?;
        let path = f.saved(false)?;
        let separator = if server.contains('/') { "/" } else { r"\" };
        let written = format!("{server}{separator}lettre 1.pdf");
        written_elsewhere(&path, &f.letter.display().to_string(), &written)?;
        // Everywhere a job names a file or a folder.
        let mut job = f.job.clone();
        job.sources.truncate(1);
        job.status = JobStatus::Interrupted;
        job.sources[0].path = written.clone();
        job.sources[0].origin_path = Some(written.clone());
        job.output.destination = OutputDestination::Folder(server.into());
        edit(
            &path,
            "UPDATE jobs SET data = ?1 WHERE id = ?2",
            &[
                &serde_json::to_string(&job).unwrap_or_default(),
                &job.id.to_string(),
            ],
        )?;

        let there = SqliteStore::in_memory()?;
        let opened = opened(&f, &there, &path, "there")?;
        let json = serde_json::to_string(server).unwrap_or_default();
        for text in texts(&there)? {
            assert!(
                !text.contains(server) && !text.contains(json.trim_matches('"')),
                "{server} kept in {text}"
            );
        }
        // Missing, in the project's own folder, its folders and its name still said.
        let doc = &there.documents(opened.project_id)?[0];
        let root = f
            .places("there")
            .originals
            .join(opened.project_id.to_string());
        let here = PathBuf::from(&doc.source.path);
        assert!(here.starts_with(&root), "{}", here.display());
        assert!(here.ends_with(Path::new("archives").join("lettre 1.pdf")));
        assert!(!here.exists());
        let job = there.job(there.links(opened.project_id)?[0].job_id)?;
        assert_eq!(job.sources[0].path, doc.source.path);

        // Found again where the researcher says it is.
        let found = FoundOriginal {
            path: doc.source.path.clone(),
            found: f.letter.display().to_string(),
            sha256: doc.source.sha256.clone(),
            documents: vec![doc.title.clone()],
        };
        assert_eq!(there.relink_originals(opened.project_id, &[found])?, 1);
        assert_eq!(
            there.documents(opened.project_id)?[0].source.path,
            f.letter.display().to_string()
        );
    }
    Ok(())
}

#[test]
fn a_frozen_text_takes_no_other_name_than_its_contents() -> Result<(), ProjectFileError> {
    let f = fixture()?;
    let path = f.saved(true)?;
    let there = SqliteStore::in_memory()?;
    let places = f.places("there");
    // Another project's text, frozen here already.
    let theirs = "The text another job read.";
    let kept = places.snapshots.join(format!(
        "{}.txt",
        kalamu_core::fingerprint::sha256_hex(theirs.as_bytes())
    ));
    std::fs::create_dir_all(&places.snapshots).map_err(corrupt)?;
    std::fs::write(&kept, theirs).map_err(corrupt)?;

    let mine = f.derived.sources[0].path.clone();
    written_elsewhere(&path, &mine, &kept.display().to_string())?;
    let opened = opened(&f, &there, &path, "there")?;
    assert_eq!(std::fs::read_to_string(&kept).map_err(corrupt)?, theirs);
    let derived = there
        .links(opened.project_id)?
        .iter()
        .filter_map(|l| there.job(l.job_id).ok())
        .find(|j| j.task == Task::Analysis)
        .ok_or(StoreError::NotFound)?;
    assert_eq!(
        std::fs::read_to_string(&derived.sources[0].path).map_err(corrupt)?,
        "Mon très cher Père,"
    );
    Ok(())
}

#[test]
fn a_file_with_a_view_in_place_of_a_table_is_refused() -> Result<(), ProjectFileError> {
    let f = fixture()?;
    let path = f.saved(true)?;
    let file = rusqlite::Connection::open(&path).map_err(db)?;
    file.execute_batch(
        "PRAGMA foreign_keys = OFF; ALTER TABLE memos RENAME TO other;
         CREATE VIEW memos AS SELECT * FROM other;",
    )
    .map_err(db)?;
    drop(file);
    let there = SqliteStore::in_memory()?;
    assert!(matches!(
        opened(&f, &there, &path, "there"),
        Err(ProjectFileError::Read(_))
    ));
    assert!(there.projects()?.is_empty());
    Ok(())
}
