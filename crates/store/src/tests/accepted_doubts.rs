//! What the researcher found right in a translation: kept once for each thing told, taken back
//! alone, and gone with its job.

use kalamu_core::AcceptedDoubt;

use super::*;

#[test]
fn an_answer_is_kept_once_taken_back_alone_and_gone_with_its_job() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let (first, second) = (job(), job());
    store.create_job(&first)?;
    store.create_job(&second)?;
    let doubt = |of: &Job, index: u32, key: &str, at: i64| AcceptedDoubt {
        job_id: of.id,
        setup_id: of.setups[0].id,
        source_id: of.sources[0].id,
        index,
        key: key.into(),
        accepted_at: Timestamp(at),
    };
    let kept = [
        doubt(&first, 0, "1957", 5),
        doubt(&first, 0, "a paragraph", 6),
        doubt(&first, 3, "1957", 7),
    ];
    for one in &kept {
        store.set_doubt_accepted(one, true)?;
    }
    store.set_doubt_accepted(&doubt(&second, 0, "1957", 8), true)?;
    // Said twice, it keeps the day it was first said.
    store.set_doubt_accepted(&doubt(&first, 0, "1957", 9), true)?;
    let mut read = store.accepted_doubts(first.id)?;
    read.sort_by_key(|d| d.accepted_at);
    assert_eq!(read, kept);

    store.set_doubt_accepted(&doubt(&first, 0, "1957", 0), false)?;
    store.set_doubt_accepted(&doubt(&first, 0, "never said", 0), false)?;
    assert_eq!(store.accepted_doubts(first.id)?.len(), 2);

    store.delete_job(first.id)?;
    assert_eq!(store.accepted_doubts(first.id)?, []);
    assert_eq!(store.accepted_doubts(second.id)?.len(), 1);
    Ok(())
}
