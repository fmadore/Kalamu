//! Whether what a job read is still there as it read it, for many documents at once: the text a
//! reading gave, corrected or read again since, or the file itself. Each job's sources are
//! looked at together, as the engine reads what their texts were made from once a job.

use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use kalamu_core::{JobId, SourceFile, SourceId};
use kalamu_engine::{Engine, EngineError, Freshness};

/// Those of `read`, each named by its key with the job that read it and what it read, whose
/// text or file has changed since. One that cannot be looked at (its file is on a disk not
/// connected, the job its text came from is gone) is not said to have changed.
pub(crate) fn changed<K: Copy + Eq + Hash>(
    engine: &Engine,
    read: impl IntoIterator<Item = (K, JobId, SourceFile)>,
) -> Result<HashSet<K>, EngineError> {
    let mut out = HashSet::new();
    let mut texts: HashMap<JobId, HashMap<SourceId, Vec<K>>> = HashMap::new();
    for (key, job, source) in read {
        if source.derived_from.is_some() {
            let of = texts.entry(job).or_default();
            of.entry(source.id).or_default().push(key);
        } else if engine.file_changed(&source) {
            out.insert(key);
        }
    }
    for (job, sources) in texts {
        let asked: HashSet<SourceId> = sources.keys().copied().collect();
        for state in engine.derived_states_of(job, &asked)? {
            if state.freshness == Freshness::Changed {
                out.extend(sources.get(&state.source_id).into_iter().flatten());
            }
        }
    }
    Ok(out)
}
