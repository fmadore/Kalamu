//! A question of the researcher's own whose answers come with the passages that show them
//! (#670), without the window: its fields written in a file with the names alone, asked of a
//! text, the answers' passages and those none shows in the results; and a scan refused, with
//! what to do about it, before anything is made or sent.

use std::sync::Mutex;

use kalamu_core::structured;

use super::*;
use crate::Command;

/// The names alone: the library gives each field its key.
const FIELDS: &str = r#"[
  {
    "label": "Archives used",
    "instructions": "Only the archives the authors worked from.",
    "kind": {
      "type": "cited",
      "max": 3,
      "answer": true,
      "fields": [{ "label": "Archive", "kind": { "type": "text" } }]
    }
  }
]"#;

const ARTICLE: &str = "Les archives de Dakar sont souvent citées.\n\n\
Nous avons dépouillé les registres de Saint-Louis.";

/// Gemini's place taken by a model that answers in fields, each text read counted.
struct Answers {
    calls: AtomicU32,
    said: Mutex<String>,
}

#[async_trait::async_trait]
impl Provider for Answers {
    fn id(&self) -> ProviderId {
        ProviderId::new("gemini")
    }

    fn accepted_inputs(&self, _task: Task) -> &'static [&'static str] {
        &["application/pdf", "text/plain"]
    }

    async fn process(
        &self,
        _key: &ApiKey,
        request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let answer = ProcessOutput {
            text: self.said.lock().unwrap().clone(),
            ..ProcessOutput::default()
        };
        structured::finish(answer, request.analysis.expect("asked for fields"))
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        Ok(vec![MODEL.into()])
    }
}

/// Runs the command line's words, as a script types them, on `shell`.
async fn cli<W: Into<OsString> + Clone + std::fmt::Debug>(
    shell: &mut Shell,
    words: &[W],
) -> Result<Code, CliError> {
    let parsed = command_line(words.to_vec());
    let parsed = parsed.unwrap_or_else(|e| panic!("{words:?} not understood: {e}"));
    match parsed.command {
        Command::Run(args) => commands::run(shell, (*args).asked()?, OUT).await,
        Command::Prompts { action, task } => prompts::dispatch(shell, action, task.as_deref(), OUT),
        _ => panic!("not a command these tests run"),
    }
}

/// A data folder with the article, the prompt's texts and the shell answering `said`.
fn asked(f: &Folder, said: serde_json::Value) -> (Arc<Answers>, Shell) {
    let model = Arc::new(Answers {
        calls: AtomicU32::new(0),
        said: Mutex::new(said.to_string()),
    });
    let shell = Shell::assemble(
        f.data(),
        None,
        Wiring {
            providers: Some(vec![model.clone()]),
            keys: Arc::new(CliKeys::given(&[("gemini", "test-key")])),
        },
    )
    .unwrap();
    for (name, text) in [
        ("fields.json", FIELDS),
        ("article.txt", ARTICLE),
        ("instructions.md", "Read the article for its sources."),
    ] {
        std::fs::write(f.dir.path().join(name), text).unwrap();
    }
    (model, shell)
}

fn path(f: &Folder, name: &str) -> String {
    f.dir.path().join(name).display().to_string()
}

/// *Archives used* made from its file.
async fn made(f: &Folder, shell: &mut Shell) {
    let (from, fields) = (path(f, "instructions.md"), path(f, "fields.json"));
    let words = [
        "prompts", "new", "--name", "Archives", "--task", "analysis", "--from", &from, "--fields",
        &fields,
    ];
    assert_eq!(cli(shell, &words).await.unwrap(), Code::Done);
}

#[tokio::test(flavor = "multi_thread")]
async fn fields_written_by_hand_are_given_their_keys_and_travel_with_the_prompt() {
    let f = Folder::new();
    let (_, mut shell) = asked(&f, serde_json::json!({}));
    made(&f, &mut shell).await;

    // What is written out is what `--fields` reads: the keys given, the rest as typed.
    let (ended, lines) = written(cli(
        &mut shell,
        &["prompts", "show", "Archives", "--fields"],
    ))
    .await;
    assert_eq!(ended.unwrap(), Code::Done);
    let shown = lines.join("\n");
    let schema: serde_json::Value = serde_json::from_str(&shown).unwrap();
    let field = &schema["fields"][0];
    assert_eq!(field["key"], "archives_used");
    assert_eq!(field["kind"]["fields"][0]["key"], "archive");
    assert_eq!(field["kind"]["answer"], true);
    assert_eq!(field["kind"]["max"], 3);
    std::fs::write(f.dir.path().join("again.json"), &shown).unwrap();
    let again = path(&f, "again.json");
    let words = ["prompts", "edit", "Archives", "--fields", &again];
    assert_eq!(cli(&mut shell, &words).await.unwrap(), Code::Done);

    // What each answer says may be a choice; with nothing to say, it is no answer.
    let says = |fields: &str| {
        let written = FIELDS.replace(
            r#"{ "label": "Archive", "kind": { "type": "text" } }"#,
            fields,
        );
        assert_ne!(written, FIELDS);
        std::fs::write(f.dir.path().join("other.json"), written).unwrap();
    };
    let other = path(&f, "other.json");
    let words = ["prompts", "edit", "Archives", "--fields", &other];
    says("");
    let refused = cli(&mut shell, &words).await;
    let Err(CliError::Usage(why)) = refused else {
        panic!("{refused:?}");
    };
    assert!(why.contains("what each answer says"), "{why}");
    says(r#"{ "label": "Use", "kind": { "type": "choice", "values": ["Read", "Cited"] } }"#);
    assert_eq!(cli(&mut shell, &words).await.unwrap(), Code::Done);

    // Shared and brought in again, it asks the same.
    let shared = path(&f, "shared.json");
    let words = ["prompts", "export", "Archives", "--to", &shared];
    assert_eq!(cli(&mut shell, &words).await.unwrap(), Code::Done);
    let words = ["prompts", "import", &shared];
    assert_eq!(cli(&mut shell, &words).await.unwrap(), Code::Done);
    let mine: Vec<_> = shell
        .engine
        .with_prompts(|l| l.list(Some(Task::Analysis)))
        .into_iter()
        .filter(|p| !p.builtin)
        .collect();
    assert_eq!(mine.len(), 2);
    assert_eq!(mine[0].schema, mine[1].schema);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_text_is_answered_with_its_passages_and_a_scan_has_to_be_read_first() {
    let f = Folder::new();
    let (model, mut shell) = asked(
        &f,
        serde_json::json!({
            "archives_used": [
                { "archive": "Registres de Saint-Louis",
                  "quotes": [{ "turn": 2, "words": "dépouillé les registres de Saint-Louis" }] },
                { "archive": "Archives d’Aix",
                  "quotes": [{ "turn": 1, "words": "les fonds d’Aix-en-Provence" }] },
            ]
        }),
    );
    made(&f, &mut shell).await;
    let results = path(&f, "results");
    let run = |file: &str, last: &str| -> Vec<String> {
        let words = [
            "run", "--task", "analysis", "--model", MODEL, "--prompt", "Archives", "--format",
            "csv", "--out", &results, file, last,
        ];
        words.map(String::from).to_vec()
    };
    let words = |line: &[String]| -> Vec<OsString> { line.iter().map(OsString::from).collect() };

    // A scan has no words to quote: said before consent is asked, and by a trial run, with what
    // to do.
    for last in ["--json", "--dry-run", "--allow-send"] {
        let line = run(&path(&f, "letter.pdf"), last);
        let refused = cli(&mut shell, &words(&line)).await;
        let Err(CliError::Usage(why)) = refused else {
            panic!("{last}: {refused:?}");
        };
        assert!(why.contains("letter.pdf is not a text"), "{why}");
        assert!(why.contains("--text-of"), "{why}");
    }
    assert!(shell.engine.jobs().unwrap().is_empty());
    assert_eq!(model.calls.load(Ordering::SeqCst), 0);

    let line = run(&path(&f, "article.txt"), "--allow-send");
    assert_eq!(cli(&mut shell, &words(&line)).await.unwrap(), Code::Done);
    let table = |end: &str| {
        let there = std::fs::read_dir(f.results()).unwrap().flatten();
        let files: Vec<PathBuf> = there.map(|e| e.path()).collect();
        let ends = |p: &&PathBuf| p.to_string_lossy().ends_with(end);
        let file = files.iter().find(ends);
        std::fs::read_to_string(file.unwrap_or_else(|| panic!("no {end}: {files:?}"))).unwrap()
    };
    let quotations = table(".quotations.csv");
    assert!(
        quotations.contains("dépouillé les registres de Saint-Louis"),
        "{quotations}"
    );
    assert!(!quotations.contains("Aix"), "{quotations}");
    // The answer no words of the text show is kept apart, with what the model gave for it.
    let exceptions = table(".exceptions.csv");
    assert!(exceptions.contains("Archives d’Aix"), "{exceptions}");
    assert!(!exceptions.contains("Saint-Louis"), "{exceptions}");
}
