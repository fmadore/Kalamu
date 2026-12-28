//! The counts and one document's rows say what a project's whole reads say.

use std::collections::BTreeSet;

use kalamu_core::{
    Collection, CollectionId, Document, DocumentId, DocumentLink, Project, ProjectCounts,
    ProjectId, ProjectStore,
};

use super::*;

fn project(name: &str) -> Project {
    Project {
        id: ProjectId::new(),
        name: name.into(),
        description: String::new(),
        archived: false,
        source_defaults: Default::default(),
        kept_here: None,
        created_at: Timestamp(1),
        updated_at: Timestamp(1),
    }
}

/// A document of `project` holding `sha256`, carrying `tags`.
fn document(project: &Project, sha256: &str, tags: &[&str]) -> Document {
    Document {
        id: DocumentId::new(),
        project_id: project.id,
        title: format!("Letter {sha256}"),
        source: SourceFile {
            id: SourceId::new(),
            sha256: sha256.into(),
            ..job().sources[0].clone()
        },
        created_at: Timestamp(3),
        tags: tags.iter().map(|t| (*t).into()).collect(),
        source_description: Default::default(),
        reference: None,
    }
}

/// Two projects that hold something, sharing a job, and one that holds nothing.
fn three_projects(store: &SqliteStore) -> Result<[Project; 3], StoreError> {
    let all = ["Letters", "Sermons", "Empty"].map(project);
    for p in &all {
        store.put_project(p)?;
    }
    let jobs = [job(), job()];
    for job in &jobs {
        store.create_job(job)?;
    }
    let [letters, sermons, _] = &all;
    let boxes = ["Box 1", "Box 2", "Box 3"].map(|name| Collection {
        id: CollectionId::new(),
        project_id: letters.id,
        name: name.into(),
        created_at: Timestamp(2),
    });
    for collection in &boxes {
        store.put_collection(collection)?;
    }
    let mut pages = document(letters, "of the pages", &[]);
    // A document made of photographs, one of which is another document's file.
    pages.source.pages = vec![kalamu_core::PageFile {
        id: "page-1".into(),
        path: "/archive/one.jpg".into(),
        file_name: "one.jpg".into(),
        sha256: "one".into(),
        size_bytes: 1,
        modified_ms: None,
        label: None,
        origin: None,
        frames: 1,
    }];
    let held = [
        document(letters, "one", &["Dakar", "1957"]),
        document(letters, "one", &[]),
        pages,
        document(letters, "two", &["dakar"]),
        document(sermons, "one", &["Bamako"]),
    ];
    for d in &held {
        store.put_document(d)?;
    }
    for (collection, document) in [(1, 0), (0, 0), (1, 3)] {
        store.add_member(boxes[collection].id, held[document].id)?;
    }
    // The first job read three documents, one of them twice and one in the other project; the
    // second read one.
    let read = [(0, 0, 9), (0, 0, 5), (0, 3, 7), (0, 4, 6), (1, 0, 1)];
    for (n, (job, document, at)) in read.into_iter().enumerate() {
        store.put_link(&DocumentLink {
            document_id: held[document].id,
            job_id: jobs[job].id,
            source_id: if n == 1 {
                SourceId::new()
            } else {
                jobs[job].sources[0].id
            },
            linked_at: Timestamp(at),
        })?;
    }
    Ok(all)
}

#[test]
fn each_project_is_counted_as_its_documents_collections_and_links_say() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    assert!(store.project_counts()?.is_empty());
    let all = three_projects(&store)?;
    let counts = store.project_counts()?;
    assert_eq!(counts.len(), 3);
    for p in &all {
        let jobs: BTreeSet<JobId> = store.links(p.id)?.iter().map(|l| l.job_id).collect();
        let whole = ProjectCounts {
            documents: store.documents(p.id)?.len() as u32,
            collections: store.collections(p.id)?.len() as u32,
            jobs: jobs.len() as u32,
        };
        assert_eq!(counts[&p.id], whole, "{}", p.name);
    }
    // And they count what is there: a job that read two documents is one job.
    let [letters, sermons, empty] = &all;
    let said = |p: &Project| {
        let c = counts[&p.id];
        (c.documents, c.collections, c.jobs)
    };
    assert_eq!(said(letters), (4, 3, 2));
    assert_eq!(said(sermons), (1, 0, 1));
    assert_eq!(said(empty), (0, 0, 0));
    Ok(())
}

#[test]
fn one_document_s_rows_are_the_project_s_for_it() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let all = three_projects(&store)?;
    for p in &all {
        let documents = store.documents(p.id)?;
        let (links, members) = (store.links(p.id)?, store.members(p.id)?);
        let carried: Vec<String> = documents.iter().flat_map(|d| d.tags.clone()).collect();
        assert_eq!(store.tags(p.id)?, carried);
        for document in &documents {
            let own: Vec<DocumentLink> = links
                .iter()
                .filter(|l| l.document_id == document.id)
                .cloned()
                .collect();
            assert_eq!(store.document_links(document.id)?, own);
            let inside: BTreeSet<CollectionId> = members
                .iter()
                .filter(|(_, d)| *d == document.id)
                .map(|(c, _)| *c)
                .collect();
            let said = store.document_collections(document.id)?;
            assert_eq!(said.len(), inside.len());
            assert_eq!(BTreeSet::from_iter(said), inside);
            let sha256 = &document.source.sha256;
            let alike: Vec<Document> = documents
                .iter()
                .filter(|d| d.source.sha256 == *sha256)
                .cloned()
                .collect();
            assert_eq!(store.documents_holding(p.id, sha256)?, alike);
        }
    }
    // Two of the letters hold it; the one with a page that does is another document, and the
    // sermon another project's.
    let [letters, ..] = &all;
    assert_eq!(store.documents_holding(letters.id, "one")?.len(), 2);
    assert!(store.documents_holding(letters.id, "none")?.is_empty());
    Ok(())
}
