//! The vector index: each chunk's vector, as little-endian 32-bit floats, in a database file of
//! its own beside the job database and the word search's index.
//!
//! Nothing in it is authoritative, but unlike the word search's index it is not free to make
//! again: a cloud model bills each chunk embedded. A file whose layout is from another version
//! is emptied rather than trusted, and one SQLite cannot read at all is set aside and made
//! anew; the researcher is shown what preparing the text again would cost. A file that fails
//! to open for any other reason is left as it is.

use std::ops::ControlFlow;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};

use kalamu_core::{
    ChunkStamp, ChunkVector, DocumentId, EmbeddingSpace, JobId, MediaKind, MediaPlace, MediaStamp,
    MediaVector, PassageKey, ProviderId, SpaceSize, StoreError, VectorIndex, VectorPlace,
};
use rusqlite::{Connection, params};

use super::index_file::{Unreadable, open_index};
use super::{Cached, corrupt, db};

/// Raised whenever the layout below changes: an index of another version is emptied.
const VERSION: i64 = 1;

const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS chunks (
    provider TEXT NOT NULL,
    model TEXT NOT NULL,
    dimensions INTEGER NOT NULL,
    job_id TEXT NOT NULL,
    setup_id TEXT NOT NULL,
    source_id TEXT NOT NULL,
    idx INTEGER NOT NULL,
    chunk INTEGER NOT NULL,
    of INTEGER NOT NULL,
    stamp TEXT NOT NULL,
    content TEXT NOT NULL,
    start INTEGER NOT NULL,
    end INTEGER NOT NULL,
    vector BLOB NOT NULL,
    PRIMARY KEY (provider, model, dimensions, job_id, setup_id, source_id, idx, chunk)
);
CREATE INDEX IF NOT EXISTS chunks_by_job ON chunks(job_id);
CREATE TABLE IF NOT EXISTS media_vectors (
    provider TEXT NOT NULL,
    model TEXT NOT NULL,
    dimensions INTEGER NOT NULL,
    document_id TEXT NOT NULL,
    sha256 TEXT NOT NULL,
    kind TEXT NOT NULL,
    part INTEGER NOT NULL,
    of INTEGER NOT NULL,
    page INTEGER,
    start_ms INTEGER,
    end_ms INTEGER,
    vector BLOB NOT NULL,
    PRIMARY KEY (provider, model, dimensions, document_id, sha256, kind, part)
);
CREATE INDEX IF NOT EXISTS media_vectors_by_doc ON media_vectors(document_id);
"#;

pub struct SqliteVectors {
    conn: Mutex<Connection>,
    generation: AtomicU64,
}

/// The vector as stored: each number's four bytes, least significant first.
pub fn to_blob(vector: &[f32]) -> Vec<u8> {
    vector.iter().flat_map(|x| x.to_le_bytes()).collect()
}

pub fn from_blob(blob: &[u8]) -> Result<Vec<f32>, StoreError> {
    let (numbers, rest) = blob.as_chunks::<4>();
    if !rest.is_empty() {
        return Err(StoreError::Corrupt("a vector of broken length".into()));
    }
    Ok(numbers.iter().map(|b| f32::from_le_bytes(*b)).collect())
}

/// [`from_blob`] into `numbers`, in place of what it held: one vector's room serves every row
/// read in turn.
fn read_blob(blob: &[u8], numbers: &mut Vec<f32>) -> Result<(), StoreError> {
    let (stored, rest) = blob.as_chunks::<4>();
    if !rest.is_empty() {
        return Err(StoreError::Corrupt("a vector of broken length".into()));
    }
    numbers.clear();
    numbers.extend(stored.iter().map(|b| f32::from_le_bytes(*b)));
    Ok(())
}

impl SqliteVectors {
    /// Opens the index file. One SQLite says is not a database, or is damaged, is set aside as
    /// `<name>.unreadable` and made anew; any other failure is returned and the file kept,
    /// since its vectors were billed.
    pub fn open(path: &Path) -> Result<Self, StoreError> {
        open_index(path, Unreadable::SetAside, Self::open_file)
    }

    fn open_file(path: &Path) -> rusqlite::Result<Self> {
        let conn = Connection::open(path)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        crate::forget_deleted(&conn)?;
        Self::init(conn)
    }

    /// A private index in memory, for tests.
    pub fn in_memory() -> Result<Self, StoreError> {
        Connection::open_in_memory()
            .and_then(Self::init)
            .map_err(db)
    }

    fn init(conn: Connection) -> rusqlite::Result<Self> {
        let version: i64 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
        if version != VERSION {
            conn.execute_batch("DROP TABLE IF EXISTS chunks; DROP TABLE IF EXISTS media_vectors;")?;
        }
        conn.execute_batch(SCHEMA)?;
        conn.pragma_update(None, "user_version", VERSION)?;
        Ok(Self {
            conn: Mutex::new(conn),
            generation: AtomicU64::new(1),
        })
    }

    fn conn(&self) -> MutexGuard<'_, Connection> {
        self.conn
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn changed(&self) {
        self.generation.fetch_add(1, Ordering::SeqCst);
    }
}

fn parse_key(job: &str, setup: &str, source: &str, index: u32) -> Result<PassageKey, StoreError> {
    Ok(PassageKey {
        job_id: job.parse().map_err(corrupt)?,
        setup_id: setup.parse().map_err(corrupt)?,
        source_id: source.parse().map_err(corrupt)?,
        index,
    })
}

/// `?1, ?2, …` for a list of jobs after `before` other arguments.
fn placeholders(before: usize, n: usize) -> String {
    (0..n)
        .map(|i| format!("?{}", before + i + 1))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The space's three columns, then the jobs, as one list of arguments.
fn space_and_jobs(space: &EmbeddingSpace, jobs: &[JobId]) -> Vec<rusqlite::types::Value> {
    let mut args: Vec<rusqlite::types::Value> = vec![
        space.provider.as_str().to_string().into(),
        space.model.clone().into(),
        i64::from(space.dimensions).into(),
    ];
    args.extend(jobs.iter().map(|j| j.to_string().into()));
    args
}

/// The space's three columns, then the documents, as one list of arguments.
fn space_and_docs(space: &EmbeddingSpace, docs: &[DocumentId]) -> Vec<rusqlite::types::Value> {
    let mut args: Vec<rusqlite::types::Value> = vec![
        space.provider.as_str().to_string().into(),
        space.model.clone().into(),
        i64::from(space.dimensions).into(),
    ];
    args.extend(docs.iter().map(|d| d.to_string().into()));
    args
}

/// Jobs at a time in one query, well under SQLite's limit of arguments.
const JOBS_AT_ONCE: usize = 500;

/// Documents at a time whose media vectors are read, each perhaps of hundreds of pages: a
/// preparation writes what it embeds between two such readings.
const MEDIA_READ_AT_ONCE: usize = 50;

impl VectorIndex for SqliteVectors {
    fn stamps(&self, space: &EmbeddingSpace, job: JobId) -> Result<Vec<ChunkStamp>, StoreError> {
        let conn = self.conn();
        let mut stmt = conn
            .prepare_cached(
                "SELECT setup_id, source_id, idx, chunk, of, stamp, content FROM chunks
                 WHERE provider = ?1 AND model = ?2 AND dimensions = ?3 AND job_id = ?4",
            )
            .map_err(db)?;
        let job_text = job.to_string();
        let rows = stmt
            .query_map(
                params![
                    space.provider.as_str(),
                    space.model,
                    space.dimensions,
                    job_text
                ],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, u32>(2)?,
                        row.get::<_, u32>(3)?,
                        row.get::<_, u32>(4)?,
                        row.get::<_, String>(5)?,
                        row.get::<_, String>(6)?,
                    ))
                },
            )
            .map_err(db)?;
        let mut out = Vec::new();
        for row in rows {
            let (setup, source, index, chunk, of, stamp, content) = row.map_err(db)?;
            out.push(ChunkStamp {
                key: parse_key(&job_text, &setup, &source, index)?,
                chunk,
                of,
                stamp,
                content,
            });
        }
        Ok(out)
    }

    fn put(&self, space: &EmbeddingSpace, chunks: &[ChunkVector]) -> Result<(), StoreError> {
        let mut conn = self.conn();
        let tx = conn.transaction().map_err(db)?;
        for c in chunks {
            let k = &c.key;
            let key = params![
                space.provider.as_str(),
                space.model,
                space.dimensions,
                k.job_id.to_string(),
                k.setup_id.to_string(),
                k.source_id.to_string(),
                k.index,
            ];
            // Chunks cut from another text of the passage are stale: gone. Those of the same
            // text take the newer stamp.
            tx.execute_cached(
                "DELETE FROM chunks WHERE provider = ?1 AND model = ?2 AND dimensions = ?3
                 AND job_id = ?4 AND setup_id = ?5 AND source_id = ?6 AND idx = ?7
                 AND content <> ?8",
                rusqlite::params_from_iter(
                    key.iter()
                        .copied()
                        .chain([&c.content as &dyn rusqlite::ToSql]),
                ),
            )
            .map_err(db)?;
            tx.execute_cached(
                "UPDATE chunks SET stamp = ?8 WHERE provider = ?1 AND model = ?2
                 AND dimensions = ?3 AND job_id = ?4 AND setup_id = ?5 AND source_id = ?6
                 AND idx = ?7",
                rusqlite::params_from_iter(
                    key.iter()
                        .copied()
                        .chain([&c.stamp as &dyn rusqlite::ToSql]),
                ),
            )
            .map_err(db)?;
            tx.execute_cached(
                "INSERT OR REPLACE INTO chunks (provider, model, dimensions, job_id, setup_id,
                 source_id, idx, chunk, of, stamp, content, start, end, vector)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
                params![
                    space.provider.as_str(),
                    space.model,
                    space.dimensions,
                    k.job_id.to_string(),
                    k.setup_id.to_string(),
                    k.source_id.to_string(),
                    k.index,
                    c.chunk,
                    c.of,
                    c.stamp,
                    c.content,
                    c.start,
                    c.end,
                    to_blob(&c.vector),
                ],
            )
            .map_err(db)?;
        }
        tx.commit().map_err(db)?;
        self.changed();
        Ok(())
    }

    fn restamp(
        &self,
        space: &EmbeddingSpace,
        key: &PassageKey,
        content: &str,
        stamp: &str,
    ) -> Result<(), StoreError> {
        let changed = self
            .conn()
            .execute(
                "UPDATE chunks SET stamp = ?9 WHERE provider = ?1 AND model = ?2
                 AND dimensions = ?3 AND job_id = ?4 AND setup_id = ?5 AND source_id = ?6
                 AND idx = ?7 AND content = ?8",
                params![
                    space.provider.as_str(),
                    space.model,
                    space.dimensions,
                    key.job_id.to_string(),
                    key.setup_id.to_string(),
                    key.source_id.to_string(),
                    key.index,
                    content,
                    stamp,
                ],
            )
            .map_err(db)?;
        // A stamp that changed is held in memory beside the vectors (a search compares it with
        // the passage's own), so what is held is read again; no row changed, nothing is.
        if changed > 0 {
            self.changed();
        }
        Ok(())
    }

    fn remove_passages(&self, keys: &[PassageKey]) -> Result<(), StoreError> {
        let mut conn = self.conn();
        let tx = conn.transaction().map_err(db)?;
        for k in keys {
            tx.execute_cached(
                "DELETE FROM chunks WHERE job_id = ?1 AND setup_id = ?2 AND source_id = ?3
                 AND idx = ?4",
                params![
                    k.job_id.to_string(),
                    k.setup_id.to_string(),
                    k.source_id.to_string(),
                    k.index
                ],
            )
            .map_err(db)?;
        }
        tx.commit().map_err(db)?;
        self.changed();
        Ok(())
    }

    fn vectors(
        &self,
        space: &EmbeddingSpace,
        jobs: &[JobId],
    ) -> Result<Vec<ChunkVector>, StoreError> {
        let conn = self.conn();
        let mut out = Vec::new();
        for some in jobs.chunks(JOBS_AT_ONCE) {
            let sql = format!(
                "SELECT job_id, setup_id, source_id, idx, chunk, of, stamp, content, start, end,
                 vector FROM chunks
                 WHERE provider = ?1 AND model = ?2 AND dimensions = ?3 AND of > 0
                 AND job_id IN ({})",
                placeholders(3, some.len())
            );
            let mut stmt = conn.prepare(&sql).map_err(db)?;
            let mut rows = stmt
                .query(rusqlite::params_from_iter(space_and_jobs(space, some)))
                .map_err(db)?;
            while let Some(row) = rows.next().map_err(db)? {
                let job: String = row.get(0).map_err(db)?;
                let setup: String = row.get(1).map_err(db)?;
                let source: String = row.get(2).map_err(db)?;
                let blob = row.get_ref(10).map_err(db)?.as_blob().map_err(corrupt)?;
                out.push(ChunkVector {
                    key: parse_key(&job, &setup, &source, row.get(3).map_err(db)?)?,
                    chunk: row.get(4).map_err(db)?,
                    of: row.get(5).map_err(db)?,
                    stamp: row.get(6).map_err(db)?,
                    content: row.get(7).map_err(db)?,
                    start: row.get(8).map_err(db)?,
                    end: row.get(9).map_err(db)?,
                    vector: from_blob(blob)?,
                });
            }
        }
        Ok(out)
    }

    fn each_vector(
        &self,
        space: &EmbeddingSpace,
        jobs: &[JobId],
        visit: &mut dyn FnMut(VectorPlace, &[f32]),
    ) -> Result<(), StoreError> {
        let conn = self.conn();
        // One vector's room, filled again for each row: neither the rows nor their contents
        // are kept here.
        let mut numbers: Vec<f32> = Vec::with_capacity(space.dimensions as usize);
        for some in jobs.chunks(JOBS_AT_ONCE) {
            let sql = format!(
                "SELECT job_id, setup_id, source_id, idx, stamp, start, end, vector FROM chunks
                 WHERE provider = ?1 AND model = ?2 AND dimensions = ?3 AND of > 0
                 AND job_id IN ({})",
                placeholders(3, some.len())
            );
            let mut stmt = conn.prepare(&sql).map_err(db)?;
            let mut rows = stmt
                .query(rusqlite::params_from_iter(space_and_jobs(space, some)))
                .map_err(db)?;
            while let Some(row) = rows.next().map_err(db)? {
                let job = row.get_ref(0).map_err(db)?.as_str().map_err(corrupt)?;
                let setup = row.get_ref(1).map_err(db)?.as_str().map_err(corrupt)?;
                let source = row.get_ref(2).map_err(db)?.as_str().map_err(corrupt)?;
                let place = VectorPlace {
                    key: parse_key(job, setup, source, row.get(3).map_err(db)?)?,
                    stamp: row.get(4).map_err(db)?,
                    start: row.get(5).map_err(db)?,
                    end: row.get(6).map_err(db)?,
                };
                let blob = row.get_ref(7).map_err(db)?.as_blob().map_err(corrupt)?;
                read_blob(blob, &mut numbers)?;
                visit(place, &numbers);
            }
        }
        Ok(())
    }

    fn vectors_at_most(&self, space: &EmbeddingSpace, jobs: &[JobId]) -> Result<usize, StoreError> {
        let conn = self.conn();
        let mut most = 0usize;
        for some in jobs.chunks(JOBS_AT_ONCE) {
            // Counted in the table's key alone: a passage kept without a vector is counted
            // too, which makes this the most there can be.
            let sql = format!(
                "SELECT COUNT(*) FROM chunks
                 WHERE provider = ?1 AND model = ?2 AND dimensions = ?3 AND job_id IN ({})",
                placeholders(3, some.len())
            );
            let count: i64 = conn
                .query_row(
                    &sql,
                    rusqlite::params_from_iter(space_and_jobs(space, some)),
                    |row| row.get(0),
                )
                .map_err(db)?;
            most = most.saturating_add(usize::try_from(count).unwrap_or_default());
        }
        Ok(most)
    }

    fn indexed_jobs(&self) -> Result<Vec<JobId>, StoreError> {
        let conn = self.conn();
        let mut stmt = conn
            .prepare("SELECT DISTINCT job_id FROM chunks")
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

    fn forget_job(&self, job: JobId) -> Result<(), StoreError> {
        self.conn()
            .execute("DELETE FROM chunks WHERE job_id = ?1", [job.to_string()])
            .map_err(db)?;
        self.changed();
        Ok(())
    }

    fn spaces(&self, jobs: &[JobId]) -> Result<Vec<SpaceSize>, StoreError> {
        let conn = self.conn();
        let mut sizes: std::collections::BTreeMap<EmbeddingSpace, (u32, u64)> =
            std::collections::BTreeMap::new();
        for some in jobs.chunks(JOBS_AT_ONCE) {
            let sql = format!(
                "SELECT provider, model, dimensions, COUNT(*), SUM(LENGTH(vector))
                 FROM chunks WHERE of > 0 AND job_id IN ({})
                 GROUP BY provider, model, dimensions",
                placeholders(0, some.len())
            );
            let mut stmt = conn.prepare(&sql).map_err(db)?;
            let mut rows = stmt
                .query(rusqlite::params_from_iter(
                    some.iter().map(|j| j.to_string()),
                ))
                .map_err(db)?;
            while let Some(row) = rows.next().map_err(db)? {
                let space = EmbeddingSpace {
                    provider: ProviderId::new(row.get::<_, String>(0).map_err(db)?),
                    model: row.get(1).map_err(db)?,
                    dimensions: row.get(2).map_err(db)?,
                };
                let count: u32 = row.get(3).map_err(db)?;
                let bytes: i64 = row.get::<_, Option<i64>>(4).map_err(db)?.unwrap_or(0);
                let entry = sizes.entry(space).or_default();
                entry.0 += count;
                entry.1 += u64::try_from(bytes).unwrap_or_default();
            }
        }
        Ok(sizes
            .into_iter()
            .map(|(space, (chunks, bytes))| SpaceSize {
                space,
                chunks,
                bytes,
            })
            .collect())
    }

    fn remove_space(&self, space: &EmbeddingSpace, jobs: &[JobId]) -> Result<(), StoreError> {
        {
            let mut conn = self.conn();
            let tx = conn.transaction().map_err(db)?;
            for some in jobs.chunks(JOBS_AT_ONCE) {
                let sql = format!(
                    "DELETE FROM chunks WHERE provider = ?1 AND model = ?2 AND dimensions = ?3
                     AND job_id IN ({})",
                    placeholders(3, some.len())
                );
                tx.execute(
                    &sql,
                    rusqlite::params_from_iter(space_and_jobs(space, some)),
                )
                .map_err(db)?;
            }
            tx.commit().map_err(db)?;
        }
        self.changed();
        Ok(())
    }

    fn generation(&self) -> u64 {
        self.generation.load(Ordering::SeqCst)
    }

    fn media_stamps(
        &self,
        space: &EmbeddingSpace,
        documents: &[DocumentId],
    ) -> Result<Vec<MediaStamp>, StoreError> {
        if documents.is_empty() {
            return Ok(Vec::new());
        }
        let conn = self.conn();
        let mut out = Vec::new();
        for some in documents.chunks(JOBS_AT_ONCE) {
            let sql = format!(
                "SELECT document_id, sha256, kind, part, of FROM media_vectors
                 WHERE provider = ?1 AND model = ?2 AND dimensions = ?3
                 AND document_id IN ({})",
                placeholders(3, some.len())
            );
            let mut stmt = conn.prepare(&sql).map_err(db)?;
            let mut rows = stmt
                .query(rusqlite::params_from_iter(space_and_docs(space, some)))
                .map_err(db)?;
            while let Some(row) = rows.next().map_err(db)? {
                let doc_id: String = row.get(0).map_err(db)?;
                let kind_str: String = row.get(2).map_err(db)?;
                let kind = MediaKind::parse(&kind_str).ok_or_else(|| {
                    StoreError::Corrupt(format!("unknown media kind: {kind_str}"))
                })?;
                out.push(MediaStamp {
                    document_id: doc_id.parse().map_err(corrupt)?,
                    sha256: row.get(1).map_err(db)?,
                    kind,
                    part: row.get(3).map_err(db)?,
                    of: row.get(4).map_err(db)?,
                });
            }
        }
        Ok(out)
    }

    fn put_media(&self, space: &EmbeddingSpace, items: &[MediaVector]) -> Result<(), StoreError> {
        if items.is_empty() {
            return Ok(());
        }
        {
            let mut conn = self.conn();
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
        self.changed();
        Ok(())
    }

    fn each_media(
        &self,
        space: &EmbeddingSpace,
        documents: &[DocumentId],
        visit: &mut dyn FnMut(MediaPlace<'_>, &[f32]) -> ControlFlow<()>,
    ) -> Result<(), StoreError> {
        // One vector's room, filled again for each row.
        let mut numbers: Vec<f32> = Vec::with_capacity(space.dimensions as usize);
        for some in documents.chunks(MEDIA_READ_AT_ONCE) {
            let sql = format!(
                "SELECT document_id, sha256, kind, part, page, start_ms, end_ms, vector
                 FROM media_vectors
                 WHERE provider = ?1 AND model = ?2 AND dimensions = ?3
                 AND document_id IN ({})",
                placeholders(3, some.len())
            );
            let asked = space_and_docs(space, some);
            let conn = self.conn();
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
                    kind: MediaKind::parse(kind).ok_or_else(|| {
                        StoreError::Corrupt(format!("unknown media kind: {kind}"))
                    })?,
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

    fn media_documents(&self) -> Result<Vec<DocumentId>, StoreError> {
        let conn = self.conn();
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

    fn remove_media_document(&self, document: DocumentId) -> Result<(), StoreError> {
        self.conn()
            .execute(
                "DELETE FROM media_vectors WHERE document_id = ?1",
                [document.to_string()],
            )
            .map_err(db)?;
        self.changed();
        Ok(())
    }

    fn remove_media_space(
        &self,
        space: &EmbeddingSpace,
        documents: &[DocumentId],
    ) -> Result<(), StoreError> {
        if documents.is_empty() {
            return Ok(());
        }
        {
            let mut conn = self.conn();
            let tx = conn.transaction().map_err(db)?;
            for some in documents.chunks(JOBS_AT_ONCE) {
                let sql = format!(
                    "DELETE FROM media_vectors
                     WHERE provider = ?1 AND model = ?2 AND dimensions = ?3
                     AND document_id IN ({})",
                    placeholders(3, some.len())
                );
                tx.execute(
                    &sql,
                    rusqlite::params_from_iter(space_and_docs(space, some)),
                )
                .map_err(db)?;
            }
            tx.commit().map_err(db)?;
        }
        self.changed();
        Ok(())
    }

    fn media_space_count(
        &self,
        space: &EmbeddingSpace,
        documents: &[DocumentId],
    ) -> Result<(u32, u64), StoreError> {
        if documents.is_empty() {
            return Ok((0, 0));
        }
        let conn = self.conn();
        let mut count = 0u32;
        let mut bytes = 0u64;
        for some in documents.chunks(JOBS_AT_ONCE) {
            let sql = format!(
                "SELECT COUNT(*), SUM(LENGTH(vector)) FROM media_vectors
                 WHERE provider = ?1 AND model = ?2 AND dimensions = ?3
                 AND document_id IN ({})",
                placeholders(3, some.len())
            );
            let mut stmt = conn.prepare(&sql).map_err(db)?;
            let (c, b): (u32, Option<i64>) = stmt
                .query_row(
                    rusqlite::params_from_iter(space_and_docs(space, some)),
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .map_err(db)?;
            count += c;
            bytes += u64::try_from(b.unwrap_or(0)).unwrap_or_default();
        }
        Ok((count, bytes))
    }
}
