//! The search index: SQLite full-text search over the folded text of every passage, in a
//! database file of its own beside the job database.
//!
//! Nothing in it is authoritative. A file SQLite cannot read, or whose layout is from another
//! version, is emptied and made again from the job store by the next search; its own
//! connection means indexing never holds the lock the review and the engine use.
//!
//! Matching uses FTS5's trigram tokenizer, so a phrase is found anywhere in the text as the
//! review's search finds it, inside words too: Arabic joins its article and some prepositions
//! to the word, and a name is found within `l'Union` or `بالمسجد`. The text arrives folded
//! (capitals, accents, vowel marks and the way a letter is drawn set aside, runs of spaces made
//! one), so the tokenizer folds nothing more; the search crate also sets every mark that is not
//! a letter, a digit or a space between spaces, so that a word of two letters, standing between
//! two spaces, is found as three characters and more.

use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use kalamu_core::{IndexSize, JobId, Passage, PassageKey, PassageWords, SearchIndex, StoreError};
use rusqlite::{Connection, OptionalExtension, params};

use super::index_file::{Unreadable, open_index};
use super::{Cached, corrupt, db, to_json};

/// Raised whenever the layout below changes: an index of another version is made again.
const VERSION: i64 = 2;

/// How many passages' texts are read at once.
const VISITED: usize = 256;

const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS passages (
    id INTEGER PRIMARY KEY,
    job_id TEXT NOT NULL,
    setup_id TEXT NOT NULL,
    source_id TEXT NOT NULL,
    idx INTEGER NOT NULL,
    stamp TEXT NOT NULL,
    words INTEGER NOT NULL,
    reviewed INTEGER NOT NULL,
    data TEXT NOT NULL,
    UNIQUE (job_id, setup_id, source_id, idx)
);
CREATE VIRTUAL TABLE IF NOT EXISTS passage_text USING fts5(
    text,
    tokenize = 'trigram case_sensitive 1',
    content = '',
    contentless_delete = 1
);
"#;

pub struct SqliteIndex {
    conn: Mutex<Connection>,
}

impl SqliteIndex {
    /// Opens the index file. One SQLite says is not a database, or is damaged, is deleted and
    /// made anew: it holds nothing that the job store does not. Any other failure is returned
    /// and the file kept.
    pub fn open(path: &Path) -> Result<Self, StoreError> {
        open_index(path, Unreadable::Delete, Self::open_file)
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
        // Reading the schema checks the file is a database at all.
        let version: i64 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
        if version != VERSION {
            drop_tables(&conn)?;
        }
        create_tables(&conn)?;
        conn.pragma_update(None, "user_version", VERSION)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    fn conn(&self) -> MutexGuard<'_, Connection> {
        self.conn
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

fn drop_tables(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch("DROP TABLE IF EXISTS passage_text; DROP TABLE IF EXISTS passages;")
}

fn create_tables(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(SCHEMA)
}

/// Removes one passage and its text, on `conn`, which may be a transaction's.
fn remove(conn: &Connection, key: &PassageKey) -> Result<(), StoreError> {
    let id: Option<i64> = conn
        .prepare_cached(
            "SELECT id FROM passages
             WHERE job_id = ?1 AND setup_id = ?2 AND source_id = ?3 AND idx = ?4",
        )
        .and_then(|mut found| {
            found
                .query_row(
                    params![
                        key.job_id.to_string(),
                        key.setup_id.to_string(),
                        key.source_id.to_string(),
                        key.index,
                    ],
                    |row| row.get(0),
                )
                .optional()
        })
        .map_err(db)?;
    if let Some(id) = id {
        conn.execute_cached("DELETE FROM passage_text WHERE rowid = ?1", [id])
            .map_err(db)?;
        conn.execute_cached("DELETE FROM passages WHERE id = ?1", [id])
            .map_err(db)?;
    }
    Ok(())
}

fn parse_key(job: &str, setup: &str, source: &str, index: u32) -> Result<PassageKey, StoreError> {
    Ok(PassageKey {
        job_id: job.parse().map_err(corrupt)?,
        setup_id: setup.parse().map_err(corrupt)?,
        source_id: source.parse().map_err(corrupt)?,
        index,
    })
}

/// A literal phrase for FTS5: quoted, its own quotes doubled.
fn phrase(folded: &str) -> String {
    format!("\"{}\"", folded.replace('"', "\"\""))
}

/// Every term as a literal phrase, a term of each group required.
fn all_of(groups: &[Vec<String>]) -> String {
    groups
        .iter()
        .map(|group| {
            let any = group
                .iter()
                .map(|t| phrase(t))
                .collect::<Vec<_>>()
                .join(" OR ");
            format!("({any})")
        })
        .collect::<Vec<_>>()
        .join(" AND ")
}

impl SearchIndex for SqliteIndex {
    fn stamps(&self, job: JobId) -> Result<Vec<(PassageKey, String)>, StoreError> {
        let conn = self.conn();
        let mut stmt = conn
            .prepare("SELECT setup_id, source_id, idx, stamp FROM passages WHERE job_id = ?1")
            .map_err(db)?;
        let job_text = job.to_string();
        let rows = stmt
            .query_map([&job_text], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, u32>(2)?,
                    row.get::<_, String>(3)?,
                ))
            })
            .map_err(db)?;
        let mut out = Vec::new();
        for row in rows {
            let (setup, source, index, stamp) = row.map_err(db)?;
            out.push((parse_key(&job_text, &setup, &source, index)?, stamp));
        }
        Ok(out)
    }

    fn put_passages(&self, passages: &[(Passage, String)]) -> Result<(), StoreError> {
        let mut conn = self.conn();
        let tx = conn.transaction().map_err(db)?;
        for (passage, folded) in passages {
            remove(&tx, &passage.key)?;
            let key = &passage.key;
            tx.execute_cached(
                "INSERT INTO passages (job_id, setup_id, source_id, idx, stamp, words, reviewed, data)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    key.job_id.to_string(),
                    key.setup_id.to_string(),
                    key.source_id.to_string(),
                    key.index,
                    passage.stamp,
                    passage.words,
                    passage.reviewed,
                    to_json(passage)?,
                ],
            )
            .map_err(db)?;
            let id = tx.last_insert_rowid();
            tx.execute_cached(
                "INSERT INTO passage_text (rowid, text) VALUES (?1, ?2)",
                params![id, folded],
            )
            .map_err(db)?;
        }
        tx.commit().map_err(db)
    }

    fn remove_passages(&self, keys: &[PassageKey]) -> Result<(), StoreError> {
        let mut conn = self.conn();
        let tx = conn.transaction().map_err(db)?;
        for key in keys {
            remove(&tx, key)?;
        }
        tx.commit().map_err(db)
    }

    fn indexed_jobs(&self) -> Result<Vec<JobId>, StoreError> {
        let conn = self.conn();
        let mut stmt = conn
            .prepare("SELECT DISTINCT job_id FROM passages")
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
        let mut conn = self.conn();
        let tx = conn.transaction().map_err(db)?;
        tx.execute(
            "DELETE FROM passage_text WHERE rowid IN (SELECT id FROM passages WHERE job_id = ?1)",
            [job.to_string()],
        )
        .map_err(db)?;
        tx.execute("DELETE FROM passages WHERE job_id = ?1", [job.to_string()])
            .map_err(db)?;
        tx.commit().map_err(db)
    }

    fn find(&self, terms: &[Vec<String>], jobs: &[JobId]) -> Result<Vec<Passage>, StoreError> {
        let mut out = Vec::new();
        if !terms.is_empty() {
            self.visit(terms, jobs, &mut |passage| {
                out.push(passage);
                true
            })?;
        }
        Ok(out)
    }

    fn visit(
        &self,
        terms: &[Vec<String>],
        jobs: &[JobId],
        each: &mut dyn FnMut(Passage) -> bool,
    ) -> Result<(), StoreError> {
        // A term too short finds nothing rather than everything; so does a group without any.
        if jobs.is_empty()
            || terms
                .iter()
                .any(|g| g.is_empty() || g.iter().any(|t| t.chars().count() < 3))
        {
            return Ok(());
        }
        // The jobs as one argument, a JSON list, so that any number of them is one statement
        // and SQLite's limit of arguments is never met. The passages are put in order by their
        // keys alone, and their texts read a batch at a time, so that a word on every page of a
        // large project is never held in memory whole, nor the index kept from anyone else.
        let jobs: Vec<String> = jobs.iter().map(ToString::to_string).collect();
        let jobs = to_json(&jobs)?;
        const ORDER: &str = "ORDER BY p.job_id, p.setup_id, p.source_id, p.idx";
        let ids: Vec<i64> = {
            let conn = self.conn();
            let ids = if terms.is_empty() {
                conn.prepare_cached(&format!(
                    "SELECT p.id FROM passages p
                     WHERE p.job_id IN (SELECT value FROM json_each(?1)) {ORDER}"
                ))
                .and_then(|mut found| found.query_map([&jobs], |row| row.get(0))?.collect())
            } else {
                conn.prepare_cached(&format!(
                    "SELECT p.id FROM passage_text t JOIN passages p ON p.id = t.rowid
                     WHERE passage_text MATCH ?1
                     AND p.job_id IN (SELECT value FROM json_each(?2)) {ORDER}"
                ))
                .and_then(|mut found| {
                    found
                        .query_map(params![all_of(terms), jobs], |row| row.get(0))?
                        .collect()
                })
            };
            ids.map_err(db)?
        };
        for batch in ids.chunks(VISITED) {
            let mut texts = Vec::with_capacity(batch.len());
            {
                let conn = self.conn();
                let mut read = conn
                    .prepare_cached("SELECT data FROM passages WHERE id = ?1")
                    .map_err(db)?;
                for id in batch {
                    // One made again or removed meanwhile is left out.
                    texts.extend(
                        read.query_row([id], |row| row.get::<_, String>(0))
                            .optional()
                            .map_err(db)?,
                    );
                }
            }
            for text in texts {
                if !each(serde_json::from_str(&text).map_err(corrupt)?) {
                    return Ok(());
                }
            }
        }
        Ok(())
    }

    fn words(&self, jobs: &[JobId]) -> Result<Vec<PassageWords>, StoreError> {
        let jobs: Vec<String> = jobs.iter().map(ToString::to_string).collect();
        let conn = self.conn();
        let mut stmt = conn
            .prepare_cached(
                "SELECT job_id, setup_id, source_id, idx, words, reviewed FROM passages
                 WHERE job_id IN (SELECT value FROM json_each(?1))",
            )
            .map_err(db)?;
        let rows = stmt
            .query_map([to_json(&jobs)?], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, u32>(3)?,
                    row.get::<_, u32>(4)?,
                    row.get::<_, bool>(5)?,
                ))
            })
            .map_err(db)?;
        let mut out = Vec::new();
        for row in rows {
            let (job, setup, source, index, words, reviewed) = row.map_err(db)?;
            out.push(PassageWords {
                key: parse_key(&job, &setup, &source, index)?,
                words,
                reviewed,
            });
        }
        Ok(out)
    }

    fn clear(&self) -> Result<(), StoreError> {
        let conn = self.conn();
        drop_tables(&conn).map_err(db)?;
        create_tables(&conn).map_err(db)?;
        // Gives the space back to the system.
        conn.execute_batch("VACUUM;").map_err(db)
    }

    fn size(&self) -> Result<IndexSize, StoreError> {
        let conn = self.conn();
        let passages: i64 = conn
            .query_row("SELECT COUNT(*) FROM passages", [], |row| row.get(0))
            .map_err(db)?;
        let pages: i64 = conn
            .pragma_query_value(None, "page_count", |row| row.get(0))
            .map_err(db)?;
        let page_size: i64 = conn
            .pragma_query_value(None, "page_size", |row| row.get(0))
            .map_err(db)?;
        Ok(IndexSize {
            passages: u64::try_from(passages).unwrap_or_default(),
            bytes: u64::try_from(pages * page_size).unwrap_or_default(),
        })
    }
}
