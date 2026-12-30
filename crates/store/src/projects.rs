//! [`ProjectStore`] for the same database as the jobs: projects, collections, documents, their
//! memberships, the links from documents to the jobs that read them, and preferred results.
//!
//! Deleting a job removes its links and preferences (foreign keys), never a document; deleting
//! a project or a document removes what organises it, never a job or a result.

use std::collections::HashMap;

use kalamu_core::new_files::{FolderFile, ProjectFolder};
use kalamu_core::{
    Collection, CollectionId, Document, DocumentId, DocumentLink, Handoff, HandoffId,
    HandoffSummary, JobId, KeptAside, PreferredResult, Project, ProjectCounts, ProjectId,
    ProjectStore, SampleSpec, SetupId, SourceId, StoreError, Task, Timestamp,
};
use rusqlite::{Connection, OptionalExtension, params, params_from_iter};

use super::{Cached, SqliteStore, checks, corrupt, db, dictionary, documents, to_json};

pub(crate) const MIGRATION: &str = r#"
CREATE TABLE projects (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    archived INTEGER NOT NULL DEFAULT 0,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);
CREATE TABLE collections (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    created_at INTEGER NOT NULL
);
CREATE TABLE documents (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    title TEXT NOT NULL,
    source TEXT NOT NULL,
    created_at INTEGER NOT NULL
);
CREATE INDEX documents_by_project ON documents(project_id);
CREATE TABLE collection_documents (
    collection_id TEXT NOT NULL REFERENCES collections(id) ON DELETE CASCADE,
    document_id TEXT NOT NULL REFERENCES documents(id) ON DELETE CASCADE,
    PRIMARY KEY (collection_id, document_id)
);
CREATE TABLE document_links (
    document_id TEXT NOT NULL REFERENCES documents(id) ON DELETE CASCADE,
    job_id TEXT NOT NULL REFERENCES jobs(id) ON DELETE CASCADE,
    source_id TEXT NOT NULL,
    linked_at INTEGER NOT NULL,
    PRIMARY KEY (document_id, job_id, source_id)
);
CREATE TABLE preferred_results (
    document_id TEXT NOT NULL REFERENCES documents(id) ON DELETE CASCADE,
    task TEXT NOT NULL,
    job_id TEXT NOT NULL REFERENCES jobs(id) ON DELETE CASCADE,
    setup_id TEXT NOT NULL,
    PRIMARY KEY (document_id, task)
);
"#;

/// The researcher's descriptions of sources: each document's own, and the parts a project's
/// documents share.
pub(crate) const DESCRIPTIONS: &str = r#"
ALTER TABLE projects ADD COLUMN source_defaults TEXT NOT NULL DEFAULT '{}';
ALTER TABLE documents ADD COLUMN source_description TEXT NOT NULL DEFAULT '{}';
"#;

/// Since when a project is kept on this computer (#282), in milliseconds; null when it is not.
/// A project file carries the column, so a project saved kept opens kept.
pub(crate) const KEPT_HERE: &str = r#"
ALTER TABLE projects ADD COLUMN kept_here INTEGER;
"#;

/// The reference a document is in the researcher's library (#217), as JSON; null when none was
/// given. A project file carries the column.
pub(crate) const REFERENCE: &str = r#"
ALTER TABLE documents ADD COLUMN reference TEXT;
"#;

/// The links `filter` keeps (`l` is `document_links`), oldest first.
pub(crate) fn links_where(
    conn: &Connection,
    filter: &str,
    args: &[String],
) -> Result<Vec<DocumentLink>, StoreError> {
    let mut stmt = conn
        .prepare(&format!(
            "SELECT l.document_id, l.job_id, l.source_id, l.linked_at FROM document_links l
             {filter} ORDER BY l.linked_at, l.rowid"
        ))
        .map_err(db)?;
    let rows = stmt
        .query_map(params_from_iter(args), |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, i64>(3)?,
            ))
        })
        .map_err(db)?;
    rows.map(|r| {
        let (d, j, s, at) = r.map_err(db)?;
        Ok(DocumentLink {
            document_id: id(&d)?,
            job_id: id(&j)?,
            source_id: id(&s)?,
            linked_at: Timestamp(at),
        })
    })
    .collect()
}

pub(crate) fn id<T: std::str::FromStr>(s: &str) -> Result<T, StoreError>
where
    T::Err: std::fmt::Display,
{
    s.parse::<T>().map_err(corrupt)
}

fn task(s: &str) -> Result<Task, StoreError> {
    serde_json::from_value(serde_json::Value::String(s.to_string())).map_err(corrupt)
}

/// `NotFound` when a statement changed no row.
fn found(changed: usize) -> Result<(), StoreError> {
    if changed == 0 {
        Err(StoreError::NotFound)
    } else {
        Ok(())
    }
}

type ProjectRow = (String, String, String, bool, String, Option<i64>, i64, i64);

const PROJECT_COLUMNS: &str =
    "id, name, description, archived, source_defaults, kept_here, created_at, updated_at";

fn project_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<ProjectRow> {
    Ok((
        row.get(0)?,
        row.get(1)?,
        row.get(2)?,
        row.get(3)?,
        row.get(4)?,
        row.get(5)?,
        row.get(6)?,
        row.get(7)?,
    ))
}

fn project(
    (pid, name, description, archived, defaults, kept, created, updated): ProjectRow,
) -> Result<Project, StoreError> {
    Ok(Project {
        id: id(&pid)?,
        name,
        description,
        archived,
        source_defaults: serde_json::from_str(&defaults).map_err(corrupt)?,
        kept_here: kept.map(Timestamp),
        created_at: Timestamp(created),
        updated_at: Timestamp(updated),
    })
}

pub(crate) type DocumentRow = (
    String,
    String,
    String,
    String,
    i64,
    String,
    String,
    Option<String>,
);

pub(crate) const DOCUMENT_COLUMNS: &str =
    "id, project_id, title, source, created_at, tags, source_description, reference";

pub(crate) fn document_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<DocumentRow> {
    Ok((
        row.get(0)?,
        row.get(1)?,
        row.get(2)?,
        row.get(3)?,
        row.get(4)?,
        row.get(5)?,
        row.get(6)?,
        row.get(7)?,
    ))
}

pub(crate) fn document(
    (did, pid, title, source, created, tags, description, reference): DocumentRow,
) -> Result<Document, StoreError> {
    Ok(Document {
        id: id(&did)?,
        project_id: id(&pid)?,
        title,
        source: serde_json::from_str(&source).map_err(corrupt)?,
        created_at: Timestamp(created),
        tags: serde_json::from_str(&tags).map_err(corrupt)?,
        source_description: serde_json::from_str(&description).map_err(corrupt)?,
        reference: reference
            .map(|r| serde_json::from_str(&r))
            .transpose()
            .map_err(corrupt)?,
    })
}

/// Inserts or updates a document on `conn`, which may be a transaction's.
fn put_document_on(conn: &Connection, document: &Document) -> Result<(), StoreError> {
    conn.execute_cached(
        "INSERT INTO documents
            (id, project_id, title, source, created_at, tags, source_description, reference)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
         ON CONFLICT(id) DO UPDATE SET title = ?3, source = ?4, tags = ?6,
            source_description = ?7, reference = ?8",
        params![
            document.id.to_string(),
            document.project_id.to_string(),
            document.title,
            to_json(&document.source)?,
            document.created_at.0,
            to_json(&document.tags)?,
            to_json(&document.source_description)?,
            document.reference.as_ref().map(to_json).transpose()?,
        ],
    )
    .map_err(db)?;
    Ok(())
}

/// Puts a document in a collection on `conn`, which may be a transaction's; once only.
fn add_member_on(conn: &Connection, cid: CollectionId, did: DocumentId) -> Result<(), StoreError> {
    conn.execute_cached(
        "INSERT OR IGNORE INTO collection_documents (collection_id, document_id)
         VALUES (?1, ?2)",
        params![cid.to_string(), did.to_string()],
    )
    .map_err(db)?;
    Ok(())
}

/// Ties a job's source to a document on `conn`, which may be a transaction's; once only.
pub(crate) fn put_link_on(conn: &Connection, link: &DocumentLink) -> Result<(), StoreError> {
    conn.execute_cached(
        "INSERT OR IGNORE INTO document_links (document_id, job_id, source_id, linked_at)
         VALUES (?1, ?2, ?3, ?4)",
        params![
            link.document_id.to_string(),
            link.job_id.to_string(),
            link.source_id.to_string(),
            link.linked_at.0,
        ],
    )
    .map_err(db)?;
    Ok(())
}

impl ProjectStore for SqliteStore {
    fn put_project(&self, project: &Project) -> Result<(), StoreError> {
        self.conn()
            .execute(
                "INSERT INTO projects
                    (id, name, description, archived, created_at, updated_at, source_defaults,
                     kept_here)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                 ON CONFLICT(id) DO UPDATE SET name = ?2, description = ?3, archived = ?4,
                    updated_at = ?6, source_defaults = ?7, kept_here = ?8",
                params![
                    project.id.to_string(),
                    project.name,
                    project.description,
                    project.archived,
                    project.created_at.0,
                    project.updated_at.0,
                    to_json(&project.source_defaults)?,
                    project.kept_here.map(|t| t.0),
                ],
            )
            .map_err(db)?;
        Ok(())
    }

    fn projects(&self) -> Result<Vec<Project>, StoreError> {
        let conn = self.read();
        let mut stmt = conn
            .prepare(&format!(
                "SELECT {PROJECT_COLUMNS} FROM projects ORDER BY updated_at DESC"
            ))
            .map_err(db)?;
        let rows = stmt.query_map([], project_row).map_err(db)?;
        rows.map(|r| project(r.map_err(db)?)).collect()
    }

    fn project(&self, pid: ProjectId) -> Result<Project, StoreError> {
        let row = self
            .conn()
            .query_row(
                &format!("SELECT {PROJECT_COLUMNS} FROM projects WHERE id = ?1"),
                [pid.to_string()],
                project_row,
            )
            .optional()
            .map_err(db)?;
        project(row.ok_or(StoreError::NotFound)?)
    }

    fn project_counts(&self) -> Result<HashMap<ProjectId, ProjectCounts>, StoreError> {
        documents::counts(self)
    }

    fn delete_project(&self, pid: ProjectId) -> Result<(), StoreError> {
        let changed = self
            .conn()
            .execute("DELETE FROM projects WHERE id = ?1", [pid.to_string()])
            .map_err(db)?;
        found(changed)
    }

    fn dictionary_texts(&self) -> Result<Vec<(ProjectId, String)>, StoreError> {
        dictionary::texts(self)
    }

    fn put_collection(&self, collection: &Collection) -> Result<(), StoreError> {
        self.conn()
            .execute(
                "INSERT INTO collections (id, project_id, name, created_at) VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(id) DO UPDATE SET name = ?3",
                params![
                    collection.id.to_string(),
                    collection.project_id.to_string(),
                    collection.name,
                    collection.created_at.0,
                ],
            )
            .map_err(db)?;
        Ok(())
    }

    fn collections(&self, pid: ProjectId) -> Result<Vec<Collection>, StoreError> {
        let conn = self.read();
        let mut stmt = conn
            .prepare(
                "SELECT id, name, created_at FROM collections WHERE project_id = ?1
                 ORDER BY name COLLATE NOCASE, created_at",
            )
            .map_err(db)?;
        let rows = stmt
            .query_map([pid.to_string()], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?,
                ))
            })
            .map_err(db)?;
        rows.map(|r| {
            let (cid, name, created) = r.map_err(db)?;
            Ok(Collection {
                id: id(&cid)?,
                project_id: pid,
                name,
                created_at: Timestamp(created),
            })
        })
        .collect()
    }

    fn delete_collection(&self, cid: CollectionId) -> Result<(), StoreError> {
        let changed = self
            .conn()
            .execute("DELETE FROM collections WHERE id = ?1", [cid.to_string()])
            .map_err(db)?;
        found(changed)
    }

    fn put_document(&self, document: &Document) -> Result<(), StoreError> {
        put_document_on(&self.conn(), document)
    }

    fn put_decided(
        &self,
        documents: &[Document],
        records: &[kalamu_core::Memo],
    ) -> Result<(), StoreError> {
        let mut conn = self.conn();
        let tx = conn.transaction().map_err(db)?;
        for document in documents {
            put_document_on(&tx, document)?;
        }
        for memo in records {
            super::memos::put(&tx, memo)?;
        }
        tx.commit().map_err(db)
    }

    fn documents(&self, pid: ProjectId) -> Result<Vec<Document>, StoreError> {
        let conn = self.read();
        let mut stmt = conn
            .prepare(&format!(
                "SELECT {DOCUMENT_COLUMNS} FROM documents
                 WHERE project_id = ?1 ORDER BY created_at, rowid"
            ))
            .map_err(db)?;
        let rows = stmt
            .query_map([pid.to_string()], document_row)
            .map_err(db)?;
        rows.map(|r| document(r.map_err(db)?)).collect()
    }

    fn document(&self, did: DocumentId) -> Result<Document, StoreError> {
        let row = self
            .conn()
            .query_row(
                &format!("SELECT {DOCUMENT_COLUMNS} FROM documents WHERE id = ?1"),
                [did.to_string()],
                document_row,
            )
            .optional()
            .map_err(db)?;
        document(row.ok_or(StoreError::NotFound)?)
    }

    fn documents_holding(
        &self,
        project: ProjectId,
        sha256: &str,
    ) -> Result<Vec<Document>, StoreError> {
        documents::holding(self, project, sha256)
    }

    fn tags(&self, project: ProjectId) -> Result<Vec<String>, StoreError> {
        documents::tags(self, project)
    }

    fn delete_document(&self, did: DocumentId) -> Result<(), StoreError> {
        let changed = self
            .conn()
            .execute("DELETE FROM documents WHERE id = ?1", [did.to_string()])
            .map_err(db)?;
        found(changed)
    }

    fn add_member(&self, cid: CollectionId, did: DocumentId) -> Result<(), StoreError> {
        add_member_on(&self.conn(), cid, did)
    }

    fn remove_member(&self, cid: CollectionId, did: DocumentId) -> Result<(), StoreError> {
        self.conn()
            .execute(
                "DELETE FROM collection_documents WHERE collection_id = ?1 AND document_id = ?2",
                params![cid.to_string(), did.to_string()],
            )
            .map_err(db)?;
        Ok(())
    }

    fn members(&self, pid: ProjectId) -> Result<Vec<(CollectionId, DocumentId)>, StoreError> {
        let conn = self.read();
        let mut stmt = conn
            .prepare(
                "SELECT m.collection_id, m.document_id FROM collection_documents m
                 JOIN collections c ON c.id = m.collection_id WHERE c.project_id = ?1",
            )
            .map_err(db)?;
        let rows = stmt
            .query_map([pid.to_string()], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(db)?;
        rows.map(|r| {
            let (c, d) = r.map_err(db)?;
            Ok((id(&c)?, id(&d)?))
        })
        .collect()
    }

    fn document_collections(&self, document: DocumentId) -> Result<Vec<CollectionId>, StoreError> {
        documents::collections(self, document)
    }

    fn put_link(&self, link: &DocumentLink) -> Result<(), StoreError> {
        put_link_on(&self.conn(), link)
    }

    fn attach_documents(
        &self,
        documents: &[Document],
        members: &[(CollectionId, DocumentId)],
        links: &[DocumentLink],
    ) -> Result<(), StoreError> {
        let mut conn = self.conn();
        let tx = conn.transaction().map_err(db)?;
        for document in documents {
            put_document_on(&tx, document)?;
        }
        for &(cid, did) in members {
            add_member_on(&tx, cid, did)?;
        }
        for link in links {
            put_link_on(&tx, link)?;
        }
        tx.commit().map_err(db)
    }

    fn remove_link(&self, did: DocumentId, job: JobId, source: SourceId) -> Result<(), StoreError> {
        self.conn()
            .execute(
                "DELETE FROM document_links
                 WHERE document_id = ?1 AND job_id = ?2 AND source_id = ?3",
                params![did.to_string(), job.to_string(), source.to_string()],
            )
            .map_err(db)?;
        Ok(())
    }

    fn links(&self, pid: ProjectId) -> Result<Vec<DocumentLink>, StoreError> {
        links_where(
            &self.read(),
            "JOIN documents d ON d.id = l.document_id WHERE d.project_id = ?1",
            &[pid.to_string()],
        )
    }

    fn document_links(&self, document: DocumentId) -> Result<Vec<DocumentLink>, StoreError> {
        documents::links(self, document)
    }

    fn links_of(&self, job: JobId, source: SourceId) -> Result<Vec<DocumentLink>, StoreError> {
        // Found through `document_links_by_job`.
        links_where(
            &self.conn(),
            "WHERE l.job_id = ?1 AND l.source_id = ?2",
            &[job.to_string(), source.to_string()],
        )
    }

    fn set_preferred(
        &self,
        did: DocumentId,
        task: Task,
        choice: Option<(JobId, SetupId)>,
    ) -> Result<(), StoreError> {
        let conn = self.conn();
        match choice {
            Some((job, setup)) => conn.execute(
                "INSERT INTO preferred_results (document_id, task, job_id, setup_id)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(document_id, task) DO UPDATE SET job_id = ?3, setup_id = ?4",
                params![
                    did.to_string(),
                    task.as_str(),
                    job.to_string(),
                    setup.to_string()
                ],
            ),
            None => conn.execute(
                "DELETE FROM preferred_results WHERE document_id = ?1 AND task = ?2",
                params![did.to_string(), task.as_str()],
            ),
        }
        .map_err(db)?;
        Ok(())
    }

    fn preferred(&self, pid: ProjectId) -> Result<Vec<PreferredResult>, StoreError> {
        let conn = self.read();
        let mut stmt = conn
            .prepare(
                "SELECT p.document_id, p.task, p.job_id, p.setup_id FROM preferred_results p
                 JOIN documents d ON d.id = p.document_id WHERE d.project_id = ?1",
            )
            .map_err(db)?;
        let rows = stmt
            .query_map([pid.to_string()], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                ))
            })
            .map_err(db)?;
        rows.map(|r| {
            let (d, t, j, s) = r.map_err(db)?;
            Ok(PreferredResult {
                document_id: id(&d)?,
                task: task(&t)?,
                job_id: id(&j)?,
                setup_id: id(&s)?,
            })
        })
        .collect()
    }

    fn set_review_sample(
        &self,
        project: ProjectId,
        scope: &str,
        sample: Option<&SampleSpec>,
    ) -> Result<(), StoreError> {
        checks::set_sample(self, project, scope, sample)
    }

    fn review_sample(
        &self,
        project: ProjectId,
        scope: &str,
    ) -> Result<Option<SampleSpec>, StoreError> {
        checks::sample(self, project, scope)
    }

    fn put_kept_aside(&self, project: ProjectId, kept: &KeptAside) -> Result<(), StoreError> {
        checks::put_kept(self, project, kept)
    }

    fn remove_kept_aside(
        &self,
        project: ProjectId,
        job: JobId,
        setup: SetupId,
        source: SourceId,
        index: Option<u32>,
    ) -> Result<(), StoreError> {
        checks::remove_kept(self, project, (job, setup, source, index))
    }

    fn kept_aside(&self, project: ProjectId) -> Result<Vec<KeptAside>, StoreError> {
        checks::kept(self, project)
    }

    fn set_result_aside(
        &self,
        project: ProjectId,
        scope: &str,
        result: (JobId, SetupId),
        aside: Option<Timestamp>,
    ) -> Result<(), StoreError> {
        checks::set_aside(self, project, scope, result, aside)
    }

    fn results_set_aside(
        &self,
        project: ProjectId,
        scope: &str,
    ) -> Result<Vec<(JobId, SetupId)>, StoreError> {
        checks::set_aside_of(self, project, scope)
    }

    fn project_folders(&self, project: ProjectId) -> Result<Vec<ProjectFolder>, StoreError> {
        super::new_files::folders(self, project)
    }

    fn folder_files(&self, project: ProjectId) -> Result<Vec<FolderFile>, StoreError> {
        super::new_files::files(self, project)
    }

    fn put_project_folder(
        &self,
        project: ProjectId,
        folder: &ProjectFolder,
    ) -> Result<(), StoreError> {
        super::new_files::put_folder(self, project, folder)
    }

    fn note_in_folders(
        &self,
        project: ProjectId,
        folders: &[ProjectFolder],
        files: &[FolderFile],
    ) -> Result<(), StoreError> {
        super::new_files::note(self, project, folders, files)
    }

    fn put_handoff(&self, handoff: &Handoff, links: &[DocumentLink]) -> Result<(), StoreError> {
        super::handoffs::put(self, handoff, links)
    }

    fn handoffs(&self, project: ProjectId) -> Result<Vec<HandoffSummary>, StoreError> {
        super::handoffs::list(self, project)
    }

    fn handoff(&self, id: HandoffId) -> Result<Handoff, StoreError> {
        super::handoffs::get(self, id)
    }

    fn handoff_of_job(&self, job: JobId) -> Result<Option<HandoffSummary>, StoreError> {
        super::handoffs::of_job(self, job)
    }

    fn reuse_decisions(
        &self,
        project: ProjectId,
    ) -> Result<Vec<kalamu_core::ReuseDecision>, StoreError> {
        super::reuse_decisions::list(self, project)
    }

    fn put_reuse_decision(&self, decision: &kalamu_core::ReuseDecision) -> Result<(), StoreError> {
        super::reuse_decisions::put(self, decision)
    }

    fn delete_reuse_decision(&self, id: kalamu_core::ReuseDecisionId) -> Result<(), StoreError> {
        super::reuse_decisions::delete(self, id)
    }

    fn memos(&self, project: ProjectId) -> Result<Vec<kalamu_core::Memo>, StoreError> {
        super::memos::list(self, project)
    }

    fn put_memo(&self, memo: &kalamu_core::Memo) -> Result<(), StoreError> {
        super::memos::put(&self.conn(), memo)
    }

    fn delete_memo(&self, id: kalamu_core::MemoId) -> Result<(), StoreError> {
        super::memos::delete(self, id)
    }
}
