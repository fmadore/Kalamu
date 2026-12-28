//! A project's search and its search by meaning, as each shell opens them: the word search's
//! index and the vectors, each a file of its own in the data folder made again from the job
//! database when lost; the embedders the search by meaning calls; and what a search's answer
//! says beside the index (analyses of text corrected since). The app opens them at launch, the
//! command line only for the commands that need them.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;

use kalamu_core::{Embedder, JobId, SearchIndex, SourceId, StoreError, Task, VectorIndex};
use kalamu_engine::{Engine, Freshness};
use kalamu_offline::LocalEmbedder;
use kalamu_search::{Search, SearchView};
use kalamu_store::{SqliteIndex, SqliteStore, SqliteVectors};

/// The search index, `search.sqlite` in `data`; kept in memory only when the file cannot be
/// opened, since it holds nothing the job database does not.
pub fn index(data: &Path) -> Result<Arc<dyn SearchIndex>, StoreError> {
    Ok(match SqliteIndex::open(&data.join("search.sqlite")) {
        Ok(index) => Arc::new(index),
        Err(e) => {
            tracing::warn!(error = %e, "search index kept in memory only");
            Arc::new(SqliteIndex::in_memory()?)
        }
    })
}

/// The search by meaning's vectors, `vectors.sqlite` in `data`; kept in memory only when the
/// file cannot be opened: lost, they cost only what embedding the text again costs, which the
/// researcher is shown before anything is sent.
pub fn vectors(data: &Path) -> Result<Arc<dyn VectorIndex>, StoreError> {
    Ok(match SqliteVectors::open(&data.join("vectors.sqlite")) {
        Ok(vectors) => Arc::new(vectors),
        Err(e) => {
            tracing::warn!(error = %e, "vector index kept in memory only");
            Arc::new(SqliteVectors::in_memory()?)
        }
    })
}

/// The project search over the job database, with the search by meaning's vectors.
pub fn search(
    store: &Arc<SqliteStore>,
    index: Arc<dyn SearchIndex>,
    vectors: Arc<dyn VectorIndex>,
) -> Arc<Search> {
    Arc::new(Search::new(store.clone(), store.clone(), index).with_vectors(vectors))
}

/// Takes the text of deleted jobs out of the word search's index and the vectors, for it leaves
/// with them. One missed is logged, and taken out when a shell next opens the index
/// ([`Search::prune`]).
pub fn forget(search: &Search, jobs: &[JobId]) {
    for job in jobs {
        if let Err(e) = search.forget_job(*job) {
            tracing::warn!(job = %job, error = %e, "passages not removed from the search index");
        }
    }
}

/// Takes out the vectors made of the pictures and recordings of documents that are gone, once
/// documents were deleted, merged or left with their project. Missed, it is logged, and done
/// when a shell next opens the index ([`Search::prune`]).
pub fn forget_deleted_documents(search: &Search) {
    if let Err(e) = search.forget_deleted_documents() {
        tracing::warn!(error = %e, "deleted documents' vectors not removed");
    }
}

/// The embedders that never change while a shell runs: each cloud provider's at `addresses`,
/// then Kalamu's own on this computer. The servers' are handed to the search by meaning apart
/// ([`super::servers::embedders`]), as they change.
pub fn embedders(
    http: &reqwest::Client,
    addresses: &kalamu_providers::Addresses,
    local: &Arc<LocalEmbedder>,
) -> Vec<Arc<dyn Embedder>> {
    let mut embedders = kalamu_providers::embedders_at(http.clone(), addresses);
    embedders.push(local.clone());
    embedders
}

/// Marks the analyses that read text corrected since, as the job's page does. Only the
/// documents listed are looked at, not every one their jobs hold.
pub fn mark_stale(engine: &Engine, view: &mut SearchView) {
    let analyses = || {
        view.documents
            .iter()
            .flat_map(|d| &d.results)
            .filter(|r| r.task == Task::Analysis)
    };
    let mut listed: HashMap<JobId, HashSet<SourceId>> = HashMap::new();
    for result in analyses() {
        let sources = listed.entry(result.job_id).or_default();
        sources.insert(result.source_id);
    }
    let mut stale: HashSet<(JobId, SourceId)> = HashSet::new();
    for (job, sources) in &listed {
        let states = engine.derived_states_of(*job, sources).unwrap_or_default();
        let changed = states.iter().filter(|s| s.freshness != Freshness::Current);
        stale.extend(changed.map(|s| (*job, s.source_id)));
    }
    for result in view.documents.iter_mut().flat_map(|d| &mut d.results) {
        result.stale =
            result.task == Task::Analysis && stale.contains(&(result.job_id, result.source_id));
    }
}
