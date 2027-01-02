//! `kalamu-cli checks` (#678): opt-in named register check sets, preview, local evaluation on
//! corrected literal rows (with zero model or network calls), acknowledgement with required note,
//! reopening after a value edit, companion `.exceptions.csv` on normal export, and standalone
//! exceptions export.

use kalamu_core::{
    AnalysisSchema, CheckRule, CheckView, Field, FieldAnswer, FieldKind, FieldValue, Job,
    JobSettings, JobStatus, JobStore, OutputSettings, PieceRef, PieceState, PieceStatus,
    ProcessOutput, PromptSnapshot, RegisterCheckSet, RowEdit, Setup, SetupId, SetupOptions,
    SourceFile, SourceId, StoredResult, Task, Timestamp,
};
use serde_json::Value;

use crate::output::short;

use super::*;

struct NeverCalled;

#[async_trait::async_trait]
impl Provider for NeverCalled {
    fn id(&self) -> ProviderId {
        ProviderId::new("gemini")
    }

    fn accepted_inputs(&self, _task: Task) -> &'static [&'static str] {
        &["text/plain"]
    }

    async fn process(
        &self,
        _key: &ApiKey,
        _request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        panic!("register checks must never call a model or network provider");
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        Ok(vec![MODEL.into()])
    }
}

fn schema() -> AnalysisSchema {
    AnalysisSchema {
        fields: vec![Field {
            key: "entries".into(),
            label: "Entries".into(),
            instructions: String::new(),
            kind: FieldKind::Entries {
                fields: vec![
                    Field {
                        key: "parish".into(),
                        label: "Parish".into(),
                        instructions: String::new(),
                        kind: FieldKind::Text,
                        reason: false,
                        no_dictionary: false,
                        part: None,
                    },
                    Field {
                        key: "year".into(),
                        label: "Year".into(),
                        instructions: String::new(),
                        kind: FieldKind::Text,
                        reason: false,
                        no_dictionary: false,
                        part: None,
                    },
                    Field {
                        key: "entry_no".into(),
                        label: "Entry number".into(),
                        instructions: String::new(),
                        kind: FieldKind::Text,
                        reason: false,
                        no_dictionary: false,
                        part: None,
                    },
                    Field {
                        key: "name".into(),
                        label: "Name".into(),
                        instructions: String::new(),
                        kind: FieldKind::Text,
                        reason: false,
                        no_dictionary: false,
                        part: None,
                    },
                ],
            },
            reason: false,
            no_dictionary: false,
            part: None,
        }],
    }
}

fn cell(key: &str, val: &str) -> FieldAnswer {
    FieldAnswer {
        key: key.into(),
        value: FieldValue::Text(val.into()),
        reason: None,
        inferred: None,
        context: None,
    }
}

fn seed_records_job(shell: &Shell, folder: &Folder) -> (kalamu_core::JobId, SetupId, SourceId) {
    let source_path = folder.dir.path().join("parish-1920.txt");
    std::fs::write(&source_path, "Parish register 1920").unwrap();
    let source_id = SourceId::new();
    let setup_id = SetupId::new();
    let job_id = kalamu_core::JobId::new();
    let out_dir = folder.dir.path().join("out");
    std::fs::create_dir_all(&out_dir).unwrap();

    let job = Job {
        id: job_id,
        name: "Parish register".into(),
        task: Task::Analysis,
        status: JobStatus::Completed,
        created_at: Timestamp(1),
        sources: vec![SourceFile {
            id: source_id,
            path: source_path.display().to_string(),
            file_name: "parish-1920.txt".into(),
            sha256: "abc".into(),
            size_bytes: 20,
            modified_ms: None,
            kind: kalamu_core::InputKind::Text,
            page_count: Some(2),
            duration_ms: None,
            split_spreads: false,
            even_out_volume: false,
            dense_pages: None,
            read_as: None,
            title: None,
            derived_from: None,
            pages: Vec::new(),
            prepared: Vec::new(),
            origin_sha256: None,
            origin_path: None,
            chosen_pages: Vec::new(),
            imported: None,
            imported_ocr: None,
        }],
        setups: vec![Setup {
            id: setup_id,
            label: "Gemini".into(),
            provider: ProviderId::new("gemini"),
            model: MODEL.into(),
            prompt: PromptSnapshot {
                preset_id: Some("analysis.records".into()),
                preset_name: "Register".into(),
                template: String::new(),
                text: String::new(),
                user_prompt: String::new(),
                schema: Some(schema()),
            },
            options: SetupOptions::default(),
            merge: None,
            pages_cap: None,
            windows: None,
        }],
        output: OutputSettings {
            destination: OutputDestination::Folder(out_dir.display().to_string()),
            formats: vec![ExportFormat::Csv],
            options: Default::default(),
            labelled: false,
            numbered: None,
        },
        settings: JobSettings::default(),
    };

    let rows_p1 = vec![
        vec![
            cell("parish", "Saint-Paul"),
            cell("year", "1920"),
            cell("entry_no", "1"),
            cell("name", "Alice"),
        ],
        vec![
            cell("parish", "Saint-Paul"),
            cell("year", "1920"),
            cell("entry_no", "3"),
            cell("name", "Claire"),
        ],
    ];
    let fields_p1 = vec![FieldAnswer {
        key: "entries".into(),
        value: FieldValue::Entries(rows_p1),
        reason: None,
        inferred: None,
        context: None,
    }];
    let res1 = StoredResult {
        cache_key: "key-p1-1234567890".into(),
        provider: ProviderId::new("gemini"),
        model: MODEL.into(),
        output: ProcessOutput {
            text: String::new(),
            fields: fields_p1,
            ..ProcessOutput::default()
        },
        request: Vec::new(),
        cost_usd: None,
        duration_ms: 10,
        created_at: Timestamp(1),
        read_on: None,
    };
    let pieces = vec![
        PieceState {
            job_id,
            setup_id,
            source_id,
            index: 0,
            piece: PieceRef::page(1),
            status: PieceStatus::Done,
            cache_key: Some(res1.cache_key.clone()),
            error: None,
            reason: None,
            attempts: 1,
            updated_at: Timestamp(1),
            alone: false,
        },
        PieceState {
            job_id,
            setup_id,
            source_id,
            index: 1,
            piece: PieceRef::page(2),
            status: PieceStatus::Failed,
            cache_key: None,
            error: Some("Page torn".into()),
            reason: None,
            attempts: 1,
            updated_at: Timestamp(1),
            alone: false,
        },
    ];
    shell
        .store
        .create_finished_job(&job, &pieces, &[res1])
        .unwrap();
    (job_id, setup_id, source_id)
}

async fn run_cli(shell: &mut Shell, words: &[&str]) -> (Result<Code, CliError>, Vec<Value>) {
    let cli = command_line(words).unwrap_or_else(|e| panic!("{words:?}: {e}"));
    let (res, lines) = written(crate::dispatch_with_shell(shell, cli.command, false, OUT)).await;
    let parsed: Vec<Value> = lines
        .iter()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .collect();
    (res, parsed)
}

#[tokio::test(flavor = "multi_thread")]
async fn register_checks_cli_lifecycle_and_companion_exceptions_export() {
    let f = Folder::new();
    let mut shell = Shell::assemble(
        f.data(),
        None,
        Wiring {
            providers: Some(vec![Arc::new(NeverCalled)]),
            keys: Arc::new(CliKeys::given(&[("gemini", "test-key")])),
        },
    )
    .unwrap();
    let (job_id, setup_id, source_id) = seed_records_job(&shell, &f);
    let job_short = short(job_id);

    // 1. Save a check set from JSON via CLI.
    let check_set = RegisterCheckSet {
        id: String::new(),
        name: "Parish checks".into(),
        description: "Serial numbering and required names".into(),
        version: 1,
        source_view: CheckView::OriginalRows,
        rules: vec![
            CheckRule::Required {
                id: "req_name".into(),
                label: "Name required".into(),
                column: "name".into(),
            },
            CheckRule::Sequence {
                id: "seq_no".into(),
                label: "Serial numbering".into(),
                column: "entry_no".into(),
                group_by: vec!["parish".into()],
                reset_on: vec!["year".into()],
                step: 1,
                flag_gaps: true,
                flag_repeats: true,
            },
        ],
    };
    let set_file = f.dir.path().join("parish-checks.json");
    std::fs::write(&set_file, serde_json::to_string_pretty(&check_set).unwrap()).unwrap();
    let set_file_str = set_file.display().to_string();

    let (res, events) = run_cli(
        &mut shell,
        &["checks", "sets", "save", "--file", &set_file_str],
    )
    .await;
    assert_eq!(res.unwrap(), Code::Done);
    assert!(events.iter().any(|e| e["event"] == "check_set_saved"));

    // 2. Preview mapping.
    let (res, events) = run_cli(
        &mut shell,
        &["checks", "preview", &job_short, "--set", "Parish checks"],
    )
    .await;
    assert_eq!(res.unwrap(), Code::Done);
    let prev = events
        .iter()
        .find(|e| e["event"] == "check_preview")
        .unwrap();
    assert_eq!(prev["preview"]["original_rows"], 2);
    assert_eq!(prev["preview"]["unread_pages"], 1);

    // 3. Attach and run: finds SequenceGap (1 -> 3) AND UnreadPage (page 2).
    let (res, events) = run_cli(
        &mut shell,
        &[
            "checks",
            "run",
            &job_short,
            "--set",
            "Parish checks",
            "--attach",
        ],
    )
    .await;
    assert_eq!(res.unwrap(), Code::Done);
    let report = events
        .iter()
        .find(|e| e["event"] == "check_report")
        .unwrap();
    assert_eq!(report["counts"]["open_broken"], 1);
    assert_eq!(report["counts"]["open_incomplete"], 1);
    let gap = events
        .iter()
        .find(|e| e["event"] == "check_finding" && e["finding"]["kind"] == "sequence_gap")
        .unwrap();
    let gap_key = gap["finding"]["key"].as_str().unwrap().to_string();

    // 4. Acknowledge the gap with a note; blank note is refused.
    let (bad, _) = run_cli(
        &mut shell,
        &[
            "checks",
            "acknowledge",
            &job_short,
            &gap_key,
            "--note",
            "   ",
        ],
    )
    .await;
    assert!(bad.is_err());

    let (res, _) = run_cli(
        &mut shell,
        &[
            "checks",
            "acknowledge",
            &job_short,
            &gap_key[..10],
            "--note",
            "Entry 2 skipped in the original ledger",
        ],
    )
    .await;
    assert_eq!(res.unwrap(), Code::Done);

    // 5. Re-running unchanged preserves the acknowledgement.
    let (res, events) = run_cli(&mut shell, &["checks", "run", &job_short]).await;
    assert_eq!(res.unwrap(), Code::Done);
    let report = events
        .iter()
        .find(|e| e["event"] == "check_report")
        .unwrap();
    assert_eq!(report["counts"]["acknowledged"], 1);
    assert_eq!(report["counts"]["open_broken"], 0);
    assert_eq!(report["counts"]["open_incomplete"], 1);

    // 6. Export normal CSV via `kalamu-cli export`: companion `.exceptions.csv` is written beside it!
    let export_dir = f.dir.path().join("exported");
    std::fs::create_dir_all(&export_dir).unwrap();
    let export_dir_str = export_dir.display().to_string();
    let (res, _) = run_cli(
        &mut shell,
        &["export", &job_short, "csv", "--to", &export_dir_str],
    )
    .await;
    assert_eq!(res.unwrap(), Code::Done);
    let entries: Vec<String> = std::fs::read_dir(&export_dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
        .collect();
    assert!(
        entries.iter().any(|n| n.ends_with(".exceptions.csv")),
        "expected companion exceptions.csv in {entries:?}"
    );

    // 7. Standalone `--export` writes JSON + XLSX + CSV.
    let stand_path = f.dir.path().join("exceptions-report.json");
    let stand_str = stand_path.display().to_string();
    let (res, _) = run_cli(
        &mut shell,
        &["checks", "run", &job_short, "--export", &stand_str],
    )
    .await;
    assert_eq!(res.unwrap(), Code::Done);
    assert!(stand_path.exists());
    assert!(stand_path.with_extension("xlsx").exists());
    assert!(stand_path.with_extension("csv").exists());

    // 8. Editing the entry number from "3" to "4" reopens the SequenceGap finding!
    shell
        .engine
        .edit_rows(
            job_id,
            setup_id,
            source_id,
            0,
            &RowEdit::Cell {
                row: 1,
                key: "entry_no".into(),
                value: "4".into(),
            },
        )
        .unwrap();
    let (res, events) = run_cli(&mut shell, &["checks", "run", &job_short]).await;
    assert_eq!(res.unwrap(), Code::Done);
    let report = events
        .iter()
        .find(|e| e["event"] == "check_report")
        .unwrap();
    assert_eq!(report["counts"]["open_broken"], 1);
    assert_eq!(report["counts"]["acknowledged"], 0);
}
