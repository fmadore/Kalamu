//! How long a model's answers took, read from the results it gave (#375): the timing each
//! answer keeps in its record ([`kalamu_core::AnswerTiming`], Ollama's durations), for New job's
//! "about N s a page on this server". Nothing is stored for it: the results already hold it.

use kalamu_core::{AnswerTiming, ProcessOutput, ProviderId, StoreError, Task};
use rusqlite::params;

use super::{SqliteStore, db};

/// The timings of the newest answers `model` of `provider` gave for jobs of `task`, newest
/// first, at most `most`. An answer is a job's through the piece that holds its key; one whose
/// record cannot be read, or that keeps no timing, is passed over.
pub(crate) fn answer_timings(
    store: &SqliteStore,
    provider: &ProviderId,
    model: &str,
    task: Task,
    most: usize,
) -> Result<Vec<AnswerTiming>, StoreError> {
    let conn = store.conn();
    let mut statement = conn
        .prepare(
            "SELECT output FROM results
             WHERE provider = ?1 AND model = ?2 AND json_extract(output, '$.timing') IS NOT NULL
               AND cache_key IN (
                   SELECT p.cache_key FROM pieces p JOIN jobs j ON j.id = p.job_id
                   WHERE j.task = ?3 AND p.cache_key IS NOT NULL)
             ORDER BY created_at DESC
             LIMIT ?4",
        )
        .map_err(db)?;
    let rows = statement
        .query_map(
            params![
                provider.as_str(),
                model,
                task.as_str(),
                i64::try_from(most).unwrap_or(i64::MAX)
            ],
            |row| row.get::<_, String>(0),
        )
        .map_err(db)?;
    let mut timings = Vec::new();
    for output in rows {
        let output = output.map_err(db)?;
        if let Some(timing) = serde_json::from_str::<ProcessOutput>(&output)
            .ok()
            .and_then(|o| o.timing)
        {
            timings.push(timing);
        }
    }
    Ok(timings)
}
