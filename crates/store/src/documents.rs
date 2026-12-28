//! What the list of projects and a document's page need without reading the project: how much
//! each project holds, counted where it is kept, the tags its documents carry, and one
//! document's own links, collections and copies. Each answers what the whole reads answer
//! ([`kalamu_core::ProjectStore`]'s `documents`, `collections`, `links` and `members`), which
//! `tests/documents.rs` holds them to.

use std::collections::HashMap;

use kalamu_core::{
    CollectionId, Document, DocumentId, DocumentLink, ProjectCounts, ProjectId, StoreError,
};
use rusqlite::params;

use super::projects::{DOCUMENT_COLUMNS, document, document_row, id, links_where};
use super::{SqliteStore, corrupt, db};

/// Every project, one that holds nothing included; a job is counted once however many of the
/// project's documents it read.
const COUNTS: &str = "SELECT p.id,
        (SELECT COUNT(*) FROM documents WHERE project_id = p.id),
        (SELECT COUNT(*) FROM collections WHERE project_id = p.id),
        (SELECT COUNT(DISTINCT l.job_id) FROM documents d
            JOIN document_links l ON l.document_id = d.id WHERE d.project_id = p.id)
    FROM projects p";

pub(crate) fn counts(store: &SqliteStore) -> Result<HashMap<ProjectId, ProjectCounts>, StoreError> {
    let conn = store.read();
    let mut stmt = conn.prepare_cached(COUNTS).map_err(db)?;
    let rows = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                ProjectCounts {
                    documents: row.get(1)?,
                    collections: row.get(2)?,
                    jobs: row.get(3)?,
                },
            ))
        })
        .map_err(db)?;
    rows.map(|r| {
        let (project, counts) = r.map_err(db)?;
        Ok((id(&project)?, counts))
    })
    .collect()
}

pub(crate) fn tags(store: &SqliteStore, project: ProjectId) -> Result<Vec<String>, StoreError> {
    let conn = store.read();
    let mut stmt = conn
        .prepare_cached(
            "SELECT tags FROM documents WHERE project_id = ?1 AND tags <> '[]'
             ORDER BY created_at, rowid",
        )
        .map_err(db)?;
    let rows = stmt
        .query_map([project.to_string()], |row| row.get::<_, String>(0))
        .map_err(db)?;
    let mut tags = Vec::new();
    for row in rows {
        tags.extend(serde_json::from_str::<Vec<String>>(&row.map_err(db)?).map_err(corrupt)?);
    }
    Ok(tags)
}

pub(crate) fn links(
    store: &SqliteStore,
    document: DocumentId,
) -> Result<Vec<DocumentLink>, StoreError> {
    links_where(
        &store.read(),
        "WHERE l.document_id = ?1",
        &[document.to_string()],
    )
}

pub(crate) fn collections(
    store: &SqliteStore,
    document: DocumentId,
) -> Result<Vec<CollectionId>, StoreError> {
    let conn = store.read();
    // Found through `collection_documents_by_document`.
    let mut stmt = conn
        .prepare_cached("SELECT collection_id FROM collection_documents WHERE document_id = ?1")
        .map_err(db)?;
    let rows = stmt
        .query_map([document.to_string()], |row| row.get::<_, String>(0))
        .map_err(db)?;
    rows.map(|r| id(&r.map_err(db)?)).collect()
}

pub(crate) fn holding(
    store: &SqliteStore,
    project: ProjectId,
    sha256: &str,
) -> Result<Vec<Document>, StoreError> {
    let conn = store.read();
    // A source is kept as JSON. SQLite passes over those the hash is nowhere in, and the few
    // left are read: it may be a page's, or what the file was made from.
    let mut stmt = conn
        .prepare_cached(&format!(
            "SELECT {DOCUMENT_COLUMNS} FROM documents
             WHERE project_id = ?1 AND instr(source, ?2) > 0 ORDER BY created_at, rowid"
        ))
        .map_err(db)?;
    let rows = stmt
        .query_map(params![project.to_string(), sha256], document_row)
        .map_err(db)?;
    let mut held = Vec::new();
    for row in rows {
        let document = document(row.map_err(db)?)?;
        if document.source.sha256 == sha256 {
            held.push(document);
        }
    }
    Ok(held)
}
