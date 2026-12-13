//! The spending ledger: lines that outlive their job and project, grouped by month, the job's
//! terms and the holds kept, and what the migration counts of an older database.

use kalamu_core::{
    Document, DocumentId, DocumentLink, EmbeddingLog, EmbeddingRun, EmbeddingRunState,
    EmbeddingSpace, JobHold, JobLimits, Project, ProjectId, ProjectStore, SpendingKind,
    SpendingLine, Usage,
};

use super::*;

fn project(store: &SqliteStore, name: &str) -> Result<ProjectId, StoreError> {
    let project = Project {
        id: ProjectId::new(),
        name: name.into(),
        description: String::new(),
        archived: false,
        source_defaults: Default::default(),
        kept_here: None,
        created_at: Timestamp(1),
        updated_at: Timestamp(1),
    };
    store.put_project(&project)?;
    Ok(project.id)
}

/// Links the job's first source to a new document of `project`.
fn link(store: &SqliteStore, project: ProjectId, job: &Job) -> Result<(), StoreError> {
    let document = Document {
        id: DocumentId::new(),
        project_id: project,
        title: "Letter".into(),
        source: job.sources[0].clone(),
        created_at: Timestamp(1),
        tags: Vec::new(),
        source_description: Default::default(),
    };
    store.put_document(&document)?;
    store.put_link(&DocumentLink {
        document_id: document.id,
        job_id: job.id,
        source_id: job.sources[0].id,
        linked_at: Timestamp(1),
    })
}

fn line(job: &Job, at: Timestamp, cost: Option<f64>) -> SpendingLine {
    SpendingLine {
        at,
        kind: SpendingKind::Piece,
        provider: ProviderId::new("gemini"),
        model: "gemini-3.8-flash".into(),
        job: Some(job.id),
        source: Some(job.sources[0].id),
        project: None,
        usage: Usage {
            input_tokens: 1000,
            output_tokens: 200,
            ..Usage::default()
        },
        cost_usd: cost,
    }
}

/// 15 March 2026 at noon UTC, a day from any month's end in every time zone.
const MARCH: Timestamp = Timestamp(1_773_576_000_000);
/// 15 April 2026 at noon UTC.
const APRIL: Timestamp = Timestamp(1_776_254_400_000);

#[test]
fn a_deleted_jobs_cost_still_counts_in_its_month() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let job = job();
    store.create_job(&job)?;
    let letters = project(&store, "Letters")?;
    link(&store, letters, &job)?;
    store.add_spending(&line(&job, MARCH, Some(0.25)))?;
    store.add_spending(&line(&job, APRIL, Some(0.5)))?;
    // An engine inside Kalamu: counted apart, never as nothing.
    store.add_spending(&SpendingLine {
        provider: ProviderId::new("tesseract"),
        model: "tesseract".into(),
        ..line(&job, APRIL, None)
    })?;
    store.delete_job(job.id)?;
    store.delete_project(letters)?;

    let report = store.spending_report(Some(2026), &[], &[])?;
    assert_eq!(report.years, vec![2026]);
    let march: Vec<_> = report
        .rows
        .iter()
        .filter(|r| r.month == "2026-03")
        .collect();
    assert_eq!(march.len(), 1);
    assert_eq!(march[0].cost_usd, 0.25);
    assert_eq!(march[0].priced, 1);
    assert_eq!(march[0].project_name.as_deref(), Some("Letters"));
    let april: f64 = report
        .rows
        .iter()
        .filter(|r| r.month == "2026-04")
        .map(|r| r.cost_usd)
        .sum();
    assert_eq!(april, 0.5);
    let unpriced: u32 = report.rows.iter().map(|r| r.unpriced).sum();
    assert_eq!(unpriced, 1);
    assert!(store.spending_report(Some(2025), &[], &[])?.rows.is_empty());

    let entries = store.spending_entries(None, &[])?;
    assert_eq!(entries.len(), 3);
    assert_eq!(entries[0].job_name.as_deref(), Some("Letters"));
    assert_eq!(entries[0].input_tokens, 1000);
    let table = kalamu_core::spending_table(&entries);
    assert_eq!(table.rows.len(), 3);
    assert_eq!(table.headings.last().map(String::as_str), Some("cost_usd"));
    assert_eq!(table.rows[2][14], "no", "not priced");
    Ok(())
}

#[test]
fn a_jobs_terms_and_its_kept_hold_are_read_back() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let job = job();
    store.create_job(&job)?;
    assert_eq!(store.job_limits(job.id)?, None);
    let hold = JobHold::Ceiling {
        limit_usd: 1.0,
        spent_usd: 1.2,
    };
    let terms = JobLimits {
        job: job.id,
        ceiling_usd: Some(1.0),
        estimate_usd: Some(0.8),
        estimated: true,
        past_estimate: false,
        hold: Some(hold.clone()),
    };
    store.put_job_limits(&terms)?;
    assert_eq!(store.job_limits(job.id)?, Some(terms.clone()));
    assert_eq!(store.kept_holds()?, vec![(job.id, hold)]);
    // A lost connection's hold is not kept.
    store.put_job_limits(&JobLimits {
        hold: Some(JobHold::Unreachable {
            provider: ProviderId::new("gemini"),
        }),
        ..terms
    })?;
    assert!(store.kept_holds()?.is_empty());
    // Deleting the job deletes its terms, not its lines.
    store.add_spending(&line(&job, MARCH, Some(0.1)))?;
    store.delete_job(job.id)?;
    assert_eq!(store.job_limits(job.id)?, None);
    assert_eq!(store.spending_entries(None, &[])?.len(), 1);
    Ok(())
}

/// The job list carries each job's ceiling from its terms, so the job's page can say where it
/// stops before it is reached (#281).
#[test]
fn the_job_list_carries_each_jobs_ceiling() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let capped = job();
    let free = job();
    store.create_job(&capped)?;
    store.create_job(&free)?;
    let ceiling = |id: JobId| -> Result<Option<f64>, StoreError> {
        Ok(store
            .list_jobs()?
            .into_iter()
            .find(|j| j.id == id)
            .and_then(|j| j.ceiling_usd))
    };
    // No terms yet: none.
    assert_eq!(ceiling(capped.id)?, None);
    store.put_job_limits(&JobLimits {
        job: capped.id,
        ceiling_usd: Some(2.0),
        ..JobLimits::default()
    })?;
    store.put_job_limits(&JobLimits {
        job: free.id,
        estimate_usd: Some(0.5),
        estimated: true,
        ..JobLimits::default()
    })?;
    assert_eq!(ceiling(capped.id)?, Some(2.0));
    assert_eq!(ceiling(free.id)?, None);
    Ok(())
}

#[test]
fn the_search_by_meaning_writes_what_it_adds() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let p = project(&store, "Presse")?;
    let space = EmbeddingSpace {
        provider: ProviderId::new("gemini"),
        model: "embed".into(),
        dimensions: 768,
    };
    store.choose_space(p, &space, Timestamp(1))?;
    store.add_query(p, &space, 12, Some(0.001))?;
    let mut run = EmbeddingRun {
        id: 0,
        project_id: p,
        space: space.clone(),
        state: EmbeddingRunState::Running,
        chunks: 0,
        tokens: 0,
        cost_usd: Some(0.0),
        started_at: Timestamp(2),
        ended_at: None,
        error: None,
        detail: None,
    };
    run.id = store.start_run(&run)?;
    run.tokens = 1000;
    run.cost_usd = Some(0.02);
    store.update_run(&run)?;
    // Written again with nothing more: no line.
    store.update_run(&run)?;
    run.tokens = 1500;
    run.cost_usd = Some(0.03);
    run.state = EmbeddingRunState::Done;
    store.update_run(&run)?;
    store.delete_project(p)?;

    let entries = store.spending_entries(None, &[])?;
    let kinds: Vec<SpendingKind> = entries.iter().map(|e| e.kind).collect();
    assert_eq!(
        kinds,
        vec![
            SpendingKind::Question,
            SpendingKind::Meaning,
            SpendingKind::Meaning
        ]
    );
    let tokens: u64 = entries.iter().map(|e| e.input_tokens).sum();
    assert_eq!(tokens, 12 + 1500);
    let cost: f64 = entries.iter().filter_map(|e| e.cost_usd).sum();
    assert!((cost - 0.031).abs() < 1e-9);
    assert!(
        entries
            .iter()
            .all(|e| e.project_name.as_deref() == Some("Presse"))
    );
    Ok(())
}

/// A database from before the ledger: what its jobs spent is counted once, at the dates their
/// answers were stored, and a cached piece costs nothing.
#[test]
fn the_update_counts_what_was_spent_before() -> Result<(), StoreError> {
    let dir = tempfile::tempdir().map_err(corrupt)?;
    let path = dir.path().join("jobs.sqlite");
    let job = job();
    {
        let store = SqliteStore::open(&path)?;
        store.create_job(&job)?;
        let letters = project(&store, "Letters")?;
        link(&store, letters, &job)?;
        store.put_result(&StoredResult {
            cache_key: "key-0".into(),
            provider: ProviderId::new("gemini"),
            model: "gemini-3.8-flash".into(),
            output: ProcessOutput {
                usage: Usage {
                    input_tokens: 900,
                    output_tokens: 100,
                    ..Usage::default()
                },
                ..ProcessOutput::default()
            },
            request: Vec::new(),
            cost_usd: Some(0.04),
            duration_ms: 1,
            created_at: MARCH,
            read_on: None,
        })?;
        store.upsert_piece(&piece(&job, 0, PieceStatus::Done))?;
        // The same answer taken from the cache by a second piece: not paid again.
        let mut cached = piece(&job, 1, PieceStatus::Cached);
        cached.cache_key = Some("key-0".into());
        store.upsert_piece(&cached)?;
        store.add_charge(&Charge {
            job_id: job.id,
            setup_id: job.setups[0].id,
            source_id: job.sources[0].id,
            index: 0,
            usage: Usage {
                input_tokens: 50,
                ..Usage::default()
            },
            cost_usd: Some(0.01),
            created_at: APRIL,
        })?;
        let conn = store.conn();
        conn.execute_batch(&format!(
            "DROP TABLE spending; DROP TABLE spending_began; DROP TABLE job_limits;
             DROP TABLE dictionary_replacements; ALTER TABLE pieces DROP COLUMN alone;
             DROP TABLE unwritten_files; ALTER TABLE meaning_runs DROP COLUMN detail;
             DROP TABLE frozen_references; ALTER TABLE results DROP COLUMN read_on;
             ALTER TABLE pieces DROP COLUMN error_reason; DROP TABLE dictionary_left_as_written;
             ALTER TABLE speaker_names DROP COLUMN role; DROP TABLE memos; PRAGMA user_version = {};",
            migrations::before(crate::spending::MIGRATION)
        ))
        .map_err(db)?;
    }
    let store = SqliteStore::open(&path)?;
    let entries = store.spending_entries(None, &[])?;
    assert_eq!(entries.len(), 2);
    assert!(entries.iter().all(|e| e.kind == SpendingKind::Earlier));
    assert_eq!(entries[0].at, MARCH);
    assert_eq!(entries[0].input_tokens, 900);
    assert_eq!(entries[0].project_name.as_deref(), Some("Letters"));
    assert_eq!(entries[1].at, APRIL);
    assert_eq!(entries[1].provider, ProviderId::new("gemini"));
    assert_eq!(entries[1].model, "gemini-3.8-flash");
    let total: f64 = entries.iter().filter_map(|e| e.cost_usd).sum();
    assert!(
        (total - store.spent(job.id)?).abs() < 1e-9,
        "the job's own cost"
    );
    let report = store.spending_report(None, &[], &[])?;
    assert!(report.earlier);
    assert!(report.since.is_some());
    Ok(())
}

/// A call to an engine inside Kalamu that 1.12.0's first candidate wrote at its catalogue price
/// of nothing reads as not priced, in the report and in the export, once its provider is named
/// apart; any other provider's line of nothing stays priced (rc1's H7).
#[test]
fn an_engine_inside_kalamu_written_at_nothing_reads_as_not_priced() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let job = job();
    store.create_job(&job)?;
    store.add_spending(&SpendingLine {
        provider: ProviderId::new("tesseract"),
        model: "tesseract-5".into(),
        ..line(&job, MARCH, Some(0.0))
    })?;
    store.add_spending(&line(&job, MARCH, Some(0.0)))?;
    store.add_spending(&line(&job, MARCH, Some(0.25)))?;
    let apart = [ProviderId::new("tesseract")];

    let report = store.spending_report(Some(2026), &apart, &[])?;
    let row = |provider: &str| {
        report
            .rows
            .iter()
            .find(|r| r.provider.as_str() == provider)
            .cloned()
            .unwrap_or_else(|| panic!("{provider}"))
    };
    assert_eq!((row("tesseract").priced, row("tesseract").unpriced), (0, 1));
    assert_eq!((row("gemini").priced, row("gemini").unpriced), (2, 0));
    assert!((row("gemini").cost_usd - 0.25).abs() < 1e-12);

    let entries = store.spending_entries(None, &apart)?;
    let tesseract: Vec<_> = entries
        .iter()
        .filter(|e| e.provider.as_str() == "tesseract")
        .collect();
    assert_eq!(tesseract.len(), 1);
    assert_eq!(tesseract[0].cost_usd, None);
    // Named nowhere, the line reads as it was written.
    let unnamed = store.spending_report(Some(2026), &[], &[])?;
    assert!(
        unnamed
            .rows
            .iter()
            .any(|r| r.provider.as_str() == "tesseract" && r.priced == 1)
    );
    Ok(())
}

/// A call without a cost on this computer (an engine inside Kalamu, a server of one's own there
/// given no price) is counted as nothing to pay; one without a cost elsewhere as not priced
/// (#412).
#[test]
fn calls_without_a_cost_on_this_computer_are_counted_apart_from_those_not_priced()
-> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let job = job();
    store.create_job(&job)?;
    let on = |provider: &str, cost: Option<f64>| SpendingLine {
        provider: ProviderId::new(provider),
        model: "gemma3:4b".into(),
        ..line(&job, MARCH, cost)
    };
    store.add_spending(&on("own-0000abcd", None))?;
    store.add_spending(&on("own-0000abcd", None))?;
    store.add_spending(&on("own-1111abcd", None))?;
    store.add_spending(&on("tesseract", Some(0.0)))?;
    store.add_spending(&on("own-0000abcd", Some(0.5)))?;
    let apart = [ProviderId::new("tesseract")];
    let here = [
        ProviderId::new("tesseract"),
        ProviderId::new("own-0000abcd"),
    ];

    let report = store.spending_report(Some(2026), &apart, &here)?;
    let row = |provider: &str| {
        report
            .rows
            .iter()
            .find(|r| r.provider.as_str() == provider)
            .cloned()
            .unwrap_or_else(|| panic!("{provider}"))
    };
    let counts = |provider: &str| {
        let r = row(provider);
        (r.priced, r.here, r.unpriced)
    };
    // On this computer, with a price typed for one call.
    assert_eq!(counts("own-0000abcd"), (1, 2, 0));
    assert!((row("own-0000abcd").cost_usd - 0.5).abs() < 1e-12);
    // On the network, given no price.
    assert_eq!(counts("own-1111abcd"), (0, 0, 1));
    assert_eq!(counts("tesseract"), (0, 1, 0));
    Ok(())
}

/// This month's spending is the lines since the month began, a deleted job's included; a
/// month past, an engine inside Kalamu set apart and a call not priced count nothing.
#[test]
fn this_month_counts_only_this_months_priced_lines() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let job = job();
    store.create_job(&job)?;
    assert_eq!(store.spent_this_month(&[])?, 0.0);
    store.add_spending(&line(&job, MARCH, Some(9.0)))?;
    store.add_spending(&line(&job, Timestamp::now(), Some(0.25)))?;
    store.add_spending(&line(&job, Timestamp::now(), None))?;
    // A call the first candidate of 1.12.0 wrote at nothing, to an engine inside Kalamu.
    store.add_spending(&SpendingLine {
        provider: ProviderId::new("tesseract"),
        model: "tesseract".into(),
        ..line(&job, Timestamp::now(), Some(0.0))
    })?;
    store.delete_job(job.id)?;
    let month = store.spent_this_month(&[ProviderId::new("tesseract")])?;
    assert!((month - 0.25).abs() < 1e-12, "{month}");
    Ok(())
}
