//! The light reads beside the job list: one job's line, counted for that job alone, and the
//! jobs' own rows with nothing counted. Each says what the list says.

use kalamu_core::bibliography::ReferencePart;
use kalamu_core::{AnalysisSchema, Charge, Field, FieldKind, JobHead, JobLimits, Usage};

use super::*;

/// Three jobs as a list holds them: one with pieces done, cached, failed and waiting, a priced
/// result, an answer billed but refused and a ceiling; one with nothing recorded yet; one
/// stopped, older than both.
fn three_jobs(store: &SqliteStore) -> Result<[Job; 3], StoreError> {
    let (mut busy, mut new, mut old) = (job(), job(), job());
    busy.name = "Busy".into();
    busy.created_at = Timestamp(2_000);
    new.name = "New".into();
    new.created_at = Timestamp(3_000);
    old.name = "Old".into();
    old.created_at = Timestamp(1_000);
    for job in [&busy, &new, &old] {
        store.create_job(job)?;
    }
    store.set_job_status(old.id, JobStatus::Interrupted)?;
    store.upsert_pieces(&[
        piece(&busy, 0, PieceStatus::Done),
        piece(&busy, 1, PieceStatus::Failed),
        PieceState {
            cache_key: Some("key-0".into()),
            ..piece(&busy, 2, PieceStatus::Cached)
        },
        piece(&old, 5, PieceStatus::Done),
    ])?;
    for (key, cost, truncated) in [("key-0", 0.25, true), ("key-5", 0.5, false)] {
        store.put_result(&StoredResult {
            cache_key: key.into(),
            provider: ProviderId::new("gemini"),
            model: "gemini-3.8-flash".into(),
            output: ProcessOutput {
                text: "Bamako".into(),
                truncated,
                ..ProcessOutput::default()
            },
            request: Vec::new(),
            cost_usd: Some(cost),
            duration_ms: 10,
            created_at: Timestamp::now(),
            read_on: None,
        })?;
    }
    store.add_charge(&Charge {
        job_id: busy.id,
        setup_id: busy.setups[0].id,
        source_id: busy.sources[0].id,
        index: 1,
        usage: Usage::default(),
        cost_usd: Some(0.125),
        created_at: Timestamp::now(),
    })?;
    store.put_job_limits(&JobLimits {
        job: busy.id,
        ceiling_usd: Some(4.0),
        estimate_usd: None,
        estimated: false,
        past_estimate: false,
        hold: None,
    })?;
    Ok([busy, new, old])
}

#[test]
fn one_job_s_line_is_the_list_s_line() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let [busy, new, old] = three_jobs(&store)?;
    let listed = store.list_jobs()?;
    assert_eq!(listed.len(), 3);
    for job in [&busy, &new, &old] {
        let line = store.job_summary(job.id)?;
        assert_eq!(Some(&line), listed.iter().find(|j| j.id == job.id));
    }
    // And it counts what the list counts, not nothing.
    let line = store.job_summary(busy.id)?;
    assert_eq!(
        (
            line.pieces_finished,
            line.pieces_failed,
            line.pieces_truncated
        ),
        (2, 1, 2)
    );
    assert_eq!(line.cost_usd, Some(0.375));
    assert_eq!(line.ceiling_usd, Some(4.0));
    assert!(matches!(
        store.job_summary(JobId::new()),
        Err(StoreError::NotFound)
    ));
    Ok(())
}

/// A job of YouTube videos is told from one that reads recordings or texts, whatever its task.
#[test]
fn a_job_of_youtube_videos_is_listed_as_one() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let video = || SourceFile::youtube("https://youtu.be/dQw4w9WgXcQ").ok_or(StoreError::NotFound);
    for (task, sources, videos) in [
        (Task::AudioTranscription, vec![video()?], true),
        (Task::Analysis, vec![video()?, video()?], true),
        (Task::AudioTranscription, job().sources, false),
    ] {
        let mut job = job();
        (job.task, job.sources) = (task, sources);
        store.create_job(&job)?;
        assert_eq!(store.job_summary(job.id)?.youtube, videos);
    }
    Ok(())
}

/// A job whose set-ups all read the works a publication cites is told from any other analysis.
#[test]
fn a_job_of_references_is_listed_as_one() -> Result<(), StoreError> {
    let column = |part| Field {
        key: "titre".into(),
        label: "Titre".into(),
        instructions: String::new(),
        kind: FieldKind::Text,
        reason: false,
        no_dictionary: true,
        part,
    };
    let rows = |part| AnalysisSchema {
        fields: vec![Field {
            kind: FieldKind::Entries {
                fields: vec![column(part)],
            },
            ..column(None)
        }],
    };
    let bibliography = || rows(Some(ReferencePart::Title));
    let store = SqliteStore::in_memory()?;
    for (schemas, references) in [
        (vec![Some(bibliography())], true),
        (vec![Some(bibliography()), Some(bibliography())], true),
        (vec![Some(bibliography()), Some(rows(None))], false),
        (vec![Some(rows(None))], false),
        (vec![None], false),
    ] {
        let mut job = job();
        job.task = Task::Analysis;
        let setup = job.setups.remove(0);
        for schema in schemas {
            let mut setup = setup.clone();
            (setup.id, setup.prompt.schema) = (SetupId::new(), schema);
            job.setups.push(setup);
        }
        store.create_job(&job)?;
        assert_eq!(store.job_summary(job.id)?.references, references);
    }
    Ok(())
}

#[test]
fn the_jobs_rows_are_the_list_s_jobs_in_its_order() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let [busy, new, old] = three_jobs(&store)?;
    let heads = store.job_heads()?;
    let listed: Vec<JobHead> = store.list_jobs()?.iter().map(JobHead::of).collect();
    assert_eq!(heads, listed);
    assert_eq!(
        heads.iter().map(|h| h.id).collect::<Vec<_>>(),
        [new.id, busy.id, old.id],
        "newest first"
    );
    assert_eq!(heads[2].status, JobStatus::Interrupted);
    assert_eq!(heads[1].name, "Busy");
    Ok(())
}

/// A record this version cannot read is in neither, as it is not in the list.
#[test]
fn an_unreadable_job_is_left_out_of_both() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let [busy, new, old] = three_jobs(&store)?;
    store
        .conn()
        .execute(
            "UPDATE jobs SET data = json_set(data, '$.task', 'divination') WHERE id = ?1",
            [new.id.to_string()],
        )
        .map_err(db)?;
    store
        .conn()
        .execute(
            "UPDATE jobs SET status = 'dreaming' WHERE id = ?1",
            [old.id.to_string()],
        )
        .map_err(db)?;
    assert_eq!(
        store.job_heads()?.iter().map(|h| h.id).collect::<Vec<_>>(),
        [busy.id]
    );
    assert_eq!(store.list_jobs()?.len(), 1);
    for gone in [new.id, old.id] {
        assert!(matches!(store.job_summary(gone), Err(StoreError::NotFound)));
    }
    Ok(())
}

/// One job's line is found by the job's key, and reads its costs from the index as the list
/// does: never every job to find one.
#[test]
fn one_job_s_line_reads_that_job_alone() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let conn = store.conn();
    let mut stmt = conn
        .prepare(&format!("EXPLAIN QUERY PLAN {}", crate::jobs::JOB_SUMMARY))
        .map_err(db)?;
    let plan: Vec<String> = stmt
        .query_map(["j"], |row| row.get(3))
        .map_err(db)?
        .collect::<Result<_, _>>()
        .map_err(db)?;
    assert!(plan.iter().any(|s| s.starts_with("SEARCH j ")), "{plan:?}");
    assert!(
        plan.iter()
            .any(|s| s.contains("COVERING INDEX results_costs")),
        "{plan:?}"
    );
    assert!(!plan.iter().any(|s| s.starts_with("SCAN j")), "{plan:?}");
    Ok(())
}
