//! `kalamu-cli profiles`, `qda`, `projects export qda` and `units` on a data folder of their
//! own: an export profile made, shown, saved back from its JSON, checked, copied, shared without
//! its fixed texts, imported and deleted, then used by a descriptions export; an analysis that
//! quotes a letter written for QDA software, alone and with its project, the documents it cannot
//! hold said, and a job that quotes nothing refused; a table of contents' items made from its entries, changed one by one and
//! exported as PDFs with their list. Nothing is sent: the stand-in is never called.

use kalamu_core::{
    AnalysisSchema, DocumentId, DocumentLink, Field, FieldAnswer, FieldKind, FieldValue, Job,
    JobId, JobSettings, JobStore, OutputSettings, PieceRef, PieceState, PieceStatus, ProjectStore,
    PromptSnapshot, Setup, SetupId, SetupOptions, SourceFile, StoredResult,
};
use serde_json::json;

use super::*;

const LETTER: &str = "Amadou Diallo wrote to Fatou Sow from Kankan about the price of salt.";

/// Runs `kalamu-cli <args>` for the commands of this batch.
fn cli(shell: &Shell, args: &[&str]) -> Result<Code, CliError> {
    let cli = command_line(args).unwrap_or_else(|e| panic!("{e}"));
    match cli.command {
        crate::Command::Profiles { action } => {
            crate::projects::profiles::dispatch(shell, action, OUT)
        }
        crate::Command::Qda(asked) => crate::projects::qda::job(shell, asked, OUT),
        crate::Command::Units(asked) => crate::units::dispatch(shell, asked, OUT),
        crate::Command::Projects(asked) => crate::projects::dispatch(shell, asked, OUT),
        _ => panic!("not a command of this batch"),
    }
}

fn ok(shell: &Shell, args: &[&str]) {
    assert_eq!(cli(shell, args).unwrap(), Code::Done, "{args:?}");
}

fn code(shell: &Shell, args: &[&str]) -> Code {
    match cli(shell, args) {
        Ok(code) => code,
        Err(e) => e.code(),
    }
}

fn path(f: &Folder, name: &str) -> String {
    f.dir.path().join(name).display().to_string()
}

/// A finished job of `task` over `source`, its one set-up asking `schema`, each piece answered
/// with `fields`, tied to `document` when one is given.
fn finished(
    shell: &Shell,
    task: Task,
    source: &SourceFile,
    schema: Option<AnalysisSchema>,
    pieces: &[(PieceRef, Vec<FieldAnswer>)],
    document: Option<DocumentId>,
) -> Job {
    let store = &shell.store;
    let setup = Setup {
        id: SetupId::new(),
        label: MODEL.into(),
        provider: ProviderId::new("gemini"),
        model: MODEL.into(),
        prompt: PromptSnapshot {
            preset_id: None,
            preset_name: "Themes".into(),
            template: String::new(),
            text: String::new(),
            user_prompt: String::new(),
            schema,
        },
        options: SetupOptions::default(),
        merge: None,
        pages_cap: None,
        windows: None,
    };
    let job = Job {
        id: JobId::new(),
        name: "Themes".into(),
        task,
        created_at: Timestamp::now(),
        sources: vec![source.clone()],
        setups: vec![setup.clone()],
        settings: JobSettings::default(),
        output: OutputSettings::default(),
        status: JobStatus::Completed,
    };
    store.create_job(&job).unwrap();
    for (index, (piece, fields)) in pieces.iter().enumerate() {
        let key = format!("{}-{}-{}-{index}", job.id, setup.id, source.id);
        store
            .put_result(&StoredResult {
                cache_key: key.clone(),
                provider: ProviderId::new("gemini"),
                model: MODEL.into(),
                output: ProcessOutput {
                    fields: fields.clone(),
                    ..ProcessOutput::default()
                },
                request: Vec::new(),
                cost_usd: Some(0.01),
                duration_ms: 1,
                created_at: Timestamp::now(),
                read_on: None,
            })
            .unwrap();
        store
            .upsert_piece(&PieceState {
                job_id: job.id,
                setup_id: setup.id,
                source_id: source.id,
                index: index as u32,
                piece: piece.clone(),
                status: PieceStatus::Done,
                cache_key: Some(key),
                error: None,
                reason: None,
                attempts: 1,
                updated_at: Timestamp::now(),
                alone: false,
            })
            .unwrap();
    }
    if let Some(document) = document {
        store
            .put_link(&DocumentLink {
                document_id: document,
                job_id: job.id,
                source_id: source.id,
                linked_at: Timestamp::now(),
            })
            .unwrap();
    }
    job
}

/// An analysis of `source` whose field *Themes* quotes it: *Trade*, at the price of salt.
fn quoting(shell: &Shell, source: &SourceFile, document: Option<DocumentId>) -> Job {
    let theme = Field {
        key: "theme".into(),
        label: "Theme".into(),
        instructions: String::new(),
        kind: FieldKind::Text,
        reason: false,
        no_dictionary: false,
        part: None,
    };
    let schema = AnalysisSchema {
        fields: vec![Field {
            key: "themes".into(),
            label: "Themes".into(),
            instructions: String::new(),
            kind: FieldKind::Cited {
                fields: vec![theme],
                max: None,
                answer: false,
            },
            reason: false,
            no_dictionary: false,
            part: None,
        }],
    };
    let start = LETTER.find("the price of salt").unwrap();
    let answer: FieldAnswer = serde_json::from_value(json!({
        "key": "themes",
        "value": { "entries": [{
            "answers": [{ "key": "theme", "value": "Trade" }],
            "evidence": [{
                "anchor": { "part": 0, "start": start, "end": start + 17 },
                "quote": "the price of salt",
                "turn": 1,
                "speaker": null,
                "start_ms": null,
                "end_ms": null,
            }],
        }] },
    }))
    .unwrap();
    finished(
        shell,
        Task::Analysis,
        source,
        Some(schema),
        &[(PieceRef::Whole, vec![answer])],
        document,
    )
}

/// A project *Letters* holding the letter, as a text file.
fn letters(f: &Folder, shell: &Shell) -> (kalamu_core::ProjectId, DocumentId, SourceFile) {
    std::fs::write(f.dir.path().join("letter.txt"), LETTER).unwrap();
    ok(shell, &["projects", "new", "Letters"]);
    ok(
        shell,
        &["projects", "add", "letters", &path(f, "letter.txt")],
    );
    let projects = kalamu_projects::Projects::new(shell.store.clone(), shell.store.clone());
    let project = projects.list().unwrap()[0].project.id;
    let document = projects.view(project).unwrap().documents[0]
        .document
        .clone();
    (project, document.id, document.source)
}

#[test]
fn an_export_profile_is_made_saved_from_its_file_shared_imported_and_used() {
    let f = Folder::new();
    let shell = f.shell();
    let (project, document, source) = letters(&f, &shell);
    quoting(&shell, &source, Some(document));

    ok(
        &shell,
        &["profiles", "new", "Omeka", "--from", "dublin-core"],
    );
    let library = || kalamu_shell::profiles::open(&f.data()).unwrap();
    let made = library().list().remove(0);
    assert_eq!(made.name, "Omeka");
    assert_eq!(made.columns[0].heading, "dcterms:identifier");
    assert_eq!(made.list_separator, "; ", "Kalamu's own default");
    assert_eq!(
        code(&shell, &["profiles", "new", "omeka"]),
        Code::Usage,
        "a name taken asks for --replace"
    );

    // Changed in its file and saved back over itself, a fixed text and an answer added.
    let mut file = serde_json::to_value(&made).unwrap();
    let columns = file["columns"].as_array_mut().unwrap();
    columns.push(
        json!({ "heading": "o:item_set", "value": { "kind": "fixed", "text": "Fonds Diallo" } }),
    );
    columns.push(json!({ "heading": "Themes", "value": { "kind": "labelled", "key": "themes" } }));
    let edited = f.dir.path().join("omeka.json");
    std::fs::write(
        &edited,
        json!({ "event": "profile", "profile": file }).to_string(),
    )
    .unwrap();
    let edited = edited.display().to_string();
    ok(&shell, &["profiles", "check", &edited]);
    assert_eq!(code(&shell, &["profiles", "save", &edited]), Code::Usage);
    ok(&shell, &["profiles", "save", &edited, "--replace"]);
    let saved = library().get(&made.id).unwrap();
    assert_eq!(saved.columns.len(), made.columns.len() + 2);

    // Made again under its name, once asked: the same profile, not a second one.
    ok(&shell, &["profiles", "new", "omeka", "--replace"]);
    assert_eq!(library().list().len(), 1);
    assert_eq!(library().get(&made.id).unwrap().name, "omeka");
    ok(&shell, &["profiles", "save", &edited, "--replace"]);

    // A heading twice is said, and nothing saved.
    let mut twice = serde_json::to_value(&saved).unwrap();
    twice["name"] = json!("Twice");
    twice["columns"][1]["heading"] = json!("DCTERMS:IDENTIFIER");
    let bad = f.dir.path().join("twice.json");
    std::fs::write(&bad, twice.to_string()).unwrap();
    let bad = bad.display().to_string();
    assert_eq!(code(&shell, &["profiles", "check", &bad]), Code::Usage);
    assert_eq!(code(&shell, &["profiles", "save", &bad]), Code::Usage);
    assert_eq!(library().list().len(), 1);

    // Shared without its fixed texts, imported beside it under a free name, copied, deleted.
    ok(&shell, &["profiles", "share", "OMEKA", &path(&f, "shared")]);
    let shared = std::fs::read_to_string(f.dir.path().join("shared.json")).unwrap();
    assert!(shared.contains("kalamu-export-profile"), "{shared}");
    assert!(!shared.contains("Fonds Diallo"), "{shared}");
    assert_eq!(
        code(
            &shell,
            &["profiles", "share", "omeka", &path(&f, "shared.json")]
        ),
        Code::Usage,
        "a file there asks for --replace"
    );
    // A program that writes it otherwise changes nothing of it.
    std::fs::write(f.dir.path().join("shared.json"), by_powershell(&shared)).unwrap();
    for action in ["check", "import"] {
        ok(&shell, &["profiles", action, &path(&f, "shared.json")]);
    }
    ok(
        &shell,
        &["profiles", "duplicate", "omeka", "--name", "Omeka"],
    );
    let names: Vec<String> = library().list().into_iter().map(|p| p.name).collect();
    assert_eq!(names, ["Omeka", "Omeka (2)", "Omeka (3)"]);
    ok(&shell, &["profiles", "delete", "omeka (3)", "--yes"]);
    assert_eq!(
        code(&shell, &["profiles", "show", "Omeka (3)"]),
        Code::NotFound
    );

    // The fields the project's analyses answered, and the profile used by an export.
    ok(&shell, &["profiles", "fields", "letters"]);
    let answered = kalamu_projects::Projects::new(shell.store.clone(), shell.store.clone())
        .answer_fields(project)
        .unwrap();
    assert_eq!(answered[0].key, "themes");
    let out = path(&f, "descriptions");
    ok(
        &shell,
        &[
            "projects",
            "export",
            "descriptions",
            "letters",
            &out,
            "--profile",
            "omeka",
        ],
    );
    let csv = std::fs::read_to_string(f.dir.path().join("descriptions.csv")).unwrap();
    assert!(
        csv.trim_start_matches('\u{feff}')
            .starts_with("dcterms:identifier"),
        "{csv}"
    );
    assert!(csv.contains("Fonds Diallo"), "{csv}");
    assert!(csv.contains("Trade"), "{csv}");
}

#[test]
fn an_analysis_that_quotes_is_written_for_qda_software_and_one_that_does_not_is_refused() {
    let f = Folder::new();
    let shell = f.shell();
    let (_, document, source) = letters(&f, &shell);
    let job = quoting(&shell, &source, Some(document));

    // What is written is what the app's export makes: one document, its quotation coded.
    let project = kalamu_shell::qda::job(&shell.engine, job.id, job.setups[0].id).unwrap();
    assert_eq!(project.documents.len(), 1);
    assert_eq!(project.documents[0].passages.len(), 1);
    assert_eq!(
        project.documents[0].passages[0]
            .code
            .last()
            .map(String::as_str),
        Some("Trade")
    );
    assert!(project.origin.starts_with("Kalamu "));

    let id = job.id.to_string();
    ok(&shell, &["qda", &id[..8], &path(&f, "letters")]);
    let written = std::fs::read(f.dir.path().join("letters.qdpx")).unwrap();
    assert!(written.starts_with(b"PK"), "a zip");

    // The whole project, through `projects export`.
    ok(
        &shell,
        &[
            "projects",
            "export",
            "qda",
            "letters",
            &path(&f, "project.QDPX"),
        ],
    );
    assert!(
        std::fs::read(f.dir.path().join("project.QDPX"))
            .unwrap()
            .starts_with(b"PK")
    );

    // A job that quotes nothing has no such export.
    let plain = finished(&shell, Task::Analysis, &source, None, &[], None);
    let plain = plain.id.to_string();
    assert_eq!(
        code(&shell, &["qda", &plain[..8], &path(&f, "none")]),
        Code::Usage
    );
    assert!(!f.dir.path().join("none.qdpx").exists());
    assert_eq!(f.calls(), 0);
}

/// The documents `said` names as left out, with why.
fn left_out(said: &[serde_json::Value]) -> Vec<(&str, &str)> {
    said.iter()
        .filter(|line| line["event"] == "left_out")
        .map(|line| {
            let word = |key: &str| line[key].as_str().unwrap_or_default();
            (word("document"), word("why"))
        })
        .collect()
}

/// A project's export holds the text files nothing has read beside the letter analysed, and
/// says what it leaves out: a scan read twice with neither reading preferred, and one not read.
#[tokio::test(flavor = "multi_thread")]
async fn a_projects_qda_export_holds_its_texts_and_says_which_documents_it_cannot() {
    let f = Folder::new();
    let shell = f.shell();
    let (project, document, source) = letters(&f, &shell);
    quoting(&shell, &source, Some(document));
    std::fs::write(
        f.dir.path().join("answer.txt"),
        "Fatou Sow answered in March.",
    )
    .unwrap();
    for file in ["answer.txt", "letter.pdf"] {
        ok(&shell, &["projects", "add", "letters", &path(&f, file)]);
    }
    let store = shell.store.clone();
    let projects = kalamu_projects::Projects::new(store.clone(), store);
    let export = |name: &str| {
        let out = path(&f, name);
        let shell = &shell;
        async move {
            let exported = async { cli(shell, &["projects", "export", "qda", "letters", &out]) };
            let (code, said) = printed(exported).await;
            assert_eq!(code.unwrap(), Code::Done);
            said
        }
    };
    let scan = projects.view(project).unwrap().documents[2]
        .document
        .clone();
    assert_eq!(scan.title, "letter");

    let said = export("before.qdpx").await;
    assert_eq!(left_out(&said), [("letter", "no_text")]);
    let written = said.last().unwrap();
    assert_eq!(written["documents"], 2, "the letter and the answer");
    assert_eq!(written["passages"], 1);

    let page = PieceRef::Page {
        number: 1,
        half: None,
    };
    for _ in 0..2 {
        let read = [(page.clone(), Vec::new())];
        let task = Task::TextExtraction;
        finished(&shell, task, &scan.source, None, &read, Some(scan.id));
    }
    let said = export("after.qdpx").await;
    assert_eq!(left_out(&said), [("letter", "undecided")]);
    assert_eq!(f.calls(), 0);
}

/// The letter was edited after its analysis: its quotation's place holds other words, so the
/// file could hold nothing, and none is written.
#[tokio::test(flavor = "multi_thread")]
async fn a_letter_changed_since_its_analysis_is_not_written_for_qda_software() {
    let f = Folder::new();
    let shell = f.shell();
    let (_, document, source) = letters(&f, &shell);
    let job = quoting(&shell, &source, Some(document)).id.to_string();
    std::fs::write(&source.path, format!("Kankan, 3 May 1957\n{LETTER}")).unwrap();
    let file = path(&f, "changed.qdpx");
    let exported = async { cli(&shell, &["qda", &job[..8], &file]) };
    let (code, said) = printed(exported).await;
    assert_eq!(code.unwrap_err().code(), Code::Error);
    let [(_, why)] = left_out(&said)[..] else {
        panic!("{said:?}")
    };
    assert_eq!(why, "changed");
    assert!(!std::path::Path::new(&file).exists());
}

fn text(key: &str, value: &str) -> FieldAnswer {
    FieldAnswer {
        key: key.into(),
        value: FieldValue::Text(value.into()),
        reason: None,
        inferred: None,
        context: None,
    }
}

#[test]
fn a_table_of_contents_items_are_made_changed_and_exported() {
    let f = Folder::new();
    let shell = f.shell();
    let (source, _) = shell.engine.inspect(&[f.letter()]).pop().unwrap().unwrap();
    let entries = vec![
        vec![text("title", "Editorial"), text("pages", "1")],
        vec![text("title", "Letters"), text("pages", "2-3")],
    ];
    let mut pieces: Vec<(PieceRef, Vec<FieldAnswer>)> =
        (1..=3).map(|n| (PieceRef::page(n), Vec::new())).collect();
    pieces.push((PieceRef::Whole, kalamu_core::contents::answers(entries)));
    let job = finished(&shell, Task::Contents, &source, None, &pieces, None);
    let id = job.id.to_string();
    let id = &id[..8];
    let units = || {
        shell
            .engine
            .units_view(job.id, job.setups[0].id, job.sources[0].id)
            .unwrap()
            .units
    };

    ok(&shell, &["units", id]);
    ok(&shell, &["units", id, "seed"]);
    assert_eq!(units().len(), 2);
    assert_eq!(
        code(&shell, &["units", id, "seed"]),
        Code::Usage,
        "made once"
    );

    ok(&shell, &["units", id, "split", "2", "--at", "1"]);
    let split: Vec<String> = units().iter().map(|v| v.pages.clone()).collect();
    assert_eq!(split, ["1", "2", "3"]);
    ok(&shell, &["units", id, "join", "2"]);
    assert_eq!(units()[1].pages, "2-3");
    ok(&shell, &["units", id, "edit", "1", "--title", "Éditorial"]);
    assert_eq!(units()[0].unit.title, "Éditorial");
    assert_eq!(units()[0].pages, "1", "its pages kept");
    ok(
        &shell,
        &["units", id, "add", "--title", "Back cover", "--pages", "3"],
    );
    assert_eq!(
        code(&shell, &["units", id, "add", "--pages", "9"]),
        Code::Usage
    );
    let back = units()[2].unit.id.to_string();
    // `id:`, for the start of an id may be figures alone, which are a number.
    let back = format!("id:{}", &back[..8]);
    ok(&shell, &["units", id, "delete", &back]);
    assert_eq!(units().len(), 2);
    assert_eq!(
        code(&shell, &["units", id, "join", "2"]),
        Code::Usage,
        "the last"
    );

    let out = f.dir.path().join("items");
    ok(
        &shell,
        &[
            "units",
            id,
            "export",
            &out.display().to_string(),
            "--unit",
            "2",
        ],
    );
    let mut written: Vec<String> = std::fs::read_dir(&out)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    written.sort();
    assert_eq!(written.len(), 4, "{written:?}");
    assert!(
        written
            .iter()
            .any(|n| n.ends_with(".pdf") && n.contains("Letters"))
    );
    assert!(
        written.iter().any(|n| n == "letter units.csv"),
        "{written:?}"
    );

    // Another task's job has no items.
    let other = shell.engine.jobs().unwrap();
    assert_eq!(other.len(), 1);
    let quoting = quoting(&shell, &source, None).id.to_string();
    assert_eq!(code(&shell, &["units", &quoting[..8]]), Code::Usage);
    assert_eq!(f.calls(), 0);
}
