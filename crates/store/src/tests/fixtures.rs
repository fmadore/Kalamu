//! Databases written by earlier releases (`crates/store/fixtures`), each by that release's own
//! store crate (`fixtures/make.sh`): migrated to the current schema, then their job, its
//! answers, its correction and, from 1.1.0, its project read back whole; and, from the release
//! that first wrote each, a failed piece's reason, a speaker's role, a memo, a name left as
//! written (1.15.0), a set-up's page sent with its text (1.16.0), a quick decision's
//! questions, answers and memo (2.0.0), a document's reference, a name's translations and what a
//! job, an answer and a batch keep besides (2.3.0), and a literature review's records (2.4.0,
//! [`since_2_4`]).

use kalamu_core::{
    CacheKey, DictionaryStore, MemoTarget, PieceStatus, Probabilities, ProjectArchive,
    ProjectFileError, ProjectStore, ResultWarning, SpeakerRole, TextReading,
};

use super::*;

mod since_2_4;

/// The releases that changed the schema or what a stored record holds. A release that changes
/// either adds its fixture (`fixtures/make.sh <tag>`) and its version here.
const FIXTURES: &[&str] = &[
    "1.0.0", "1.1.0", "1.2.0", "1.3.0", "1.4.0", "1.5.0", "1.6.0", "1.7.0", "1.8.0", "1.9.0",
    "1.10.0", "1.11.0", "1.12.0", "1.13.0", "1.14.0", "1.15.0", "1.16.0", "2.0.0", "2.3.0",
    "2.4.0",
];

/// The first release with projects.
const PROJECTS_FROM: &str = "1.1.0";
/// The first release with a failed piece's reason, speakers' roles, memos and the names left as
/// written, whose fixtures hold one of each, and a third piece, failed.
const RECORDS_FROM: &str = "1.15.0";
/// The first release whose set-up may send a page with its text.
const WITH_PAGE_FROM: &str = "1.16.0";
/// The first release with quick decisions.
const DECISIONS_FROM: &str = "2.0.0";
/// The first release with references, names' translations, glossaries and the way a text is read.
const REFERENCES_FROM: &str = "2.3.0";
/// The first release that hands a selection on, with imported transcripts, answers with their
/// passages and passages found reused: its fixtures hold two jobs and a document more.
const SELECTIONS_FROM: &str = "2.4.0";

fn fixture(version: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(format!("jobs-{version}.sqlite"))
}

/// A copy of the fixture to migrate, so the one in the repository is never changed.
fn copied(version: &str) -> Result<(tempfile::TempDir, std::path::PathBuf), StoreError> {
    let dir = tempfile::tempdir().map_err(|e| StoreError::Database(e.to_string()))?;
    let path = dir.path().join("jobs.sqlite");
    std::fs::copy(fixture(version), &path)
        .map_err(|e| StoreError::Database(format!("{version}: {e}")))?;
    Ok((dir, path))
}

/// The job every fixture has, the letters read.
fn letters(store: &SqliteStore) -> Result<kalamu_core::JobSummary, StoreError> {
    let listed = store.list_jobs()?;
    let letters = listed.into_iter().find(|j| j.name == "Letters");
    letters.ok_or(StoreError::NotFound)
}

/// Gives the fixtures' letter a fingerprint: it has none, and every file of a researcher's has.
fn with_a_fingerprint(store: &SqliteStore) -> Result<(), StoreError> {
    let sha256 = kalamu_core::fingerprint::sha256_hex(b"a letter");
    for (table, column, at) in [
        ("jobs", "data", "$.sources[0].sha256"),
        ("documents", "source", "$.sha256"),
    ] {
        let given = format!(
            "UPDATE {table} SET {column} = json_set({column}, '{at}', ?1)
             WHERE json_extract({column}, '{at}') = 'abc'"
        );
        store.conn().execute(&given, [&sha256]).map_err(db)?;
    }
    Ok(())
}

#[test]
fn every_release_s_database_is_migrated_and_read_back() -> Result<(), StoreError> {
    for &version in FIXTURES {
        let (_dir, path) = copied(version)?;
        let store = SqliteStore::open(&path)?;
        let applied: i64 = store
            .conn()
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .map_err(db)?;
        assert_eq!(applied as usize, migrations::MIGRATIONS.len(), "{version}");

        // The job, whole, with its two pages read.
        assert_eq!(store.unreadable_jobs()?, vec![], "{version}");
        let selections = !version_before(version, SELECTIONS_FROM);
        let others = 2 * usize::from(selections);
        assert_eq!(store.list_jobs()?.len(), 1 + others, "{version}");
        let summary = letters(&store)?;
        assert_eq!(summary.status, JobStatus::Completed, "{version}");
        let records = !version_before(version, RECORDS_FROM);
        let decisions = !version_before(version, DECISIONS_FROM);
        let failed = usize::from(records);
        assert_eq!(
            (summary.pieces_finished, summary.pieces_total),
            (2, 2 + failed as u32),
            "{version}"
        );
        assert!(
            summary.cost_usd.is_some_and(|c| (c - 0.02).abs() < 1e-9),
            "{version}"
        );
        let job = store.job(summary.id)?;
        assert_eq!(job.sources[0].file_name, "letter.pdf", "{version}");
        assert_eq!(job.setups[0].model, "gemini-3.8-flash", "{version}");
        assert_eq!(
            job.sources[0].chosen_pages.is_empty(),
            !selections,
            "{version}"
        );
        let pieces = store.pieces(job.id)?;
        assert_eq!(pieces.len(), 2 + failed, "{version}");
        assert_eq!(
            job.setups[0].options.with_page,
            !version_before(version, WITH_PAGE_FROM),
            "{version}"
        );
        let questions = job.setups[0].options.questions.as_ref();
        assert_eq!(
            questions.map(|q| q.questions[0].key.as_str()),
            decisions.then_some("handwritten"),
            "{version}"
        );
        assert_eq!(
            job.setups[0].options.resolution.as_deref(),
            decisions.then_some("low"),
            "{version}"
        );
        let references = !version_before(version, REFERENCES_FROM);
        assert_eq!(
            (
                job.settings.pipeline.as_deref(),
                job.sources[0].read_as,
                job.setups[0].options.glossary.as_deref(),
                job.setups[0].options.page_blocks,
            ),
            if references {
                (
                    Some("letters"),
                    Some(TextReading::Windows1252),
                    Some("cadi = qadi"),
                    true,
                )
            } else {
                (None, None, None, false)
            },
            "{version}"
        );
        assert_eq!(
            store
                .batches(job.id)?
                .iter()
                .map(|b| b.estimate_usd)
                .collect::<Vec<_>>(),
            if references {
                vec![Some(0.03)]
            } else {
                Vec::new()
            },
            "{version}"
        );
        let answer = store
            .finished_result(&pieces[0])?
            .ok_or(StoreError::NotFound)?;
        assert_eq!(answer.output.text, "Page 1", "{version}");
        assert_eq!(
            answer.output.warnings,
            if references {
                vec![ResultWarning::BadTimestamps]
            } else {
                Vec::new()
            },
            "{version}"
        );
        assert_eq!(
            answer
                .output
                .decisions
                .iter()
                .map(|d| (d.key.as_str(), &d.answer))
                .collect::<Vec<_>>(),
            if decisions {
                vec![("handwritten", &Probabilities::YesNo { yes: 0.75 })]
            } else {
                Vec::new()
            },
            "{version}"
        );
        assert!(
            store
                .cached_result(&CacheKey("key-1".into()))?
                .is_some_and(|r| r.output.text == "Page 2"),
            "{version}"
        );

        // The researcher's correction, on top of the answer.
        let corrections = store.corrections(job.id)?;
        assert_eq!(corrections.len(), 1, "{version}");
        assert_eq!(
            (corrections[0].text.as_deref(), corrections[0].reviewed),
            (Some("Corrected page 1"), true),
            "{version}"
        );

        // The piece that failed, with why, and the speaker's name and role.
        if records {
            let failed = &pieces[2];
            assert_eq!(failed.status, PieceStatus::Failed, "{version}");
            assert_eq!(
                failed.error.as_deref(),
                Some("The computer ran out of memory."),
                "{version}"
            );
            assert_eq!(
                failed.reason.as_ref().map(|r| r.id.as_str()),
                Some("provider.out_of_memory"),
                "{version}"
            );
        }
        let speakers = store.speaker_names(job.id)?;
        assert_eq!(speakers.len(), failed, "{version}");
        if let Some(names) = speakers.first() {
            assert_eq!(
                names.names.get("Speaker 1").map(String::as_str),
                Some("Awa"),
                "{version}"
            );
            assert_eq!(
                names.roles.get("Speaker 1"),
                Some(&SpeakerRole::Interviewer),
                "{version}"
            );
        }

        // The project, its collection, document, link and chosen result.
        let projects = store.projects()?;
        if version_before(version, PROJECTS_FROM) {
            assert!(projects.is_empty(), "{version}");
            continue;
        }
        assert_eq!(projects.len(), 1, "{version}");
        let project = &projects[0];
        assert_eq!(project.name, "Mission archives", "{version}");
        let documents = store.documents(project.id)?;
        assert_eq!(documents.len(), 1 + usize::from(selections), "{version}");
        assert_eq!(documents[0].title, "Letter of 1915", "{version}");
        assert_eq!(documents[0].tags, vec!["Letters".to_string()], "{version}");
        assert_eq!(
            documents[0]
                .reference
                .as_ref()
                .map(|r| (r.key.as_deref(), r.csl["title"].as_str())),
            references.then_some((Some("mission1915"), Some("Letter of 1915"))),
            "{version}"
        );
        assert_eq!(
            store
                .entries(project.id)?
                .iter()
                .map(|e| (
                    e.label.as_str(),
                    e.translations.get("en").map(String::as_str)
                ))
                .collect::<Vec<_>>(),
            if references {
                vec![("Awa", Some("Hawa"))]
            } else {
                Vec::new()
            },
            "{version}"
        );
        assert_eq!(
            store.collections(project.id)?[0].name,
            "Letters",
            "{version}"
        );
        assert_eq!(store.members(project.id)?.len(), 1, "{version}");
        let links = store.links(project.id)?;
        assert_eq!(links.len(), 1 + others, "{version}");
        assert_eq!(links[0].job_id, job.id, "{version}");
        let preferred = store.preferred(project.id)?;
        assert_eq!(preferred.len(), 1, "{version}");
        assert_eq!(preferred[0].task, Task::TextExtraction, "{version}");

        // Its memos, the newest first, and the name left as written in its document.
        let memos = store.memos(project.id)?;
        let mut expected = Vec::new();
        if decisions {
            expected.push(("Sort", MemoTarget::Job { job_id: job.id }));
        }
        if records {
            let document_id = documents[0].id;
            expected.push(("Setting", MemoTarget::Document { document_id }));
        }
        assert_eq!(
            memos
                .iter()
                .map(|m| (m.title.as_str(), m.target.clone()))
                .collect::<Vec<_>>(),
            expected,
            "{version}"
        );
        let left = store.left_as_written(project.id, documents[0].id)?;
        assert_eq!(
            left.iter()
                .map(|l| (l.sha256.as_str(), l.at, l.written.as_str()))
                .collect::<Vec<_>>(),
            if records {
                vec![("abc", 12, "Bobo")]
            } else {
                Vec::new()
            },
            "{version}"
        );
    }
    Ok(())
}

/// Every release made its tables with the statements today's first migrations are, word for word:
/// what a project file it saved is known by, and refused without. A migration that has been in a
/// release is never edited, only followed by another.
#[test]
fn every_release_s_tables_are_those_its_migrations_make() -> Result<(), StoreError> {
    fn made(conn: &rusqlite::Connection) -> rusqlite::Result<Vec<String>> {
        let mut stmt = conn.prepare(
            "SELECT json_array(type, name, tbl_name, sql) FROM sqlite_schema ORDER BY name",
        )?;
        stmt.query_map([], |row| row.get(0))?.collect()
    }
    for &version in FIXTURES {
        let (_dir, path) = copied(version)?;
        let theirs = rusqlite::Connection::open(&path).map_err(db)?;
        let applied: i64 = theirs
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .map_err(db)?;
        let ours = rusqlite::Connection::open_in_memory().map_err(db)?;
        crate::migrate_to(&ours, applied as usize).map_err(crate::OpenFailure::into_store)?;
        assert_eq!(
            made(&theirs).map_err(db)?,
            made(&ours).map_err(db)?,
            "{version}"
        );
    }
    Ok(())
}

/// What a release kept of a project is saved to a file by this version and opened again: nothing
/// it wrote is refused as what no Kalamu writes.
#[test]
fn every_release_s_project_is_saved_and_opened() -> Result<(), ProjectFileError> {
    for &version in FIXTURES {
        if version_before(version, PROJECTS_FROM) {
            continue;
        }
        let (dir, path) = copied(version)?;
        let store = SqliteStore::open(&path)?;
        with_a_fingerprint(&store)?;
        let selections = usize::from(!version_before(version, SELECTIONS_FROM));
        let project = store.projects()?[0].id;
        let places = |name: &str| project_file::places(dir.path(), name);
        let file = dir.path().join("Mission archives.kalamu");
        store.save_project_file(project, &file, false, &places("here"), &|_| {})?;

        let there = SqliteStore::in_memory()?;
        let opened = there.open_project_file(&file, &places("there"), &|_| {})?;
        assert_eq!(
            (opened.documents as usize, opened.jobs as usize),
            (1 + selections, 1 + 2 * selections),
            "{version}: the letter and its job, and what was made of them"
        );
        let job = there.job(there.links(opened.project_id)?[0].job_id)?;
        assert_eq!(
            there.pieces(job.id)?.len(),
            store.pieces(letters(&store)?.id)?.len(),
            "{version}"
        );
        assert_eq!(there.corrections(job.id)?.len(), 1, "{version}");
        assert_eq!(
            there.memos(opened.project_id)?.len(),
            store.memos(project)?.len(),
            "{version}"
        );
        assert_eq!(
            there.documents(opened.project_id)?[0].reference,
            store.documents(project)?[0].reference,
            "{version}"
        );
        assert_eq!(
            there
                .entries(opened.project_id)?
                .iter()
                .map(|e| (e.label.clone(), e.translations.clone()))
                .collect::<Vec<_>>(),
            store
                .entries(project)?
                .iter()
                .map(|e| (e.label.clone(), e.translations.clone()))
                .collect::<Vec<_>>(),
            "{version}"
        );
    }
    Ok(())
}

/// Opened again, a migrated database is left as it is, and keeps working: a job added beside
/// the old one, a correction changed.
#[test]
fn a_migrated_database_takes_new_work() -> Result<(), StoreError> {
    let (_dir, path) = copied(FIXTURES[0])?;
    let old = { letters(&SqliteStore::open(&path)?)?.id };
    let store = SqliteStore::open(&path)?;
    let added = job();
    store.create_job(&added)?;
    let mut correction = store.corrections(old)?.remove(0);
    correction.text = Some("Corrected again".into());
    store.put_correction(&correction)?;
    assert_eq!(store.list_jobs()?.len(), 2);
    assert_eq!(
        store.corrections(old)?[0].text.as_deref(),
        Some("Corrected again")
    );
    Ok(())
}

/// Every fixture listed is in the folder, and every one in the folder is listed.
#[test]
fn the_fixtures_listed_are_the_fixtures_kept() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    let mut kept: Vec<String> = std::fs::read_dir(&dir)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .filter_map(|e| {
                    let name = e.file_name().into_string().ok()?;
                    Some(
                        name.strip_prefix("jobs-")?
                            .strip_suffix(".sqlite")?
                            .to_owned(),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    kept.sort_by_key(|v| version_order(v));
    assert_eq!(kept, FIXTURES);
}

fn version_order(version: &str) -> Vec<u32> {
    version.split('.').filter_map(|n| n.parse().ok()).collect()
}

fn version_before(version: &str, other: &str) -> bool {
    version_order(version) < version_order(other)
}
