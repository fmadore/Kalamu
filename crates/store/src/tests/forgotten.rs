//! What is deleted leaves the file (#288): `secure_delete` overwrites it with zeros as it goes,
//! so a corrected transcript deleted with its job is not left in the database's free pages.

use kalamu_core::Correction;

use super::*;

/// How often `needle` appears in the database file and its write-ahead log.
fn found(path: &std::path::Path, needle: &[u8]) -> usize {
    let mut wal = path.as_os_str().to_owned();
    wal.push("-wal");
    [path.to_path_buf(), std::path::PathBuf::from(wal)]
        .iter()
        .filter_map(|p| std::fs::read(p).ok())
        .map(|bytes| bytes.windows(needle.len()).filter(|w| *w == needle).count())
        .sum()
}

#[test]
fn a_correction_deleted_with_its_job_is_not_left_in_the_file() -> Result<(), StoreError> {
    let dir = tempfile::tempdir().map_err(|e| StoreError::Database(e.to_string()))?;
    let path = dir.path().join("jobs.sqlite");
    let secret = "Interview of Awa K., 12 March: what she asked to be forgotten. ".repeat(200);
    {
        let store = SqliteStore::open(&path)?;
        let job = job();
        store.create_job(&job)?;
        store.put_correction(&Correction {
            job_id: job.id,
            setup_id: job.setups[0].id,
            source_id: job.sources[0].id,
            index: 0,
            text: Some(secret.clone()),
            fields: None,
            reviewed: true,
            updated_at: Timestamp::now(),
        })?;
        store.delete_job(job.id)?;
    }
    // Closed: the write-ahead log is folded into the file, as at any exit.
    assert_eq!(found(&path, b"what she asked to be forgotten"), 0);
    Ok(())
}
