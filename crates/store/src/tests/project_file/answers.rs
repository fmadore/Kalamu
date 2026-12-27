//! The models' answers a project file holds, once it is opened: the project's own, which its
//! records find wherever they name one, and never among those this computer answers other jobs
//! from, whatever the file says a model answered.

use kalamu_core::brought::is_brought;
use kalamu_core::{AdjustedRegion, DrawnRegion};

use super::hostile::{column, edit, full};
use super::*;

/// The keys of the answers this computer has for a request made here.
fn for_any_job(store: &SqliteStore) -> Result<Vec<String>, StoreError> {
    let mut keys = column(store, "SELECT cache_key FROM results ORDER BY cache_key")?;
    keys.retain(|key| !is_brought(key));
    Ok(keys)
}

fn text_under(store: &SqliteStore, key: &CacheKey) -> Result<Option<String>, StoreError> {
    Ok(store.cached_result(key)?.map(|r| r.output.text))
}

#[test]
fn a_file_s_answers_are_never_those_of_a_request_made_here() -> Result<(), ProjectFileError> {
    let f = full()?;
    let path = f.saved(false)?;
    let there = SqliteStore::in_memory()?;
    // One of the file's requests was made here too, and answered otherwise.
    there.put_result(&result("key-mine-0", "As read here"))?;

    // Opened twice, each time beside what is here.
    let first = opened(&f, &there, &path, "there")?.project_id;
    let second = opened(&f, &there, &path, "there")?.project_id;
    assert_eq!(for_any_job(&there)?, ["key-mine-0"]);
    let key = CacheKey("key-mine-0".into());
    assert_eq!(text_under(&there, &key)?.as_deref(), Some("As read here"));
    for project in [first, second] {
        let theirs = text_under(&there, &key.brought(project))?;
        assert_eq!(theirs.as_deref(), Some("Mon cher Père,"));
    }

    // Deleted, a project's answers go with those no job names; the ones read here stay with
    // the jobs that hold them.
    let mut mine = job();
    mine.name = "My own job".into();
    there.create_job(&mine)?;
    there.upsert_piece(&piece_of(&mine, 0, 0, "key-mine-0"))?;
    let jobs: Vec<JobId> = there.links(first)?.iter().map(|l| l.job_id).collect();
    there.delete_jobs(&jobs)?;
    there.prune_results()?;
    assert_eq!(text_under(&there, &key.brought(first))?, None);
    assert!(text_under(&there, &key.brought(second))?.is_some());
    assert_eq!(text_under(&there, &key)?.as_deref(), Some("As read here"));
    Ok(())
}

#[test]
fn each_record_that_names_an_answer_finds_the_project_s_own() -> Result<(), ProjectFileError> {
    let f = full()?;
    f.store.put_result(&result("key-passage", "Gouverneur"))?;
    f.store.put_result(&result("key-region", "A stamp"))?;
    let (job, source, setup) = (f.job.id, f.job.sources[0].id, f.job.setups[0].id);
    // A box the researcher gave a block of the page as it was read.
    let drawn = f.store.source_regions(job, source)?.remove(0);
    f.store.put_region(&DrawnRegion {
        id: DrawnRegion::new_id(),
        adjusts: Some(AdjustedRegion {
            result: "key-mine-0".into(),
            region: "block-1".into(),
        }),
        ..drawn
    })?;

    // As opened, then as opened from what was saved there.
    let there = SqliteStore::in_memory()?;
    let first = opened(&f, &there, &f.saved(false)?, "there")?;
    let again = f.dir.path().join("again.kalamu");
    let places = f.places("there");
    there.save_project_file(first.project_id, &again, false, &places, &|_| {})?;
    let further = SqliteStore::in_memory()?;
    let second = opened(&f, &further, &again, "further")?;
    let (once, twice) = (first.project_id, second.project_id);
    for (store, project, through) in [
        (&there, once, vec![once]),
        (&further, twice, vec![once, twice]),
    ] {
        let marked = |key: &str| {
            let key = CacheKey(key.into());
            through.iter().fold(key, |key, opened| key.brought(*opened))
        };
        let found = |key: &str, text: &str| -> Result<(), StoreError> {
            assert_eq!(text_under(store, &marked(key))?.as_deref(), Some(text));
            Ok(())
        };
        let links = store.links(project)?;
        let read = store.job(links[0].job_id)?;
        let pieces = store.pieces(read.id)?;
        assert_eq!(pieces[0].cache_key, Some(marked("key-mine-0").0));
        found("key-mine-0", "Mon cher Père,")?;
        let passage = store.source_passages(read.id, setup, source)?.remove(0);
        assert_eq!(passage.cache_key, marked("key-passage").0);
        found("key-passage", "Gouverneur")?;
        let region = store.source_region_readings(read.id, source)?.remove(0);
        assert_eq!(region.cache_key, marked("key-region").0);
        found("key-region", "A stamp")?;
        let adjusted: Vec<String> = store
            .source_regions(read.id, source)?
            .into_iter()
            .filter_map(|r| r.adjusts.map(|a| a.result))
            .collect();
        assert_eq!(adjusted, [marked("key-mine-0").0]);
        // Nothing the file brought is kept that none of these would find, and none of it
        // answers a request made here.
        for table in ["passages", "region_readings"] {
            let held = column(store, &format!("SELECT cache_key FROM {table}"))?;
            assert!(held.iter().all(|key| is_brought(key)), "{table}: {held:?}");
        }
        assert_eq!(for_any_job(store)?, [""; 0]);
        assert_eq!(store.unused_results()?.results, 0);
    }
    Ok(())
}

#[test]
fn an_answer_no_record_of_the_file_names_is_left_out() -> Result<(), ProjectFileError> {
    let f = full()?;
    let path = f.saved(false)?;
    edit(
        &path,
        "INSERT INTO results (cache_key, provider, model, output, cost_usd, duration_ms,
                              created_at, request, truncated, read_on)
         SELECT 'key-of-no-record', provider, model, output, cost_usd, duration_ms,
                created_at, request, truncated, read_on
         FROM results LIMIT 1",
        &[],
    )?;
    let there = SqliteStore::in_memory()?;
    opened(&f, &there, &path, "there")?;
    let keys = column(&there, "SELECT cache_key FROM results")?;
    assert!(!keys.is_empty());
    assert!(
        !keys.iter().any(|key| key.starts_with("key-of-no-record")),
        "{keys:?}"
    );
    Ok(())
}

/// A record may name an answer the file does not hold: it finds none, not one of this computer's
/// under the same key.
#[test]
fn an_answer_the_file_does_not_hold_is_not_one_read_here() -> Result<(), ProjectFileError> {
    let f = full()?;
    let path = f.saved(false)?;
    edit(&path, "DELETE FROM results", &[])?;
    let there = SqliteStore::in_memory()?;
    for key in ["key-mine-0", "key-passage", "key-region"] {
        there.put_result(&result(key, "As read here"))?;
    }
    let project = opened(&f, &there, &path, "there")?.project_id;
    for link in there.links(project)? {
        for piece in there.pieces(link.job_id)? {
            assert!(there.finished_result(&piece)?.is_none(), "{piece:?}");
        }
    }
    Ok(())
}
