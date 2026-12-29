//! What a project's screens read of its jobs without reading the jobs: each result counted
//! where its pieces and corrections are kept, what one result, or each of a job's, cost from the
//! index of costs, and the answers of several analyses in one query, their fields alone, and
//! when each was given.
//! Each answers what the store's plain reads answer ([`kalamu_core::JobStore`]'s own versions,
//! built on them), which `tests/counted.rs` holds them to.

use std::collections::HashMap;

use kalamu_core::{
    CacheKey, FieldAnswer, JobId, Priced, ResultCounts, SetupId, SourceId, StoreError, Timestamp,
};
use rusqlite::{params, params_from_iter};

use super::{SqliteStore, corrupt, db, to_json};

/// A job's pieces counted by result, a long text's parts left out
/// ([`kalamu_core::PieceRef::is_window`], which a test holds this to), for the sources `$of`
/// keeps. A macro, so all of them and one hold the same words.
macro_rules! pieces {
    ($of:literal) => {
        concat!(
            "SELECT setup_id, source_id, COUNT(*),
        SUM(status IN ('done', 'cached')), SUM(status = 'failed')
    FROM pieces
    WHERE job_id = ?1",
            $of,
            " AND json_extract(piece, '$.kind') IS NOT 'turns'
    GROUP BY setup_id, source_id"
        )
    };
}

/// A job's corrections counted by result: those that mark a piece reviewed, and those that
/// change it ([`kalamu_core::Correction::changes`], which a test holds this to). Whether a text
/// is there is read from its row's head, never the text.
macro_rules! corrections {
    ($of:literal) => {
        concat!(
            "SELECT setup_id, source_id, COALESCE(SUM(reviewed != 0), 0),
        COALESCE(SUM(text IS NOT NULL OR (fields IS NOT NULL
            AND json_extract(fields, '$[0].context.only_checked') IS NOT 1)), 0)
    FROM corrections
    WHERE job_id = ?1",
            $of,
            "
    GROUP BY setup_id, source_id"
        )
    };
}

pub(crate) const PIECES: &str = pieces!("");
pub(crate) const PIECES_OF_ONE: &str = pieces!(" AND source_id = ?2");
pub(crate) const CORRECTIONS: &str = corrections!("");
pub(crate) const CORRECTIONS_OF_ONE: &str = corrections!(" AND source_id = ?2");

/// The priced answers one result's own pieces stored, in the pieces' order, read from
/// `results_costs` as the job list reads them.
pub(crate) const COSTS: &str = "SELECT r.cost_usd FROM pieces p
    JOIN results r INDEXED BY results_costs ON r.cache_key = p.cache_key
    WHERE p.job_id = ?1 AND p.setup_id = ?2 AND p.source_id = ?3 AND p.status = 'done'
        AND r.cost_usd IS NOT NULL
    ORDER BY p.idx";

/// What the priced answers of each of a job's results were billed, those taken from the cache
/// too, and how long the parts of a recording among them are, read from `results_costs`.
pub(crate) const PRICES: &str = "SELECT p.setup_id, p.source_id, SUM(r.cost_usd), COUNT(*),
        COALESCE(SUM(MAX(json_extract(p.piece, '$.end_ms')
            - json_extract(p.piece, '$.start_ms'), 0)), 0)
    FROM pieces p
    JOIN results r INDEXED BY results_costs ON r.cache_key = p.cache_key
    WHERE p.job_id = ?1 AND p.status IN ('done', 'cached') AND r.cost_usd IS NOT NULL
    GROUP BY p.setup_id, p.source_id";

/// The answers stored under the keys asked for (`?1`, a JSON list): their fields alone.
pub(crate) const FIELDS: &str = "SELECT cache_key, json_extract(output, '$.fields')
    FROM results
    WHERE cache_key IN (SELECT value FROM json_each(?1))";

/// When the answers under a JSON list of keys were given.
pub(crate) const ANSWERED_AT: &str = "SELECT cache_key, created_at
    FROM results
    WHERE cache_key IN (SELECT value FROM json_each(?1))";

fn result(setup: String, source: String) -> Result<(SetupId, SourceId), StoreError> {
    Ok((
        setup.parse::<SetupId>().map_err(corrupt)?,
        source.parse::<SourceId>().map_err(corrupt)?,
    ))
}

pub(crate) fn result_counts(
    store: &SqliteStore,
    job: JobId,
    source: Option<SourceId>,
) -> Result<HashMap<(SetupId, SourceId), ResultCounts>, StoreError> {
    let (pieces, corrections) = match source {
        Some(_) => (PIECES_OF_ONE, CORRECTIONS_OF_ONE),
        None => (PIECES, CORRECTIONS),
    };
    let of: Vec<String> = [Some(job.to_string()), source.map(|s| s.to_string())]
        .into_iter()
        .flatten()
        .collect();
    let conn = store.read();
    let mut out: HashMap<(SetupId, SourceId), ResultCounts> = HashMap::new();
    let mut stmt = conn.prepare_cached(pieces).map_err(db)?;
    let rows = stmt
        .query_map(params_from_iter(&of), |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, u32>(2)?,
                row.get::<_, u32>(3)?,
                row.get::<_, u32>(4)?,
            ))
        })
        .map_err(db)?;
    for row in rows {
        let (setup, source, pieces, finished, failed) = row.map_err(db)?;
        let counts = out.entry(result(setup, source)?).or_default();
        counts.pieces = pieces;
        counts.finished = finished;
        counts.failed = failed;
    }
    let mut stmt = conn.prepare_cached(corrections).map_err(db)?;
    let rows = stmt
        .query_map(params_from_iter(&of), |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, u32>(2)?,
                row.get::<_, u32>(3)?,
            ))
        })
        .map_err(db)?;
    for row in rows {
        let (setup, source, reviewed, corrected) = row.map_err(db)?;
        let counts = out.entry(result(setup, source)?).or_default();
        counts.reviewed = reviewed;
        counts.corrected = corrected;
    }
    Ok(out)
}

pub(crate) fn result_cost(
    store: &SqliteStore,
    job: JobId,
    setup: SetupId,
    source: SourceId,
) -> Result<Option<f64>, StoreError> {
    let conn = store.read();
    let mut stmt = conn.prepare_cached(COSTS).map_err(db)?;
    let rows = stmt
        .query_map(
            params![job.to_string(), setup.to_string(), source.to_string()],
            |row| row.get::<_, f64>(0),
        )
        .map_err(db)?;
    // Added up here, in the pieces' order, so the total is the one adding them one by one
    // gives, to the last digit.
    let mut total: Option<f64> = None;
    for cost in rows {
        total = Some(total.unwrap_or(0.0) + cost.map_err(db)?);
    }
    Ok(total)
}

pub(crate) fn result_prices(
    store: &SqliteStore,
    job: JobId,
) -> Result<HashMap<(SetupId, SourceId), Priced>, StoreError> {
    let conn = store.read();
    let mut stmt = conn.prepare_cached(PRICES).map_err(db)?;
    let rows = stmt
        .query_map([job.to_string()], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                Priced {
                    cost_usd: row.get(2)?,
                    pieces: row.get(3)?,
                    ms: row.get::<_, i64>(4)?.max(0) as u64,
                },
            ))
        })
        .map_err(db)?;
    let mut out = HashMap::new();
    for row in rows {
        let (setup, source, priced) = row.map_err(db)?;
        out.insert(result(setup, source)?, priced);
    }
    Ok(out)
}

pub(crate) fn stored_fields(
    store: &SqliteStore,
    keys: &[CacheKey],
) -> Result<HashMap<String, Vec<FieldAnswer>>, StoreError> {
    if keys.is_empty() {
        return Ok(HashMap::new());
    }
    let wanted = to_json(&keys.iter().map(CacheKey::as_str).collect::<Vec<_>>())?;
    let conn = store.read();
    let mut stmt = conn.prepare_cached(FIELDS).map_err(db)?;
    let rows = stmt
        .query_map([wanted], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?))
        })
        .map_err(db)?;
    let mut out = HashMap::with_capacity(keys.len());
    for row in rows {
        let (key, fields) = row.map_err(db)?;
        // An answer stored with no fields has none, as reading it whole says.
        let fields = match fields {
            Some(json) => serde_json::from_str(&json).map_err(corrupt)?,
            None => Vec::new(),
        };
        out.insert(key, fields);
    }
    Ok(out)
}

pub(crate) fn answered_at(
    store: &SqliteStore,
    keys: &[CacheKey],
) -> Result<HashMap<String, Timestamp>, StoreError> {
    if keys.is_empty() {
        return Ok(HashMap::new());
    }
    let wanted = to_json(&keys.iter().map(CacheKey::as_str).collect::<Vec<_>>())?;
    let conn = store.read();
    let mut stmt = conn.prepare_cached(ANSWERED_AT).map_err(db)?;
    let rows = stmt
        .query_map([wanted], |row| {
            Ok((row.get::<_, String>(0)?, Timestamp(row.get(1)?)))
        })
        .map_err(db)?;
    rows.collect::<Result<_, _>>().map_err(db)
}
