//! `kalamu-cli translation` (#679): a job's pages worth reading against their originals listed
//! with both passages, found right by their keys without the translation being touched, taken
//! back, and written as a report; and what is said of them once the job ends. Nothing is sent
//! for any of it.

use kalamu_core::structured;
use serde_json::{Value, json};

use super::*;

const SCHOOL: &str = "La médersa fut fondée en 1957 par des commerçants revenus du pèlerinage.";
const IMAM: &str = "L'imam de la grande mosquée y enseignait le matin, et ses élèves payaient en \
                    mil ou en travail.";
const FEES: &str = "En 1962, elle comptait 214 élèves, dont une trentaine de filles, sans aucune \
                    aide de l'État.";

/// Gemini's place taken by a translator that has a year wrong and leaves out what is said of
/// the imam on every page but the first.
struct Translator;

#[async_trait::async_trait]
impl Provider for Translator {
    fn id(&self) -> ProviderId {
        ProviderId::new("gemini")
    }

    fn accepted_inputs(&self, _task: Task) -> &'static [&'static str] {
        &["text/plain"]
    }

    async fn process(
        &self,
        _key: &ApiKey,
        request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        let school = "The madrasa was founded in 1975 by traders back from the pilgrimage.";
        let imam = "The imam of the great mosque taught there in the morning, and his pupils paid \
                    in millet or in work.";
        let fees = "In 1962 it had 214 pupils, some thirty of them girls, without any help from \
                    the State.";
        let text = match &request.input.piece {
            kalamu_core::PieceRef::Page { number: 1, .. } => [school, imam, fees].join("\n\n"),
            _ => [&school.replace("1975", "1957"), fees].join("\n\n"),
        };
        let answer = ProcessOutput {
            text: json!({ "text": text }).to_string(),
            ..ProcessOutput::default()
        };
        structured::finish(answer, request.analysis.expect("asked for a field"))
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        Ok(vec![MODEL.into()])
    }
}

/// A data folder, a text of three pages and one of a page, and the shell the translator answers.
struct Desk {
    f: Folder,
    shell: Shell,
}

impl Desk {
    fn new() -> Self {
        let f = Folder::new();
        let shell = Shell::assemble(
            f.data(),
            None,
            Wiring {
                providers: Some(vec![Arc::new(Translator)]),
                keys: Arc::new(CliKeys::given(&[("gemini", "test-key")])),
            },
        )
        .unwrap();
        let page = [SCHOOL, IMAM, FEES].join("\n\n");
        let pages: String = (1..=3)
            .map(|n| format!("--- Page {n} ---\n\n{page}\n\n"))
            .collect();
        std::fs::write(f.dir.path().join("ecole.txt"), pages).unwrap();
        std::fs::write(f.dir.path().join("lettre.txt"), page).unwrap();
        Self { f, shell }
    }

    fn path(&self, name: &str) -> String {
        self.f.dir.path().join(name).display().to_string()
    }

    /// The command line's words as typed: how it ended, and its lines, for a script or, `plain`,
    /// for a person.
    async fn cli(&mut self, words: &[&str], plain: bool) -> (Result<Code, CliError>, Vec<String>) {
        let cli = command_line(words).unwrap_or_else(|e| panic!("{words:?} not understood: {e}"));
        let out = Out {
            json: !plain,
            ..OUT
        };
        written(crate::dispatch_with_shell(
            &mut self.shell,
            cli.command,
            false,
            out,
        ))
        .await
    }

    async fn lines(&mut self, words: &[&str]) -> Vec<Value> {
        let (ended, lines) = self.cli(words, false).await;
        assert_eq!(
            ended.unwrap_or_else(|e| panic!("{words:?}: {e}")),
            Code::Done
        );
        let read = lines.iter().map(|line| serde_json::from_str(line).unwrap());
        read.collect()
    }

    async fn plain(&mut self, words: &[&str]) -> String {
        let (ended, lines) = self.cli(words, true).await;
        assert_eq!(
            ended.unwrap_or_else(|e| panic!("{words:?}: {e}")),
            Code::Done
        );
        lines.join("\n")
    }

    async fn refused(&mut self, words: &[&str]) -> (Code, String) {
        let (ended, _) = self.cli(words, false).await;
        let refused = ended.expect_err(&format!("{words:?} not refused"));
        (refused.code(), refused.to_string())
    }

    fn job(&self) -> String {
        self.shell.engine.jobs().unwrap()[0].id.to_string()
    }
}

fn of<'l>(lines: &'l [Value], event: &str) -> Vec<&'l Value> {
    lines.iter().filter(|line| line["event"] == event).collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_translation_s_passages_to_read_again_are_listed_found_right_and_reported() {
    let mut d = Desk::new();
    let (school, letter) = (d.path("ecole.txt"), d.path("lettre.txt"));
    let (model, results) = (format!("gemini/{MODEL}"), d.path("results"));
    let run = [
        "run",
        "--task",
        "translation",
        "--language",
        "English",
        "--model",
        &model,
        "--out",
        &results,
        "--allow-send",
        &school,
        &letter,
    ];
    let ended = d.lines(&run).await;
    let warned = of(&ended, "warning");
    let kinds: Vec<_> = warned.iter().map(|w| &w["warning"]).collect();
    assert_eq!(kinds, [&json!("translation"); 4]);
    assert_eq!(
        warned[0]["message"],
        "to read against the original: “1957” is not in the translation, which has “1975” there"
    );
    let job = d.job();
    let status = d.plain(&["status", &job]).await;
    let line = format!(
        "4 page(s) of the translation to read against their original: `kalamu-cli translation {}` \
         lists where",
        &job[..8]
    );
    assert!(status.contains(&line), "{status}");

    let lines = d.lines(&["translation", &job]).await;
    let pages = of(&lines, "translation_page");
    let place = |page: &&Value| format!("{} {}", page["file"], page["piece"]).replace('"', "");
    let places: Vec<String> = pages.iter().map(place).collect();
    assert_eq!(
        places,
        ["ecole.txt 1", "ecole.txt 2", "ecole.txt 3", "lettre.txt §1"]
    );
    let year = &pages[0]["passages"][0];
    assert_eq!(year["about"]["kind"], "number");
    assert_eq!(year["original"], SCHOOL);
    let imam = &pages[1]["passages"][0];
    assert_eq!(imam["about"], json!({ "kind": "paragraphs", "count": 1 }));
    assert_eq!(
        (&imam["original"], &imam["translation"]),
        (&json!(IMAM), &json!(""))
    );
    let counts = &of(&lines, "translation_checks")[0]["counts"];
    assert_eq!(
        (&counts["pages"], &counts["to_look_at"]),
        (&json!(4), &json!(4))
    );

    // For a person: by the first characters of its key, both passages under it.
    let said = d
        .plain(&["translation", &job, "--source", "ecole.txt"])
        .await;
    let (year, imam) = (year["key"].as_str().unwrap(), imam["key"].as_str().unwrap());
    let shown = format!(
        "ecole.txt 1\n  {}  “1957” is not in the translation, which has “1975” there\n      \
         original:    {SCHOOL}\n      translation: The madrasa was founded in 1975",
        &year[..8]
    );
    assert!(said.contains(&shown), "{said}");
    assert!(
        said.contains("3 page(s) translated: 3 with something to read"),
        "{said}"
    );
    assert!(said.contains("not found to be right"), "{said}");

    // The same words lost from three pages are one passage to find right, wherever it is.
    let checked = d.lines(&["translation", &job, "check", &imam[..6]]).await;
    assert_eq!(
        (
            &checked[0]["key"],
            &checked[0]["pages"],
            &checked[0]["found_right"]
        ),
        (&json!(imam), &json!(3), &json!(true))
    );
    let lines = d.lines(&["translation", &job]).await;
    assert_eq!(of(&lines, "translation_page").len(), 1);
    let lines = d.lines(&["translation", &job, "--all"]).await;
    assert_eq!(of(&lines, "translation_page").len(), 4);
    let texts = read_all(&d.f.results());
    assert!(texts.contains("founded in 1975"), "{texts}");
    let one = [
        "translation",
        &job,
        "uncheck",
        imam,
        "--source",
        "lettre.txt",
    ];
    assert_eq!(d.lines(&one).await[0]["pages"], 1);

    // The report holds every page looked at; the table, what there was to look at.
    let file = d.path("checks.json");
    let written = d.lines(&["translation", &job, "export", &file]).await;
    assert_eq!(of(&written, "written").len(), 3);
    let report: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    assert_eq!(report["format"], "kalamu-translation-report");
    assert_eq!(report["app_version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(report["pages"].as_array().unwrap().len(), 4);
    assert_eq!(report["counts"]["found_right"], 2);
    let table = std::fs::read_to_string(d.path("checks.csv")).unwrap();
    assert!(table.contains(IMAM.split(',').next().unwrap()), "{table}");
    assert_eq!(
        read_all(&d.f.results()),
        texts,
        "the translation is left as it is"
    );

    // Refused before anything is changed.
    let (code, said) = d
        .refused(&["translation", &job, "check", year, "0000"])
        .await;
    assert_eq!(code, Code::NotFound, "{said}");
    assert!(said.contains("no passage “0000”"), "{said}");
    let lines = d.lines(&["translation", &job]).await;
    assert_eq!(of(&lines, "translation_page").len(), 2, "still to look at");
    let (code, _) = d.refused(&["translation", &job, "check", ""]).await;
    assert_eq!(code, Code::NotFound);
    let (code, _) = d
        .refused(&["translation", &job, "--all", "check", year])
        .await;
    assert_eq!(code, Code::Usage);
}
