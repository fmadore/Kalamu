//! A full disk, as SQLite says it (`SQLITE_FULL`): the store calls it [`StoreError::Full`], by
//! its code and never by its words, so the engine pauses the job instead of failing it (#288).
//! SQLite's own limit on the pages a database may hold stands in for the disk.

use kalamu_core::{ProcessOutput, ProviderId, StoredResult, Timestamp};

use super::*;

fn answer(key: &str, text: String) -> StoredResult {
    StoredResult {
        cache_key: key.into(),
        provider: ProviderId::new("gemini"),
        model: "gemini-3.8-flash".into(),
        output: ProcessOutput {
            text,
            ..ProcessOutput::default()
        },
        request: Vec::new(),
        cost_usd: None,
        duration_ms: 1,
        created_at: Timestamp::now(),
        read_on: None,
    }
}

#[test]
fn a_database_that_cannot_grow_says_the_disk_is_full() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let pages: i64 = store
        .conn()
        .pragma_query_value(None, "page_count", |r| r.get(0))
        .map_err(db)?;
    store
        .conn()
        .pragma_update(None, "max_page_count", pages + 4)
        .map_err(db)?;
    let mut failure = None;
    for i in 0..64 {
        if let Err(e) = store.put_result(&answer(&format!("k{i}"), "Bamako ".repeat(800))) {
            failure = Some(e);
            break;
        }
    }
    let failure = failure.unwrap_or_else(|| panic!("the database kept growing"));
    assert!(failure.is_disk_full(), "{failure:?}");
    // What was kept before stays readable.
    assert!(store.cached_result(&CacheKey("k0".into()))?.is_some());
    Ok(())
}

#[test]
fn a_file_beside_the_database_that_cannot_be_written_for_want_of_space_is_full() {
    let full = io_error(std::io::Error::from(std::io::ErrorKind::StorageFull));
    assert!(full.is_disk_full());
    let other = io_error(std::io::Error::from(std::io::ErrorKind::PermissionDenied));
    assert!(!other.is_disk_full());
}
