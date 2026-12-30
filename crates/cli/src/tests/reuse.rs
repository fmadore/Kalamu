//! `kalamu-cli projects reuse` on a project whose two newspapers and letter a stand-in read: a
//! reprint is found, said to be one, known again from the other side and after a correction, and
//! written as a table; nothing is sent for it.

use serde_json::{Value, json};

use super::project_search::code;
use super::*;

const ARTICLE: &str = "The minister received a delegation of the Muslim community on Tuesday, \
    come to speak of the pilgrimage. The talks were about the cost of the journey, which the \
    community finds too high, and about the lodging of the pilgrims in the holy cities.";

/// Reads each page as the words of the newspaper its file is named after.
struct Press {
    calls: AtomicU32,
}

#[async_trait::async_trait]
impl Provider for Press {
    fn id(&self) -> ProviderId {
        ProviderId::new("gemini")
    }

    fn accepted_inputs(&self, _task: Task) -> &'static [&'static str] {
        &["application/pdf"]
    }

    async fn process(
        &self,
        _key: &ApiKey,
        request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        // A page is sent as `daily-p1-1.pdf`.
        let text = match request.input.file_name.split('-').next() {
            Some("daily") => format!("The Daily. {ARTICLE} They leave on the first of August."),
            Some("weekly") => format!("Last week. {}", ARTICLE.replace("Tuesday", "Thursday")),
            _ => "Dear friend, the millet harvest looks good after two years of drought.".into(),
        };
        Ok(ProcessOutput {
            text,
            ..ProcessOutput::default()
        })
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        Ok(vec![MODEL.into()])
    }
}

async fn run(shell: &Shell, args: &[&str], out: Out) -> Result<Code, CliError> {
    let cli = command_line(["projects"].iter().chain(args)).unwrap();
    let crate::Command::Projects(asked) = cli.command else {
        panic!("not a projects command");
    };
    crate::projects::dispatch(shell, asked, out)
}

/// How a command ended and the `--json` lines it printed.
async fn asked(shell: &Shell, args: &[&str]) -> (Code, Vec<Value>) {
    let json = Out {
        json: true,
        said: false,
    };
    let (ended, lines) = printed(run(shell, args, json)).await;
    (ended.unwrap(), lines)
}

/// What a person reads.
async fn read_as(shell: &Shell, args: &[&str]) -> String {
    let (ended, lines) = written(run(shell, args, Out::default())).await;
    assert_eq!(ended.unwrap(), Code::Done);
    lines.join("\n")
}

#[tokio::test(flavor = "multi_thread")]
async fn a_reprint_is_found_decided_and_written_as_a_table() {
    let f = Folder::new();
    f.agree_in_settings();
    let press = Arc::new(Press {
        calls: AtomicU32::new(0),
    });
    let shell = Shell::assemble(
        f.data(),
        None,
        Wiring {
            providers: Some(vec![press.clone()]),
            keys: Arc::new(CliKeys::given(&[("gemini", "k")])),
        },
    )
    .unwrap();
    let folder = f.dir.path();
    let files = ["daily.pdf", "weekly.pdf", "letter.pdf"].map(|name| folder.join(name));
    for (n, file) in files.iter().enumerate() {
        // Each of its own size: two files with the same bytes are read once.
        let page = kalamu_media::sample_pdf(&[(595.0, 842.0 + n as f32)], false);
        std::fs::write(file, page).unwrap();
    }
    let mut run = f.run(true, None);
    run.files = files.to_vec();
    assert_eq!(commands::run(&shell, run, OUT).await.unwrap(), Code::Done);
    let job = shell.engine.jobs().unwrap()[0].id.to_string();
    for args in [
        &["new", "Press"][..],
        &["link", "press", &job],
        &["describe", "press", "daily", "--set", "date=4 August 1987"],
        &[
            "describe",
            "press",
            "weekly",
            "--set",
            "date=11 August 1987",
        ],
    ] {
        assert_eq!(code(&shell, args), Code::Done, "{args:?}");
    }
    let read = press.calls.load(Ordering::SeqCst);

    let find = ["reuse", "press", "find", "daily"];
    let table = folder.join("shared.xlsx").display().to_string();
    let (ended, lines) = asked(&shell, &[&find[..], &["--export", &table]].concat()).await;
    assert_eq!(ended, Code::Done);
    let [passage, done, ..] = lines.as_slice() else {
        panic!("one passage, then the count: {lines:?}");
    };
    assert_eq!(passage["event"], "reuse_passage");
    let passage = &passage["passage"];
    assert_eq!(passage["other"]["title"], "weekly");
    assert_eq!(
        (&passage["shared"], &passage["mark"]),
        (&json!(42), &Value::Null)
    );
    let differs = &passage["stretches"][1];
    assert_eq!(
        (differs["own"].as_str(), differs["other"].as_str()),
        (Some("Tuesday, "), Some("Thursday, "))
    );
    assert_eq!((&done["found"], &done["least"]), (&json!(1), &json!(25)));
    assert_eq!(done["coverage"]["read"], 3);
    let csv = std::fs::read_to_string(folder.join("shared.csv")).unwrap();
    assert!(
        csv.contains("daily,") && csv.contains("11 August 1987"),
        "{csv}"
    );

    // Said once under its code, and known from the other side.
    let id = passage["id"].as_str().unwrap().to_string();
    let decide = ["reuse", "press", "decide", "daily", &id, "likely-reuse"];
    let (ended, lines) = asked(&shell, &[&decide[..], &["--note", "a week later"]].concat()).await;
    assert_eq!(
        (ended, &lines[0]["event"]),
        (Code::Done, &json!("reuse_decided"))
    );
    let (_, lines) = asked(&shell, &["reuse", "press", "find", "weekly"]).await;
    let mark = &lines[0]["passage"]["mark"];
    assert_eq!(
        (&mark["verdict"], &mark["changed"], &mark["note"]),
        (
            &json!("likely_reuse"),
            &json!(false),
            &json!("a week later")
        )
    );
    let decisions = folder.join("decisions.xlsx").display().to_string();
    let list = ["reuse", "press", "decisions", "--export", &decisions];
    let (_, lines) = asked(&shell, &list).await;
    assert_eq!(lines[0]["decided"]["own"]["title"], "daily");
    assert_eq!(
        (&lines[1]["decisions"], &lines[1]["changed"]),
        (&json!(1), &json!(0))
    );
    let csv = std::fs::read_to_string(folder.join("decisions.csv")).unwrap();
    assert!(csv.contains(",likely reuse,"), "{csv}");
    let said = read_as(&shell, &find).await;
    for part in [
        "weekly (11 August 1987), at 1: 42 words the same, 1 nearly",
        "80 % of the 52 words looked for, at 1 here; 93 % of its own 45",
        "“Tuesday,” → “Thursday,”",
        "(a week later)",
        "1 passage(s) of 25 words or more shared with 1 other document(s)",
    ] {
        assert!(said.contains(part), "{part}\n{said}");
    }
    let said = read_as(&shell, &["reuse", "press", "decisions"]).await;
    assert!(
        said.contains("daily, at 1, and weekly, at 1: 42 words the same"),
        "{said}"
    );

    // Taken back, and what cannot be asked.
    let clear = ["reuse", "press", "decide", "daily", &id, "clear"];
    assert_eq!(code(&shell, &clear), Code::Done);
    let (_, lines) = asked(&shell, &["reuse", "press", "decisions"]).await;
    assert_eq!(lines[0]["event"], "reuse_decisions_done");
    let unknown = [
        "reuse",
        "press",
        "decide",
        "daily",
        "ffffffffffff",
        "unrelated",
    ];
    assert_eq!(code(&shell, &unknown), Code::NotFound);
    let with = |options: &[&str]| code(&shell, &[&find[..], options].concat());
    assert_eq!(with(&["--from", "last summer"]), Code::Usage);
    assert_eq!(with(&["--passage", "millet harvest"]), Code::Usage);
    let (_, lines) = asked(&shell, &[&find[..], &["--to", "5 August 1987"]].concat()).await;
    assert_eq!(
        (&lines[0]["found"], &lines[0]["coverage"]["undated"]),
        (&json!(0), &json!(1))
    );
    assert_eq!(press.calls.load(Ordering::SeqCst), read, "nothing is sent");
}
