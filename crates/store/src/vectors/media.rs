//! The media half of the vector index: a vector for each page read as a picture and each part of a
//! recording heard, kept by document and by the file's fingerprint (#475). Each function is the
//! [`VectorIndex`](kalamu_core::VectorIndex) method that calls it.

use std::ops::ControlFlow;

use kalamu_core::{
    DocumentId, EmbeddingSpace, MediaKind, MediaPlace, MediaStamp, MediaVector, StoreError,
};
use rusqlite::params;

use super::{AT_ONCE, SqliteVectors, placeholders, read_blob, space_and, to_blob};
use crate::{Cached, corrupt, db};

/// Documents at a time whose vectors are read, each perhaps of hundreds of pages: a preparation
/// writes what it embeds between two such readings.
const READ_AT_ONCE: usize = 50;

fn kind_of(name: &str) -> Result<MediaKind, StoreError> {
    MediaKind::parse(name).ok_or_else(|| StoreError::Corrupt(format!("unknown media kind: {name}")))
}

pub(super) fn stamps(
    index: &SqliteVectors,
    space: &EmbeddingSpace,
    documents: &[DocumentId],
) -> Result<Vec<MediaStamp>, StoreError> {
    if documents.is_empty() {
        return Ok(Vec::new());
    }
    let conn = index.conn();
    let mut out = Vec::new();
    for some in documents.chunks(AT_ONCE) {
        let sql = format!(
            "SELECT document_id, sha256, kind, part, of FROM media_vectors
             WHERE provider = ?1 AND model = ?2 AND dimensions = ?3
             AND document_id IN ({})",
            placeholders(3, some.len())
        );
        let mut stmt = conn.prepare(&sql).map_err(db)?;
        let mut rows = stmt
            .query(rusqlite::params_from_iter(space_and(space, some)))
            .map_err(db)?;
        while let Some(row) = rows.next().map_err(db)? {
            let doc_id: String = row.get(0).map_err(db)?;
            out.push(MediaStamp {
                document_id: doc_id.parse().map_err(corrupt)?,
                sha256: row.get(1).map_err(db)?,
                kind: kind_of(row.get_ref(2).map_err(db)?.as_str().map_err(corrupt)?)?,
                part: row.get(3).map_err(db)?,
                of: row.get(4).map_err(db)?,
            });
        }
    }
    Ok(out)
}

pub(super) fn put(
    index: &SqliteVectors,
    space: &EmbeddingSpace,
    items: &[MediaVector],
) -> Result<(), StoreError> {
    if items.is_empty() {
        return Ok(());
    }
    {
        let mut conn = index.conn();
        let tx = conn.transaction().map_err(db)?;
        for item in items {
            let doc_id = item.document_id.to_string();
            let kind = item.kind.as_str();
            // Drop stale vectors from an older version of the same document file.
            tx.execute_cached(
                "DELETE FROM media_vectors
                 WHERE provider = ?1 AND model = ?2 AND dimensions = ?3
                 AND document_id = ?4 AND kind = ?5 AND sha256 <> ?6",
                params![
                    space.provider.as_str(),
                    space.model,
                    space.dimensions,
                    doc_id,
                    kind,
                    item.sha256,
                ],
            )
            .map_err(db)?;
            tx.execute_cached(
                "INSERT OR REPLACE INTO media_vectors
                 (provider, model, dimensions, document_id, sha256, kind, part, of,
                  page, start_ms, end_ms, vector)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
                params![
                    space.provider.as_str(),
                    space.model,
                    space.dimensions,
                    doc_id,
                    item.sha256,
                    kind,
                    item.part,
                    item.of,
                    item.page,
                    item.start_ms.map(|v| v as i64),
                    item.end_ms.map(|v| v as i64),
                    to_blob(&item.vector),
                ],
            )
            .map_err(db)?;
        }
        tx.commit().map_err(db)?;
    }
    index.changed();
    Ok(())
}

pub(super) fn each(
    index: &SqliteVectors,
    space: &EmbeddingSpace,
    documents: &[DocumentId],
    visit: &mut dyn FnMut(MediaPlace<'_>, &[f32]) -> ControlFlow<()>,
) -> Result<(), StoreError> {
    // One vector's room, filled again for each row.
    let mut numbers: Vec<f32> = Vec::with_capacity(space.dimensions as usize);
    for some in documents.chunks(READ_AT_ONCE) {
        let sql = format!(
            "SELECT document_id, sha256, kind, part, page, start_ms, end_ms, vector
             FROM media_vectors
             WHERE provider = ?1 AND model = ?2 AND dimensions = ?3
             AND document_id IN ({})",
            placeholders(3, some.len())
        );
        let asked = space_and(space, some);
        let conn = index.conn();
        let mut stmt = conn.prepare(&sql).map_err(db)?;
        let mut rows = stmt.query(rusqlite::params_from_iter(asked)).map_err(db)?;
        while let Some(row) = rows.next().map_err(db)? {
            let document = row.get_ref(0).map_err(db)?.as_str().map_err(corrupt)?;
            let kind = row.get_ref(2).map_err(db)?.as_str().map_err(corrupt)?;
            let start_ms: Option<i64> = row.get(5).map_err(db)?;
            let end_ms: Option<i64> = row.get(6).map_err(db)?;
            let place = MediaPlace {
                document_id: document.parse().map_err(corrupt)?,
                sha256: row.get_ref(1).map_err(db)?.as_str().map_err(corrupt)?,
                kind: kind_of(kind)?,
                part: row.get(3).map_err(db)?,
                page: row.get(4).map_err(db)?,
                start_ms: start_ms.and_then(|v| u64::try_from(v).ok()),
                end_ms: end_ms.and_then(|v| u64::try_from(v).ok()),
            };
            let blob = row.get_ref(7).map_err(db)?.as_blob().map_err(corrupt)?;
            read_blob(blob, &mut numbers)?;
            if visit(place, &numbers).is_break() {
                return Ok(());
            }
        }
    }
    Ok(())
}

pub(super) fn documents(index: &SqliteVectors) -> Result<Vec<DocumentId>, StoreError> {
    let conn = index.conn();
    let mut stmt = conn
        .prepare("SELECT DISTINCT document_id FROM media_vectors")
        .map_err(db)?;
    let rows = stmt
        .query_map([], |row| row.get::<_, String>(0))
        .map_err(db)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row.map_err(db)?.parse().map_err(corrupt)?);
    }
    Ok(out)
}

pub(super) fn remove_document(
    index: &SqliteVectors,
    document: DocumentId,
) -> Result<(), StoreError> {
    index
        .conn()
        .execute(
            "DELETE FROM media_vectors WHERE document_id = ?1",
            [document.to_string()],
        )
        .map_err(db)?;
    index.changed();
    Ok(())
}

pub(super) fn remove_space(
    index: &SqliteVectors,
    space: &EmbeddingSpace,
    documents: &[DocumentId],
) -> Result<(), StoreError> {
    if documents.is_empty() {
        return Ok(());
    }
    {
        let mut conn = index.conn();
        let tx = conn.transaction().map_err(db)?;
        for some in documents.chunks(AT_ONCE) {
            let sql = format!(
                "DELETE FROM media_vectors
                 WHERE provider = ?1 AND model = ?2 AND dimensions = ?3
                 AND document_id IN ({})",
                placeholders(3, some.len())
            );
            tx.execute(&sql, rusqlite::params_from_iter(space_and(space, some)))
                .map_err(db)?;
        }
        tx.commit().map_err(db)?;
    }
    index.changed();
    Ok(())
}

pub(super) fn count(
    index: &SqliteVectors,
    space: &EmbeddingSpace,
    documents: &[DocumentId],
) -> Result<(u32, u64), StoreError> {
    if documents.is_empty() {
        return Ok((0, 0));
    }
    let conn = index.conn();
    let mut count = 0u32;
    let mut bytes = 0u64;
    for some in documents.chunks(AT_ONCE) {
        let sql = format!(
            "SELECT COUNT(*), SUM(LENGTH(vector)) FROM media_vectors
             WHERE provider = ?1 AND model = ?2 AND dimensions = ?3
             AND document_id IN ({})",
            placeholders(3, some.len())
        );
        let mut stmt = conn.prepare(&sql).map_err(db)?;
        let (c, b): (u32, Option<i64>) = stmt
            .query_row(rusqlite::params_from_iter(space_and(space, some)), |row| {
                Ok((row.get(0)?, row.get(1)?))
            })
            .map_err(db)?;
        count += c;
        bytes += u64::try_from(b.unwrap_or(0)).unwrap_or_default();
    }
    Ok((count, bytes))
}
