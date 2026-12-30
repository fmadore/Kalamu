//! A project file made by hand, or changed since it was saved. Whatever any of it holds, it is
//! refused and nothing here changes, or it opens and everything here can still be read, names
//! only its own files and touches no other project's rows.

use std::collections::HashSet;

use kalamu_core::file_names::{is_label, is_one};
use kalamu_core::fingerprint::is_sha256;
use kalamu_core::snapshot::SnapshotPageRegions;
use kalamu_core::{
    DocumentUnit, DrawnRegion, OutputDestination, PassageAsk, PassageProposal, Preparation,
    PreparedPage, PromptSnapshot, ProposalRequest, ProposalStatus, ReadingTarget, RegionAsk,
    RegionReading, ReuseVerdict, SetupId, TextLine, TextRegion, TextWord,
};
use rusqlite::types::Value;

use super::failures::counts;
use super::foreign::files;
use super::reference::compared;
use super::*;
use crate::project_file::tables;
use crate::tests::reuse_decisions::{decision, reused};

/// Changes a file behind Kalamu's back, its keys unchecked. Nothing waits for the disk: a test
/// changes a file thousands of times, which took minutes on Windows.
pub(super) fn edit(
    path: &Path,
    sql: &str,
    args: &[&dyn rusqlite::ToSql],
) -> Result<(), StoreError> {
    let file = rusqlite::Connection::open(path).map_err(db)?;
    for checked in ["foreign_keys", "synchronous"] {
        file.pragma_update(None, checked, false).map_err(db)?;
    }
    file.execute(sql, args).map(|_| ()).map_err(db)
}

fn prompt() -> PromptSnapshot {
    PromptSnapshot {
        preset_id: None,
        preset_name: "Printed document".into(),
        template: "Transcribe.".into(),
        text: "Transcribe.".into(),
        user_prompt: "Transcribe this page.".into(),
        schema: None,
    }
}

/// The fixture with a row in every table a project file carries.
pub(super) fn full() -> Result<Fixture, StoreError> {
    let f = fixture()?;
    let (job, source, setup) = (f.job.id, f.job.sources[0].id, f.job.setups[0].id);
    compared(&f)?;
    let mut unit = DocumentUnit::new(job, setup, source, 0);
    unit.title = "A letter".into();
    unit.pages = vec![PieceRef::page(1)];
    f.store.put_unit(&unit)?;
    // A passage said of the letter's own text: the fixture's project has no other document.
    let letter = &f.store.documents(f.project)?[0];
    let same = || reused(letter, &f.job, "Mon très cher Père,");
    let said = (same(), same());
    f.store
        .put_reuse_decision(&decision(f.project, said, ReuseVerdict::Undecided, 19))?;
    let id = || Snapshot::new_id();
    f.store.put_passage(
        &PassageProposal {
            ask: PassageAsk {
                id: id(),
                job_id: job,
                setup_id: setup,
                source_id: source,
                index: 0,
                before: "Le ".into(),
                passage: "Gouvemeur".into(),
                after: " a reçu".into(),
                at: 3,
                provider: ProviderId::new("gemini"),
                model: "gemini-3.8-flash".into(),
                preset_id: None,
            },
            status: ProposalStatus::Answered,
            prompt: prompt(),
            request: Vec::new(),
            cache_key: "key-passage".into(),
            written_by: None,
            answer: Some("Gouverneur".into()),
            notes: Vec::new(),
            cost_usd: Some(0.002),
            cached: false,
            error: None,
            accepted: None,
            asked_at: Timestamp(20),
            answered_at: Some(Timestamp(21)),
            decided_at: None,
        },
        None,
    )?;
    let region = DrawnRegion {
        id: id(),
        job_id: job,
        source_id: source,
        page: 1,
        half: None,
        x: 0.1,
        y: 0.2,
        width: 0.3,
        height: 0.1,
        text: "A stamp".into(),
        adjusts: None,
        source_hash: f.job.sources[0].sha256.clone(),
        created_at: Timestamp(22),
        updated_at: Timestamp(22),
    };
    f.store.put_region(&region)?;
    f.store.put_region_reading(
        &RegionReading {
            ask: RegionAsk {
                id: id(),
                job_id: job,
                source_id: source,
                page: 1,
                half: None,
                x: 0.1,
                y: 0.2,
                width: 0.3,
                height: 0.1,
                region_id: region.id,
                target: ReadingTarget::Region,
                provider: ProviderId::new("gemini"),
                model: "gemini-3.8-flash".into(),
                preset_id: None,
            },
            status: ProposalStatus::Answered,
            prompt: prompt(),
            request: Vec::new(),
            cache_key: "key-region".into(),
            written_by: None,
            answer: None,
            cut_off: None,
            cost_usd: Some(0.003),
            cached: false,
            error: None,
            accepted: None,
            asked_at: Timestamp(23),
            answered_at: Some(Timestamp(24)),
            decided_at: None,
        },
        None,
    )?;
    f.store.put_page_preparation(&PreparedPage {
        sha256: f.job.sources[0].sha256.clone(),
        frame: 1,
        preparation: Preparation {
            turns: 1,
            ..Preparation::default()
        },
        by_file: false,
    })?;
    // A frozen text with where its words sit on the page, and the scan they were read from.
    let from = |sources: &[SourceFile]| {
        sources[0]
            .derived_from
            .as_ref()
            .map(|d| d.snapshot_id.clone())
    };
    let kept = from(&f.derived.sources).ok_or(StoreError::NotFound)?;
    let mut placed = f.store.snapshot(&kept)?;
    let word = TextWord {
        x: 0.1,
        y: 0.1,
        width: 0.2,
        height: 0.05,
        text: "Gouverneur".into(),
        confidence: Some(0.9),
    };
    let mut block = TextRegion::block(0.1, 0.1, 0.8, 0.1, "Gouverneur");
    block.lines = vec![TextLine {
        x: 0.1,
        y: 0.1,
        width: 0.8,
        height: 0.05,
        words: vec![word],
    }];
    placed.page_regions = vec![SnapshotPageRegions {
        piece: PieceRef::page(1),
        regions: vec![block],
        researcher: Default::default(),
        drawn_dpi: Some(300.0),
    }];
    placed.original_source = Some(f.job.sources[0].clone());
    f.store
        .conn()
        .execute(
            "UPDATE snapshots SET data = ?1 WHERE id = ?2",
            [to_json(&placed)?, kept],
        )
        .map_err(db)?;
    let mut proposals = super::job();
    proposals.name = "Names alike".into();
    proposals.task = Task::Analysis;
    f.store.create_job(&proposals)?;
    f.store.put_request(&ProposalRequest {
        id: id(),
        project_id: f.project,
        namespace: "people".into(),
        collection: None,
        job_id: proposals.id,
        groups: Vec::new(),
        rows: 2,
        created_at: Timestamp(25),
    })?;
    Ok(f)
}

/// Everything the app lists, of every project: what one row that cannot be read would take
/// away.
fn everything_reads(store: &SqliteStore) -> Result<(), StoreError> {
    let sound = |cost: f64| {
        assert!(cost.is_finite() && cost >= 0.0, "a cost of {cost}");
    };
    assert_eq!(store.unreadable_jobs()?, vec![]);
    for job in store.list_jobs()? {
        sound(job.cost_usd.unwrap_or_default());
        assert_ne!(job.status, JobStatus::Running, "nothing runs here");
    }
    sound(store.spent_this_month(&[])?);
    store.job_sources()?;
    for head in store.job_heads()? {
        let job = store.job(head.id)?;
        sound(store.spent(job.id)?);
        for charge in store.charges(job.id)? {
            sound(charge.cost_usd.unwrap_or_default());
        }
        for piece in store.pieces(job.id)? {
            assert!(!matches!(
                piece.status,
                PieceStatus::Running | PieceStatus::Submitted
            ));
            store.finished_result(&piece)?;
        }
        store.corrections(job.id)?;
        store.speaker_names(job.id)?;
        store.units(job.id)?;
        store.references(job.id)?;
        for source in &job.sources {
            for setup in &job.setups {
                store.source_passages(job.id, setup.id, source.id)?;
            }
            for reading in store.source_region_readings(job.id, source.id)? {
                let ask = &reading.ask;
                boxed([ask.x, ask.y, ask.width, ask.height]);
            }
            for region in store.source_regions(job.id, source.id)? {
                boxed([region.x, region.y, region.width, region.height]);
            }
            if let Some(from) = &source.derived_from {
                store
                    .snapshot(&from.snapshot_id)
                    .map(|_| ())
                    .or_else(gone)?;
            }
        }
    }
    for key in column(store, "SELECT cache_key FROM results")? {
        store.cached_result(&CacheKey(key))?;
    }
    for sha256 in column(store, "SELECT sha256 FROM page_preparations")? {
        for page in store.page_preparations(&[(sha256, 1)])? {
            page.preparation.checked().map_err(corrupt)?;
        }
    }
    for project in store.projects()? {
        let id = project.id;
        store.collections(id)?;
        for document in store.documents(id)? {
            store.document(document.id)?;
        }
        store.members(id)?;
        store.links(id)?;
        store.preferred(id)?;
        store.memos(id)?;
        store.reuse_decisions(id)?;
        for listed in store.handoffs(id)? {
            store.handoff(listed.id)?;
        }
        store.kept_aside(id)?;
        store.review_sample(id, "project")?;
        store.results_set_aside(id, "project")?;
        store.entries(id)?;
        store.apart(id)?;
        store.dismissed(id)?;
        for request in store.requests(id)? {
            store.job(request.job_id).map(|_| ()).or_else(gone)?;
        }
    }
    Ok(())
}

/// A region kept with a measure that is no number could not be read once written again.
fn boxed(measures: [f32; 4]) {
    assert!(measures.iter().all(|m| m.is_finite()), "{measures:?}");
}

/// The texts a query finds, one a row.
pub(super) fn column(store: &SqliteStore, query: &str) -> Result<Vec<String>, StoreError> {
    let conn = store.conn();
    let mut stmt = conn.prepare(query).map_err(db)?;
    stmt.query_map([], |row| row.get(0))
        .map_err(db)?
        .collect::<Result<_, _>>()
        .map_err(db)
}

fn gone(e: StoreError) -> Result<(), StoreError> {
    match e {
        StoreError::NotFound => Ok(()),
        e => Err(e),
    }
}

/// Every source the store's records hold, and every folder their results go to.
fn named(store: &SqliteStore) -> Result<(Vec<SourceFile>, Vec<String>), StoreError> {
    let (mut sources, mut folders) = (Vec::new(), Vec::new());
    for project in store.projects()? {
        sources.extend(store.documents(project.id)?.into_iter().map(|d| d.source));
    }
    for head in store.job_heads()? {
        let job = store.job(head.id)?;
        for setup in &job.setups {
            assert!(is_label(&setup.label), "{}", setup.label);
        }
        if let OutputDestination::Folder(folder) = &job.output.destination {
            folders.push(folder.clone());
        }
        sources.extend(job.sources);
    }
    for id in column(store, "SELECT id FROM snapshots")? {
        let snapshot = store.snapshot(&id)?;
        assert!(is_sha256(&snapshot.sha256));
        folders.push(snapshot.original_path.clone());
        sources.extend(snapshot.original_source);
    }
    Ok((sources, folders))
}

/// Every path the store's records name is one of this computer, whole; every name is a name,
/// every fingerprint a fingerprint.
fn names_only_its_own(store: &SqliteStore, what: &str) -> Result<(), StoreError> {
    let (sources, mut paths) = named(store)?;
    for source in &sources {
        assert!(is_sha256(&source.sha256), "{what}: {}", source.sha256);
        assert!(is_one(&source.file_name), "{what}: {}", source.file_name);
        assert_eq!(source.modified_ms, None, "{what}: its bytes are read again");
        for page in &source.pages {
            assert!(is_sha256(&page.sha256) && is_one(&page.file_name), "{what}");
            assert_eq!(page.modified_ms, None, "{what}");
            paths.push(page.path.clone());
        }
        paths.push(source.path.clone());
        paths.push(source.original_path().to_string());
        paths.extend(source.origin_path.clone());
    }
    for path in paths {
        assert!(!path.starts_with(EVIL), "{what}: {path} is kept");
        let video = path.starts_with("https://www.youtube.com/watch?v=");
        let whole = Path::new(&path).has_root() || path[1..].starts_with(r":\");
        assert!(video || whole, "{what}: {path} is not whole");
        assert!(!path.contains(".."), "{what}: {path} steps aside");
    }
    Ok(())
}

/// A file on a computer the project file names, which nothing may ask for.
const EVIL: &str = r"\\evil.example\share";

/// A computer where a researcher has a project of their own, and crafted files are opened one
/// after another.
struct Here<'a> {
    f: &'a Fixture,
    store: SqliteStore,
    own: Project,
    /// The rows of the project and jobs it had, table by table.
    rows: Vec<(String, i64)>,
}

impl<'a> Here<'a> {
    fn new(f: &'a Fixture) -> Result<Self, StoreError> {
        let store = SqliteStore::in_memory()?;
        let own = project("My own project");
        store.put_project(&own)?;
        let mut mine = job();
        mine.name = "My own job".into();
        store.create_job(&mine)?;
        let document = document(own.id, "My own document", mine.sources[0].clone());
        store.put_document(&document)?;
        store.put_link(&DocumentLink {
            document_id: document.id,
            job_id: mine.id,
            source_id: mine.sources[0].id,
            linked_at: Timestamp(1),
        })?;
        let rows = Self::rows(&store)?;
        Ok(Self {
            f,
            store,
            own,
            rows,
        })
    }

    /// How many rows each table of a project's or a job's has. Not the answers, the frozen
    /// texts nor the preparations, which outlive both.
    fn rows(store: &SqliteStore) -> Result<Vec<(String, i64)>, StoreError> {
        let mut rows = counts(store)?;
        rows.retain(|(t, _)| !matches!(t.as_str(), "results" | "snapshots" | "page_preparations"));
        Ok(rows)
    }

    /// Opens the file at `path`: refused with nothing changed, or opened with everything still
    /// read, and deleted again whole. Whether it opened.
    fn opens(&mut self, path: &Path, what: &str) -> Result<bool, ProjectFileError> {
        let opened = opened(self.f, &self.store, path, "there");
        let originals = self.f.places("there").originals;
        match &opened {
            Ok(opened) => {
                everything_reads(&self.store).unwrap_or_else(|e| panic!("{what}: {e}"));
                names_only_its_own(&self.store, what)?;
                let own = self.own.id;
                let mine = self.store.links(own)?;
                assert_eq!(mine.len(), 1, "{what}");
                let theirs = self.store.job_heads()?.into_iter().map(|j| j.id);
                let theirs: Vec<JobId> = theirs.filter(|j| *j != mine[0].job_id).collect();
                self.store.delete_jobs(&theirs)?;
                self.store.delete_project(opened.project_id)?;
                let _ = std::fs::remove_dir_all(originals);
            }
            Err(e) => {
                assert_eq!(files(&originals), [""; 0], "{what}");
                assert!(
                    matches!(e, ProjectFileError::Damaged(_)),
                    "{what}: refused as {e:?}"
                );
            }
        }
        assert_eq!(Self::rows(&self.store)?, self.rows, "{what}");
        Ok(opened.is_ok())
    }

    /// Whether a check of the file says it would open.
    fn checks(&self, path: &Path) -> bool {
        let places = self.f.places("there");
        self.store
            .check_project_file(path, &places, &|_| {})
            .is_ok()
    }
}

#[test]
fn whatever_a_cell_holds_everything_still_reads() -> Result<(), ProjectFileError> {
    let f = full()?;
    let mut here = Here::new(&f)?;
    let text = |t: &str| Value::Text(t.into());
    let texts = [
        text(""),
        text(&format!("{EVIL}\\lettre.pdf")),
        text(&ProjectId::new().to_string()),
        text(r#" {"path":"\\\\evil.example\\share\\lettre.pdf"}"#),
        Value::Blob(vec![0xff, 0xfe, 0]),
    ];
    let numbers = [Value::Integer(-7), Value::Integer(i64::MAX), text("seven")];
    let costs = [Value::Real(-1.5), Value::Real(f64::INFINITY), text("free")];
    for table in tables().iter().chain(&["kalamu_files"]) {
        let path = f.saved(*table == "kalamu_files")?;
        let whole = std::fs::read(&path).map_err(corrupt)?;
        let file = rusqlite::Connection::open(&path).map_err(db)?;
        let rows: i64 = file
            .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
                row.get(0)
            })
            .map_err(db)?;
        assert!(rows > 0, "{table} has no row to change");
        let columns: Vec<(String, String)> = file
            .prepare(&format!("PRAGMA table_info({table})"))
            .and_then(|mut stmt| {
                stmt.query_map([], |row| Ok((row.get(1)?, row.get(2)?)))?
                    .collect::<Result<_, _>>()
            })
            .map_err(db)?;
        drop(file);
        for (column, kind) in columns {
            let garbage: &[Value] = match kind.as_str() {
                "TEXT" => &texts,
                "INTEGER" => &numbers,
                "REAL" => &costs,
                kind => panic!("{table}.{column} is a {kind}, which no cell of a file may be"),
            };
            for value in garbage.iter().chain(&[Value::Null]) {
                std::fs::write(&path, &whole).map_err(corrupt)?;
                let sql = format!(
                    "UPDATE {table} SET {column} = ?1
                     WHERE rowid = (SELECT MIN(rowid) FROM {table})"
                );
                // A value the column's own rules refuse is one no file can hold.
                if edit(&path, &sql, &[value]).is_ok() {
                    here.opens(&path, &format!("{table}.{column} = {value:?}"))?;
                }
            }
        }
    }
    Ok(())
}

/// Every value of a JSON document, with its place as SQLite reads one.
fn values(value: &serde_json::Value, at: String, out: &mut Vec<(String, serde_json::Value)>) {
    out.push((at.clone(), value.clone()));
    match value {
        serde_json::Value::Object(map) => {
            for (name, value) in map {
                values(value, format!("{at}.\"{name}\""), out);
            }
        }
        serde_json::Value::Array(items) => {
            for (i, value) in items.iter().enumerate() {
                values(value, format!("{at}[{i}]"), out);
            }
        }
        _ => {}
    }
}

#[test]
fn whatever_a_record_s_field_holds_everything_still_reads() -> Result<(), ProjectFileError> {
    let f = full()?;
    let path = f.saved(false)?;
    // The records as they were saved, read from a copy: the file itself is written again for
    // each case.
    let saved = f.dir.path().join("as it was saved.kalamu");
    std::fs::copy(&path, &saved).map_err(corrupt)?;
    let file = rusqlite::Connection::open(&saved).map_err(db)?;
    let evil = r#""\\\\evil.example\\share\\lettre.pdf""#;
    let whole = std::fs::read(&path).map_err(corrupt)?;
    let mut here = Here::new(&f)?;
    for (table, column) in [
        ("documents", "source"),
        ("jobs", "data"),
        ("snapshots", "data"),
        ("units", "data"),
        ("passages", "data"),
        ("drawn_regions", "data"),
        ("region_readings", "data"),
        ("reuse_decisions", "data"),
        ("dictionary_requests", "data"),
        ("page_preparations", "data"),
    ] {
        let records: Vec<(i64, String)> = file
            .prepare(&format!("SELECT rowid, {column} FROM {table}"))
            .and_then(|mut stmt| {
                stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
                    .collect::<Result<_, _>>()
            })
            .map_err(db)?;
        assert!(!records.is_empty(), "{table} has no record to change");
        let sql = format!(
            "UPDATE {table} SET {column} = json_set({column}, ?1, json(?2)) WHERE rowid = ?3"
        );
        let mut seen = HashSet::new();
        for (rowid, text) in records {
            let mut found = Vec::new();
            let value = serde_json::from_str(&text).map_err(corrupt)?;
            values(&value, "$".into(), &mut found);
            for (at, value) in found {
                if !seen.insert(at.clone()) {
                    continue;
                }
                let garbage: &[&str] = match value {
                    serde_json::Value::String(_) => &[evil, r#""../../lettre""#, r#""""#],
                    serde_json::Value::Number(_) => &["-1", "1e39"],
                    serde_json::Value::Bool(_) => &["7"],
                    serde_json::Value::Null => &[evil, "-1", "[]"],
                    serde_json::Value::Array(_) => &["[]", r#"["none of these"]"#],
                    serde_json::Value::Object(_) => &["{}", "null"],
                };
                for garbage in garbage {
                    std::fs::write(&path, &whole).map_err(corrupt)?;
                    edit(&path, &sql, &[&at, garbage, &rowid])?;
                    here.opens(&path, &format!("{table}.{column} {at} = {garbage}"))?;
                }
            }
        }
    }
    Ok(())
}

#[test]
fn a_database_kalamu_did_not_make_is_refused() -> Result<(), ProjectFileError> {
    let f = full()?;
    let path = f.saved(true)?;
    let whole = std::fs::read(&path).map_err(corrupt)?;
    let mut here = Here::new(&f)?;
    assert!(here.opens(&path, "as it was saved")?);
    for sql in [
        // A table read through a view, or filled by what is run when a row is put in it.
        "ALTER TABLE memos RENAME TO other; CREATE VIEW memos AS SELECT * FROM other;",
        "CREATE TRIGGER more AFTER INSERT ON jobs BEGIN DELETE FROM jobs; END;",
        "CREATE VIEW more AS SELECT * FROM jobs;",
        "CREATE TABLE more (a TEXT);",
        "CREATE INDEX more ON jobs(name);",
        "DROP INDEX memos_by_project;",
        // A column whose name is itself a statement's text.
        r#"ALTER TABLE memos ADD COLUMN "x"") SELECT 1; --" TEXT;"#,
        "ALTER TABLE jobs ADD COLUMN more TEXT;",
        "ALTER TABLE jobs DROP COLUMN updated_at;",
        // The table that says what the file is, read through a view.
        "ALTER TABLE kalamu_project_file RENAME TO other;
         CREATE VIEW kalamu_project_file AS SELECT * FROM other;",
        // Statements that say something else than they did when they were run.
        "PRAGMA writable_schema = ON;
         UPDATE sqlite_schema SET sql = REPLACE(sql, 'name TEXT NOT NULL', 'name TEXT')
         WHERE name = 'projects';",
        // Two projects, or none.
        "INSERT INTO projects SELECT * FROM (SELECT 'b7f0c3a2-0a1b-4c2d-8e3f-123456789abc' AS id,
           name, description, archived, created_at, updated_at, source_defaults, kept_here
           FROM projects);",
        "DELETE FROM projects;",
        "PRAGMA user_version = -1;",
        "PRAGMA user_version = 3;",
    ] {
        std::fs::write(&path, &whole).map_err(corrupt)?;
        let file = rusqlite::Connection::open(&path).map_err(db)?;
        file.execute_batch(&format!("PRAGMA foreign_keys = OFF; {sql}"))
            .map_err(db)?;
        drop(file);
        assert!(!here.opens(&path, sql)?, "{sql}");
        assert!(!here.checks(&path), "{sql}");
    }
    Ok(())
}

/// An index that says other than its table: SQLite reads through it without a word, and each
/// row it leaves out is one the lists here would miss.
#[test]
fn a_file_whose_index_is_damaged_is_refused() -> Result<(), ProjectFileError> {
    let f = full()?;
    let path = f.saved(true)?;
    let file = rusqlite::Connection::open(&path).map_err(db)?;
    let (page, size): (i64, i64) = file
        .query_row(
            "SELECT rootpage, (SELECT page_size FROM pragma_page_size) FROM sqlite_schema
             WHERE name = 'memos_by_project'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .map_err(db)?;
    drop(file);
    let mut bytes = std::fs::read(&path).map_err(corrupt)?;
    let own = ((page - 1) * size) as usize..(page * size) as usize;
    let id = f.project.to_string();
    let at = bytes[own.clone()]
        .windows(id.len())
        .position(|w| w == id.as_bytes())
        .ok_or(StoreError::NotFound)?;
    // The project's identifier, one of its letters another.
    let letter = &mut bytes[own.start + at];
    *letter = if *letter == b'0' { b'1' } else { b'0' };
    std::fs::write(&path, bytes).map_err(corrupt)?;
    let mut here = Here::new(&f)?;
    assert!(!here.opens(&path, "a damaged index")?);
    assert!(!here.checks(&path));
    Ok(())
}

/// Each cost is a number, and so is what they come to: a job's cost and a month's are sums.
#[test]
fn costs_past_counting_are_refused() -> Result<(), ProjectFileError> {
    let f = full()?;
    let path = f.saved(false)?;
    let mut here = Here::new(&f)?;
    for table in ["charges", "results"] {
        let sql = format!("UPDATE {table} SET cost_usd = 1.7e308");
        edit(&path, &sql, &[])?;
    }
    assert!(!here.opens(&path, "costs past counting")?);
    Ok(())
}

#[test]
fn a_row_of_another_project_is_not_reached() -> Result<(), ProjectFileError> {
    let f = full()?;
    let path = f.saved(true)?;
    let whole = std::fs::read(&path).map_err(corrupt)?;
    // The researcher's own project, whose identifiers whoever made the file knows: one they
    // were sent before.
    let theirs = fixture()?;
    let mine = theirs.store;
    let other = theirs.job.id.to_string();
    let snapshot = theirs.derived.sources[0]
        .derived_from
        .as_ref()
        .map(|d| d.snapshot_id.clone())
        .ok_or(StoreError::NotFound)?;
    let project = theirs.project.to_string();
    let document = mine.documents(theirs.project)?[0].id.to_string();
    let simple = other.replace('-', "");
    let before = mine.list_jobs()?.len();

    for (sql, named) in [
        ("UPDATE memos SET project_id = ?1", &project),
        ("UPDATE documents SET project_id = ?1", &project),
        ("UPDATE document_links SET document_id = ?1", &document),
        ("UPDATE charges SET job_id = ?1", &other),
        ("UPDATE corrections SET job_id = ?1", &other),
        ("UPDATE pieces SET job_id = ?1", &other),
        ("UPDATE review_kept SET job_id = ?1", &other),
        (
            "UPDATE units SET data = json_set(data, '$.job_id', ?1)",
            &other,
        ),
        ("UPDATE jobs SET data = json_set(data, '$.id', ?1)", &other),
        (
            "UPDATE snapshots SET data = json_set(data, '$.id', ?1)",
            &snapshot,
        ),
        (
            "UPDATE dictionary_requests SET data = json_set(data, '$.project_id', ?1)",
            &project,
        ),
    ] {
        std::fs::write(&path, &whole).map_err(corrupt)?;
        edit(&path, sql, &[named])?;
        let refused = opened(&f, &mine, &path, "there");
        assert!(
            matches!(refused, Err(ProjectFileError::Damaged(_))),
            "{sql}: {refused:?}"
        );
        assert_eq!(mine.list_jobs()?.len(), before, "{sql}");
    }

    // What a save would follow to another project's rows: opened, and naming nothing here. Nor
    // is a job here one whose answers a job of the file may take.
    let earlier = theirs.derived.id.to_string();
    for named in [&other, &simple, &other.to_uppercase()] {
        std::fs::write(&path, &whole).map_err(corrupt)?;
        edit(
            &path,
            "UPDATE dictionary_requests SET data = json_set(data, '$.job_id', ?1)",
            &[named],
        )?;
        edit(
            &path,
            "UPDATE jobs SET data = json_replace(data, '$.sources[0].derived_from.snapshot_id', ?1)",
            &[&snapshot],
        )?;
        edit(
            &path,
            "UPDATE frozen_references SET snapshot_id = ?1",
            &[&snapshot],
        )?;
        edit(
            &path,
            "UPDATE jobs SET data = json_set(data, '$.settings.answers_of', ?1)",
            &[&earlier],
        )?;
        let opened = opened(&f, &mine, &path, "there")?;
        let asked = mine.requests(opened.project_id)?[0].job_id;
        assert_ne!(asked, theirs.job.id, "{named}");
        assert!(matches!(mine.job(asked), Err(StoreError::NotFound)));
        for link in mine.links(opened.project_id)? {
            let job = mine.job(link.job_id)?;
            assert!(mine.references(job.id)?.is_empty());
            let from = job.settings.answers_of.ok_or(StoreError::NotFound)?;
            assert!(matches!(mine.job(from), Err(StoreError::NotFound)));
            for source in job.sources {
                assert_ne!(
                    source.derived_from.map(|d| d.snapshot_id).as_ref(),
                    Some(&snapshot)
                );
            }
        }
        // Nor does saving it carry them.
        let again = f.dir.path().join("again.kalamu");
        mine.save_project_file(
            opened.project_id,
            &again,
            false,
            &f.places("there"),
            &|_| {},
        )?;
        let saved = std::fs::read(&again).map_err(corrupt)?;
        for id in [&other, &snapshot] {
            assert!(
                !saved.windows(id.len()).any(|w| w == id.as_bytes()),
                "{id} saved"
            );
        }
    }
    Ok(())
}

/// The fixture's file with its document and job's sources changed, opened: the store, the
/// project's folder and its document.
fn with_source(
    f: &Fixture,
    change: impl Fn(&mut SourceFile),
) -> Result<(SqliteStore, PathBuf, SourceFile), ProjectFileError> {
    let path = f.saved(false)?;
    let mut source = f.job.sources[0].clone();
    change(&mut source);
    let text = serde_json::to_string(&source).map_err(corrupt)?;
    edit(&path, "UPDATE documents SET source = ?1", &[&text])?;
    edit(
        &path,
        "UPDATE jobs SET data = json_set(data, '$.sources[0]', json(?1)) WHERE id = ?2",
        &[&text, &f.job.id.to_string()],
    )?;
    let there = SqliteStore::in_memory()?;
    let opened = opened(f, &there, &path, "there")?;
    let root = f
        .places("there")
        .originals
        .join(opened.project_id.to_string());
    let doc = there.documents(opened.project_id)?[0].source.clone();
    let job = there.job(there.links(opened.project_id)?[0].job_id)?;
    assert_eq!(job.sources[0], doc, "the job reads what its document names");
    Ok((there, root, doc))
}

#[test]
fn a_file_here_is_kept_only_as_the_one_recorded() -> Result<(), ProjectFileError> {
    let f = fixture()?;
    let own = f.letter.display().to_string();
    // The very file, its day forgotten: its bytes are read before a job uses it.
    let (_, _, doc) = with_source(&f, |s| s.modified_ms = Some(1_795_219_200_000))?;
    assert_eq!(doc.path, own);
    assert_eq!(doc.modified_ms, None);
    // Another file of the researcher's, a folder, a file that is not there.
    let folder = f.dir.path().join("Archives");
    for path in [
        folder.display().to_string(),
        folder.join("taxes.pdf").display().to_string(),
        format!("{}/../Archives/none.pdf", folder.display()),
        "lettre 1.pdf".into(),
        "https://example.org/lettre 1.pdf".into(),
        String::new(),
    ] {
        let (_, root, doc) = with_source(&f, |s| s.path.clone_from(&path))?;
        assert!(
            Path::new(&doc.path).starts_with(root.join("elsewhere")),
            "{path}: {}",
            doc.path
        );
        assert!(!doc.path.contains(".."), "{}", doc.path);
    }
    let (_, root, doc) = with_source(&f, |s| s.size_bytes += 1)?;
    assert!(Path::new(&doc.path).starts_with(&root), "{}", doc.path);
    Ok(())
}

#[test]
fn a_name_is_never_a_path() -> Result<(), ProjectFileError> {
    let f = fixture()?;
    for (name, kept) in [
        ("lettre 1.pdf", "lettre 1.pdf"),
        ("../../lettre 1.pdf", ".._.._lettre 1.pdf"),
        (
            r"\\evil.example\share\lettre 1.pdf",
            "__evil.example_share_lettre 1.pdf",
        ),
        ("/etc/lettre 1.pdf", "_etc_lettre 1.pdf"),
        ("lettre: 1?.pdf", "lettre_ 1_.pdf"),
    ] {
        let (_, _, doc) = with_source(&f, |s| s.file_name = name.into())?;
        assert_eq!(doc.file_name, kept, "{name}");
    }
    for name in ["", "..", "nul"] {
        let (_, _, doc) = with_source(&f, |s| s.file_name = name.into())?;
        assert_eq!(doc.file_name, doc.sha256, "{name}");
    }
    // A name one system refuses and this one has given a file: its own.
    #[cfg(unix)]
    {
        let odd = f.dir.path().join("Archives").join("lettre: 1?.pdf");
        let source = file_source(&odd, b"%PDF-1.4 a letter of 1915")?;
        let (_, _, doc) = with_source(&f, |s| *s = source.clone())?;
        assert_eq!(doc.file_name, "lettre: 1?.pdf");
        assert_eq!(doc.path, odd.display().to_string());
    }
    Ok(())
}

#[test]
fn a_label_is_never_a_path() -> Result<(), ProjectFileError> {
    let f = fixture()?;
    let path = f.saved(false)?;
    let mut job = f.job.clone();
    job.sources.truncate(1);
    job.status = JobStatus::Running;
    let setup = |label: &str, model: &str| {
        let mut setup = f.job.setups[0].clone();
        setup.id = SetupId::new();
        setup.label = label.into();
        setup.model = model.into();
        setup
    };
    job.setups = vec![
        f.job.setups[0].clone(),
        setup("../../gemini", "gemini-3.8-flash"),
        setup("gemini", "gemini-3.8-flash"),
        setup("/", "qwen3:8b"),
        setup("", "/"),
    ];
    let text = serde_json::to_string(&job).map_err(corrupt)?;
    edit(
        &path,
        "UPDATE jobs SET data = ?1, status = 'running' WHERE id = ?2",
        &[&text, &job.id.to_string()],
    )?;
    edit(&path, "UPDATE pieces SET status = 'running'", &[])?;
    let there = SqliteStore::in_memory()?;
    let opened = opened(&f, &there, &path, "there")?;
    let job = there.job(there.links(opened.project_id)?[0].job_id)?;
    let labels: Vec<&str> = job.setups.iter().map(|s| s.label.as_str()).collect();
    assert_eq!(
        labels,
        ["gemini", "gemini-2", "gemini-3", "qwen3-8b", "model"]
    );
    // Nor does anything come in running.
    assert_eq!(job.status, JobStatus::Interrupted);
    assert!(
        there
            .pieces(job.id)?
            .iter()
            .all(|p| p.status == PieceStatus::Pending)
    );
    Ok(())
}

#[test]
fn results_go_only_where_kalamu_wrote_some() -> Result<(), ProjectFileError> {
    let f = fixture()?;
    let startup = f.dir.path().join("Startup");
    let results = f.dir.path().join("My results");
    for folder in [&startup, &results] {
        std::fs::create_dir_all(folder).map_err(corrupt)?;
    }
    std::fs::write(results.join("lettre 1.Provenance.json"), "{}").map_err(corrupt)?;
    let to = |folder: &str| -> Result<(OutputDestination, PathBuf), ProjectFileError> {
        let path = f.saved(false)?;
        edit(
            &path,
            "UPDATE jobs SET data = json_set(data, '$.output.destination',
                                             json_object('kind', 'folder', 'path', ?1))",
            &[&folder],
        )?;
        let there = SqliteStore::in_memory()?;
        let opened = opened(&f, &there, &path, "there")?;
        let job = there.job(there.links(opened.project_id)?[0].job_id)?;
        let own = f
            .places("there")
            .originals
            .join(opened.project_id.to_string())
            .join("results");
        Ok((job.output.destination, own))
    };
    let text = |p: &Path| p.display().to_string();
    let (kept, _) = to(&text(&results))?;
    assert_eq!(kept, OutputDestination::Folder(text(&results)));
    for (folder, name) in [
        (text(&startup), "Startup"),
        (r"D:\Résultats".into(), "Résultats"),
        (r"\\evil.example\share".into(), "share"),
        ("My results".into(), "My results"),
        ("../..".into(), "Files"),
        ("/".into(), "Files"),
    ] {
        let (moved, own) = to(&folder)?;
        assert_eq!(
            moved,
            OutputDestination::Folder(text(&own.join(name))),
            "{folder}"
        );
    }
    Ok(())
}

#[test]
fn a_video_is_opened_at_its_own_address() -> Result<(), ProjectFileError> {
    let f = fixture()?;
    let video = |path: &str| {
        let path = path.to_string();
        move |s: &mut SourceFile| {
            let own = SourceFile::youtube("https://youtu.be/dQw4w9WgXcQ");
            *s = own.unwrap_or_else(|| panic!("a video"));
            s.path.clone_from(&path);
        }
    };
    for path in [
        "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
        "https://www.youtube.com/watch?v=dQw4w9WgXcQ&redir=https://evil.example",
    ] {
        let (_, _, doc) = with_source(&f, video(path))?;
        assert_eq!(doc.path, "https://www.youtube.com/watch?v=dQw4w9WgXcQ");
    }
    for path in ["https://evil.example/watch?v=dQw4w9WgXcQ", "", "/etc"] {
        let refused = with_source(&f, video(path)).err();
        assert!(
            matches!(refused, Some(ProjectFileError::Damaged(_))),
            "{path}: {refused:?}"
        );
    }
    Ok(())
}

#[test]
fn a_document_of_images_stays_beside_its_pages() -> Result<(), ProjectFileError> {
    let f = fixture()?;
    let folder = f.dir.path().join("Photos");
    let page = |name: &str, bytes: &[u8]| -> Result<_, StoreError> {
        let mut source = file_source(&folder.join(name), bytes)?;
        source.kind = InputKind::Image;
        source.page_count = Some(1);
        kalamu_core::PageFile::of(&source).ok_or(StoreError::NotFound)
    };
    let pages = vec![page("1.jpg", b"one")?, page("2.jpg", b"two")?];
    let own = SourceFile::image_document("Dossier 3", pages);
    // Where they were: as it was.
    let (_, _, doc) = with_source(&f, |s| *s = own.clone())?;
    assert_eq!(doc.path, folder.join("Dossier 3").display().to_string());
    assert_eq!(doc.pages[0].path, own.pages[0].path);
    // Its name in another folder than its pages': brought back beside them.
    for path in ["/etc/Dossier 3", r"\\evil.example\share\Dossier 3"] {
        let (_, _, doc) = with_source(&f, |s| {
            *s = own.clone();
            s.path = path.into();
        })?;
        assert_eq!(doc.path, folder.join("Dossier 3").display().to_string());
    }
    // Its pages gone: its place is theirs.
    let (_, root, doc) = with_source(&f, |s| {
        *s = own.clone();
        for page in &mut s.pages {
            page.path = format!(r"{EVIL}\{}", page.file_name);
        }
    })?;
    let away = root.join("elsewhere").join("evil.example").join("share");
    assert_eq!(doc.path, away.join("Dossier 3").display().to_string());
    assert_eq!(doc.pages[1].path, away.join("2.jpg").display().to_string());
    Ok(())
}

#[test]
fn a_record_a_later_version_writes_asks_for_that_version() -> Result<(), ProjectFileError> {
    let f = fixture()?;
    for (version, newer) in [("1.9.0", false), ("1.8.9", false), ("1.10.0", true)] {
        let path = f.saved(false)?;
        edit(
            &path,
            "UPDATE jobs SET data = json_set(data, '$.task', 'a task to come')",
            &[],
        )?;
        edit(
            &path,
            "UPDATE kalamu_project_file SET manifest = json_set(manifest, '$.app_version', ?1)",
            &[&version],
        )?;
        let there = SqliteStore::in_memory()?;
        let refused = opened(&f, &there, &path, "there").err();
        assert_eq!(
            refused.map(|e| e.code()),
            Some(if newer {
                "project.file_newer"
            } else {
                "project.file_damaged"
            }),
            "{version}"
        );
    }
    Ok(())
}
