//! Photographs' preparations (#53): how each page is turned, cropped and split before it is
//! read, kept by the page's file content and frame for the next job, apart from any job.

use kalamu_core::{PreparedPage, StoreError, Timestamp};
use rusqlite::params;

use super::{SqliteStore, corrupt, db, to_json};

/// One row a page: its preparation as JSON, so a later version of it reads in the same column.
/// `IF NOT EXISTS`, so a test that winds the schema back to an earlier migration runs it again.
pub(crate) const MIGRATION: &str = r#"
CREATE TABLE IF NOT EXISTS page_preparations (
    sha256 TEXT NOT NULL,
    frame INTEGER NOT NULL,
    data TEXT NOT NULL,
    updated_at INTEGER NOT NULL,
    PRIMARY KEY (sha256, frame)
);
"#;

pub(crate) fn of_pages(
    store: &SqliteStore,
    pages: &[(String, u32)],
) -> Result<Vec<PreparedPage>, StoreError> {
    let conn = store.conn();
    let mut stmt = conn
        .prepare_cached("SELECT data FROM page_preparations WHERE sha256 = ?1 AND frame = ?2")
        .map_err(db)?;
    let mut out = Vec::new();
    for (sha256, frame) in pages {
        let found: Option<String> = stmt
            .query_row(params![sha256, frame], |row| row.get(0))
            .map(Some)
            .or_else(|e| match e {
                rusqlite::Error::QueryReturnedNoRows => Ok(None),
                e => Err(e),
            })
            .map_err(db)?;
        let Some(data) = found else { continue };
        let preparation = serde_json::from_str(&data).map_err(corrupt)?;
        let page = PreparedPage {
            sha256: sha256.clone(),
            frame: *frame,
            preparation,
            by_file: false,
        };
        if !out.contains(&page) {
            out.push(page);
        }
    }
    Ok(out)
}

pub(crate) fn put(store: &SqliteStore, page: &PreparedPage) -> Result<(), StoreError> {
    let conn = store.conn();
    if page.preparation.is_as_photographed() {
        conn.execute(
            "DELETE FROM page_preparations WHERE sha256 = ?1 AND frame = ?2",
            params![page.sha256, page.frame],
        )
        .map_err(db)?;
        return Ok(());
    }
    conn.execute(
        "INSERT INTO page_preparations (sha256, frame, data, updated_at) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT (sha256, frame) DO UPDATE SET
            data = excluded.data, updated_at = excluded.updated_at",
        params![
            page.sha256,
            page.frame,
            to_json(&page.preparation)?,
            Timestamp::now().0
        ],
    )
    .map_err(db)?;
    Ok(())
}
