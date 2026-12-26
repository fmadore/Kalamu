//! A folder's files added to a project: each file once whatever the project or the same batch
//! already holds of it, and the whole folder or nothing.

use kalamu_core::DocumentId;

use super::*;

#[test]
fn a_file_is_known_by_its_place_and_its_content() {
    let f = fixture();
    let p = f.projects.create("Archives", "").unwrap().id;
    let letters = f.projects.create_collection(p, "Letters").unwrap().id;
    let a = f.file("a.pdf", "a");
    let known = f
        .projects
        .add_documents(p, vec![a.clone()], None)
        .unwrap()
        .remove(0);

    // The same bytes under another name, the same place since written over, a file given twice,
    // and the one the project holds, each inspected anew.
    let again = |file: &SourceFile| SourceFile {
        id: SourceId::new(),
        ..file.clone()
    };
    let copy = f.file("copy.pdf", "a");
    let rewritten = SourceFile {
        sha256: kalamu_core::fingerprint::sha256_hex(b"a, since corrected"),
        ..again(&a)
    };
    let batch = [&copy, &rewritten, &a, &copy, &rewritten].map(again);
    let docs = f
        .projects
        .add_documents(p, batch.to_vec(), Some(letters))
        .unwrap();
    let [first, second, third, fourth, fifth] = docs[..] else {
        panic!("one answer for each file given: {docs:?}");
    };
    assert_eq!(third, known);
    assert_eq!((first, second), (fourth, fifth), "given twice, added once");
    assert!(first != known && second != known && first != second);

    // The documents in the order they came, those known put in the collection too.
    let held = |f: &Fixture| -> Vec<DocumentId> {
        let documents = f.store.documents(p).unwrap();
        documents.iter().map(|d| d.id).collect()
    };
    assert_eq!(held(&f), [known, first, second]);
    let mut members: Vec<_> = f.store.members(p).unwrap();
    members.sort();
    let mut expected = [known, first, second].map(|d| (letters, d));
    expected.sort();
    assert_eq!(members, expected);

    // The same folder again: the same documents, none added.
    let repeated = f
        .projects
        .add_documents(p, batch.to_vec(), Some(letters))
        .unwrap();
    assert_eq!(repeated, docs);
    assert_eq!(held(&f).len(), 3);
}

/// A disk that fills up part way through a folder leaves the project as it was: half a folder,
/// some of it outside the collection asked for, would be the researcher's to sort out.
#[test]
fn a_folder_is_added_whole_or_not_at_all() {
    let f = fixture();
    let path = f.dir.path().join("jobs.sqlite");
    let store = Arc::new(SqliteStore::open(&path).unwrap());
    let projects = Projects::new(store.clone(), store.clone());
    let p = projects.create("Archives", "").unwrap().id;
    let letters = projects.create_collection(p, "Letters").unwrap().id;
    let known = projects
        .add_documents(p, vec![f.file("known.pdf", "known")], None)
        .unwrap();
    let before = store.project(p).unwrap();
    let refusing = rusqlite::Connection::open(&path).unwrap();
    refusing
        .execute_batch(
            "CREATE TRIGGER full BEFORE INSERT ON collection_documents
             WHEN (SELECT COUNT(*) FROM collection_documents) = 2
             BEGIN SELECT RAISE(ABORT, 'the disk is full'); END;",
        )
        .unwrap();

    let folder: Vec<SourceFile> = ["known.pdf", "b.pdf", "c.pdf", "d.pdf"]
        .iter()
        .map(|name| f.file(name, name.trim_end_matches(".pdf")))
        .collect();
    let refused = projects.add_documents(p, folder.clone(), Some(letters));
    assert!(refused.is_err());
    let documents = store.documents(p).unwrap();
    assert_eq!(documents.iter().map(|d| d.id).collect::<Vec<_>>(), known);
    assert!(store.members(p).unwrap().is_empty());
    assert_eq!(store.project(p).unwrap(), before);

    // Room made, the same folder goes in whole.
    refusing.execute_batch("DROP TRIGGER full").unwrap();
    let docs = projects.add_documents(p, folder, Some(letters)).unwrap();
    assert_eq!(docs[0], known[0]);
    assert_eq!(store.documents(p).unwrap().len(), 4);
    assert_eq!(store.members(p).unwrap().len(), 4);
}
