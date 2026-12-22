//! A job database that fails to read any job, as a locked or damaged file would: search must
//! say so rather than count the documents as having nothing read.

use kalamu_core::StoreError;
use kalamu_core::test_support::WatchedStore;

use super::*;

#[test]
fn a_job_database_failure_is_said_not_counted_as_nothing_read() {
    let f = Fixture::new();
    let document = f.document("lettre.pdf", InputKind::Pdf);
    f.extraction(&document, &["Le cercle de Dakar."]);
    let search = Search::new(
        f.store.clone(),
        Arc::new(WatchedStore::new(f.store.clone(), |call| match call {
            "job" => Err(StoreError::Database("disk I/O error".into())),
            _ => Ok(()),
        })),
        f.index.clone(),
    );
    let failed = search.search(f.project, &request("cercle"), &never, &quiet);
    assert!(
        matches!(failed, Err(SearchError::Jobs(StoreError::Database(_)))),
        "{failed:?}"
    );
    assert!(matches!(
        search.prepare(f.project, &never, &quiet),
        Err(SearchError::Jobs(_))
    ));
}
