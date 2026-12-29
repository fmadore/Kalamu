//! The comparison table without the window (#675): what was read of a project's documents by one
//! analysis, which it lacks, a filter and columns asked for by name, both files, and what it
//! lacks read by the saved pipeline that asks it. A stand-in answers for the model, and the
//! table never asks it anything.

use std::collections::HashMap;
use std::sync::Mutex;

use kalamu_core::{DecidedBy, Handoff, JobId, Outcome, structured};
use kalamu_projects::Projects;
use serde_json::{Value, json};

use super::*;
use crate::Command;

const PROJECT: &str = "Review";
const PIPELINE: &str = "Evidence";

const FIELDS: &str = r#"[
  { "label": "Argument", "kind": { "type": "text" } },
  {
    "label": "Sources",
    "kind": {
      "type": "cited",
      "fields": [
        { "label": "Archive", "kind": { "type": "text" } },
        { "label": "Use", "kind": { "type": "choice",
          "values": ["Used by the authors", "Only discussed"] } }
      ]
    }
  }
]"#;

/// Six articles: one that uses an archive, one that only speaks of it, one that says nothing of
/// what is asked, one the model refuses the first time, one set aside and one undecided.
const ARTICLES: [(&str, &str); 6] = [
    (
        "uses.txt",
        "Les archives de Dakar sont souvent citées.\n\n\
         Nous avons dépouillé les registres de Saint-Louis.",
    ),
    (
        "speaks.txt",
        "D’autres ont lu les registres de Saint-Louis.\n\n\
         Nous nous appuyons sur des entretiens.",
    ),
    ("silent.txt", "Un compte rendu de deux pages."),
    ("refused.txt", "Un chapitre que le modèle refuse d’abord."),
    ("aside.txt", "Un autre sujet."),
    ("open.txt", "À lire avant d’en décider."),
];

/// Gemini's place taken by a model that answers what each article says.
struct Reader {
    /// How many times each file was sent.
    sent: Mutex<HashMap<String, u32>>,
}

#[async_trait::async_trait]
impl Provider for Reader {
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
        // An article is sent under a name of its own that starts as its file's does.
        let sent_as = &request.input.file_name;
        let named =
            |(name, _): &&(&'static str, &str)| sent_as.starts_with(name.trim_end_matches(".txt"));
        let file = ARTICLES.iter().find(named).map_or("", |(name, _)| name);
        let times = {
            let mut sent = self.sent.lock().unwrap();
            let times = sent.entry(file.to_string()).or_default();
            *times += 1;
            *times
        };
        let registers = |using: &str, turn: u32, words: &str| {
            json!({
                "argument": "The registers of Saint-Louis were kept for the tax.",
                "sources": [{
                    "archive": "Registres de Saint-Louis",
                    "use": using,
                    "quotes": [{ "turn": turn, "words": words }],
                }],
            })
        };
        let said = match file {
            "refused.txt" if times == 1 => {
                return Err(ProviderError::blocked("PROHIBITED_CONTENT"));
            }
            "uses.txt" => registers(
                "Used by the authors",
                2,
                "dépouillé les registres de Saint-Louis",
            ),
            "speaks.txt" => registers("Only discussed", 1, "lu les registres de Saint-Louis"),
            _ => json!({ "argument": "", "sources": [] }),
        };
        let answer = ProcessOutput {
            text: said.to_string(),
            usage: Usage {
                input_tokens: 1_000,
                output_tokens: 100,
                ..Usage::default()
            },
            ..ProcessOutput::default()
        };
        structured::finish(answer, request.analysis.expect("asked for fields"))
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        Ok(vec![MODEL.into()])
    }
}

/// The project, its articles screened: four kept, one set aside, one left undecided.
struct Desk {
    f: Folder,
    model: Arc<Reader>,
    shell: Shell,
}

impl Desk {
    async fn new() -> Self {
        let f = Folder::new();
        f.agree_in_settings();
        let model = Arc::new(Reader {
            sent: Mutex::new(HashMap::new()),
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
        let mut desk = Self { f, model, shell };
        desk.write("fields.json", FIELDS);
        desk.write("ask.md", "Read the article for its sources.");
        let (ask, fields) = (desk.path("ask.md"), desk.path("fields.json"));
        desk.done(&[
            "prompts", "new", "--name", "Evidence", "--task", "analysis", "--from", &ask,
            "--fields", &fields,
        ])
        .await;
        desk.done(&[
            "pipelines",
            "new",
            "--name",
            PIPELINE,
            "--task",
            "analysis",
            "--model",
            MODEL,
            "--prompt",
            "Evidence",
            "--format",
            "csv",
        ])
        .await;
        desk.done(&["projects", "new", PROJECT]).await;
        for (name, text) in ARTICLES {
            desk.write(name, text);
            let file = desk.path(name);
            desk.done(&["projects", "add", PROJECT, &file]).await;
        }
        desk.done(&[
            "projects",
            "decide",
            PROJECT,
            "keep",
            "uses.txt",
            "speaks.txt",
            "silent.txt",
            "refused.txt",
        ])
        .await;
        desk.done(&["projects", "decide", PROJECT, "set-aside", "aside.txt"])
            .await;
        desk
    }

    fn write(&self, name: &str, text: &str) {
        std::fs::write(self.f.dir.path().join(name), text).unwrap();
    }

    fn path(&self, name: &str) -> String {
        self.f.dir.path().join(name).display().to_string()
    }

    /// The CSV written under `name`, and its rows cut at their commas.
    fn csv(&self, name: &str) -> (String, Vec<Vec<String>>) {
        let text = std::fs::read_to_string(self.path(name)).unwrap();
        let text = text.trim_start_matches('\u{feff}').to_string();
        let cut = |line: &str| line.split(',').map(String::from).collect();
        let rows = text.lines().map(cut).collect();
        (text, rows)
    }

    async fn cli(&mut self, words: &[&str]) -> Result<Code, CliError> {
        self.said(words, OUT).await
    }

    async fn said(&mut self, words: &[&str], out: Out) -> Result<Code, CliError> {
        let shell = &mut self.shell;
        let parsed = command_line(words.iter().map(OsString::from));
        let parsed = parsed.unwrap_or_else(|e| panic!("{words:?} not understood: {e}"));
        match parsed.command {
            Command::Projects(args) => crate::projects::dispatch(shell, args, out),
            Command::Pipelines { action } => pipelines::dispatch(shell, action, out),
            Command::Profiles { action } => crate::projects::profiles::dispatch(shell, action, out),
            Command::Prompts { action, task } => {
                prompts::dispatch(shell, action, task.as_deref(), out)
            }
            _ => panic!("not a command these tests run"),
        }
    }

    async fn done(&mut self, words: &[&str]) {
        let code = self
            .cli(words)
            .await
            .unwrap_or_else(|e| panic!("{words:?}: {e}"));
        assert_eq!(code, Code::Done, "{words:?}");
    }

    /// `projects matrix` with what `more` adds: what is compared, then each document's line.
    async fn matrix(&mut self, more: &[&str]) -> (Value, Vec<Value>) {
        let mut words = vec!["projects", "matrix", PROJECT];
        words.extend_from_slice(more);
        let (ended, mut lines) = printed(self.cli(&words)).await;
        assert_eq!(ended.unwrap(), Code::Done);
        let documents = lines.split_off(1);
        assert_eq!(lines[0]["event"], "matrix");
        let row = |mut line: Value| {
            assert_eq!(line["event"], "matrix_document");
            line["document"].take()
        };
        (lines.remove(0), documents.into_iter().map(row).collect())
    }

    /// The titles of the documents shown with what `more` adds.
    async fn titles(&mut self, more: &[&str]) -> Vec<String> {
        let rows = self.matrix(more).await.1;
        let title = |row: Value| row["title"].as_str().unwrap().to_string();
        rows.into_iter().map(title).collect()
    }

    /// The selection the pipeline would be given with what `more` adds, then given.
    async fn go_on(&mut self, more: &[&str]) -> (Value, Handoff) {
        let base = [
            "projects",
            "continue",
            PROJECT,
            "--pipeline",
            PIPELINE,
            "--leave-behind",
        ];
        let words = [&base[..], more].concat();
        let (ended, lines) = printed(self.cli(&words)).await;
        assert_eq!(ended.unwrap(), Code::Done);
        let shown = lines[0]["preview"].clone();
        let code = shown["digest"].as_str().unwrap()[..12].to_string();
        let out = self.path("results");
        let words = [&words[..], &["--out", &out, "--approve", &code]].concat();
        let (ended, lines) = printed(self.cli(&words)).await;
        assert!(ended.is_ok(), "{ended:?}: {lines:?}");
        let projects = Projects::new(self.shell.store.clone(), self.shell.store.clone());
        let project = projects.list().unwrap().remove(0).project.id;
        let last = projects.handoffs(project).unwrap().remove(0);
        (shown, projects.handoff(last.id).unwrap())
    }

    fn sent(&self) -> u32 {
        self.model.sent.lock().unwrap().values().sum()
    }
}

fn states(row: &Value) -> Vec<String> {
    let states = row["readings"][0]["states"].as_array().unwrap();
    let word = |s: &Value| s.as_str().unwrap().to_string();
    states.iter().map(word).collect()
}

fn titles_of(record: &Handoff) -> Vec<&str> {
    record.documents.iter().map(|d| d.title.as_str()).collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn what_an_analysis_read_and_what_it_lacks_are_told_without_asking_a_model() {
    let mut d = Desk::new().await;
    // Nothing analysed yet: every document kept is there all the same.
    let (matrix, rows) = d.matrix(&[]).await;
    assert_eq!(matrix["analyses"].as_array().unwrap().len(), 0);
    assert_eq!((rows.len(), &matrix["decision"]), (4, &json!("kept")));

    d.go_on(&[]).await;
    let sent = d.sent();
    let (matrix, rows) = d.matrix(&[]).await;
    assert_eq!(matrix["decisions"]["all"], 6);
    assert_eq!(matrix["selected"], 4);
    let analysis = &matrix["analyses"][0];
    let counts = &analysis["counts"];
    for (state, n) in [
        ("documents", 4),
        ("read", 3),
        ("failed", 1),
        ("not_read", 0),
        ("to_review", 3),
    ] {
        assert_eq!(counts[state], n, "{state}: {counts}");
    }
    assert_eq!(analysis["lacking"].as_array().unwrap().len(), 1);
    // The saved pipeline that asks it is named, for what is lacking to be read.
    let pipeline = d.shell.pipelines.named(PIPELINE).unwrap().id;
    assert_eq!(analysis["pipeline_id"], pipeline);
    let titles: Vec<&str> = rows.iter().map(|r| r["title"].as_str().unwrap()).collect();
    assert_eq!(titles, ["refused", "silent", "speaks", "uses"]);
    assert_eq!(states(&rows[0]), ["failed"]);
    let cells = |row: &Value| row["readings"][0]["cells"].clone();
    // Nothing answered is said to be that, never a finding.
    assert_eq!(cells(&rows[1])[0]["kind"], "no_answer");
    let sources = &cells(&rows[3])[1]["answer"]["value"];
    assert_eq!(
        sources["entries"][0]["evidence"][0]["quote"],
        "dépouillé les registres de Saint-Louis"
    );

    // Everything the project holds, those set aside and undecided among it.
    let all = d.matrix(&["--decision", "all"]).await.0;
    assert_eq!(all["analyses"][0]["counts"]["not_read"], 2);
    assert_eq!(d.sent(), sent, "the table asks no model anything");
}

#[tokio::test(flavor = "multi_thread")]
async fn documents_and_columns_are_asked_for_by_name() {
    let mut d = Desk::new().await;
    d.go_on(&[]).await;
    // An archive used is not one spoken of, though both articles name the same.
    let used = "Sources/Use=Used by the authors";
    assert_eq!(d.titles(&["--answer", used]).await, ["uses"]);
    let either = "sources/archive=registres";
    assert_eq!(d.titles(&["--answer", either]).await, ["speaks", "uses"]);
    assert_eq!(d.titles(&["--answer", "Argument="]).await, ["silent"]);
    assert_eq!(d.titles(&["--state", "failed"]).await, ["refused"]);
    assert_eq!(d.titles(&["--words", "SAINT-louis"]).await.len(), 2);

    let shown = |matrix: &Value| -> Vec<(String, bool)> {
        let columns = matrix["analyses"][0]["columns"].as_array().unwrap();
        let named = columns.iter().map(|c| {
            let label = c["field"]["label"].as_str().unwrap().to_string();
            (label, c["shown"].as_bool().unwrap())
        });
        named.collect()
    };
    let one = |argument, sources| {
        vec![
            ("Argument".to_string(), argument),
            ("Sources".to_string(), sources),
        ]
    };
    let (matrix, rows) = d.matrix(&["--column", "argument"]).await;
    assert_eq!(shown(&matrix), one(true, false));
    assert_eq!(rows[3]["readings"][0]["cells"].as_array().unwrap().len(), 1);
    let (matrix, _) = d.matrix(&["--without-column", "Argument"]).await;
    assert_eq!(shown(&matrix), one(false, true));

    // A slip is said, with what would be understood.
    for (more, says) in [
        (["--column", "Method"], "Argument, Sources"),
        (["--analysis", "Themes"], "projects matrix"),
        (["--reading", "0000"], "projects matrix"),
        (["--answer", "Sources/Use=Used"], "Only discussed"),
        (["--answer", "Used by the authors"], "equals sign"),
    ] {
        let words = ["projects", "matrix", PROJECT, more[0], more[1]];
        let why = d.cli(&words).await.unwrap_err();
        assert!(why.to_string().contains(says), "{more:?}: {why}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn both_files_say_the_same_and_name_what_the_jobs_own_files_name() {
    let mut d = Desk::new().await;
    let (_, record) = d.go_on(&[]).await;
    let sent = d.sent();
    let file = d.path("table.xlsx");
    d.done(&["projects", "export", "matrix", PROJECT, &file])
        .await;
    let (_, table) = d.csv("table.csv");
    assert_eq!(table.len(), 1 + 4, "a row for each document kept");
    assert_eq!(table[0][..2], ["document_id", "document"]);
    let ids: HashMap<&str, &str> = table[1..]
        .iter()
        .map(|row| (row[1].as_str(), row[0].as_str()))
        .collect();

    let file = d.path("evidence.xlsx");
    d.done(&["projects", "export", "evidence", PROJECT, &file])
        .await;
    let (_, evidence) = d.csv("evidence.csv");
    assert_eq!(evidence.len(), 1 + 2);
    let own: String = std::fs::read_dir(d.f.results())
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.to_string_lossy().ends_with(".quotations.csv"))
        .map(|p| std::fs::read_to_string(p).unwrap())
        .collect();
    let last_two =
        |row: &[String]| -> [String; 2] { row[row.len() - 2..].to_vec().try_into().unwrap() };
    assert_eq!(last_two(&evidence[0]), ["answer_id", "passage_id"]);
    let job: JobId = record.job_id;
    assert_eq!(d.shell.engine.job(job).unwrap().sources.len(), 4);
    for row in &evidence[1..] {
        assert_eq!(ids[row[1].as_str()], row[0], "joined by the document");
        // The job's own files know the answer and its passage so.
        for id in last_two(row) {
            assert!(!id.is_empty() && own.contains(&id), "{id} not in {own}");
        }
    }

    // The same documents through an export profile, and only those asked for.
    d.done(&["profiles", "new", "Keys"]).await;
    let file = d.path("profiled.json");
    d.done(&[
        "projects",
        "export",
        "matrix",
        PROJECT,
        &file,
        "--profile",
        "Keys",
        "--answer",
        "Sources/Use=Only discussed",
    ])
    .await;
    let written: Value =
        serde_json::from_str(&std::fs::read_to_string(d.path("profiled.json")).unwrap()).unwrap();
    let rows = written["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 1, "{written}");
    // A column that quotes nothing has no evidence to write.
    let file = d.path("none.xlsx");
    let words = [
        "projects", "export", "evidence", PROJECT, &file, "--column", "Argument",
    ];
    let refused = d.cli(&words).await.unwrap_err();
    assert_eq!(refused.code(), Code::Usage);
    assert!(!Path::new(&file).exists());
    assert_eq!(d.sent(), sent);
}

#[tokio::test(flavor = "multi_thread")]
async fn only_what_an_analysis_lacks_is_read() {
    let mut d = Desk::new().await;
    // None was read yet: all four kept.
    let (_, first) = d.go_on(&["--lacking"]).await;
    assert_eq!(titles_of(&first).len(), 4);
    assert_eq!(d.sent(), 4);

    // One the model refused, then one kept since.
    let (_, second) = d.go_on(&["--lacking"]).await;
    assert!(second.named);
    assert_eq!(titles_of(&second), ["refused"]);
    assert_eq!(d.sent(), 5);
    let counts = d.matrix(&[]).await.0["analyses"][0]["counts"].clone();
    assert_eq!((&counts["read"], &counts["failed"]), (&json!(4), &json!(0)));
    let more = [
        "projects",
        "continue",
        PROJECT,
        "--pipeline",
        PIPELINE,
        "--lacking",
    ];
    let (ended, lines) = printed(d.cli(&more)).await;
    assert_eq!((ended.unwrap(), lines.len()), (Code::Done, 0));

    // The prompt asks more now. The document read next is read by its new version, and the
    // table keeps what the first version answered of the others apart.
    d.write(
        "ask.md",
        "Read the article for its sources, and nothing else.",
    );
    let ask = d.path("ask.md");
    d.done(&["prompts", "edit", "Evidence", "--from", &ask])
        .await;
    let (shown, third) = d.go_on(&["--document", "open.txt"]).await;
    assert_eq!(shown["counts"]["named"], 1);
    assert_eq!(third.documents[0].decision, None);
    assert_eq!(third.documents[0].decided_by, Some(DecidedBy::Named));
    assert!(matches!(third.documents[0].outcome, Outcome::Reads { .. }));
    d.done(&["projects", "decide", PROJECT, "keep", "open.txt"])
        .await;
    let matrix = d.matrix(&[]).await.0;
    let analysis = &matrix["analyses"][0];
    assert_eq!(analysis["versions"].as_array().unwrap().len(), 2);
    assert_eq!(analysis["counts"]["earlier_version"], 4);
    assert_eq!(analysis["lacking"].as_array().unwrap().len(), 0);
    let sent = d.sent();
    let (_, fourth) = d.go_on(&["--lacking", "--outdated"]).await;
    assert_eq!(titles_of(&fourth).len(), 4);
    assert_eq!(d.sent(), sent + 4);
    // Read under both versions, and the answers of neither are lost: a reading has to be chosen,
    // or the kind that stands said.
    let matrix = d.matrix(&[]).await.0;
    let analysis = &matrix["analyses"][0];
    assert_eq!(analysis["counts"]["to_choose"], 4);
    let newest = analysis["kinds"][0]["id"].as_str().unwrap().to_string();
    let (matrix, _) = d.matrix(&["--reading", &newest]).await;
    assert_eq!(matrix["analyses"][0]["counts"]["read"], 5);
    assert_eq!(matrix["analyses"][0]["counts"]["earlier_version"], 0);
}

/// An article whose file is no longer the one that was read is said to have changed.
#[tokio::test(flavor = "multi_thread")]
async fn an_article_changed_since_is_told() {
    let mut d = Desk::new().await;
    d.go_on(&[]).await;
    assert!(d.titles(&["--state", "changed"]).await.is_empty());
    d.write("speaks.txt", "D’autres ont lu les registres de Kayes.");
    let (matrix, rows) = d.matrix(&["--state", "changed"]).await;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["title"], "speaks");
    assert_eq!(
        matrix["analyses"][0]["lacking"].as_array().unwrap().len(),
        2
    );
}

/// For a person: what is compared, then each document with what became of it, its answers and
/// their passages below when they are asked for.
#[tokio::test(flavor = "multi_thread")]
async fn it_is_said_in_words_too() {
    let mut d = Desk::new().await;
    d.go_on(&[]).await;
    let words = ["projects", "matrix", PROJECT, "--with-answers"];
    let (ended, lines) = written(d.said(&words, Out::default())).await;
    assert_eq!(ended.unwrap(), Code::Done);
    let text = lines.join("\n");
    for says in [
        "“Review”: the 4 document(s) kept, of 6 (4 kept, 1 set aside, 1 undecided)",
        "Evidence: 3 read, 1 could not be read; of those read, 3 to review",
        "column  Sources: 2 answer(s) (Use: Used by the authors 1, Only discussed 1)",
        "1 document(s) lack it, or changed since: `kalamu-cli projects continue \"Review\" \
         --pipeline \"Evidence\" --lacking` reads them",
        "“silent”, kept: read, to review",
        "    Argument: no answer",
        "      Archive: Registres de Saint-Louis · Use: Used by the authors",
        "        “dépouillé les registres de Saint-Louis”",
    ] {
        assert!(text.contains(says), "not said: {says}\n{text}");
    }
}
