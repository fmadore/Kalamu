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

/// Every file under a folder, by its name.
pub(super) fn files(folder: &Path) -> Vec<String> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        if entry.path().is_dir() {
            found.extend(files(&entry.path()));
        } else {
            found.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    found
}

/// The letter saved with its original as `written` on the other computer, under `file_name`,
/// then opened and checked: the names of the files written, with whether its document has its
/// file.
fn written_as(written: &str, file_name: &str) -> Result<(Vec<String>, bool), ProjectFileError> {
    let f = fixture()?;
    let path = f.saved(true)?;
    written_elsewhere(&path, &f.letter.display().to_string(), written)?;
    edit(
        &path,
        "UPDATE kalamu_files SET file_name = ?1 WHERE role = 'original'",
        &[file_name],
    )?;
    let there = SqliteStore::in_memory()?;
    let places = f.places("there");
    let checked = there.check_project_file(&path, &places, &|_| {})?;
    let opened = opened(&f, &there, &path, "there")?;
    let doc = &there.documents(opened.project_id)?[0];
    let found = Path::new(&doc.source.path).is_file();
    // The check says what opening does.
    assert_eq!(checked.originals, opened.originals);
    assert_eq!(checked.originals_left, u32::from(!found));
    let to_find: &[&str] = if found { &[] } else { &["Letter of 1915"] };
    assert_eq!(checked.to_find, to_find);
    assert_eq!(files(&places.originals).len() as u32, opened.originals);
    Ok((files(&places.originals), found))
}

#[test]
fn an_original_of_another_kind_than_kalamu_reads_is_left_out() -> Result<(), ProjectFileError> {
    for name in [
        "letter.hta",
        "letter.pdf.exe",
        "letter.PDF.Js ",
        "letter.lnk.",
        "letter",
        // Added before 1.8.0, which read workbooks.
        "letter.xlsx",
    ] {
        let written = format!(r"C:\Users\Ama\Archives\{name}");
        assert_eq!(written_as(&written, name)?, (vec![], false), "{name}");
    }
    assert_eq!(
        written_as(r"C:\Users\Ama\Archives\..", "letter.exe")?,
        (vec![], false)
    );
    // Its own name, or the one it was added under when its path's says nothing: an original
    // found again under another name.
    for (written, file_name, name) in [
        (r"C:\Users\Ama\Archives\letter.PDF", "", "letter.PDF"),
        (r"D:\copies\0001", "letter.pdf", "letter.pdf"),
        (r"D:\copies\0001.tmp", "letter.pdf", "letter.pdf"),
    ] {
        assert_eq!(
            written_as(written, file_name)?,
            (vec![name.to_string()], true),
            "{written}"
        );
    }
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
        // Missing, in the project's own folder, its folders and its name still said; so are the
        // results that went to a folder there.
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
        assert_eq!(
            job.output.destination,
            OutputDestination::Folder(root.join("results").join("archives").display().to_string())
        );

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
