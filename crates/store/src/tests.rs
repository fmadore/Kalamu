use kalamu_core::{
    BatchCleanup, BatchItem, BatchPhase, DocumentId, FieldAnswer, FieldValue, InputKind,
    JobSettings, Memo, MemoId, MemoTarget, OutputSettings, ProcessOutput, Project, ProjectId,
    ProjectStore, PromptSnapshot, RequestSetting, Setup, SetupOptions, SourceFile, Task,
};

use super::*;
use kalamu_core::{PieceRef, PieceStatus, ProviderId, SetupId, SourceId, Timestamp};

mod accepted_doubts;
mod ahead;
mod counted;
mod documents;
mod fixtures;
mod forgotten;
mod full;
mod handoffs;
mod imported;
mod left_as_written;
mod light;
mod meaning;
mod media_vectors;
mod new_files;
mod passages;
mod preparations;
mod progress;
mod project_file;
mod projects;
mod protect;
mod reader;
mod reasons;
mod region_readings;
mod regions;
mod reuse_decisions;
mod runs;
mod scoped;
mod search;
mod second_place;
mod spending;
mod timings;
mod unreadable;

fn job() -> Job {
    Job {
        id: JobId::new(),
        name: "Letters".into(),
        task: Task::TextExtraction,
        created_at: Timestamp::now(),
        sources: vec![SourceFile {
            id: SourceId::new(),
            path: r"C:\archive\letter.pdf".into(),
            file_name: "letter.pdf".into(),
            sha256: "abc".into(),
            size_bytes: 10,
            modified_ms: None,
            kind: InputKind::Pdf,
            page_count: Some(2),
            duration_ms: None,
            split_spreads: false,
            even_out_volume: false,
            dense_pages: None,
            title: None,
            derived_from: None,
            pages: Vec::new(),
            prepared: Vec::new(),
            origin_sha256: None,
            origin_path: None,
            chosen_pages: Vec::new(),
            imported: None,
            imported_ocr: None,
            read_as: None,
        }],
        setups: vec![Setup {
            id: SetupId::new(),
            label: "gemini".into(),
            provider: ProviderId::new("gemini"),
            model: "gemini-3.8-flash".into(),
            prompt: PromptSnapshot {
                preset_id: None,
                preset_name: "Printed".into(),
                template: "Transcribe.".into(),
                text: "Transcribe.".into(),
                user_prompt: "Transcribe this page.".into(),
                schema: None,
            },
            options: SetupOptions::default(),
            merge: None,
            pages_cap: None,
            windows: None,
        }],
        settings: JobSettings::default(),
        output: OutputSettings::default(),
        status: JobStatus::Pending,
    }
}

fn piece(job: &Job, index: u32, status: PieceStatus) -> PieceState {
    PieceState {
        job_id: job.id,
        setup_id: job.setups[0].id,
        source_id: job.sources[0].id,
        index,
        piece: PieceRef::page(index + 1),
        status,
        cache_key: Some(format!("key-{index}")),
        error: None,
        reason: None,
        attempts: 1,
        updated_at: Timestamp::now(),
        alone: false,
    }
}

/// The database at `from` as the release with the first `up_to` migrations would have held it,
/// written to `to` (which must not exist): made by those migrations alone
/// ([`SqliteStore::open_at`]), then given every row of `from` in the columns that release had,
/// and `from`'s journal mode. A table no migration makes (a project file's own) is copied whole;
/// one a later migration makes is left out. Nothing here names a migration, so adding one never
/// changes it.
fn wound_back(from: &Path, to: &Path, up_to: usize) -> Result<(), StoreError> {
    fn tables(conn: &Connection, schema: &str) -> Result<Vec<(String, String)>, StoreError> {
        let mut stmt = conn
            .prepare(&format!(
                "SELECT name, sql FROM {schema}.sqlite_master
                 WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name"
            ))
            .map_err(db)?;
        let rows = stmt
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .map_err(db)?
            .collect::<Result<_, _>>()
            .map_err(db)?;
        Ok(rows)
    }
    fn columns(conn: &Connection, schema: &str, table: &str) -> Result<Vec<String>, StoreError> {
        let mut stmt = conn
            .prepare(&format!("PRAGMA {schema}.table_info(\"{table}\")"))
            .map_err(db)?;
        let names = stmt
            .query_map([], |row| row.get(1))
            .map_err(db)?
            .collect::<Result<_, _>>()
            .map_err(db)?;
        Ok(names)
    }

    let made_by_migrations: Vec<String> = tables(&SqliteStore::in_memory()?.conn(), "main")?
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    // On one connection: the journal mode is set at the end, which a second one would forbid.
    let store = SqliteStore::open_at(to, up_to)?.alone();
    let conn = store.conn();
    conn.execute(
        "ATTACH DATABASE ?1 AS newer",
        [from.to_string_lossy().as_ref()],
    )
    .map_err(db)?;
    let mode: String = conn
        .query_row("PRAGMA newer.journal_mode", [], |row| row.get(0))
        .map_err(db)?;
    // Rows go in table by table, a child before its parent at times.
    conn.pragma_update(None, "foreign_keys", "OFF")
        .map_err(db)?;
    conn.execute_batch("BEGIN").map_err(db)?;
    let older = tables(&conn, "main")?;
    for (table, sql) in tables(&conn, "newer")? {
        if !older.iter().any(|(t, _)| *t == table) {
            if made_by_migrations.contains(&table) {
                continue;
            }
            conn.execute_batch(&sql).map_err(db)?;
        }
        let kept = columns(&conn, "main", &table)?;
        let names = columns(&conn, "newer", &table)?
            .into_iter()
            .filter(|c| kept.contains(c))
            .map(|c| format!("\"{c}\""))
            .collect::<Vec<_>>()
            .join(", ");
        conn.execute_batch(&format!(
            "INSERT INTO main.\"{table}\" ({names}) SELECT {names} FROM newer.\"{table}\";"
        ))
        .map_err(db)?;
    }
    conn.execute_batch("COMMIT; DETACH DATABASE newer;")
        .map_err(db)?;
    conn.pragma_update(None, "foreign_keys", "ON").map_err(db)?;
    conn.pragma_update(None, "journal_mode", mode).map_err(db)?;
    Ok(())
}

#[test]
fn jobs_round_trip_and_are_listed_with_progress() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let job = job();
    store.create_job(&job)?;
    assert_eq!(store.job(job.id)?, job);

    store.upsert_piece(&piece(&job, 0, PieceStatus::Done))?;
    store.upsert_piece(&piece(&job, 1, PieceStatus::Failed))?;
    let listed = store.list_jobs()?;
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].pieces_total, 2);
    assert_eq!(listed[0].pieces_finished, 1);
    assert_eq!(listed[0].pieces_failed, 1);
    Ok(())
}

/// A job counts all its pieces from the start, not only those of the sources opened so far:
/// two images read by three set-ups are six pieces before the second image is opened.
#[test]
fn a_job_counts_the_pieces_of_sources_not_yet_opened() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let mut job = job();
    let mut image = job.sources[0].clone();
    image.id = SourceId::new();
    image.kind = InputKind::Image;
    image.page_count = None;
    job.sources.push(image);
    for label in ["claude", "gpt"] {
        let mut setup = job.setups[0].clone();
        setup.id = SetupId::new();
        setup.label = label.into();
        job.setups.push(setup);
    }
    store.create_job(&job)?;
    // The two pages of the PDF and the image, for three set-ups, before anything is opened.
    assert_eq!(store.list_jobs()?[0].pieces_total, 9);

    // The PDF opened: its pieces recorded for every set-up, one of them read.
    for setup in &job.setups {
        for index in 0..2 {
            let read = index == 0 && setup.id == job.setups[0].id;
            let status = if read {
                PieceStatus::Done
            } else {
                PieceStatus::Pending
            };
            store.upsert_piece(&PieceState {
                setup_id: setup.id,
                ..piece(&job, index, status)
            })?;
        }
    }
    let listed = store.list_jobs()?;
    assert_eq!((listed[0].pieces_finished, listed[0].pieces_total), (1, 9));

    // A sample of one page counts one page of the PDF.
    let mut sample = job.clone();
    sample.id = JobId::new();
    sample.settings.sample_pages = Some(1);
    store.create_job(&sample)?;
    let listed = store.list_jobs()?;
    let tried = listed.iter().find(|j| j.id == sample.id);
    assert_eq!(tried.map(|j| j.pieces_total), Some(6));
    Ok(())
}

/// Pieces recorded together are recorded all or none: one that cannot be written (here, of a
/// job the database does not hold) leaves none of the others behind.
#[test]
fn pieces_recorded_together_are_all_or_none() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let job = job();
    store.create_job(&job)?;
    let mut stray = piece(&job, 2, PieceStatus::Pending);
    stray.job_id = JobId::new();
    let refused = store.upsert_pieces(&[
        piece(&job, 0, PieceStatus::Pending),
        piece(&job, 1, PieceStatus::Pending),
        stray,
    ]);
    assert!(refused.is_err());
    assert!(store.pieces(job.id)?.is_empty(), "nothing kept");

    store.upsert_pieces(&[
        piece(&job, 0, PieceStatus::Pending),
        piece(&job, 1, PieceStatus::Done),
    ])?;
    let pieces = store.pieces(job.id)?;
    assert_eq!(pieces.len(), 2);
    assert_eq!(pieces[1].status, PieceStatus::Done);
    Ok(())
}

/// The Jobs page finds a job by a file it read: each source's name, and a video's title.
#[test]
fn job_sources_name_every_file_and_title() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let older = job();
    let mut newer = job();
    newer.created_at = Timestamp(older.created_at.0 + 1000);
    let mut video = newer.sources[0].clone();
    video.id = SourceId::new();
    video.file_name = "abc123".into();
    video.title = Some("Sermon du vendredi".into());
    newer.sources.push(video);
    store.create_job(&older)?;
    store.create_job(&newer)?;

    let listed = store.job_sources()?;
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[0].job_id, newer.id);
    assert_eq!(
        listed[0].names,
        ["letter.pdf", "abc123", "Sermon du vendredi"]
    );
    assert_eq!(listed[1].job_id, older.id);
    assert_eq!(listed[1].names, ["letter.pdf"]);
    Ok(())
}

/// A file is known by what it holds, in every job that has it, whatever its name there, and so
/// is each file of a document of images.
#[test]
fn job_contents_give_every_file_of_every_job_by_its_hash() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let first = job();
    let mut second = job();
    let letter = &mut second.sources[0];
    letter.path = r"C:\archive\renamed.pdf".into();
    letter.size_bytes = 5_000_000_000;
    letter.modified_ms = Some(1_766_620_800_000);
    let mut album = letter.clone();
    album.id = SourceId::new();
    album.sha256 = "of the whole".into();
    album.pages = vec![kalamu_core::PageFile {
        id: "page".into(),
        path: r"C:\archive\IMG_1.jpg".into(),
        file_name: "IMG_1.jpg".into(),
        sha256: "of the page".into(),
        size_bytes: 12,
        modified_ms: None,
        frames: 1,
        label: None,
        origin: None,
    }];
    second.sources.push(album);
    store.create_job(&first)?;
    store.create_job(&second)?;

    let held = store.job_contents()?;
    assert_eq!(held.len(), 4);
    let of = |sha: &str| {
        let mut found: Vec<_> = held.iter().filter(|c| c.sha256 == sha).collect();
        found.sort_by_key(|c| c.job_id != first.id);
        found
    };
    let letters = of(&first.sources[0].sha256);
    assert_eq!(letters.len(), 2, "one content in two jobs");
    assert_eq!(letters[0].job_id, first.id);
    assert_eq!(letters[0].path, first.sources[0].path);
    assert_eq!(letters[1].job_id, second.id);
    assert_eq!(letters[1].path, r"C:\archive\renamed.pdf");
    assert_eq!(letters[1].size_bytes, 5_000_000_000);
    assert_eq!(letters[1].modified_ms, Some(1_766_620_800_000));
    let page = of("of the page");
    assert_eq!((page.len(), page[0].job_id), (1, second.id));
    assert_eq!(page[0].size_bytes, 12);
    assert_eq!(of("of the whole").len(), 1);
    Ok(())
}

/// A document of images keeps its pages, their order, hashes and labels in the job's own row,
/// so it survives a restart; a job stored before such documents existed reads as it was.
#[test]
fn a_document_of_pages_is_kept_with_its_job_in_order() -> Result<(), StoreError> {
    let page = |name: &str, sha: &str| kalamu_core::PageFile {
        id: kalamu_core::ordered::page_id(name, sha),
        path: format!(r"C:\archive\Box 3\{name}"),
        file_name: name.into(),
        sha256: sha.into(),
        size_bytes: 100,
        modified_ms: Some(1),
        frames: 1,
        label: Some(format!("f. {name}")),
        origin: None,
    };
    let mut job = job();
    job.sources = vec![SourceFile::image_document(
        "Box 3",
        vec![page("10.jpg", "bb"), page("2.jpg", "aa")],
    )];
    let dir = tempfile::tempdir().map_err(|e| StoreError::Database(e.to_string()))?;
    let path = dir.path().join("jobs.db");
    SqliteStore::open(&path)?.create_job(&job)?;
    // Opened again, as after a restart.
    let reopened = SqliteStore::open(&path)?.job(job.id)?;
    assert_eq!(reopened.sources, job.sources);
    let names: Vec<&str> = reopened.sources[0]
        .pages
        .iter()
        .map(|p| p.file_name.as_str())
        .collect();
    assert_eq!(
        names,
        ["10.jpg", "2.jpg"],
        "the researcher's order, not sorted again"
    );

    // A source written without pages, as every job before them was.
    let old: SourceFile = serde_json::from_value(serde_json::json!({
        "id": SourceId::new(), "path": "C:\\a.pdf", "file_name": "a.pdf", "sha256": "x",
        "size_bytes": 1, "kind": "pdf", "page_count": 1, "duration_ms": null
    }))
    .map_err(|e| StoreError::Database(e.to_string()))?;
    assert!(old.pages.is_empty() && !old.is_page_set());
    Ok(())
}

#[test]
fn a_renamed_job_keeps_everything_else() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let job = job();
    store.create_job(&job)?;
    store.upsert_piece(&piece(&job, 0, PieceStatus::Done))?;
    store.rename_job(job.id, "Lettres du gouverneur, 1957")?;

    let renamed = store.job(job.id)?;
    assert_eq!(renamed.name, "Lettres du gouverneur, 1957");
    assert_eq!(renamed.sources, job.sources);
    assert_eq!(renamed.setups, job.setups);
    let listed = store.list_jobs()?;
    assert_eq!(listed[0].name, "Lettres du gouverneur, 1957");
    assert_eq!(listed[0].pieces_finished, 1);
    assert!(matches!(
        store.rename_job(JobId::new(), "x"),
        Err(StoreError::NotFound)
    ));

    // The same for where its files go and how they are named.
    let output = OutputSettings {
        labelled: true,
        numbered: Some(2),
        ..job.output.clone()
    };
    store.set_job_output(job.id, &output)?;
    let settled = store.job(job.id)?;
    assert_eq!(settled.output, output);
    assert_eq!(settled.name, renamed.name);
    assert_eq!(settled.setups, job.setups);
    assert_eq!(store.list_jobs()?[0].pieces_finished, 1);
    assert!(matches!(
        store.set_job_output(JobId::new(), &output),
        Err(StoreError::NotFound)
    ));
    Ok(())
}

/// A job has spent what its own pieces cost over all its runs, not what it reused.
#[test]
fn a_job_has_spent_what_its_own_pieces_cost() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let job = job();
    store.create_job(&job)?;
    assert_eq!(store.spent(job.id)?, 0.0);
    for (index, status, cost) in [
        (0, PieceStatus::Done, Some(0.01)),
        (1, PieceStatus::Cached, Some(0.02)),
        (2, PieceStatus::Done, Some(0.04)),
        (3, PieceStatus::Done, None),
    ] {
        store.put_result(&StoredResult {
            cache_key: format!("key-{index}"),
            provider: ProviderId::new("gemini"),
            model: "gemini-3.8-flash".into(),
            output: ProcessOutput::default(),
            request: Vec::new(),
            cost_usd: cost,
            duration_ms: 10,
            created_at: Timestamp::now(),
            read_on: None,
        })?;
        store.upsert_piece(&piece(&job, index, status))?;
    }
    store.upsert_piece(&piece(&job, 4, PieceStatus::Failed))?;
    assert!((store.spent(job.id)? - 0.05).abs() < 1e-12);
    let listed = store.list_jobs()?;
    assert!(listed[0].cost_usd.is_some_and(|c| (c - 0.05).abs() < 1e-12));
    Ok(())
}

/// An answer billed but refused for breaking its fields counts in what the job spent, in the
/// job list too, and goes with the job when it is deleted.
#[test]
fn answers_billed_but_refused_count_in_what_a_job_spent() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let job = job();
    store.create_job(&job)?;
    assert_eq!(store.list_jobs()?[0].cost_usd, None);
    let charge = Charge {
        job_id: job.id,
        setup_id: job.setups[0].id,
        source_id: job.sources[0].id,
        index: 0,
        usage: kalamu_core::Usage {
            input_tokens: 900,
            output_tokens: 40,
            ..kalamu_core::Usage::default()
        },
        cost_usd: Some(0.003),
        created_at: Timestamp::now(),
    };
    store.add_charge(&charge)?;
    store.add_charge(&Charge {
        cost_usd: None,
        ..charge.clone()
    })?;
    assert!((store.spent(job.id)? - 0.003).abs() < 1e-12);
    assert!(
        store.list_jobs()?[0]
            .cost_usd
            .is_some_and(|c| (c - 0.003).abs() < 1e-12)
    );
    let charges = store.charges(job.id)?;
    assert_eq!(charges.len(), 2);
    assert_eq!(charges[0], charge);

    // Kept results add to it.
    store.put_result(&StoredResult {
        cache_key: "key-1".into(),
        provider: ProviderId::new("gemini"),
        model: "gemini-3.8-flash".into(),
        output: ProcessOutput::default(),
        request: Vec::new(),
        cost_usd: Some(0.01),
        duration_ms: 10,
        created_at: Timestamp::now(),
        read_on: None,
    })?;
    store.upsert_piece(&piece(&job, 1, PieceStatus::Done))?;
    assert!((store.spent(job.id)? - 0.013).abs() < 1e-12);
    assert!(
        store.list_jobs()?[0]
            .cost_usd
            .is_some_and(|c| (c - 0.013).abs() < 1e-12)
    );

    store.delete_job(job.id)?;
    assert!(store.charges(job.id)?.is_empty());
    Ok(())
}

#[test]
fn piece_updates_replace_the_previous_state() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let job = job();
    store.create_job(&job)?;
    store.upsert_piece(&piece(&job, 0, PieceStatus::Running))?;
    store.upsert_piece(&piece(&job, 0, PieceStatus::Done))?;
    let pieces = store.pieces(job.id)?;
    assert_eq!(pieces.len(), 1);
    assert_eq!(pieces[0].status, PieceStatus::Done);
    Ok(())
}

#[test]
fn startup_marks_running_jobs_and_pieces_as_interrupted() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let job = job();
    store.create_job(&job)?;
    store.set_job_status(job.id, JobStatus::Running)?;
    store.upsert_piece(&piece(&job, 0, PieceStatus::Running))?;

    assert_eq!(store.mark_running_as_interrupted()?, vec![job.id]);
    assert_eq!(store.job(job.id)?.status, JobStatus::Interrupted);
    assert_eq!(store.pieces(job.id)?[0].status, PieceStatus::Pending);
    Ok(())
}

#[test]
fn results_outlive_their_job() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let job = job();
    store.create_job(&job)?;
    let result = StoredResult {
        cache_key: "k".into(),
        provider: ProviderId::new("gemini"),
        model: "gemini-3.8-flash".into(),
        output: ProcessOutput {
            text: "Bamako, le 3 mai 1957".into(),
            ..ProcessOutput::default()
        },
        request: vec![RequestSetting::new(
            "generationConfig.thinkingConfig.thinkingLevel",
            "low",
        )],
        cost_usd: Some(0.001),
        duration_ms: 1200,
        created_at: Timestamp::now(),
        read_on: None,
    };
    store.put_result(&result)?;
    store.delete_job(job.id)?;
    assert!(matches!(store.job(job.id), Err(StoreError::NotFound)));
    assert_eq!(
        store.cached_result(&CacheKey("k".into()))?,
        Some(result.clone())
    );
    assert_eq!(store.cached_result(&CacheKey("other".into()))?, None);
    Ok(())
}

/// Where a result was read and by what exact model is kept with it (#372), and read back.
#[test]
fn a_result_keeps_where_it_was_read() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let result = StoredResult {
        cache_key: "k@359d".into(),
        provider: ProviderId::new("own-1"),
        model: "qwen3:4b".into(),
        output: ProcessOutput {
            text: "Bamako".into(),
            ..ProcessOutput::default()
        },
        request: Vec::new(),
        cost_usd: None,
        duration_ms: 1200,
        created_at: Timestamp::now(),
        read_on: kalamu_core::ReadOn::of(
            Some(kalamu_core::ServerRecord {
                name: "Lab".into(),
                address: "http://10.0.0.2:11434".into(),
            }),
            Some(kalamu_core::ModelIdentity {
                digest: Some("359d".into()),
                server_version: Some("0.40.21".into()),
                ..kalamu_core::ModelIdentity::default()
            }),
        ),
    };
    store.put_result(&result)?;
    assert_eq!(
        store.cached_result(&CacheKey("k@359d".into()))?,
        Some(result)
    );
    Ok(())
}

/// A second answer under the same key never replaces the first: corrections made over it stay
/// over the text they corrected.
#[test]
fn the_first_answer_under_a_key_is_kept() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let answer = |text: &str, truncated: bool| StoredResult {
        cache_key: "k".into(),
        provider: ProviderId::new("gemini"),
        model: "gemini-3.8-flash".into(),
        output: ProcessOutput {
            text: text.into(),
            truncated,
            ..ProcessOutput::default()
        },
        request: Vec::new(),
        cost_usd: None,
        duration_ms: 10,
        created_at: Timestamp::now(),
        read_on: None,
    };
    store.put_result(&answer("Bamako, le 3 mai", true))?;
    store.put_result(&answer("Bamako, le 5 mai", false))?;
    let kept = store
        .cached_result(&CacheKey("k".into()))?
        .ok_or(StoreError::NotFound)?;
    assert_eq!(kept.output.text, "Bamako, le 3 mai");
    assert!(kept.output.truncated);
    Ok(())
}

/// A result stored before request settings were kept reads back with none, not as corrupt.
#[test]
fn older_results_have_no_request_settings() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let output = to_json(&ProcessOutput {
        text: "Ségou".into(),
        ..ProcessOutput::default()
    })?;
    store
        .conn()
        .execute(
            "INSERT INTO results (cache_key, provider, model, output, duration_ms, created_at)
             VALUES ('old', 'claude', 'claude-sonnet-5-5', ?1, 10, 0)",
            [output],
        )
        .map_err(db)?;
    let result = store
        .cached_result(&CacheKey("old".into()))?
        .ok_or(StoreError::NotFound)?;
    assert_eq!(result.output.text, "Ségou");
    assert!(result.request.is_empty());
    Ok(())
}

#[test]
fn corrections_are_kept_per_piece() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let job = job();
    store.create_job(&job)?;
    let mut correction = Correction {
        job_id: job.id,
        setup_id: job.setups[0].id,
        source_id: job.sources[0].id,
        index: 0,
        text: None,
        fields: None,
        reviewed: true,
        updated_at: Timestamp::now(),
    };
    store.put_correction(&correction)?;
    correction.text = Some("Corrected".into());
    correction.fields = Some(vec![FieldAnswer {
        key: "places".into(),
        value: FieldValue::List(vec!["Bamako".into()]),
        reason: None,
        inferred: None,
        context: None,
    }]);
    store.put_correction(&correction)?;
    assert_eq!(store.corrections(job.id)?, vec![correction]);
    Ok(())
}

#[test]
fn corrections_saved_together_are_all_kept_or_none() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let job = job();
    store.create_job(&job)?;
    let correction = |job_id: JobId, index: u32| Correction {
        job_id,
        setup_id: job.setups[0].id,
        source_id: job.sources[0].id,
        index,
        text: Some(format!("Page {}", index + 1)),
        fields: None,
        reviewed: true,
        updated_at: Timestamp::now(),
    };
    let both = [correction(job.id, 0), correction(job.id, 1)];
    store.put_corrections(&both)?;
    assert_eq!(store.corrections(job.id)?, both.to_vec());
    assert_eq!(store.outdated_files(Some(job.id))?.len(), 1);

    // The second belongs to no job: the first, written before it, is not kept either.
    let mut changed = correction(job.id, 0);
    changed.text = Some("Changed".into());
    assert!(
        store
            .put_corrections(&[changed, correction(JobId::new(), 0)])
            .is_err()
    );
    assert_eq!(store.corrections(job.id)?, both.to_vec());
    Ok(())
}

#[test]
fn jobs_deleted_together_go_with_everything_they_hold() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let (first, second, kept) = (job(), job(), job());
    for job in [&first, &second, &kept] {
        store.create_job(job)?;
        store.upsert_piece(&piece(job, 0, PieceStatus::Done))?;
    }
    store.delete_jobs(&[first.id, second.id])?;
    let left: Vec<JobId> = store.list_jobs()?.iter().map(|j| j.id).collect();
    assert_eq!(left, vec![kept.id]);
    assert!(store.pieces(first.id)?.is_empty());
    assert_eq!(store.pieces(kept.id)?.len(), 1);
    Ok(())
}

#[test]
fn speaker_names_replace_each_other() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let job = job();
    store.create_job(&job)?;
    let mut names = SpeakerNames {
        setup_id: job.setups[0].id,
        source_id: job.sources[0].id,
        names: [
            ("Speaker 1".to_string(), "Imam Traoré".to_string()),
            ("Speaker 2".to_string(), "Interviewer".to_string()),
        ]
        .into_iter()
        .collect(),
        roles: [
            (
                "Speaker 1".to_string(),
                kalamu_core::SpeakerRole::Interlocutor,
            ),
            (
                "Speaker 2".to_string(),
                kalamu_core::SpeakerRole::Interviewer,
            ),
        ]
        .into_iter()
        .collect(),
    };
    store.put_speaker_names(job.id, &names)?;
    names.names.remove("Speaker 2");
    names.roles.remove("Speaker 2");
    names.names.insert("Speaker 3".into(), "  ".into());
    store.put_speaker_names(job.id, &names)?;
    names.names.remove("Speaker 3");
    assert_eq!(store.speaker_names(job.id)?, vec![names]);
    Ok(())
}

/// A save marks its source's files out of date with it; a mark is cleared only at the
/// generation the files were written from, and goes with its job.
#[test]
fn saves_mark_files_out_of_date_until_written() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let job = job();
    store.create_job(&job)?;
    let (setup, source) = (job.setups[0].id, job.sources[0].id);
    assert!(store.outdated_files(None)?.is_empty());
    let correction = Correction {
        job_id: job.id,
        setup_id: setup,
        source_id: source,
        index: 0,
        text: Some("Corrected".into()),
        fields: None,
        reviewed: true,
        updated_at: Timestamp::now(),
    };
    store.put_correction(&correction)?;
    let marked = store.outdated_files(Some(job.id))?;
    assert_eq!(marked.len(), 1);
    assert_eq!((marked[0].setup_id, marked[0].source_id), (setup, source));

    // Names saved after the files were read: clearing the earlier generation keeps the mark.
    let names = SpeakerNames {
        setup_id: setup,
        source_id: source,
        names: [("Speaker 1".to_string(), "Imam".to_string())]
            .into_iter()
            .collect(),
        roles: Default::default(),
    };
    store.put_speaker_names(job.id, &names)?;
    store.clear_outdated(&marked[0])?;
    let later = store.outdated_files(None)?;
    assert_eq!(later.len(), 1);
    assert!(later[0].generation > marked[0].generation);
    store.clear_outdated(&later[0])?;
    assert!(store.outdated_files(None)?.is_empty());

    store.put_correction(&correction)?;
    assert_eq!(store.outdated_files(Some(job.id))?.len(), 1);
    assert!(store.outdated_files(Some(JobId::new()))?.is_empty());
    store.delete_job(job.id)?;
    assert!(
        store.outdated_files(None)?.is_empty(),
        "deleted with the job"
    );
    Ok(())
}

#[test]
fn batches_are_kept_with_their_job_and_survive_startup() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let job = job();
    store.create_job(&job)?;
    store.set_job_status(job.id, JobStatus::Running)?;
    store.upsert_piece(&piece(&job, 0, PieceStatus::Submitted))?;
    let mut batch = BatchRecord {
        id: "b1".into(),
        job_id: job.id,
        setup_id: job.setups[0].id,
        provider: ProviderId::new("gemini"),
        remote_id: None,
        phase: BatchPhase::Sending,
        items: vec![BatchItem {
            id: "p0".into(),
            source_id: job.sources[0].id,
            index: 0,
            request: vec![RequestSetting::new("max_tokens", 32000)],
        }],
        submitted_at: Timestamp::now(),
        updated_at: Timestamp::now(),
        cleanup: None,
        uploaded: Vec::new(),
        requests_file: None,
        estimate_usd: None,
    };
    store.put_batch(&batch)?;
    batch.remote_id = Some("batches/123".into());
    batch.phase = BatchPhase::Waiting;
    store.put_batch(&batch)?;
    assert_eq!(store.batches(job.id)?, vec![batch.clone()]);

    // A piece waiting at the provider is not lost work: it stays submitted.
    store.mark_running_as_interrupted()?;
    assert_eq!(store.pieces(job.id)?[0].status, PieceStatus::Submitted);

    store.delete_job(job.id)?;
    assert!(store.batches(job.id)?.is_empty());
    assert_eq!(
        store.batch_leftovers()?,
        vec![batch],
        "the provider is still answering it: kept, to be stopped there"
    );
    Ok(())
}

/// A batch never sent leaves nothing behind its job, unless files were uploaded for it.
#[test]
fn a_deleted_job_s_unsent_batch_is_kept_for_the_files_it_uploaded() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let job = job();
    store.create_job(&job)?;
    let mut unsent = ended_batch(&job, "b1", None);
    unsent.phase = BatchPhase::Sending;
    unsent.remote_id = None;
    let mut uploading = unsent.clone();
    uploading.id = "b2".into();
    uploading.uploaded = vec!["file-in".into()];
    store.put_batch(&unsent)?;
    store.put_batch(&uploading)?;
    store.delete_job(job.id)?;
    assert_eq!(store.batch_leftovers()?, vec![uploading]);
    Ok(())
}

fn ended_batch(job: &Job, id: &str, cleanup: Option<BatchCleanup>) -> BatchRecord {
    BatchRecord {
        id: id.into(),
        job_id: job.id,
        setup_id: job.setups[0].id,
        provider: ProviderId::new("openai"),
        remote_id: Some(format!("remote-{id}")),
        phase: BatchPhase::Collected,
        items: Vec::new(),
        submitted_at: Timestamp::now(),
        updated_at: Timestamp::now(),
        cleanup,
        uploaded: Vec::new(),
        requests_file: None,
        estimate_usd: None,
    }
}

/// A job deleted while what its batches left at the provider is still to delete keeps those
/// batches' records, apart from it, until the deleting ends; batches with nothing left go.
#[test]
fn a_deleted_job_s_batches_with_files_to_delete_are_kept_until_deleted() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let job = job();
    store.create_job(&job)?;
    let pending = ended_batch(&job, "b1", Some(BatchCleanup::default()));
    let named = ended_batch(
        &job,
        "b2",
        Some(BatchCleanup {
            files: Some(vec!["file-in".into()]),
            ..BatchCleanup::default()
        }),
    );
    let done = ended_batch(
        &job,
        "b3",
        Some(BatchCleanup {
            files: Some(Vec::new()),
            ..BatchCleanup::default()
        }),
    );
    let left = ended_batch(
        &job,
        "b4",
        Some(BatchCleanup {
            given_up: true,
            ..BatchCleanup::default()
        }),
    );
    let older = ended_batch(&job, "b5", None);
    for batch in [&pending, &named, &done, &left, &older] {
        store.put_batch(batch)?;
    }
    store.delete_job(job.id)?;
    assert!(store.batches(job.id)?.is_empty());
    assert_eq!(
        store.batch_leftovers()?,
        vec![pending.clone(), named.clone()]
    );

    // Its files deleted, a batch is forgotten; one still in progress is kept as it stands.
    let mut finished = pending;
    finished.cleanup = Some(BatchCleanup {
        files: Some(Vec::new()),
        ..BatchCleanup::default()
    });
    store.put_batch_leftover(&finished)?;
    let mut failed = named;
    if let Some(cleanup) = failed.cleanup.as_mut() {
        cleanup.failures = 1;
    }
    store.put_batch_leftover(&failed)?;
    assert_eq!(store.batch_leftovers()?, vec![failed]);
    Ok(())
}

/// A database from before comparisons kept a frozen reference (#361) opens with the table
/// added, its jobs read as before, none with a reference.
#[test]
fn a_database_from_before_frozen_references_opens_without_any() -> Result<(), StoreError> {
    let dir = tempfile::tempdir().map_err(corrupt)?;
    let path = dir.path().join("jobs.sqlite");
    let job = job();
    let now = dir.path().join("now.sqlite");
    SqliteStore::open(&now)?.create_job(&job)?;
    wound_back(
        &now,
        &path,
        migrations::before(frozen_references::MIGRATION),
    )?;
    let store = SqliteStore::open(&path)?;
    assert_eq!(store.job(job.id)?.name, job.name);
    assert!(store.references(job.id)?.is_empty());
    let version: i64 = store
        .conn()
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(db)?;
    assert_eq!(version as usize, migrations::MIGRATIONS.len());
    Ok(())
}

/// A database from before batches' files were deleted opens: the table for deleted jobs'
/// batches is added, and a batch recorded then reads with no cleanup due, so nothing it left
/// is deleted behind the researcher's back.
#[test]
fn a_database_from_before_batch_cleanup_opens_with_its_batches() -> Result<(), StoreError> {
    let dir = tempfile::tempdir().map_err(corrupt)?;
    let path = dir.path().join("jobs.sqlite");
    let job = job();
    let batch = ended_batch(&job, "b1", None);
    let now = dir.path().join("now.sqlite");
    SqliteStore::open(&now)?.create_job(&job)?;
    // As the release before the table was added held it.
    wound_back(&now, &path, migrations::before(batches::LEFTOVERS))?;
    {
        let conn = Connection::open(&path).map_err(db)?;
        // A batch as the previous version wrote it: no `cleanup` field.
        let mut old = serde_json::to_value(&batch).map_err(corrupt)?;
        if let Some(fields) = old.as_object_mut() {
            fields.remove("cleanup");
        }
        conn.execute(
            "INSERT INTO batches (id, job_id, phase, submitted_at, data)
             VALUES ('b1', ?1, 'collected', 0, ?2)",
            rusqlite::params![job.id.to_string(), old.to_string()],
        )
        .map_err(db)?;
    }
    let store = SqliteStore::open(&path)?;
    let read = store.batches(job.id)?;
    assert_eq!(read, vec![batch]);
    assert!(!read[0].cleanup_pending());
    assert!(store.batch_leftovers()?.is_empty());
    let version: i64 = store
        .conn()
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(db)?;
    assert_eq!(version, migrations::MIGRATIONS.len() as i64);
    Ok(())
}

#[test]
fn a_database_file_survives_reopening() -> Result<(), StoreError> {
    let dir = tempfile::tempdir().map_err(corrupt)?;
    let path = dir.path().join("jobs.sqlite");
    let job = job();
    {
        let store = SqliteStore::open(&path)?;
        store.create_job(&job)?;
        store.upsert_piece(&piece(&job, 0, PieceStatus::Done))?;
    }
    let store = SqliteStore::open(&path)?;
    assert_eq!(store.job(job.id)?.name, "Letters");
    assert_eq!(store.pieces(job.id)?.len(), 1);
    Ok(())
}

/// A database a newer Kalamu migrated further is refused, and left as it was, rather than run
/// on by a version that does not know its tables.
#[test]
fn a_database_from_a_newer_version_is_refused_and_left_alone() -> Result<(), StoreError> {
    let dir = tempfile::tempdir().map_err(corrupt)?;
    let path = dir.path().join("jobs.sqlite");
    let job = job();
    let known = migrations::MIGRATIONS.len() as i64;
    {
        let store = SqliteStore::open(&path)?;
        store.create_job(&job)?;
        store
            .conn()
            .pragma_update(None, "user_version", known + 1)
            .map_err(db)?;
    }
    match SqliteStore::open(&path) {
        Err(StoreError::Newer { found, known: k }) => {
            assert_eq!((found, k), (known as u64 + 1, known as u64));
        }
        Err(e) => panic!("refused for another reason: {e}"),
        Ok(_) => panic!("a newer database was opened"),
    }
    let version: i64 = Connection::open(&path)
        .map_err(db)?
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(db)?;
    assert_eq!(version, known + 1);
    assert_eq!(
        schema_known(known, migrations::MIGRATIONS.len())?,
        known as usize
    );
    assert_eq!(schema_known(0, migrations::MIGRATIONS.len())?, 0);
    Ok(())
}

#[test]
fn units_are_kept_in_order_and_go_with_their_job() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let job = job();
    store.create_job(&job)?;
    let ids = (job.id, job.setups[0].id, job.sources[0].id);
    let mut second = kalamu_core::DocumentUnit::new(ids.0, ids.1, ids.2, 1);
    second.title = "Lettre".into();
    second.pages = vec![PieceRef::page(2)];
    let first = kalamu_core::DocumentUnit::new(ids.0, ids.1, ids.2, 0);
    store.put_unit(&second)?;
    store.put_unit(&first)?;
    assert_eq!(store.units(job.id)?, [first.clone(), second.clone()]);

    second.revision += 1;
    second.pages.push(PieceRef::page(1));
    store.put_unit(&second)?;
    assert_eq!(store.unit(second.id)?, second);
    store.delete_unit(first.id)?;
    assert_eq!(store.units(job.id)?, [second.clone()]);
    assert!(matches!(store.unit(first.id), Err(StoreError::NotFound)));

    store.delete_job(job.id)?;
    assert!(store.units(job.id)?.is_empty());
    Ok(())
}

#[test]
fn memos_persist_update_and_delete() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let project = Project {
        id: ProjectId::new(),
        name: "Fieldwork".into(),
        description: String::new(),
        archived: false,
        source_defaults: Default::default(),
        kept_here: None,
        created_at: Timestamp(1),
        updated_at: Timestamp(1),
    };
    store.put_project(&project)?;
    let doc_id = DocumentId::new();
    let mut memo = Memo {
        id: MemoId::new(),
        project_id: project.id,
        target: MemoTarget::Document {
            document_id: doc_id,
        },
        title: "Setting".into(),
        body: "Quiet courtyard.".into(),
        created_at: Timestamp(10),
        updated_at: Timestamp(10),
    };
    store.put_memo(&memo)?;
    assert_eq!(store.memos(project.id)?, [memo.clone()]);
    memo.body = "Quiet courtyard, morning.".into();
    memo.updated_at = Timestamp(20);
    store.put_memo(&memo)?;
    assert_eq!(store.memos(project.id)?, [memo.clone()]);
    store.delete_memo(memo.id)?;
    assert!(store.memos(project.id)?.is_empty());
    Ok(())
}

/// Lookups by job and by document have indexes of their own.
#[test]
fn lookups_by_job_and_by_document_are_indexed() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let conn = store.conn();
    let mut stmt = conn
        .prepare("SELECT name FROM sqlite_master WHERE type = 'index'")
        .map_err(db)?;
    let names: Vec<String> = stmt
        .query_map([], |row| row.get(0))
        .map_err(db)?
        .collect::<Result<_, _>>()
        .map_err(db)?;
    for index in [
        "document_links_by_job",
        "preferred_results_by_job",
        "collection_documents_by_document",
    ] {
        assert!(names.iter().any(|n| n == index), "{index}: {names:?}");
    }
    Ok(())
}
