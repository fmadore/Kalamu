//! The names left as written in a document's pseudonymised copy (#214): kept beyond the open
//! copy, read back in the order they were left, forgotten one by one, gone with their document
//! or their project, and added to a database from before them.

use kalamu_core::pseudonym::LeftAsWritten;
use kalamu_core::{
    DictionaryStore, Document, DocumentId, Entry, EntryId, Project, ProjectId, ProjectStore,
};

use super::*;

struct Place {
    store: SqliteStore,
    project: ProjectId,
    document: DocumentId,
    entry: EntryId,
}

fn place(store: SqliteStore) -> Result<Place, StoreError> {
    let job = job();
    store.create_job(&job)?;
    let project = Project {
        id: ProjectId::new(),
        name: "Interviews".into(),
        description: String::new(),
        archived: false,
        source_defaults: Default::default(),
        kept_here: None,
        created_at: Timestamp(1),
        updated_at: Timestamp(1),
    };
    store.put_project(&project)?;
    let document = Document {
        id: DocumentId::new(),
        project_id: project.id,
        title: "Interview 3".into(),
        source: job.sources[0].clone(),
        created_at: Timestamp(2),
        tags: Vec::new(),
        source_description: Default::default(),
    };
    store.put_document(&document)?;
    let entry = Entry {
        id: EntryId::new(),
        project_id: project.id,
        namespace: "people".into(),
        label: "Rose".into(),
        forms: vec!["Rose".into()],
        reviewed: true,
        created_at: Timestamp(3),
        updated_at: Timestamp(3),
    };
    store.put_entry(&entry)?;
    Ok(Place {
        store,
        project: project.id,
        document: document.id,
        entry: entry.id,
    })
}

fn left(p: &Place, at: u32) -> LeftAsWritten {
    LeftAsWritten {
        sha256: "text-1".into(),
        at,
        entry: p.entry,
        written: "Rose".into(),
    }
}

#[test]
fn names_left_as_written_are_kept_read_back_and_forgotten_one_by_one() -> Result<(), StoreError> {
    let p = place(SqliteStore::in_memory()?)?;
    let (s, project, doc) = (&p.store, p.project, p.document);
    assert!(s.left_as_written(project, doc)?.is_empty());
    s.put_left_as_written(project, doc, &left(&p, 40))?;
    s.put_left_as_written(project, doc, &left(&p, 7))?;
    // Left twice, kept once.
    s.put_left_as_written(project, doc, &left(&p, 40))?;
    assert_eq!(
        s.left_as_written(project, doc)?,
        [left(&p, 40), left(&p, 7)]
    );
    // Another project sees none of them.
    assert!(s.left_as_written(ProjectId::new(), doc)?.is_empty());

    s.remove_left_as_written(project, doc, &left(&p, 40))?;
    assert_eq!(s.left_as_written(project, doc)?, [left(&p, 7)]);
    Ok(())
}

#[test]
fn names_left_as_written_go_with_their_document_and_their_project() -> Result<(), StoreError> {
    let p = place(SqliteStore::in_memory()?)?;
    let (s, project, doc) = (&p.store, p.project, p.document);
    s.put_left_as_written(project, doc, &left(&p, 1))?;
    s.delete_document(doc)?;
    assert!(s.left_as_written(project, doc)?.is_empty());

    let p = place(SqliteStore::in_memory()?)?;
    let s = &p.store;
    s.put_left_as_written(p.project, p.document, &left(&p, 1))?;
    s.delete_project(p.project)?;
    let rows: i64 = s
        .conn()
        .query_row("SELECT COUNT(*) FROM dictionary_left_as_written", [], |r| {
            r.get(0)
        })
        .map_err(db)?;
    assert_eq!(rows, 0, "deleting the project deletes them");
    Ok(())
}

/// A database from before the names left as written were kept opens with the table added and
/// nothing in it: every name of a copy is replaced until the researcher leaves one again.
#[test]
fn a_database_from_before_names_were_kept_opens_with_none() -> Result<(), StoreError> {
    let dir = tempfile::tempdir().map_err(corrupt)?;
    let path = dir.path().join("jobs.sqlite");
    let previous = migrations::before(crate::dictionary::LEFT_AS_WRITTEN) as i64;
    let (project, document, entry) = {
        let p = place(SqliteStore::open(&path)?)?;
        p.store
            .set_replacement(p.project, p.entry, Some("Person 1"))?;
        let conn = p.store.conn();
        conn.execute_batch(
            "DROP TABLE dictionary_left_as_written;
             ALTER TABLE speaker_names DROP COLUMN role; DROP TABLE memos;",
        )
        .map_err(db)?;
        conn.pragma_update(None, "user_version", previous)
            .map_err(db)?;
        (p.project, p.document, p.entry)
    };
    let store = SqliteStore::open(&path)?;
    assert!(store.left_as_written(project, document)?.is_empty());
    assert_eq!(
        store.replacements(project)?,
        [(entry, "Person 1".to_string())]
    );
    let version: i64 = store
        .conn()
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(db)?;
    assert_eq!(version as usize, migrations::MIGRATIONS.len());
    store.put_left_as_written(
        project,
        document,
        &LeftAsWritten {
            sha256: "text-1".into(),
            at: 0,
            entry,
            written: "Rose".into(),
        },
    )?;
    assert_eq!(store.left_as_written(project, document)?.len(), 1);
    Ok(())
}
