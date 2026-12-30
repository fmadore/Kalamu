// The fixture generator, appended by `make.sh` to an old release's own store tests: to
// `src/tests/projects.rs` from 1.1.0, which has projects, and to `src/tests.rs` before, with the
// lines between the PROJECTS markers left out. It uses that release's own test helpers (`job`,
// `piece`, `project`, `collection`, `document`), so the records are exactly as it wrote them.
// The lines between a pair of markers are for the releases that can write them, and `make.sh`
// leaves them out for the others: READ-ON (a result's `read_on`), RECORDS-1.15 (a failed
// piece's reason, a speaker's role, a memo, a name left as written), WITH-PAGE (1.16.0's set-up
// option), DECISIONS (2.0.0's questions, answers and a memo on a job), RECORDS-2.3 (the
// pipeline a job was made with, how its text is read, its glossary, a model's page read as
// blocks, what an answer lacks, a batch's estimate, a document's reference and a name's
// translations) and RECORDS-2.4 (the pages chosen of a file, and what `records_2_4` writes).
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
        // RECORDS-2.4-BEGIN
        let job = {
            let mut job = job;
            job.sources[0].chosen_pages = vec![kalamu_core::PageRange { first: 1, last: 2 }];
            job
        };
        // RECORDS-2.4-END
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
        // RECORDS-2.4-BEGIN
        let doc = {
            let mut doc = doc;
            doc.source.chosen_pages.clear();
            doc
        };
        // RECORDS-2.4-END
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
        // RECORDS-2.4-BEGIN
        records_2_4(&store, &p, &job, &doc)?;
        // RECORDS-2.4-END
        // PROJECTS-END
    }
    // Closed, so the write-ahead log is folded in and the fixture is one file.
    assert!(!out.with_extension("sqlite-wal").exists());
    Ok(())
}

// RECORDS-2.4-BEGIN
/// What 2.4.0 first kept, beside the letters: an interview imported from its subtitles with its
/// recording; the letter's text handed on to an analysis whose answers have their passages; what
/// was found right in a translation and said of a passage two documents share; the folder the
/// project looks in; and a passage and a region asked again, with what wrote their answers.
fn records_2_4(
    store: &SqliteStore,
    project: &Project,
    letters: &Job,
    letter: &Document,
) -> Result<(), StoreError> {
    use kalamu_core::analysis::cited::{CitedEntry, CitedValue, Evidence, Unsupported};
    use kalamu_core::*;

    let link = |document: &Document, job: &Job| DocumentLink {
        document_id: document.id,
        job_id: job.id,
        source_id: job.sources[0].id,
        linked_at: Timestamp(8),
    };
    let text = |key: &str, text: &str| FieldAnswer::new(key, FieldValue::Text(text.into()));
    let written_by = Some(WrittenBy {
        provider: ProviderId::new("gemini"),
        model: "gemini-3.8-flash".into(),
        version: Some("gemini-3.8-flash-001".into()),
        server: None,
        written_at: Timestamp(8),
    });

    let subtitles = "WEBVTT\n\n00:01.000 --> 00:03.000\n<v Fatou>Où êtes-vous né ?\n\n\
                     00:03.000 --> 00:04.000\n<v Oumar>À Gao.\n";
    let read = captions::read(subtitles.as_bytes())
        .map_err(|e| StoreError::Database(e.to_string()))?;
    let mut interview = super::job();
    interview.name = "Interview".into();
    interview.task = Task::AudioTranscription;
    interview.status = JobStatus::Completed;
    interview.setups = vec![Setup::imported()];
    let recording = SourceFile {
        path: "/archive/interview.mp3".into(),
        file_name: "interview.mp3".into(),
        sha256: "ca".repeat(32),
        kind: InputKind::Audio,
        page_count: None,
        duration_ms: Some(5_000),
        ..interview.sources[0].clone()
    };
    interview.sources[0] = SourceFile {
        id: SourceId::new(),
        path: "/archive/interview.vtt".into(),
        file_name: "interview.vtt".into(),
        sha256: "5e".repeat(32),
        kind: InputKind::Captions,
        duration_ms: Some(4_000),
        imported: Some(Box::new(ImportedTranscript {
            captions: read.imported(Timestamp(8), &[]),
            recording: Some(Box::new(recording.clone())),
        })),
        ..recording
    };
    let part = captions::lines::parts(&read.cues).remove(0);
    let key = CacheKey::imported(interview.id, interview.sources[0].id, &part.piece).0;
    store.create_finished_job(
        &interview,
        &[PieceState {
            piece: part.piece,
            cache_key: Some(key.clone()),
            ..piece(&interview, 0, PieceStatus::Done)
        }],
        &[StoredResult {
            cache_key: key,
            provider: interview.setups[0].provider.clone(),
            model: String::new(),
            output: ProcessOutput {
                text: part.text,
                segments: part.lines,
                ..Default::default()
            },
            request: Vec::new(),
            cost_usd: None,
            duration_ms: 0,
            created_at: Timestamp(8),
            read_on: None,
        }],
    )?;
    let transcript = Document {
        title: "Interview of 1998".into(),
        created_at: Timestamp(8),
        ..document(project, &interview)
    };
    store.put_document(&transcript)?;
    store.put_link(&link(&transcript, &interview))?;

    // The letter's text as frozen for the analysis, and the analysis.
    let frozen = "--- Page 1 ---\nMon cher Père, la pluie manque.\n";
    let snapshot = Snapshot {
        id: Snapshot::new_id(),
        job_id: letters.id,
        setup_id: letters.setups[0].id,
        source_id: letters.sources[0].id,
        task: letters.task,
        original_path: letters.sources[0].path.clone(),
        sha256: fingerprint::sha256_hex(frozen.as_bytes()),
        parts: vec![SnapshotPart {
            piece: PieceRef::page(1),
            start: 15,
            end: 46,
            reviewed: true,
            corrected: true,
        }],
        missing: vec![3],
        created_at: Timestamp(8),
        lines: Vec::new(),
        turns: Vec::new(),
        speaker_roles: Default::default(),
        page_regions: Vec::new(),
        original_source: None,
    };
    store.put_snapshot(&snapshot)?;
    let mut evidence = super::job();
    evidence.name = "Evidence".into();
    evidence.task = Task::Analysis;
    evidence.status = JobStatus::Completed;
    evidence.sources[0] = SourceFile {
        path: "/archive/letter.txt".into(),
        file_name: "letter.txt".into(),
        sha256: snapshot.sha256.clone(),
        kind: InputKind::Text,
        page_count: None,
        derived_from: Some(DerivedFrom {
            snapshot_id: snapshot.id.clone(),
            job_id: letters.id,
            setup_id: letters.setups[0].id,
            source_id: letters.sources[0].id,
            original_path: snapshot.original_path.clone(),
            unit: None,
            timed: false,
            pseudonymised: false,
            made_with: None,
            upstream_sha256: None,
            made_from: Some("what it was made from".into()),
            placed: false,
            has_pages: false,
        }),
        ..evidence.sources[0].clone()
    };
    let field = |key: &str, label: &str, kind: FieldKind| Field {
        key: key.into(),
        label: label.into(),
        instructions: String::new(),
        kind,
        reason: false,
        no_dictionary: false,
        part: None,
    };
    evidence.setups[0].prompt.schema = Some(AnalysisSchema {
        fields: vec![field(
            "rain",
            "What is said of the rain",
            FieldKind::Cited {
                fields: vec![field("answer", "Answer", FieldKind::Text)],
                max: Some(3),
                answer: true,
            },
        )],
    });
    store.create_job(&evidence)?;
    let cited = |confirmed: bool| {
        let value = FieldValue::Cited(CitedValue {
            entries: vec![CitedEntry {
                id: 1,
                answers: vec![text("answer", "It is late.")],
                evidence: vec![Evidence {
                    anchor: Anchor {
                        part: 0,
                        start: 30,
                        end: 45,
                    },
                    quote: "la pluie manque".into(),
                    turn: 1,
                    page: Some(PieceRef::page(1)),
                    ..Default::default()
                }],
                rejected: vec!["la pluie tarde".into()],
                confirmed,
                ..Default::default()
            }],
            left_out: 2,
            dropped: 1,
            unsupported: vec![Unsupported {
                id: 2,
                answers: vec![text("answer", "It floods.")],
                rejected: vec!["il pleut".into()],
            }],
            numbered: 2,
        });
        vec![FieldAnswer::new("rain", value)]
    };
    store.put_result(&StoredResult {
        cache_key: "evidence".into(),
        provider: evidence.setups[0].provider.clone(),
        model: evidence.setups[0].model.clone(),
        output: ProcessOutput {
            text: "It is late.".into(),
            fields: cited(false),
            ..Default::default()
        },
        request: Vec::new(),
        cost_usd: Some(0.01),
        duration_ms: 10,
        created_at: Timestamp(8),
        read_on: None,
    })?;
    store.upsert_piece(&PieceState {
        piece: PieceRef::Whole,
        cache_key: Some("evidence".into()),
        ..piece(&evidence, 0, PieceStatus::Done)
    })?;
    store.put_correction(&Correction {
        job_id: evidence.id,
        setup_id: evidence.setups[0].id,
        source_id: evidence.sources[0].id,
        index: 0,
        text: None,
        fields: Some(cited(true)),
        reviewed: true,
        updated_at: Timestamp(9),
    })?;
    let handed = |document: &Document, decision: TagDecision, outcome: Outcome| HandoffDocument {
        document_id: document.id,
        title: document.title.clone(),
        file_name: document.source.file_name.clone(),
        sha256: document.source.sha256.clone(),
        decision: Some(decision),
        decided_by: Some(DecidedBy::Hand),
        asked: None,
        changed: false,
        outcome,
    };
    let reads = Outcome::Reads {
        source_id: evidence.sources[0].id,
        input: HandoffInput {
            from: InputFrom::Reading {
                job_id: letters.id,
                setup_id: letters.setups[0].id,
                source_id: letters.sources[0].id,
                job_name: letters.name.clone(),
                task: letters.task,
                model: letters.setups[0].model.clone(),
            },
            file_name: "letter.txt".into(),
            sha256: snapshot.sha256.clone(),
            missing: vec![3],
            prepared: None,
        },
    };
    store.put_handoff(
        &Handoff {
            id: HandoffId::new(),
            project_id: project.id,
            approved_at: Timestamp(8),
            job_id: evidence.id,
            job_name: evidence.name.clone(),
            collection: None,
            reads: HandoffReads::Texts,
            question: None,
            sorts: Vec::new(),
            pipeline: HandoffPipeline {
                id: "evidence".into(),
                name: "Evidence".into(),
                task: evidence.task,
                saved_at: Timestamp(7),
                version: "v1".into(),
                setups: Vec::new(),
            },
            earlier: None,
            named: false,
            documents: vec![
                handed(letter, TagDecision::Keep, reads),
                handed(&transcript, TagDecision::SetAside, Outcome::SetAside),
            ],
        },
        &[link(letter, &evidence)],
    )?;

    store.set_doubt_accepted(
        &AcceptedDoubt {
            job_id: letters.id,
            setup_id: letters.setups[0].id,
            source_id: letters.sources[0].id,
            index: 0,
            key: "a year written in words".into(),
            accepted_at: Timestamp(9),
        },
        true,
    )?;
    let shared = |document: &Document, job: &Job, text: &str| ReusedText {
        document_id: document.id,
        job_id: job.id,
        setup_id: job.setups[0].id,
        source_id: job.sources[0].id,
        index: 0,
        piece: PieceRef::page(1),
        last_index: 0,
        last_piece: PieceRef::page(1),
        start: 0,
        end: text.chars().count() as u32,
        text: text.into(),
    };
    store.put_reuse_decision(&ReuseDecision {
        id: ReuseDecisionId::new(),
        project_id: project.id,
        verdict: ReuseVerdict::Unrelated,
        note: "a greeting".into(),
        task: None,
        own: shared(letter, letters, "Mon cher Père"),
        other: shared(&transcript, &interview, "mon cher père"),
        shared: 3,
        near: 0,
        decided_at: Timestamp(9),
    })?;
    store.put_project_folder(
        project.id,
        &new_files::ProjectFolder {
            folder: "/archive".into(),
            deep: true,
            followed: true,
            looked_at: Some(Timestamp(9)),
        },
    )?;
    store.note_in_folders(
        project.id,
        &[],
        &[new_files::FolderFile {
            path: "/archive/plan.pdf".into(),
            size_bytes: 10,
            modified_ms: Some(7),
            sha256: None,
            left_out: true,
        }],
    )?;

    let prompt = letters.setups[0].prompt.clone();
    store.put_passage(
        &PassageProposal {
            ask: PassageAsk {
                id: JobId::new().to_string(),
                job_id: letters.id,
                setup_id: letters.setups[0].id,
                source_id: letters.sources[0].id,
                index: 0,
                before: String::new(),
                passage: "Corected".into(),
                after: " page 1".into(),
                at: 0,
                provider: ProviderId::new("gemini"),
                model: "gemini-3.8-flash".into(),
                preset_id: None,
            },
            status: ProposalStatus::Answered,
            prompt: prompt.clone(),
            request: Vec::new(),
            cache_key: "passage".into(),
            written_by: written_by.clone(),
            answer: Some("Corrected".into()),
            notes: Vec::new(),
            cost_usd: None,
            cached: true,
            error: None,
            accepted: None,
            asked_at: Timestamp(8),
            answered_at: Some(Timestamp(8)),
            decided_at: None,
        },
        None,
    )?;
    store.put_region_reading(
        &RegionReading {
            ask: RegionAsk {
                id: JobId::new().to_string(),
                job_id: letters.id,
                source_id: letters.sources[0].id,
                page: 1,
                half: None,
                x: 0.1,
                y: 0.2,
                width: 0.3,
                height: 0.1,
                region_id: "d1".into(),
                target: ReadingTarget::Region,
                provider: ProviderId::new("gemini"),
                model: "gemini-3.8-flash".into(),
                preset_id: None,
            },
            status: ProposalStatus::Answered,
            prompt,
            request: Vec::new(),
            cache_key: "region".into(),
            written_by,
            answer: Some("In the margin".into()),
            cut_off: Some(CutReason::Filter),
            cost_usd: None,
            cached: true,
            error: None,
            accepted: None,
            asked_at: Timestamp(8),
            answered_at: Some(Timestamp(8)),
            decided_at: None,
        },
        None,
    )
}
// RECORDS-2.4-END
