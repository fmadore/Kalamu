//! The models' answers a project file holds. Nothing in a file proves a model gave them, and
//! this store answers every job from its answers, so they are never put among them: each is kept
//! under a key of its own, marked with the project the file is opened as
//! ([`kalamu_core::brought`]), and every record that names it follows. The answers themselves
//! are kept as they are. One that no record of the file names is left out: nothing would find it.

use kalamu_core::{CacheKey, ProjectFileError, ProjectId};
use rusqlite::types::Value;

use super::rows;

/// The answers the file's own records name, those Kalamu saves in one.
pub(super) const NAMED: &str = "WHERE cache_key IN
     (SELECT cache_key FROM pieces WHERE cache_key IS NOT NULL
      UNION SELECT cache_key FROM passages
      UNION SELECT cache_key FROM region_readings)";

/// The column that holds an answer's key, in every table that names one by it.
const KEY: &str = "cache_key";

/// The records that name an answer inside what they hold: the table, and where its key stands in
/// its `data`.
const WITHIN: [(&str, &str); 3] = [
    ("passages", "/cache_key"),
    ("region_readings", "/cache_key"),
    // A region the researcher moved is of one reading, which it names.
    ("drawn_regions", "/adjusts/result"),
];

/// Marks the keys a row holds, those of `project`'s own answers from now on.
pub(super) fn mark(
    table: &str,
    columns: &[String],
    row: &mut [Value],
    project: ProjectId,
) -> Result<(), ProjectFileError> {
    if let Some(at) = rows::column(columns, KEY)
        && let Value::Text(key) = &mut row[at]
    {
        *key = marked(key, project);
    }
    let within = WITHIN.iter().find(|(named, _)| *named == table);
    if let Some((_, place)) = within
        && let Some(at) = rows::column(columns, "data")
        && let Value::Text(data) = &mut row[at]
    {
        let unreadable = |e: serde_json::Error| ProjectFileError::Damaged(e.to_string());
        let mut record: serde_json::Value = serde_json::from_str(data).map_err(unreadable)?;
        if let Some(serde_json::Value::String(key)) = record.pointer_mut(place) {
            *key = marked(key, project);
            *data = serde_json::to_string(&record).map_err(unreadable)?;
        }
    }
    Ok(())
}

/// A request refused before it was keyed holds no key, and names no answer.
fn marked(key: &str, project: ProjectId) -> String {
    if key.is_empty() {
        return String::new();
    }
    CacheKey(key.to_string()).brought(project).0
}
