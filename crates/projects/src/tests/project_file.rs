//! A project saved to a file and opened in another job database reads as it did: the same
//! documents in the same collections, with the same results, reviews, choices and tags (#213).

use kalamu_core::{ArchivePlaces, ProjectArchive};

use super::*;

/// The project's view as the researcher reads it, without the identifiers and dates that a
/// project opened from a file has anew.
/// A document as seen: its title, its collections, its results by task and its tags.
type Seen = (String, Vec<String>, Vec<TaskBrief>, Vec<String>);

fn seen(view: &ProjectView) -> Vec<Seen> {
    view.documents
        .iter()
        .map(|row| {
            let collections = row
                .collections
                .iter()
                .filter_map(|id| view.collections.iter().find(|c| c.collection.id == *id))
                .map(|c| c.collection.name.clone())
                .collect();
            (
                row.document.title.clone(),
                collections,
                row.tasks.clone(),
                row.document.tags.clone(),
            )
        })
        .collect()
}

#[test]
fn a_project_opened_from_its_file_reads_as_it_did() {
    let f = fixture();
    let p = f.projects.create("Mission archives", "Letters").unwrap();
    let letters = f.projects.create_collection(p.id, "Letters").unwrap();
    let (a, b) = (
        f.file("letter-1915.pdf", "a"),
        f.file("letter-1916.pdf", "b"),
    );
    let docs = f
        .projects
        .add_documents(p.id, vec![a.clone(), b.clone()], Some(letters.id))
        .unwrap();
    let job = f.job(Task::TextExtraction, vec![a, b]);
    f.projects.link_job(p.id, job.id, None).unwrap();
    f.projects
        .set_preferred(
            p.id,
            docs[0],
            Task::TextExtraction,
            Some((job.id, job.setups[0].id)),
        )
        .unwrap();
    f.projects.tag_documents(p.id, &[docs[1]], "Kept").unwrap();

    let places = ArchivePlaces {
        snapshots: f.dir.path().join("snapshots"),
        originals: f.dir.path().join("originals"),
        working: f.dir.path().join("working"),
        app_version: "1.9.0".into(),
    };
    let path = f.dir.path().join("Mission archives.kalamu");
    f.store
        .save_project_file(p.id, &path, false, &places, &|_| {})
        .unwrap();
    let there = Arc::new(SqliteStore::in_memory().unwrap());
    let opened = there.open_project_file(&path, &places, &|_| {}).unwrap();
    let projects = Projects::new(there.clone(), there.clone());

    let before = f.projects.view(p.id).unwrap();
    let after = projects.view(opened.project_id).unwrap();
    assert_eq!(seen(&after), seen(&before));
    assert_eq!(after.project.name, "Mission archives");
    assert_eq!(after.jobs.len(), 1);
    assert_eq!(projects.list().unwrap()[0].jobs, 1);
}

#[test]
fn the_originals_missing_are_listed_then_found_again() {
    let f = fixture();
    let p = f.projects.create("Mission archives", "").unwrap();
    let (a, b) = (
        f.file("letter-1915.pdf", "a"),
        f.file("letter-1916.pdf", "b"),
    );
    // Two documents of one file, a third of a file still there.
    let twice = kalamu_core::Document {
        id: kalamu_core::DocumentId::new(),
        project_id: p.id,
        title: "Letter of 1915, again".into(),
        source: a.clone(),
        created_at: Timestamp::now(),
        tags: Vec::new(),
        source_description: Default::default(),
        reference: None,
    };
    f.projects
        .add_documents(p.id, vec![a.clone(), b.clone()], None)
        .unwrap();
    kalamu_core::ProjectStore::put_document(f.store.as_ref(), &twice).unwrap();
    let job = f.job(Task::TextExtraction, vec![a.clone()]);
    f.projects.link_job(p.id, job.id, None).unwrap();
    assert!(f.projects.missing_originals(p.id).unwrap().is_empty());

    let moved = f.dir.path().join("moved").join("scan 1.pdf");
    std::fs::create_dir_all(moved.parent().unwrap()).unwrap();
    std::fs::rename(&a.path, &moved).unwrap();
    let missing = f.projects.missing_originals(p.id).unwrap();
    assert_eq!(missing.len(), 1, "one file, named by two documents");
    assert_eq!(missing[0].path, a.path);
    assert_eq!(missing[0].sha256, a.sha256);
    // In the order the documents were made, which two made within the clock's tick share.
    let mut named = missing[0].documents.clone();
    named.sort();
    assert_eq!(named, ["Letter of 1915, again", "letter-1915"]);

    let found = kalamu_core::FoundOriginal {
        path: a.path.clone(),
        found: moved.display().to_string(),
        sha256: a.sha256.clone(),
        documents: missing[0].documents.clone(),
    };
    assert_eq!(f.store.relink_originals(p.id, &[found]).unwrap(), 2);
    assert!(f.projects.missing_originals(p.id).unwrap().is_empty());
    let view = f.projects.view(p.id).unwrap();
    assert!(view.documents.iter().all(|d| !d.missing));
    // The job that read it reads it where it is now: a retry, the review's pages.
    assert_eq!(
        f.store.job(job.id).unwrap().sources[0].path,
        moved.display().to_string()
    );
}
