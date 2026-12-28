// The fixture generator, appended by `make.sh` to an old release's own store tests: to
// `src/tests/projects.rs` from 1.1.0, which has projects, and to `src/tests.rs` before, with the
// lines between the PROJECTS markers left out. It uses that release's own test helpers (`job`,
// `piece`, `project`, `collection`, `document`), so the records are exactly as it wrote them.
// The lines between a pair of markers are for the releases that can write them, and `make.sh`
// leaves them out for the others: READ-ON (a result's `read_on`), RECORDS-1.15 (a failed
// piece's reason, a speaker's role, a memo, a name left as written), WITH-PAGE (1.16.0's set-up
// option), DECISIONS (2.0.0's questions, answers and a memo on a job) and RECORDS-2.3 (the
// pipeline a job was made with, how its text is read, its glossary, a model's page read as
// blocks, what an answer lacks, a batch's estimate, a document's reference and a name's
// translations).
//
// Not compiled here: `src/` does not include it.

#[test]
#[ignore = "writes a fixture for the current store's migration tests"]
fn write_fixture() -> Result<(), StoreError> {
    let Ok(out) = std::env::var("KALAMU_FIXTURE_OUT") else {
        return Ok(());
    };
    let out = std::path::PathBuf::from(out);
    let _ = std::fs::remove_file(&out);
    {
        let store = SqliteStore::open(&out)?;
        let job = job();
        // WITH-PAGE-BEGIN
        let job = {
            let mut job = job;
            job.setups[0].options.with_page = true;
            job
        };
        // WITH-PAGE-END
        // DECISIONS-BEGIN
        let job = {
            let mut job = job;
            job.setups[0].options.questions = Some(kalamu_core::QuestionSet {
                questions: vec![kalamu_core::Question {
                    key: "handwritten".into(),
                    instructions: "Is this page handwritten?".into(),
                    kind: kalamu_core::QuestionKind::YesNo {
                        yes: None,
                        no: None,
                    },
                }],
            });
            job.setups[0].options.resolution = Some("low".into());
            job
        };
        // DECISIONS-END
        // RECORDS-2.3-BEGIN
        let job = {
            let mut job = job;
            job.settings.pipeline = Some("letters".into());
            job.sources[0].read_as = Some(kalamu_core::TextReading::Windows1252);
            job.setups[0].options.glossary = Some("cadi = qadi".into());
            job.setups[0].options.page_blocks = true;
            job
        };
        // RECORDS-2.3-END
        store.create_job(&job)?;
        for index in 0..2u32 {
            store.put_result(&kalamu_core::StoredResult {
                cache_key: format!("key-{index}"),
                provider: kalamu_core::ProviderId::new("gemini"),
                model: "gemini-3.8-flash".into(),
                output: kalamu_core::ProcessOutput {
                    text: format!("Page {}", index + 1),
                    // DECISIONS-BEGIN
                    decisions: vec![kalamu_core::Decision {
                        key: "handwritten".into(),
                        answer: kalamu_core::Probabilities::YesNo { yes: 0.75 },
                    }],
                    // DECISIONS-END
                    // RECORDS-2.3-BEGIN
                    warnings: vec![kalamu_core::ResultWarning::BadTimestamps],
                    // RECORDS-2.3-END
                    ..Default::default()
                },
                request: Vec::new(),
                cost_usd: Some(0.01),
                duration_ms: 10,
                created_at: kalamu_core::Timestamp(1_790_000_000_000),
                // READ-ON-BEGIN
                read_on: None,
                // READ-ON-END
            })?;
            store.upsert_piece(&piece(&job, index, kalamu_core::PieceStatus::Done))?;
        }
        store.put_correction(&kalamu_core::Correction {
            job_id: job.id,
            setup_id: job.setups[0].id,
            source_id: job.sources[0].id,
            index: 0,
            text: Some("Corrected page 1".into()),
            fields: None,
            reviewed: true,
            updated_at: kalamu_core::Timestamp(1_790_000_000_500),
        })?;
        // RECORDS-1.15-BEGIN
        let mut failed = piece(&job, 2, kalamu_core::PieceStatus::Failed);
        failed.cache_key = None;
        failed.error = Some("The computer ran out of memory.".into());
        failed.reason = Some(kalamu_core::FailureReason::new("provider.out_of_memory"));
        store.upsert_piece(&failed)?;
        store.put_speaker_names(
            job.id,
            &kalamu_core::SpeakerNames {
                setup_id: job.setups[0].id,
                source_id: job.sources[0].id,
                names: [("Speaker 1".to_string(), "Awa".to_string())].into(),
                roles: [(
                    "Speaker 1".to_string(),
                    kalamu_core::SpeakerRole::Interviewer,
                )]
                .into(),
            },
        )?;
        // RECORDS-1.15-END
        // RECORDS-2.3-BEGIN
        store.put_batch(&kalamu_core::BatchRecord {
            id: "batch-1".into(),
            job_id: job.id,
            setup_id: job.setups[0].id,
            provider: kalamu_core::ProviderId::new("gemini"),
            remote_id: Some("batches/1".into()),
            phase: kalamu_core::BatchPhase::Collected,
            items: Vec::new(),
            submitted_at: kalamu_core::Timestamp(1_790_000_000_000),
            updated_at: kalamu_core::Timestamp(1_790_000_000_000),
            cleanup: None,
            uploaded: Vec::new(),
            requests_file: None,
            estimate_usd: Some(0.03),
        })?;
        // RECORDS-2.3-END
        store.set_job_status(job.id, kalamu_core::JobStatus::Completed)?;
        // PROJECTS-BEGIN
        let p = project("Mission archives");
        store.put_project(&p)?;
        let letters = collection(&p, "Letters");
        store.put_collection(&letters)?;
        let doc = document(&p, &job);
        // RECORDS-2.3-BEGIN
        let doc = {
            let mut doc = doc;
            doc.reference = Some(kalamu_core::DocumentReference {
                key: Some("mission1915".into()),
                csl: serde_json::json!({ "type": "letter", "title": "Letter of 1915" }),
            });
            doc
        };
        kalamu_core::DictionaryStore::put_entry(
            &store,
            &kalamu_core::Entry {
                id: kalamu_core::EntryId::new(),
                project_id: p.id,
                namespace: "people".into(),
                label: "Awa".into(),
                forms: vec!["Awa".into(), "Aoua".into()],
                reviewed: true,
                translations: [("en".to_string(), "Hawa".to_string())].into(),
                created_at: kalamu_core::Timestamp(7),
                updated_at: kalamu_core::Timestamp(7),
            },
        )?;
        // RECORDS-2.3-END
        store.put_document(&doc)?;
        store.add_member(letters.id, doc.id)?;
        store.put_link(&kalamu_core::DocumentLink {
            document_id: doc.id,
            job_id: job.id,
            source_id: job.sources[0].id,
            linked_at: kalamu_core::Timestamp(4),
        })?;
        store.set_preferred(
            doc.id,
            kalamu_core::Task::TextExtraction,
            Some((job.id, job.setups[0].id)),
        )?;
        // RECORDS-1.15-BEGIN
        store.put_memo(&kalamu_core::Memo {
            id: kalamu_core::MemoId::new(),
            project_id: p.id,
            target: kalamu_core::MemoTarget::Document {
                document_id: doc.id,
            },
            title: "Setting".into(),
            body: "Read in the mission's reading room.".into(),
            created_at: kalamu_core::Timestamp(5),
            updated_at: kalamu_core::Timestamp(5),
        })?;
        kalamu_core::DictionaryStore::put_left_as_written(
            &store,
            p.id,
            doc.id,
            &kalamu_core::pseudonym::LeftAsWritten {
                sha256: "abc".into(),
                at: 12,
                entry: kalamu_core::EntryId::new(),
                written: "Bobo".into(),
            },
        )?;
        // RECORDS-1.15-END
        // DECISIONS-BEGIN
        store.put_memo(&kalamu_core::Memo {
            id: kalamu_core::MemoId::new(),
            project_id: p.id,
            target: kalamu_core::MemoTarget::Job { job_id: job.id },
            title: "Sort".into(),
            body: "Kept above 0.8, set aside below 0.2.".into(),
            created_at: kalamu_core::Timestamp(6),
            updated_at: kalamu_core::Timestamp(6),
        })?;
        // DECISIONS-END
        // PROJECTS-END
    }
    // Closed, so the write-ahead log is folded in and the fixture is one file.
    assert!(!out.with_extension("sqlite-wal").exists());
    Ok(())
}
