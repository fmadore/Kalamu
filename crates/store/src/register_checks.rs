//! Persisted register check attachments and finding decisions (#678), stored beside the job
//! (never inside AI answers or corrections). Deleting a job cascades to both tables.

use kalamu_core::{
    AttachedCheckSet, FindingDecision, FindingDecisionKind, JobId, RegisterCheckSet, SetupId,
    StoreError, Timestamp,
};
use rusqlite::{OptionalExtension, params};

use super::{SqliteStore, corrupt, db};

pub(crate) const MIGRATION: &str = r#"
CREATE TABLE job_register_checks (
    job_id TEXT NOT NULL REFERENCES jobs(id) ON DELETE CASCADE,
    setup_id TEXT NOT NULL,
    check_set TEXT NOT NULL,
    attached_at INTEGER NOT NULL,
    PRIMARY KEY (job_id, setup_id)
);
CREATE TABLE register_check_decisions (
    job_id TEXT NOT NULL REFERENCES jobs(id) ON DELETE CASCADE,
    setup_id TEXT NOT NULL,
    finding_key TEXT NOT NULL,
    check_set_id TEXT NOT NULL,
    rule_id TEXT NOT NULL,
    rule_version INTEGER NOT NULL,
    row_ids TEXT NOT NULL,
    reading_version TEXT NOT NULL,
    decision TEXT NOT NULL,
    note TEXT NOT NULL,
    decided_at INTEGER NOT NULL,
    PRIMARY KEY (job_id, setup_id, finding_key)
);
"#;

pub(crate) fn attached(
    store: &SqliteStore,
    job: JobId,
    setup: SetupId,
) -> Result<Option<AttachedCheckSet>, StoreError> {
    let conn = store.read();
    let row = conn
        .query_row(
            "SELECT check_set, attached_at FROM job_register_checks
             WHERE job_id = ?1 AND setup_id = ?2",
            params![job.to_string(), setup.to_string()],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?)),
        )
        .optional()
        .map_err(db)?;
    let Some((json, attached_at)) = row else {
        return Ok(None);
    };
    let check_set: RegisterCheckSet = serde_json::from_str(&json).map_err(corrupt)?;
    Ok(Some(AttachedCheckSet {
        job_id: job,
        setup_id: setup,
        check_set,
        attached_at: Timestamp(attached_at),
    }))
}

pub(crate) fn attached_of_job(
    store: &SqliteStore,
    job: JobId,
) -> Result<Vec<AttachedCheckSet>, StoreError> {
    let conn = store.read();
    let mut stmt = conn
        .prepare_cached(
            "SELECT setup_id, check_set, attached_at FROM job_register_checks
             WHERE job_id = ?1",
        )
        .map_err(db)?;
    let rows = stmt
        .query_map([job.to_string()], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)?,
            ))
        })
        .map_err(db)?;
    rows.map(|row| {
        let (setup, json, attached_at) = row.map_err(db)?;
        let check_set: RegisterCheckSet = serde_json::from_str(&json).map_err(corrupt)?;
        Ok(AttachedCheckSet {
            job_id: job,
            setup_id: setup.parse().map_err(corrupt)?,
            check_set,
            attached_at: Timestamp(attached_at),
        })
    })
    .collect()
}

pub(crate) fn put_attached(
    store: &SqliteStore,
    attached: &AttachedCheckSet,
) -> Result<(), StoreError> {
    let json = serde_json::to_string(&attached.check_set).map_err(corrupt)?;
    store
        .conn()
        .execute(
            "INSERT INTO job_register_checks (job_id, setup_id, check_set, attached_at)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (job_id, setup_id)
             DO UPDATE SET check_set = excluded.check_set, attached_at = excluded.attached_at",
            params![
                attached.job_id.to_string(),
                attached.setup_id.to_string(),
                json,
                attached.attached_at.0,
            ],
        )
        .map(|_| ())
        .map_err(db)
}

pub(crate) fn remove_attached(
    store: &SqliteStore,
    job: JobId,
    setup: SetupId,
) -> Result<(), StoreError> {
    store
        .conn()
        .execute(
            "DELETE FROM job_register_checks WHERE job_id = ?1 AND setup_id = ?2",
            params![job.to_string(), setup.to_string()],
        )
        .map(|_| ())
        .map_err(db)
}

pub(crate) fn put_decision(
    store: &SqliteStore,
    decision: &FindingDecision,
) -> Result<(), StoreError> {
    let row_ids = serde_json::to_string(&decision.row_ids).map_err(corrupt)?;
    let kind = match decision.decision {
        FindingDecisionKind::Acknowledged => "acknowledged",
        FindingDecisionKind::Deferred => "deferred",
    };
    store
        .conn()
        .execute(
            "INSERT INTO register_check_decisions (
                 job_id, setup_id, finding_key, check_set_id, rule_id, rule_version,
                 row_ids, reading_version, decision, note, decided_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
             ON CONFLICT (job_id, setup_id, finding_key)
             DO UPDATE SET
                 check_set_id = excluded.check_set_id,
                 rule_id = excluded.rule_id,
                 rule_version = excluded.rule_version,
                 row_ids = excluded.row_ids,
                 reading_version = excluded.reading_version,
                 decision = excluded.decision,
                 note = excluded.note,
                 decided_at = excluded.decided_at",
            params![
                decision.job_id.to_string(),
                decision.setup_id.to_string(),
                decision.finding_key,
                decision.check_set_id,
                decision.rule_id,
                i64::from(decision.rule_version),
                row_ids,
                decision.reading_version,
                kind,
                decision.note,
                decision.decided_at.0,
            ],
        )
        .map(|_| ())
        .map_err(db)
}

pub(crate) fn delete_decision(
    store: &SqliteStore,
    job: JobId,
    setup: SetupId,
    finding_key: &str,
) -> Result<(), StoreError> {
    store
        .conn()
        .execute(
            "DELETE FROM register_check_decisions
             WHERE job_id = ?1 AND setup_id = ?2 AND finding_key = ?3",
            params![job.to_string(), setup.to_string(), finding_key],
        )
        .map(|_| ())
        .map_err(db)
}

pub(crate) fn decisions(
    store: &SqliteStore,
    job: JobId,
    setup: Option<SetupId>,
) -> Result<Vec<FindingDecision>, StoreError> {
    let conn = store.read();
    let base = "SELECT setup_id, finding_key, check_set_id, rule_id, rule_version,
                       row_ids, reading_version, decision, note, decided_at
                FROM register_check_decisions WHERE job_id = ?1";
    let sql = if setup.is_some() {
        format!("{base} AND setup_id = ?2")
    } else {
        base.to_string()
    };
    let mut stmt = conn.prepare_cached(&sql).map_err(db)?;
    let map_row = |row: &rusqlite::Row<'_>| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
            row.get::<_, i64>(4)?,
            row.get::<_, String>(5)?,
            row.get::<_, String>(6)?,
            row.get::<_, String>(7)?,
            row.get::<_, String>(8)?,
            row.get::<_, i64>(9)?,
        ))
    };
    let raw_rows: Vec<_> = match setup {
        Some(s) => stmt
            .query_map(params![job.to_string(), s.to_string()], map_row)
            .map_err(db)?
            .collect::<Result<_, _>>()
            .map_err(db)?,
        None => stmt
            .query_map([job.to_string()], map_row)
            .map_err(db)?
            .collect::<Result<_, _>>()
            .map_err(db)?,
    };
    raw_rows
        .into_iter()
        .map(
            |(
                setup_id,
                finding_key,
                check_set_id,
                rule_id,
                rule_version,
                row_ids,
                reading_version,
                decision,
                note,
                decided_at,
            )| {
                let decision = match decision.as_str() {
                    "acknowledged" => FindingDecisionKind::Acknowledged,
                    "deferred" => FindingDecisionKind::Deferred,
                    other => {
                        return Err(StoreError::Corrupt(format!(
                            "unknown register check decision {other:?}"
                        )));
                    }
                };
                Ok(FindingDecision {
                    job_id: job,
                    setup_id: setup_id.parse().map_err(corrupt)?,
                    finding_key,
                    check_set_id,
                    rule_id,
                    rule_version: u32::try_from(rule_version).map_err(corrupt)?,
                    row_ids: serde_json::from_str(&row_ids).map_err(corrupt)?,
                    reading_version,
                    decision,
                    note,
                    decided_at: Timestamp(decided_at),
                })
            },
        )
        .collect()
}
