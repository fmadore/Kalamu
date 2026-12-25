//! Photographs' preparations kept for the next job (#53).

use kalamu_core::{JobStore, Preparation, PreparedPage};

use crate::SqliteStore;

fn page(sha256: &str, frame: u32, turns: u8) -> PreparedPage {
    PreparedPage {
        sha256: sha256.into(),
        frame,
        preparation: Preparation {
            turns,
            ..Preparation::default()
        },
        by_file: false,
    }
}

#[test]
fn a_preparation_is_kept_by_its_page_replaced_and_forgotten_as_photographed()
-> Result<(), kalamu_core::StoreError> {
    let store = SqliteStore::in_memory()?;
    let asked = [
        ("aa".to_string(), 1),
        ("aa".to_string(), 2),
        ("bb".to_string(), 1),
    ];
    assert!(store.page_preparations(&asked)?.is_empty());

    store.put_page_preparation(&page("aa", 2, 1))?;
    store.put_page_preparation(&page("bb", 1, 3))?;
    assert_eq!(
        store.page_preparations(&asked)?,
        vec![page("aa", 2, 1), page("bb", 1, 3)]
    );

    // Saved again, it replaces what was there.
    store.put_page_preparation(&page("aa", 2, 2))?;
    assert_eq!(
        store.page_preparations(&asked[1..2])?,
        vec![page("aa", 2, 2)]
    );

    // As photographed: forgotten.
    store.put_page_preparation(&page("aa", 2, 0))?;
    assert_eq!(store.page_preparations(&asked)?, vec![page("bb", 1, 3)]);
    // A page asked twice, as two places of one document, is given once.
    let twice = [("bb".to_string(), 1), ("bb".to_string(), 1)];
    assert_eq!(store.page_preparations(&twice)?.len(), 1);
    Ok(())
}
