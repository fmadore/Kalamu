//! The works a publication cites (#664), from the command line: the pages of its bibliography
//! looked for or given, and those alone sent; its references listed with what there is to check,
//! corrected by their keys without a call, and every document's written as one file, twice the
//! same; and what is refused before anything is made or sent.

use std::sync::Mutex;

use kalamu_core::{FieldKind, PieceRef, structured};
use serde_json::{Value, json};

use super::*;

/// Gemini's place taken by a model that reads the articles below, each page it is sent noted.
struct Reader {
    sent: Mutex<Vec<String>>,
}

/// A reference as the model reads it: its printed words, then the parts it fills.
type Entry = (&'static str, &'static [(&'static str, &'static str)]);

const TRAORE: Entry = (
    "Traoré, M. (2004). Le fleuve. Karthala.",
    &[
        ("kind_of_work", "Book"),
        ("authors", "Traoré, M."),
        ("date", "2004"),
        ("title", "Le fleuve"),
        ("publisher_or_institution", "Karthala"),
    ],
);
/// Cut by the page break after its title.
const DIALLO: Entry = (
    "Diallo, A. & S. Koné (2019). Archives et mémoire.",
    &[
        ("kind_of_work", "Journal article"),
        ("authors", "Diallo, A.;Koné, S."),
        ("date", "2019"),
        ("title", "Archives et mémoire"),
    ],
);
const ITS_REST: Entry = (
    "Revue des études locales, 12(2), 41–58.",
    &[
        ("published_in", "Revue des études locales"),
        ("volume", "12"),
        ("issue", "2"),
        ("pages", "41–58"),
    ],
);
/// Two references read as one, and a doubt of the model's.
const TWO: Entry = (
    "Sow, F. (2021). Femmes et savoirs. Karthala. Keïta, B. (1998). La route. L'Harmattan.",
    &[
        ("kind_of_work", "Book"),
        ("authors", "Sow, F.;Keïta, B."),
        ("date", "2021"),
        ("title", "Femmes et savoirs"),
        ("publisher_or_institution", "Karthala"),
        ("to_check", "Two works may be on this line."),
    ],
);
/// A running head, taken for a reference.
const HEAD: Entry = (
    "Études du Sahel, 14",
    &[("kind_of_work", "Other"), ("title", "Études du Sahel")],
);

fn read_on(file: &str, page: u32) -> (&'static [Entry], bool) {
    match (file, page) {
        ("article", 2) => (&[TRAORE, DIALLO], false),
        ("article", 3) => (&[ITS_REST, TWO, HEAD], true),
        ("letter", 2) => (&[TRAORE], false),
        _ => (&[], false),
    }
}

#[async_trait::async_trait]
impl Provider for Reader {
    fn id(&self) -> ProviderId {
        ProviderId::new("gemini")
    }

    fn accepted_inputs(&self, _task: Task) -> &'static [&'static str] {
        &["application/pdf", "text/plain", "audio/mpeg"]
    }

    async fn process(
        &self,
        _key: &ApiKey,
        request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        // A page is sent under its file's name and its own: `article-page-2.txt`.
        let file = request.input.file_name.split('-').next();
        let file = file.unwrap_or_default().to_string();
        let PieceRef::Page { number, .. } = request.input.piece else {
            panic!("read page by page: {:?}", request.input.piece);
        };
        self.sent.lock().unwrap().push(format!("{file} {number}"));
        let schema = request.analysis.expect("asked for fields");
        let (entries, continues) = read_on(&file, number);
        let mut answer = serde_json::Map::new();
        for field in &schema.fields {
            let said = match &field.kind {
                FieldKind::Entries { fields } => entries.iter().map(|e| row(e, fields)).collect(),
                FieldKind::Choice { .. } => json!(if continues { "yes" } else { "no" }),
                _ => json!([]),
            };
            answer.insert(field.key.clone(), said);
        }
        let answer = ProcessOutput {
            text: Value::Object(answer).to_string(),
            ..ProcessOutput::default()
        };
        structured::finish(answer, schema)
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        Ok(vec![MODEL.into()])
    }
}

fn row((printed, parts): &Entry, columns: &[kalamu_core::Field]) -> Value {
    let cell = |column: &kalamu_core::Field| {
        let said = parts.iter().find(|(key, _)| *key == column.key);
        let said = match column.key.as_str() {
            "reference_as_printed" => printed,
            _ => said.map_or("", |(_, value)| value),
        };
        let value = match column.kind {
            FieldKind::List { .. } => {
                json!(
                    said.split(';')
                        .filter(|s| !s.is_empty())
                        .collect::<Vec<_>>()
                )
            }
            _ => json!(said),
        };
        (column.key.clone(), value)
    };
    Value::Object(columns.iter().map(cell).collect())
}

/// A data folder, an article whose bibliography is on pages 2 and 3 of its text, the letter,
/// which is a scan, and the shell the reader answers.
struct Desk {
    f: Folder,
    reader: Arc<Reader>,
    shell: Shell,
}

impl Desk {
    fn new() -> Self {
        let f = Folder::new();
        let reader = Arc::new(Reader {
            sent: Mutex::default(),
        });
        let shell = Shell::assemble(
            f.data(),
            None,
            Wiring {
                providers: Some(vec![reader.clone()]),
                keys: Arc::new(CliKeys::given(&[("gemini", "test-key")])),
            },
        )
        .unwrap();
        let entry = |n: u32| format!("Auteur {n}, A. ({}). Titre {n}. Karthala.\n", 1990 + n);
        let list: String = (1..20).map(entry).collect();
        let text = format!(
            "--- Page 1 ---\nLe fleuve traverse la ville.\n--- Page 2 ---\nBibliographie\n{list}\
             --- Page 3 ---\n{list}--- Page 4 ---\nIndex\nfleuve, 12\n"
        );
        std::fs::write(f.dir.path().join("article.txt"), text).unwrap();
        Self { f, reader, shell }
    }

    fn path(&self, name: &str) -> String {
        self.f.dir.path().join(name).display().to_string()
    }

    fn sent(&self) -> Vec<String> {
        self.reader.sent.lock().unwrap().clone()
    }

    /// The command line's words as a script types them: how it ended, and its lines.
    async fn cli(&mut self, words: &[&str]) -> (Result<Code, CliError>, Vec<Value>) {
        let cli = command_line(words).unwrap_or_else(|e| panic!("{words:?} not understood: {e}"));
        printed(crate::dispatch_with_shell(
            &mut self.shell,
            cli.command,
            false,
            OUT,
        ))
        .await
    }

    /// The sentence a command is refused with, and its code.
    async fn refused(&mut self, words: &[&str]) -> (Code, String) {
        let (ended, _) = self.cli(words).await;
        let refused = ended.expect_err(&format!("{words:?} not refused"));
        (refused.code(), refused.to_string())
    }

    /// `run` on these files with the references' prompt.
    async fn run(&mut self, words: &[&str]) -> (Result<Code, CliError>, Vec<Value>) {
        let (model, out) = (format!("gemini/{MODEL}"), self.path("results"));
        let run = [
            "run",
            "--prompt",
            "references",
            "--model",
            &model,
            "--out",
            &out,
        ];
        self.cli(&[&run, words].concat()).await
    }

    /// The article and page 2 of the letter read, in one job: its id.
    async fn job(&mut self) -> String {
        let (article, letter) = (self.path("article.txt"), self.path("letter.pdf"));
        let words = [
            "--allow-send",
            "--bibliography-pages",
            "--pages",
            "letter.pdf=2",
            &article,
            &letter,
        ];
        let (ended, lines) = self.run(&words).await;
        assert_eq!(ended.unwrap(), Code::Done, "{lines:?}");
        self.shell.engine.jobs().unwrap()[0].id.to_string()
    }
}

/// The lines of one event.
fn of<'l>(lines: &'l [Value], event: &str) -> Vec<&'l Value> {
    lines.iter().filter(|line| line["event"] == event).collect()
}

fn keys(lines: &[Value]) -> Vec<&str> {
    let references = of(lines, "cited_reference");
    references
        .iter()
        .map(|line| line["key"].as_str().unwrap())
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn only_the_bibliography_s_pages_are_read_and_a_file_without_one_is_named() {
    let mut d = Desk::new();
    let (article, letter) = (d.path("article.txt"), d.path("letter.pdf"));
    // Neither read whole nor left out without a word: the letter is a scan with no text.
    let (ended, _) = d
        .run(&["--allow-send", "--bibliography-pages", &article, &letter])
        .await;
    let refused = ended.unwrap_err();
    assert_eq!(refused.code(), Code::Usage);
    let said = refused.to_string();
    assert!(said.contains("letter.pdf: it has no text"), "{said}");
    assert!(said.contains("--pages \"letter.pdf=24-31\""), "{said}");
    assert!(!said.contains("article.txt"), "{said}");
    assert!(d.shell.engine.jobs().unwrap().is_empty() && d.sent().is_empty());

    // Looked for and said before anything is made, for the researcher to look at.
    let (ended, lines) = d
        .run(&["--dry-run", "--bibliography-pages", &article])
        .await;
    assert_eq!(ended.unwrap(), Code::Done);
    let chosen = of(&lines, "pages_chosen");
    assert_eq!(chosen.len(), 1);
    assert_eq!(chosen[0]["pages"], "2-3");
    assert_eq!(chosen[0]["headings"], json!(["Bibliographie"]));
    assert!(d.sent().is_empty());

    let job = d.job().await;
    let mut sent = d.sent();
    sent.sort();
    assert_eq!(sent, ["article 2", "article 3", "letter 2"]);
    // Written beside the results as every job writes its own: BibTeX and a workbook, unasked.
    let written = |name: &str| d.f.results().join(name).exists();
    assert!(written("article.analysis.bib") && written("article.analysis.xlsx"));

    let (ended, lines) = d.cli(&["references", &job]).await;
    assert_eq!(ended.unwrap(), Code::Done);
    let documents = of(&lines, "bibliography");
    assert_eq!(documents.len(), 2);
    assert_eq!(documents[0]["file"], "article.txt");
    assert_eq!(documents[0]["counts"]["found"], 4);
    let all = &of(&lines, "bibliographies")[0]["counts"];
    assert_eq!((&all["found"], &all["to_check"]), (&json!(5), &json!(2)));
    // One work read over a page break, with both its pages; the same work cited by two
    // publications, twice.
    let references = of(&lines, "cited_reference");
    assert_eq!(references[1]["pages"], json!(["2", "3"]));
    assert_eq!(references[1]["parts"]["volume"], "12");
    assert_eq!(references[0]["parts"], references[4]["parts"]);
    assert_ne!(references[0]["key"], references[4]["key"]);

    let (_, lines) = d.cli(&["references", &job, "--to-check"]).await;
    let doubts = of(&lines, "cited_reference");
    assert_eq!(doubts.len(), 2);
    assert_eq!(doubts[0]["reasons"][0]["kind"], "said", "{}", doubts[0]);
    let (_, lines) = d.cli(&["references", &job, "--source", "letter.pdf"]).await;
    assert_eq!(keys(&lines).len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn references_are_corrected_by_their_keys_and_written_as_one_file() {
    let mut d = Desk::new();
    let job = d.job().await;
    let read = d.sent().len();
    let (_, lines) = d.cli(&["references", &job]).await;
    let given: Vec<String> = keys(&lines).into_iter().map(String::from).collect();
    let [traore, diallo, two, head, _] = given.as_slice() else {
        panic!("{given:?}");
    };
    let mut change = async |words: &[&str]| {
        let (ended, lines) = d.cli(&[&["references", &job], words].concat()).await;
        assert_eq!(
            ended.unwrap_or_else(|e| panic!("{words:?}: {e}")),
            Code::Done
        );
        lines
    };

    let said = change(&["set", traore, "title=Le fleuve Niger", "volume=2", "date="]).await;
    assert_eq!(keys(&said), [traore], "said once, as it is now");
    assert_eq!(said[0]["parts"]["title"], "Le fleuve Niger");
    assert_eq!(said[0]["corrected"], true);
    let said = change(&["put-back", traore, "date", "Volume"]).await;
    assert_eq!(said[0]["parts"]["date"], "2004");
    assert_eq!(said[0]["parts"]["volume"], "");
    assert_eq!(said[0]["parts"]["title"], "Le fleuve Niger");

    // Cut where the second begins, each value with the words that print it.
    let said = change(&["split", two, "--at", "Keïta, B. (1998)"]).await;
    let halves = keys(&said);
    assert_eq!((halves.len(), halves[0]), (2, two.as_str()));
    assert_eq!(said[1]["parts"]["authors"], json!(["Keïta, B."]));
    assert_eq!(said[0]["parts"]["authors"], json!(["Sow, F."]));
    let keita = halves[1].to_string();

    let said = change(&["leave-out", head]).await;
    assert_eq!(said[0]["included"], false);
    assert_eq!(change(&["leave-out", head]).await.len(), 0, "so already");
    let said = change(&["check", two, &keita]).await;
    assert!(
        said.iter()
            .all(|line| line["checked"] == true && line["to_check"] == false)
    );

    // A wrong continuation undone, then done again.
    let said = change(&["separate", diallo]).await;
    assert_eq!(said.len(), 2);
    let rest = keys(&said)[1].to_string();
    let said = change(&["join", &rest]).await;
    assert_eq!(said[0]["event"], "cited_reference_gone");
    assert_eq!(said[1]["pages"], json!(["2", "3"]));

    let printed = "Camara, L. (1953). L'enfant noir. Plon.";
    let said = change(&["add", printed, "--after", diallo]).await;
    let camara = keys(&said)[0].to_string();
    assert_eq!(said[0]["parts"]["printed"], printed);
    change(&[
        "set",
        &camara,
        "authors=Camara, L.",
        "kind=book",
        "title=L'enfant noir",
    ])
    .await;
    let said = change(&["add", "Index", "--page", "3", "--source", "article.txt"]).await;
    let index = keys(&said)[0].to_string();
    assert_eq!(change(&["remove", &index]).await.len(), 1);

    let (_, lines) = d.cli(&["references", &job]).await;
    let all = &of(&lines, "bibliographies")[0]["counts"];
    assert_eq!(
        (&all["found"], &all["included"], &all["left_out"]),
        (&json!(7), &json!(6), &json!(1)),
        "{all}"
    );

    // Every document's in one file, the table that has them all beside it; a table of the
    // researcher's own under the same name is kept.
    let folder = PathBuf::from(d.path("export"));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("works.csv"), "my notes").unwrap();
    let file = |name: &str| folder.join(name).display().to_string();
    let content = |name: &str| std::fs::read_to_string(folder.join(name)).unwrap();
    let mut first = Vec::new();
    for turn in 0..2 {
        for name in ["works.bib", "works.ris", "works.json"] {
            let (ended, lines) = d.cli(&["references", &job, "export", &file(name)]).await;
            assert_eq!(ended.unwrap(), Code::Done);
            let written = of(&lines, "references_written");
            assert_eq!(written[0]["counts"]["included"], 6);
            assert_eq!(written[0]["counts"]["left_out"], 1);
            let written = content(name);
            assert!(written.contains("Niger"), "{written}");
            assert!(!written.contains("Études du Sahel"), "{written}");
            match turn {
                0 => first.push(written),
                _ => assert!(first.contains(&written), "{name} written otherwise"),
            }
        }
    }
    assert_eq!(content("works.csv"), "my notes");
    let table = content("works (2).csv");
    assert_eq!(table.lines().count(), 8, "a row each, the one left out too");
    let (left, _) = head.split_once('.').unwrap();
    assert!(
        table.contains(left) && table.contains("article.txt"),
        "{table}"
    );
    assert_eq!(first[0].matches("\n@").count() + 1, 6, "{}", first[0]);

    // What the app's page of the job counts is what was listed here, document by document.
    let job = d.shell.engine.jobs().unwrap()[0].id;
    let job = d.shell.engine.job(job).unwrap();
    let listed: Vec<Value> = of(&lines, "bibliography")
        .iter()
        .map(|line| line["counts"].clone())
        .collect();
    let counted =
        kalamu_shell::bibliographies::counted(&d.shell.engine, &job, job.setups[0].id).unwrap();
    assert_eq!(
        counted.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
        job.sources.iter().map(|s| s.id).collect::<Vec<_>>(),
        "in the job's order"
    );
    let counted: Vec<Value> = counted.iter().map(|(_, counts)| json!(counts)).collect();
    assert_eq!(counted, listed);

    // The model's own answers are as they were, and nothing was sent again.
    assert_eq!(d.sent().len(), read);
    let left_in = d.shell.store.clone();
    let pieces = kalamu_core::JobStore::pieces(left_in.as_ref(), job.id).unwrap();
    let result = kalamu_core::JobStore::finished_result(left_in.as_ref(), &pieces[0]).unwrap();
    assert!(!result.unwrap().output.text.contains("Niger"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_mistyped_command_says_what_is_there_and_changes_nothing() {
    let mut d = Desk::new();
    let job = d.job().await;
    let (_, before) = d.cli(&["references", &job]).await;
    let given: Vec<String> = keys(&before).into_iter().map(String::from).collect();
    let (traore, diallo) = (given[0].as_str(), given[1].as_str());
    for (words, code, said) in [
        (
            vec!["check", "nobody2020"],
            Code::NotFound,
            "no reference “nobody2020”",
        ),
        (
            vec!["set", traore, "titre=Rien"],
            Code::Usage,
            "printed, kind, authors",
        ),
        (
            vec!["set", traore, "title"],
            Code::Usage,
            "a part and its value",
        ),
        (
            vec!["set", traore, "title=X", "kind=Poem"],
            Code::Usage,
            "Journal article",
        ),
        (
            vec!["set", diallo, "printed=X"],
            Code::Usage,
            "read in 2 pieces",
        ),
        (
            vec!["split", traore, "--at", "Nowhere"],
            Code::Usage,
            "“Traoré, M. (2004)",
        ),
        (vec!["separate", traore], Code::Usage, "one piece"),
        (vec!["join", traore], Code::Usage, "no reference before"),
        (vec!["remove", traore], Code::Usage, "leave this one out"),
        (vec!["add", "X", "--page", "2"], Code::Usage, "--source"),
        (vec!["export", "works.txt"], Code::Usage, ".bib (BibTeX)"),
        (
            vec!["--to-check", "check", traore],
            Code::Usage,
            "which references to list",
        ),
    ] {
        let words = [vec!["references", job.as_str()], words].concat();
        let (refused, why) = d.refused(&words).await;
        assert_eq!(refused, code, "{words:?}: {why}");
        assert!(why.contains(said), "{words:?}: {why}");
    }
    let (_, after) = d.cli(&["references", &job]).await;
    assert_eq!(before, after);
}

#[tokio::test(flavor = "multi_thread")]
async fn what_cannot_be_read_so_is_refused_before_anything_is_made_or_sent() {
    let mut d = Desk::new();
    let (article, letter) = (d.path("article.txt"), d.path("letter.pdf"));
    // Consent, asked last: what is wrong with the pages is said first.
    let (ended, _) = d.run(&["--pages", "2-3", &article]).await;
    assert_eq!(ended.unwrap_err().code(), Code::Consent);
    for (words, code, said) in [
        (vec!["--pages", "2-9", &letter], Code::Usage, "letter.pdf"),
        (vec!["--pages", "the end", &letter], Code::Usage, "the end"),
        (
            vec!["--pages", "1", "--pages", "2", &letter],
            Code::Usage,
            "3-5, 8",
        ),
        (
            vec!["--pages", "other.pdf=1", &letter],
            Code::NotFound,
            "other.pdf",
        ),
        (
            vec!["--pages", "1", "--bibliography-pages", &article],
            Code::Usage,
            "name the file",
        ),
    ] {
        let (ended, _) = d.run(&words).await;
        let refused = ended.expect_err(&format!("{words:?} not refused"));
        assert_eq!(refused.code(), code, "{words:?}: {refused}");
        assert!(refused.to_string().contains(said), "{words:?}: {refused}");
    }
    // An analysis that reads a file whole has no pages to choose, and none to look for.
    let model = format!("gemini/{MODEL}");
    let whole = ["run", "--task", "analysis", "--model", &model];
    for option in [vec!["--pages", "2"], vec!["--bibliography-pages"]] {
        let words = [whole.to_vec(), option, vec![&article]].concat();
        assert_eq!(d.refused(&words).await.0, Code::Usage, "{words:?}");
    }
    // Only a bibliography is written for a reference manager.
    let words = [whole.to_vec(), vec!["--format", "bibtex", &article]].concat();
    let (code, why) = d.refused(&words).await;
    assert_eq!(code, Code::Usage);
    assert!(why.contains("--prompt references"), "{why}");

    // Nor does it leave a project kept on this computer, whatever is agreed to.
    let projects = kalamu_projects::Projects::new(d.shell.store.clone(), d.shell.store.clone());
    let project = projects.create("Lectures", "").unwrap().id;
    let source = d
        .shell
        .engine
        .inspect(&[&article])
        .pop()
        .unwrap()
        .unwrap()
        .0;
    projects.add_documents(project, vec![source], None).unwrap();
    projects.set_kept_here(project, true).unwrap();
    let (ended, _) = d.run(&["--allow-send", "--pages", "2-3", &article]).await;
    assert_eq!(ended.unwrap_err().code(), Code::KeptHere);
    assert!(d.shell.engine.jobs().unwrap().is_empty() && d.sent().is_empty());
}

/// A folder read again for what is new in it is not held up by an article without a
/// bibliography: that one is said, and left out.
#[tokio::test(flavor = "multi_thread")]
async fn a_new_file_with_no_bibliography_keeps_no_other_from_being_read() {
    let mut d = Desk::new();
    let model = format!("gemini/{MODEL}");
    let new = [
        "pipelines",
        "new",
        "--name",
        "Citations",
        "--prompt",
        "references",
        "--model",
        &model,
        "--out",
    ];
    let results = d.path("results");
    let (made, _) = d.cli(&[&new[..], &[&results]].concat()).await;
    assert_eq!(made.unwrap(), Code::Done);
    let folder = PathBuf::from(d.path("articles"));
    std::fs::create_dir_all(&folder).unwrap();
    for name in ["article.txt", "letter.pdf"] {
        std::fs::copy(d.path(name), folder.join(name)).unwrap();
    }
    let folder = folder.display().to_string();
    let run = [
        "run",
        "-p",
        "Citations",
        "--only-new",
        "--bibliography-pages",
        "--allow-send",
        &folder,
    ];
    let (ended, lines) = d.cli(&run).await;
    assert_eq!(ended.unwrap(), Code::Unfinished);
    let left = of(&lines, "not_read");
    assert_eq!(left.len(), 1);
    assert_eq!(left[0]["file"], "letter.pdf");
    assert_eq!(d.sent(), ["article 2", "article 3"]);
}

/// What a person reads: each reference by its key, with its pages, its words as printed and why
/// it is to be looked at; what a correction made of it; and what a file could not hold.
#[tokio::test(flavor = "multi_thread")]
async fn a_person_reads_each_reference_with_what_there_is_to_check() {
    let mut d = Desk::new();
    let job = d.job().await;
    let export = d.path("works.ris");
    let mut said = async |words: &[&str]| {
        let words = [&["references", job.as_str()], words].concat();
        let cli = command_line(&words).unwrap_or_else(|e| panic!("{e}"));
        let work = crate::dispatch_with_shell(&mut d.shell, cli.command, false, Out::default());
        let (ended, lines) = written(work).await;
        assert_eq!(ended.unwrap(), Code::Done);
        lines
    };
    let list = said(&[]).await;
    assert_eq!(
        list[..5],
        [
            "article.txt: 4 reference(s), 2 to check",
            "  traore2004fleuve.1  (page 2)  Traoré, M. (2004). Le fleuve. Karthala.",
            "  diallo2019archives.1  (pages 2, 3)  Diallo, A. & S. Koné (2019). Archives et \
             mémoire. Revue des études locales, 12(2), 41–58.",
            "  sow2021femmes.1  (page 3)  Sow, F. (2021). Femmes et savoirs. Karthala. Keïta, B. \
             (1998). La route. L'Harmattan.\n      to check: the model says: Two works may be on \
             this line; may be several references read as one",
            "  etudes.1  (page 3)  Études du Sahel, 14\n      to check: kind of work not known; \
             Date: missing",
        ]
    );
    assert_eq!(
        list.last().unwrap(),
        "2 document(s): 5 reference(s), 2 to check"
    );
    let words = [
        "set",
        "TRAORE2004fleuve.1",
        "title=Le fleuve Niger",
        "publisher=",
    ];
    assert_eq!(
        said(&words).await,
        [
            "changed: traore2004fleuve.1  (page 2, corrected)  Traoré, M. (2004). Le fleuve. \
             Karthala.\n      as corrected: Title: Le fleuve Niger; Publisher or institution: none"
        ]
    );
    let words = ["leave-out", "etudes.1"];
    assert_eq!(
        said(&words).await,
        ["changed: etudes.1  (page 3, left out)  Études du Sahel, 14"]
    );
    let rest = said(&["separate", "diallo2019archives.1"]).await;
    assert!(
        rest[1].starts_with("changed: ref.1  (page 3)  Revue"),
        "{rest:?}"
    );
    let back = said(&["join", "ref.1"]).await;
    assert_eq!(back[0], "ref.1: joined to the one before");
    said(&["separate", "diallo2019archives.1"]).await;
    let export = said(&["export", &export]).await;
    assert_eq!(
        export.len(),
        5,
        "three files, the count and the losses: {export:?}"
    );
    assert_eq!(
        export[3],
        "5 in the file, of 6 reference(s), 1 left out, 3 to check, 1 corrected"
    );
    assert!(
        export[4].contains("the table beside it does: 1 of no kind"),
        "{}",
        export[4]
    );
}
