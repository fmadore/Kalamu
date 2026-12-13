//! A project's originals found again (#213): its documents and the jobs that read them pointed
//! at the files found with the same fingerprint, nothing else changed, and a file that is not
//! the original, or not the project's, never linked.

use kalamu_core::FoundOriginal;

use super::*;

fn found(path: &str, at: &Path, sha256: &str) -> FoundOriginal {
    FoundOriginal {
        path: path.into(),
        found: at.display().to_string(),
        sha256: sha256.into(),
        documents: vec!["Letter of 1915".into()],
    }
}

#[test]
fn a_moved_original_is_pointed_at_where_it_was_found() -> Result<(), ProjectFileError> {
    let f = fixture()?;
    let old = f.letter.display().to_string();
    let sha = f.job.sources[0].sha256.clone();
    let moved = f.dir.path().join("Found").join("1915").join("scan 7.pdf");
    std::fs::create_dir_all(moved.parent().unwrap_or(Path::new("."))).map_err(corrupt)?;
    std::fs::rename(&f.letter, &moved).map_err(corrupt)?;
    let theirs = f.job.sources[1].path.clone();
    let before = f.store.cached_result(&CacheKey("key-mine-0".into()))?;

    // Not linked: a path the project does not name, a fingerprint that is not the original's,
    // a file that is not there.
    let elsewhere = found(&theirs, &moved, &f.job.sources[1].sha256);
    let other_bytes = found(&old, &moved, &"0".repeat(64));
    let nowhere = found(&old, &f.dir.path().join("nowhere.pdf"), &sha);
    assert_eq!(
        f.store
            .relink_originals(f.project, &[elsewhere, other_bytes, nowhere])?,
        0
    );
    assert_eq!(f.store.documents(f.project)?[0].source.path, old);

    let n = f
        .store
        .relink_originals(f.project, &[found(&old, &moved, &sha.to_uppercase())])?;
    assert_eq!(n, 1);
    let new = moved.display().to_string();
    assert_eq!(f.store.documents(f.project)?[0].source.path, new);
    // The job that read it: its source pointed there, the other project's file left as it was.
    let job = f.store.job(f.job.id)?;
    assert_eq!(job.sources[0].path, new);
    assert_eq!(job.sources[1].path, theirs);
    // The analysis of its corrected text knows where its original is now.
    let derived = f.store.job(f.derived.id)?;
    let from = derived.sources[0]
        .derived_from
        .as_ref()
        .map(|d| d.original_path.clone());
    assert_eq!(from.as_deref(), Some(new.as_str()));
    // The answers and the corrections are not touched; the file found is not either.
    assert_eq!(
        f.store.cached_result(&CacheKey("key-mine-0".into()))?,
        before
    );
    let corrected = f.store.corrections(f.job.id)?;
    let mine = corrected
        .iter()
        .find(|c| c.source_id == f.job.sources[0].id)
        .and_then(|c| c.text.as_deref());
    assert_eq!(mine, Some("Mon très cher Père,"));
    assert_eq!(
        std::fs::read(&moved).map_err(corrupt)?,
        b"%PDF-1.4 a letter of 1915"
    );
    // The other project's document still names its own file.
    let other = f
        .store
        .projects()?
        .into_iter()
        .find(|p| p.id != f.project)
        .ok_or(StoreError::NotFound)?;
    assert_eq!(f.store.documents(other.id)?[0].source.path, theirs);

    // Found once, it is no longer missing: asking again changes nothing.
    assert_eq!(
        f.store
            .relink_originals(f.project, &[found(&old, &moved, &sha)])?,
        0
    );
    Ok(())
}
