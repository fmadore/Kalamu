//! The spending ledger (#281) and what each job may spend.
//!
//! `spending` holds one line per paid call or batch answer, with the price applied when it was
//! paid. It refers to no other table: a line outlives its job and its project, whose names it
//! keeps as they were when it was written, and it is never carried in a project's file (the
//! researcher's accounts, not the project's content). `job_limits` holds a job's ceiling, its
//! estimate and a hold about spending, which outlives the app; deleting the job deletes it.
//!
//! The migration counts what the database held before it as lines of their own (`earlier`):
//! the results of the pieces each job did, the answers billed but refused, the passages and
//! regions asked from the review, and the search by meaning's runs and questions, each at the
//! date it was stored. A job deleted before the update is not counted, as nothing of it is left.

use kalamu_core::{
    JobHold, JobId, JobLimits, ProjectId, ProviderId, SpendingEntry, SpendingKind, SpendingLine,
    SpendingReport, SpendingRow, StoreError, Timestamp,
};
use rusqlite::{Connection, OptionalExtension, Row, params};

use super::{SqliteStore, corrupt, db};

/// The project of a job's source, by the documents it is linked to; the first project when it
/// is several projects' document.
const PROJECT_OF_SOURCE: &str = "SELECT d.project_id FROM document_links l
     JOIN documents d ON d.id = l.document_id
     WHERE l.job_id = ?1 AND l.source_id = ?2
     ORDER BY l.linked_at, d.project_id LIMIT 1";

/// The migration: the two tables, the moment the ledger began, and what was spent before it,
/// each line at the date its answer was stored and in the project its source belonged to.
pub(crate) const MIGRATION: &str = r#"
CREATE TABLE spending (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    at INTEGER NOT NULL,
    kind TEXT NOT NULL,
    provider TEXT NOT NULL,
    model TEXT NOT NULL,
    job_id TEXT,
    job_name TEXT,
    project_id TEXT,
    project_name TEXT,
    input_tokens INTEGER NOT NULL DEFAULT 0,
    output_tokens INTEGER NOT NULL DEFAULT 0,
    audio_seconds REAL NOT NULL DEFAULT 0,
    pages INTEGER NOT NULL DEFAULT 0,
    batch INTEGER NOT NULL DEFAULT 0,
    cost_usd REAL
);
CREATE INDEX spending_by_time ON spending(at);
CREATE TABLE spending_began (at INTEGER NOT NULL);
INSERT INTO spending_began (at) VALUES (CAST(strftime('%s', 'now') AS INTEGER) * 1000);
CREATE TABLE job_limits (
    job_id TEXT PRIMARY KEY REFERENCES jobs(id) ON DELETE CASCADE,
    ceiling_usd REAL,
    estimate_usd REAL,
    estimated INTEGER NOT NULL DEFAULT 0,
    past_estimate INTEGER NOT NULL DEFAULT 0,
    hold TEXT
);
-- The pieces each job did itself (not those it took from the cache), at their result's price.
INSERT INTO spending (at, kind, provider, model, job_id, job_name, project_id, project_name,
    input_tokens, output_tokens, audio_seconds, pages, batch, cost_usd)
SELECT r.created_at, 'earlier', r.provider, r.model, j.id, j.name, pr.id, pr.name,
    COALESCE(json_extract(r.output, '$.usage.input_tokens'), 0),
    COALESCE(json_extract(r.output, '$.usage.output_tokens'), 0),
    COALESCE(json_extract(r.output, '$.usage.audio_seconds'), 0),
    COALESCE(json_extract(r.output, '$.usage.pages'), 0),
    COALESCE(json_extract(r.output, '$.usage.batch'), 0),
    r.cost_usd
FROM pieces p JOIN jobs j ON j.id = p.job_id
JOIN results r ON r.cache_key = p.cache_key
LEFT JOIN projects pr ON pr.id = (SELECT d.project_id FROM document_links l
         JOIN documents d ON d.id = l.document_id
         WHERE l.job_id = p.job_id AND l.source_id = p.source_id
         ORDER BY l.linked_at, d.project_id LIMIT 1)
WHERE p.status = 'done' AND (r.cost_usd IS NULL OR r.cost_usd > 0);
-- Answers billed but refused, under the model of the set-up they were charged to.
INSERT INTO spending (at, kind, provider, model, job_id, job_name, project_id, project_name,
    input_tokens, output_tokens, audio_seconds, pages, batch, cost_usd)
SELECT c.created_at, 'earlier', COALESCE((SELECT json_extract(s.value, '$.provider') FROM json_each(j.data, '$.setups') s
        WHERE json_extract(s.value, '$.id') = c.setup_id), ''),
    COALESCE((SELECT json_extract(s.value, '$.model') FROM json_each(j.data, '$.setups') s
        WHERE json_extract(s.value, '$.id') = c.setup_id), ''),
    j.id, j.name, pr.id, pr.name,
    COALESCE(json_extract(c.usage, '$.input_tokens'), 0),
    COALESCE(json_extract(c.usage, '$.output_tokens'), 0),
    COALESCE(json_extract(c.usage, '$.audio_seconds'), 0),
    COALESCE(json_extract(c.usage, '$.pages'), 0),
    COALESCE(json_extract(c.usage, '$.batch'), 0),
    c.cost_usd
FROM charges c JOIN jobs j ON j.id = c.job_id
LEFT JOIN projects pr ON pr.id = (SELECT d.project_id FROM document_links l
         JOIN documents d ON d.id = l.document_id
         WHERE l.job_id = c.job_id AND l.source_id = c.source_id
         ORDER BY l.linked_at, d.project_id LIMIT 1)
WHERE c.cost_usd > 0;
-- Passages asked from the review and paid for (none answered from the cache).
INSERT INTO spending (at, kind, provider, model, job_id, job_name, project_id, project_name,
    input_tokens, output_tokens, audio_seconds, pages, batch, cost_usd)
SELECT COALESCE(r.created_at, x.created_at), 'earlier', COALESCE(r.provider, ''),
    COALESCE(r.model, ''), j.id, j.name, pr.id, pr.name,
    COALESCE(json_extract(r.output, '$.usage.input_tokens'), 0),
    COALESCE(json_extract(r.output, '$.usage.output_tokens'), 0),
    COALESCE(json_extract(r.output, '$.usage.audio_seconds'), 0),
    COALESCE(json_extract(r.output, '$.usage.pages'), 0),
    COALESCE(json_extract(r.output, '$.usage.batch'), 0),
    x.cost_usd
FROM passages x JOIN jobs j ON j.id = x.job_id
LEFT JOIN results r ON r.cache_key = x.cache_key
LEFT JOIN projects pr ON pr.id = (SELECT d.project_id FROM document_links l
         JOIN documents d ON d.id = l.document_id
         WHERE l.job_id = x.job_id AND l.source_id = x.source_id
         ORDER BY l.linked_at, d.project_id LIMIT 1)
WHERE x.cost_usd > 0;
-- Regions asked from the review and paid for (none answered from the cache).
INSERT INTO spending (at, kind, provider, model, job_id, job_name, project_id, project_name,
    input_tokens, output_tokens, audio_seconds, pages, batch, cost_usd)
SELECT COALESCE(r.created_at, x.created_at), 'earlier', COALESCE(r.provider, ''),
    COALESCE(r.model, ''), j.id, j.name, pr.id, pr.name,
    COALESCE(json_extract(r.output, '$.usage.input_tokens'), 0),
    COALESCE(json_extract(r.output, '$.usage.output_tokens'), 0),
    COALESCE(json_extract(r.output, '$.usage.audio_seconds'), 0),
    COALESCE(json_extract(r.output, '$.usage.pages'), 0),
    COALESCE(json_extract(r.output, '$.usage.batch'), 0),
    x.cost_usd
FROM region_readings x JOIN jobs j ON j.id = x.job_id
LEFT JOIN results r ON r.cache_key = x.cache_key
LEFT JOIN projects pr ON pr.id = (SELECT d.project_id FROM document_links l
         JOIN documents d ON d.id = l.document_id
         WHERE l.job_id = x.job_id AND l.source_id = x.source_id
         ORDER BY l.linked_at, d.project_id LIMIT 1)
WHERE x.cost_usd > 0;
-- The search by meaning: each preparation at its start; the questions together at the date
-- their model was chosen, as no question's own date was kept.
INSERT INTO spending (at, kind, provider, model, job_id, job_name, project_id, project_name,
    input_tokens, output_tokens, audio_seconds, pages, batch, cost_usd)
SELECT m.started_at, 'earlier', m.provider, m.model, NULL, NULL, pr.id, pr.name,
    m.tokens, 0, 0, 0, 0, m.cost_usd
FROM meaning_runs m JOIN projects pr ON pr.id = m.project_id
WHERE m.tokens > 0 AND (m.cost_usd IS NULL OR m.cost_usd > 0);
INSERT INTO spending (at, kind, provider, model, job_id, job_name, project_id, project_name,
    input_tokens, output_tokens, audio_seconds, pages, batch, cost_usd)
SELECT q.chosen_at, 'earlier', q.provider, q.model, NULL, NULL, pr.id, pr.name,
    q.query_tokens, 0, 0, 0, 0, q.query_cost_usd
FROM meaning_spaces q JOIN projects pr ON pr.id = q.project_id
WHERE q.queries > 0 AND q.query_cost_usd > 0;
"#;

/// Writes a line, the job's and the project's names as they are now.
pub(crate) fn add(store: &SqliteStore, line: &SpendingLine) -> Result<(), StoreError> {
    let conn = store.conn();
    add_on(&conn, line)
}

/// [`add`], on a connection already held (inside a transaction of the search by meaning's log).
pub(crate) fn add_on(conn: &Connection, line: &SpendingLine) -> Result<(), StoreError> {
    let job = line.job.map(|j| j.to_string());
    let job_name: Option<String> = match &job {
        Some(id) => conn
            .query_row("SELECT name FROM jobs WHERE id = ?1", [id], |r| r.get(0))
            .optional()
            .map_err(db)?,
        None => None,
    };
    let project: Option<String> = match (line.project, &job, line.source) {
        (Some(project), _, _) => Some(project.to_string()),
        (None, Some(job), Some(source)) => conn
            .query_row(PROJECT_OF_SOURCE, params![job, source.to_string()], |r| {
                r.get(0)
            })
            .optional()
            .map_err(db)?,
        _ => None,
    };
    let project_name: Option<String> = match &project {
        Some(id) => conn
            .query_row("SELECT name FROM projects WHERE id = ?1", [id], |r| {
                r.get(0)
            })
            .optional()
            .map_err(db)?,
        None => None,
    };
    let u = &line.usage;
    conn.execute(
        "INSERT INTO spending (at, kind, provider, model, job_id, job_name, project_id,
             project_name, input_tokens, output_tokens, audio_seconds, pages, batch, cost_usd)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
        params![
            line.at.0,
            line.kind.as_str(),
            line.provider.as_str(),
            line.model,
            job,
            job_name,
            project,
            project_name,
            i64::try_from(u.input_tokens).unwrap_or(i64::MAX),
            i64::try_from(u.output_tokens).unwrap_or(i64::MAX),
            u.audio_seconds,
            u.pages,
            u.batch,
            line.cost_usd,
        ],
    )
    .map_err(db)?;
    Ok(())
}

/// A line's cost as the report and the export read it: none for a call to an engine inside
/// Kalamu, whose providers are bound as a JSON list in `?2`, which 1.12.0's first candidate wrote
/// at its catalogue price of nothing (rc1's H7). Such a call is counted apart, never added in as
/// nothing; the engine writes it without a cost since.
const COST: &str = "CASE WHEN cost_usd = 0 AND provider IN (SELECT value FROM json_each(?2))
     THEN NULL ELSE cost_usd END";

/// The providers read as not priced, as the JSON list [`COST`] takes.
fn apart_json(apart: &[ProviderId]) -> String {
    serde_json::to_string(&apart.iter().map(ProviderId::as_str).collect::<Vec<_>>())
        .unwrap_or_else(|_| "[]".into())
}

/// The month and the year of a line, in the computer's own time zone.
const MONTH: &str = "strftime('%Y-%m', at / 1000, 'unixepoch', 'localtime')";
const YEAR: &str = "strftime('%Y', at / 1000, 'unixepoch', 'localtime')";

impl SqliteStore {
    /// The ledger added up by month, provider, model and project, for one year (in the
    /// computer's own time zone) or every year, newest month first. Calls to the providers
    /// `apart` (the engines inside Kalamu) have no cost. A call without a cost to one of
    /// `here` (the providers on this computer, #412) is counted as on this computer, nothing to
    /// pay; any other as not priced.
    pub fn spending_report(
        &self,
        year: Option<i32>,
        apart: &[ProviderId],
        here: &[ProviderId],
    ) -> Result<SpendingReport, StoreError> {
        let conn = self.conn();
        let year = year.map(|y| format!("{y:04}"));
        let apart = apart_json(apart);
        let here = apart_json(here);
        let mut stmt = conn
            .prepare(&format!(
                "SELECT {MONTH} AS month, provider, model, project_id,
                     COALESCE((SELECT name FROM projects WHERE id = project_id),
                              MAX(project_name)),
                     SUM(cost_usd IS NOT NULL),
                     SUM(cost_usd IS NULL
                         AND provider NOT IN (SELECT value FROM json_each(?3))),
                     SUM(input_tokens), SUM(output_tokens), COALESCE(SUM(cost_usd), 0),
                     SUM(cost_usd IS NULL AND provider IN (SELECT value FROM json_each(?3)))
                 FROM (SELECT at, provider, model, project_id, project_name, input_tokens,
                           output_tokens, {COST} AS cost_usd FROM spending)
                 WHERE ?1 IS NULL OR {YEAR} = ?1
                 GROUP BY month, provider, model, project_id
                 ORDER BY month DESC, provider, model, project_id"
            ))
            .map_err(db)?;
        let rows = stmt
            .query_map(params![year, apart, here], |r| {
                Ok(SpendingRow {
                    month: r.get(0)?,
                    provider: ProviderId::new(r.get::<_, String>(1)?),
                    model: r.get(2)?,
                    project_id: r.get(3)?,
                    project_name: r.get(4)?,
                    priced: r.get(5)?,
                    unpriced: r.get(6)?,
                    input_tokens: u64::try_from(r.get::<_, i64>(7)?).unwrap_or_default(),
                    output_tokens: u64::try_from(r.get::<_, i64>(8)?).unwrap_or_default(),
                    cost_usd: r.get(9)?,
                    here: r.get(10)?,
                })
            })
            .map_err(db)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(db)?;
        let mut stmt = conn
            .prepare(&format!(
                "SELECT DISTINCT CAST({YEAR} AS INTEGER) AS y FROM spending ORDER BY y DESC"
            ))
            .map_err(db)?;
        let years = stmt
            .query_map([], |r| r.get(0))
            .map_err(db)?
            .collect::<Result<Vec<i32>, _>>()
            .map_err(db)?;
        let since: Option<i64> = conn
            .query_row("SELECT MIN(at) FROM spending_began", [], |r| r.get(0))
            .map_err(db)?;
        let earlier: bool = conn
            .query_row(
                "SELECT EXISTS (SELECT 1 FROM spending WHERE kind = 'earlier')",
                [],
                |r| r.get(0),
            )
            .map_err(db)?;
        Ok(SpendingReport {
            years,
            rows,
            since: since.map(Timestamp),
            earlier,
        })
    }

    /// The ledger's lines of one year, or of every year, oldest first: what the export writes.
    /// Calls to the providers `apart` (the engines inside Kalamu) have no cost.
    pub fn spending_entries(
        &self,
        year: Option<i32>,
        apart: &[ProviderId],
    ) -> Result<Vec<SpendingEntry>, StoreError> {
        let conn = self.conn();
        let year = year.map(|y| format!("{y:04}"));
        let apart = apart_json(apart);
        let mut stmt = conn
            .prepare(&format!(
                "SELECT at, {MONTH}, kind, provider, model, job_id, job_name, project_id,
                     COALESCE((SELECT name FROM projects WHERE id = project_id), project_name),
                     input_tokens, output_tokens, audio_seconds, pages, batch, {COST}
                 FROM spending WHERE ?1 IS NULL OR {YEAR} = ?1 ORDER BY at, id"
            ))
            .map_err(db)?;
        let rows = stmt.query_map(params![year, apart], entry).map_err(db)?;
        let mut out = Vec::new();
        for row in rows {
            let (kind, mut e) = row.map_err(db)?;
            e.kind = SpendingKind::parse(&kind).ok_or_else(|| corrupt(kind))?;
            out.push(e);
        }
        Ok(out)
    }
}

fn entry(r: &Row<'_>) -> rusqlite::Result<(String, SpendingEntry)> {
    Ok((
        r.get(2)?,
        SpendingEntry {
            at: Timestamp(r.get(0)?),
            month: r.get(1)?,
            kind: SpendingKind::Piece,
            provider: ProviderId::new(r.get::<_, String>(3)?),
            model: r.get(4)?,
            job_id: r.get(5)?,
            job_name: r.get(6)?,
            project_id: r.get(7)?,
            project_name: r.get(8)?,
            input_tokens: u64::try_from(r.get::<_, i64>(9)?).unwrap_or_default(),
            output_tokens: u64::try_from(r.get::<_, i64>(10)?).unwrap_or_default(),
            audio_seconds: r.get(11)?,
            pages: r.get(12)?,
            batch: r.get(13)?,
            cost_usd: r.get(14)?,
        },
    ))
}

pub(crate) fn limits(store: &SqliteStore, job: JobId) -> Result<Option<JobLimits>, StoreError> {
    let conn = store.conn();
    let row = conn
        .query_row(
            "SELECT ceiling_usd, estimate_usd, estimated, past_estimate, hold
             FROM job_limits WHERE job_id = ?1",
            [job.to_string()],
            |r| {
                Ok((
                    r.get::<_, Option<f64>>(0)?,
                    r.get::<_, Option<f64>>(1)?,
                    r.get::<_, bool>(2)?,
                    r.get::<_, bool>(3)?,
                    r.get::<_, Option<String>>(4)?,
                ))
            },
        )
        .optional()
        .map_err(db)?;
    let Some((ceiling_usd, estimate_usd, estimated, past_estimate, hold)) = row else {
        return Ok(None);
    };
    Ok(Some(JobLimits {
        job,
        ceiling_usd,
        estimate_usd,
        estimated,
        past_estimate,
        hold: read_hold(hold.as_deref()),
    }))
}

/// A hold as stored; one a later version wrote that this one cannot read is none, so the job
/// still lists, paused as any job.
fn read_hold(json: Option<&str>) -> Option<JobHold> {
    json.and_then(|j| serde_json::from_str(j).ok())
}

pub(crate) fn put_limits(store: &SqliteStore, limits: &JobLimits) -> Result<(), StoreError> {
    let hold = limits
        .hold
        .as_ref()
        .filter(|h| h.is_kept())
        .map(super::to_json)
        .transpose()?;
    store
        .conn()
        .execute(
            "INSERT INTO job_limits (job_id, ceiling_usd, estimate_usd, estimated, past_estimate,
                 hold) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT (job_id) DO UPDATE SET ceiling_usd = ?2, estimate_usd = ?3,
                 estimated = ?4, past_estimate = ?5, hold = ?6",
            params![
                limits.job.to_string(),
                limits.ceiling_usd,
                limits.estimate_usd,
                limits.estimated,
                limits.past_estimate,
                hold,
            ],
        )
        .map_err(db)?;
    Ok(())
}

/// The ledger's priced lines since this month began in the computer's own time zone, added up:
/// the lines are stored in milliseconds since 1970, compared with the month's first instant.
pub(crate) fn spent_this_month(
    store: &SqliteStore,
    apart: &[ProviderId],
) -> Result<f64, StoreError> {
    let conn = store.conn();
    conn.query_row(
        &format!(
            "SELECT COALESCE(SUM({COST}), 0) FROM spending
             WHERE at >= unixepoch('now', 'localtime', 'start of month', 'utc') * 1000"
        ),
        // `?1` is not used: [`COST`] reads the providers set apart as `?2`.
        params![Option::<String>::None, apart_json(apart)],
        |r| r.get::<_, f64>(0),
    )
    .map_err(db)
}

pub(crate) fn kept_holds(store: &SqliteStore) -> Result<Vec<(JobId, JobHold)>, StoreError> {
    let conn = store.conn();
    let mut stmt = conn
        .prepare("SELECT job_id, hold FROM job_limits WHERE hold IS NOT NULL")
        .map_err(db)?;
    let rows = stmt
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
        .map_err(db)?;
    let mut out = Vec::new();
    for row in rows {
        let (job, hold) = row.map_err(db)?;
        if let (Ok(job), Some(hold)) = (job.parse::<JobId>(), read_hold(Some(&hold))) {
            out.push((job, hold));
        }
    }
    Ok(out)
}

/// A line for what a run or a question of the search by meaning added, written by its log in
/// the same transaction.
pub(crate) fn meaning_line(
    kind: SpendingKind,
    project: ProjectId,
    space: &kalamu_core::EmbeddingSpace,
    tokens: u64,
    cost_usd: Option<f64>,
) -> SpendingLine {
    SpendingLine {
        at: Timestamp::now(),
        kind,
        provider: space.provider.clone(),
        // The model's name, without the version a server's space carries.
        model: space.model_id().to_string(),
        job: None,
        source: None,
        project: Some(project),
        usage: kalamu_core::Usage {
            input_tokens: tokens,
            ..Default::default()
        },
        cost_usd,
    }
}
