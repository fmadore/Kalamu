//! Files named in a list (`--files-from`), and files read for a project in one command
//! (`--project` with files, `--make-project`): the job tied to the project, its documents titled
//! as the list says or by a readable name, and nothing made when the work is refused.

use kalamu_projects::Projects;
use serde_json::Value;

use super::*;
use crate::projects::chosen::{FromProject, Goes};

/// The data folder of [`Folder`], and a folder of press articles, named as their addresses are.
struct Desk {
    folder: Folder,
    shell: Shell,
}

const DJIBO: &str = "burkina-faso-une-attaque-a-djibo.pdf";
const IMAMS: &str = "2024-05-12-niger-les-imams-appellent-au-calme.pdf";

impl Desk {
    fn new() -> Self {
        let folder = Folder::new();
        folder.agree_in_settings();
        let shell = folder.shell();
        let desk = Self { folder, shell };
        std::fs::create_dir_all(desk.path("press")).unwrap();
        for (pages, name) in [(1, DJIBO), (2, IMAMS), (3, "other.pdf")] {
            let pdf = kalamu_media::sample_pdf(&vec![(595.0, 842.0); pages], false);
            std::fs::write(desk.path("press").join(name), pdf).unwrap();
        }
        desk
    }

    fn path(&self, name: &str) -> PathBuf {
        self.folder.dir.path().join(name)
    }

    fn article(&self, name: &str) -> String {
        self.path("press").join(name).display().to_string()
    }

    /// A list of so many lines, in a file of that name.
    fn list(&self, name: &str, lines: &[String]) -> String {
        std::fs::write(self.path(name), lines.join("\r\n")).unwrap();
        self.path(name).display().to_string()
    }

    async fn run(&mut self, words: &[&str]) -> (Result<Code, CliError>, Vec<Value>) {
        let cli = command_line(words).unwrap_or_else(|e| panic!("{words:?}: {e}"));
        printed(crate::dispatch_with_shell(
            &mut self.shell,
            cli.command,
            false,
            OUT,
        ))
        .await
    }

    async fn done(&mut self, words: &[&str]) -> Vec<Value> {
        let (ended, lines) = self.run(words).await;
        assert_eq!(ended.unwrap(), Code::Done, "{words:?}");
        lines
    }

    fn projects(&self) -> Projects {
        Projects::new(self.shell.store.clone(), self.shell.store.clone())
    }

    /// The projects' names, and the only one's documents: their titles and their files.
    fn kept(&self) -> (Vec<String>, Vec<(String, String)>) {
        let all = self.projects().list().unwrap();
        let documents = match all.as_slice() {
            [one] => self
                .projects()
                .project_documents(one.project.id)
                .unwrap()
                .into_iter()
                .map(|d| (d.title, d.source.file_name))
                .collect(),
            _ => Vec::new(),
        };
        (all.into_iter().map(|s| s.project.name).collect(), documents)
    }
}

fn event<'a>(lines: &'a [Value], event: &str) -> &'a Value {
    let found = lines.iter().find(|line| line["event"] == event);
    found.unwrap_or_else(|| panic!("no {event}: {lines:?}"))
}

fn documents(titles: &[(&str, &str)]) -> Vec<(String, String)> {
    let owned = |(title, file): &(&str, &str)| (title.to_string(), file.to_string());
    titles.iter().map(owned).collect()
}

/// One command where three were needed: the project made, the job tied to it, its documents
/// titled; the same command again finds the project and its documents.
#[tokio::test(flavor = "multi_thread")]
async fn a_list_of_files_is_read_for_a_project_made_on_the_way() {
    let mut d = Desk::new();
    let list = d.list(
        "new-articles.txt",
        &[
            format!("{}\tUne attaque à Djibo", d.article(DJIBO)),
            String::new(),
            format!("\"{}\"", d.article(IMAMS)),
        ],
    );
    let results = d.folder.results().display().to_string();
    let run = [
        "run",
        "-p",
        "letters",
        "--files-from",
        &list,
        "--project",
        "Press",
        "--make-project",
        "--collection",
        "May 2024",
        "--out",
        &results,
    ];

    // Only looked at, nothing is made.
    let mut dry = run.to_vec();
    dry.push("--dry-run");
    let lines = d.done(&dry).await;
    assert!(lines.iter().all(|l| l["event"] != "project"), "{lines:?}");
    assert_eq!(d.kept(), (Vec::new(), Vec::new()));

    let lines = d.done(&run).await;
    assert_eq!(event(&lines, "project")["project"]["name"], "Press");
    assert_eq!(event(&lines, "job_created")["files"], 2);
    let tied = event(&lines, "tied");
    assert_eq!(tied["documents"].as_array().unwrap().len(), 2);
    assert!(tied["collection"].is_string());
    let titled = event(&lines, "titled")["documents"].as_array().unwrap();
    assert_eq!(titled.len(), 1);
    assert_eq!(titled[0]["title"], "Une attaque à Djibo");
    let kept = documents(&[
        ("Une attaque à Djibo", DJIBO),
        ("2024-05-12 Niger les imams appellent au calme", IMAMS),
    ]);
    assert_eq!(d.kept(), (vec!["Press".into()], kept.clone()));
    // Said in the results already written as well.
    assert!(read_all(&d.folder.results()).contains("Une attaque à Djibo"));

    let lines = d.done(&run).await;
    assert!(lines.iter().all(|l| l["event"] != "project"), "{lines:?}");
    assert_eq!(d.kept(), (vec!["Press".into()], kept));

    // A collection of a project already there is made as well.
    let mut other = run;
    other[9] = "June 2024";
    d.done(&other).await;
    let project = d.projects().list().unwrap()[0].project.id;
    let view = d.projects().view(project).unwrap();
    let names: Vec<_> = view
        .collections
        .iter()
        .map(|c| &c.collection.name)
        .collect();
    assert_eq!(names, ["June 2024", "May 2024"]);
    // Both hold the documents, which were in the project before the second was made.
    let held: Vec<_> = view.documents.iter().map(|d| d.collections.len()).collect();
    assert_eq!(held, [2, 2]);
}

/// A project misspelt is not made, and neither is one whose work is refused.
#[tokio::test(flavor = "multi_thread")]
async fn a_project_is_made_only_when_asked_and_only_for_work_that_starts() {
    let mut d = Desk::new();
    let article = d.article(DJIBO);
    let (ended, _) = d
        .run(&["run", "-p", "letters", &article, "--project", "Press"])
        .await;
    let refused = ended.unwrap_err();
    assert_eq!(refused.code(), Code::NotFound);
    assert!(refused.to_string().contains("--make-project"), "{refused}");

    // No consent: refused before the project is made.
    std::fs::write(d.folder.data().join("settings.json"), "{}").unwrap();
    d.shell = d.folder.shell();
    let make = [
        "run",
        "-p",
        "letters",
        &article,
        "--project",
        "Press",
        "--make-project",
    ];
    let (ended, _) = d.run(&make).await;
    assert_eq!(ended.unwrap_err().code(), Code::Consent);
    assert_eq!(d.kept().0, Vec::<String>::new());
    assert_eq!(d.folder.calls(), 0);

    // Refused once it is made: it goes, while one that was there stays.
    let asked = FromProject {
        project: Some("Press".into()),
        make_project: true,
        ..FromProject::default()
    };
    let place = |d: &Desk| {
        Goes::to(&d.shell, &asked)
            .unwrap()
            .made(&d.shell, OUT)
            .unwrap()
    };
    let made = place(&d);
    assert_eq!(d.kept().0, ["Press"]);
    let there = place(&d);
    there.take_back(&d.shell, OUT);
    assert_eq!(d.kept().0, ["Press"]);
    // A collection made for it goes too, from a project that stays.
    let collected = |name: &str| FromProject {
        collection: Some(name.into()),
        ..asked.clone()
    };
    let collections = |d: &Desk| {
        let project = d.projects().list().unwrap()[0].project.id;
        d.projects().view(project).unwrap().collections.len()
    };
    let goes = Goes::to(&d.shell, &collected("May 2024")).unwrap();
    let in_collection = goes.made(&d.shell, OUT).unwrap();
    assert_eq!(collections(&d), 1);
    let ((), said) = printed(async { in_collection.take_back(&d.shell, OUT) }).await;
    assert_eq!(
        event(&said, "deleted")["collection"],
        serde_json::json!(in_collection.collection)
    );
    assert_eq!((d.kept().0, collections(&d)), (vec!["Press".into()], 0));
    let ((), said) = printed(async { made.take_back(&d.shell, OUT) }).await;
    assert_eq!(
        event(&said, "deleted")["project"],
        serde_json::json!(made.project)
    );
    assert_eq!(d.kept().0, Vec::<String>::new());

    // A name left empty by a script is refused before anything is made.
    d.folder.agree_in_settings();
    d.shell = d.folder.shell();
    for (named, empty) in [("Press", "  "), ("", "May 2024")] {
        let mut run = make.to_vec();
        run[5] = named;
        run.extend(["--collection", empty]);
        let (ended, _) = d.run(&run).await;
        assert_eq!(ended.unwrap_err().code(), Code::Usage, "{run:?}");
        assert_eq!(d.kept().0, Vec::<String>::new());
    }

    // It reads the files named: with none, there is nothing to make it of.
    let (ended, _) = d
        .run(&[
            "run",
            "-p",
            "letters",
            "--project",
            "Press",
            "--make-project",
        ])
        .await;
    assert_eq!(ended.unwrap_err().code(), Code::Usage);
}

/// A project kept on this computer is given no file for work that would send it: refused before
/// anything is added.
#[tokio::test(flavor = "multi_thread")]
async fn a_project_kept_here_takes_no_file_for_work_that_leaves() {
    let mut d = Desk::new();
    d.done(&["projects", "new", "Press"]).await;
    d.done(&["projects", "keep", "press"]).await;
    let article = d.article(DJIBO);
    for more in [None, Some("--dry-run")] {
        let mut run = vec!["run", "-p", "letters", &article, "--project", "press"];
        run.extend(more);
        let (ended, _) = d.run(&run).await;
        assert_eq!(ended.unwrap_err().code(), Code::KeptHere, "{run:?}");
    }
    assert_eq!(d.kept(), (vec!["Press".into()], Vec::new()));
    assert!(d.shell.engine.jobs().unwrap().is_empty());
    assert_eq!(d.folder.calls(), 0);
}

/// Every file of a list that is not there is named at once, and nothing is read.
#[tokio::test(flavor = "multi_thread")]
async fn the_files_of_a_list_that_are_gone_are_named_together() {
    let mut d = Desk::new();
    let gone: Vec<String> = (1..=12)
        .map(|n| d.article(&format!("gone-{n:02}.pdf")))
        .collect();
    let mut lines = vec![d.article(DJIBO)];
    lines.extend(gone);
    let list = d.list("list.txt", &lines);
    for command in [
        vec!["run", "-p", "letters", "--files-from", &list],
        vec!["projects", "add", "press", "--files-from", &list],
        vec!["transcripts", "check", "--files-from", &list],
    ] {
        if command[0] == "projects" {
            d.done(&["projects", "new", "Press"]).await;
        }
        let (ended, _) = d.run(&command).await;
        let refused = ended.unwrap_err();
        assert_eq!(refused.code(), Code::NotFound, "{command:?}");
        let said = refused.to_string();
        assert!(said.starts_with("12 files cannot be found:"), "{said}");
        assert!(
            said.contains("gone-01.pdf") && said.contains("gone-10.pdf"),
            "{said}"
        );
        assert!(
            !said.contains("gone-11.pdf") && said.ends_with("and 2 more"),
            "{said}"
        );
    }
    assert_eq!(d.kept(), (vec!["Press".into()], Vec::new()));
}

/// Added to a project, the documents take the list's titles; one the researcher named keeps its
/// name. A job made without a pipeline is named after the list.
#[tokio::test(flavor = "multi_thread")]
async fn a_list_names_a_project_s_documents_and_the_job_that_reads_them() {
    let mut d = Desk::new();
    d.done(&["projects", "new", "Press"]).await;
    let list = d.list(
        "kept in May.txt",
        &[
            format!("{}\tA first title", d.article(DJIBO)),
            format!("{}\tAn imams' call", d.article(IMAMS)),
        ],
    );
    let other = d.article("other.pdf");
    let add = ["projects", "add", "press", &other, "--files-from", &list];
    let lines = d.done(&add).await;
    assert_eq!(
        event(&lines, "titled")["documents"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    // Named by its file, its extension left out, whatever it is called now.
    let stem = DJIBO.trim_end_matches(".pdf");
    let rename = ["projects", "rename-document", "press", stem, "My own title"];
    d.done(&rename).await;
    let list = d.list(
        "kept in May.txt",
        &[
            format!("{}\tAnother title", d.article(DJIBO)),
            d.article(IMAMS),
        ],
    );
    let lines = d
        .done(&["projects", "add", "press", "--files-from", &list])
        .await;
    assert_eq!(event(&lines, "titled")["documents"], serde_json::json!([]));
    let kept = documents(&[
        ("other", "other.pdf"),
        ("My own title", DJIBO),
        ("An imams' call", IMAMS),
    ]);
    assert_eq!(d.kept().1, kept);

    let results = d.folder.results().display().to_string();
    let run = [
        "run",
        "--task",
        "text-extraction",
        "--model",
        MODEL,
        "--files-from",
        &list,
        "--out",
        &results,
    ];
    let lines = d.done(&run).await;
    assert_eq!(event(&lines, "job_created")["name"], "kept in May");
}

/// A list is read as any text a researcher gives: as Windows PowerShell writes one, or Excel on a
/// Mac, whose lines end in a carriage return alone.
#[tokio::test(flavor = "multi_thread")]
async fn a_list_is_read_in_the_encodings_and_line_ends_programs_write() {
    let mut d = Desk::new();
    let lines = [
        format!("{}\tUne attaque à Djibo", d.article(DJIBO)),
        d.article(IMAMS),
    ];
    let of = |ends: &str| lines.join(ends);
    let mut utf16 = vec![0xFF, 0xFE];
    utf16.extend(of("\r\n").encode_utf16().flat_map(u16::to_le_bytes));
    let windows: Vec<u8> = of("\n").chars().map(|c| c as u8).collect();
    for (name, bytes) in [
        ("powershell", utf16),
        ("windows-1252", windows),
        ("mac", of("\r").into_bytes()),
        ("marked", format!("\u{feff}{}", of("\n")).into_bytes()),
    ] {
        let list = d.path(name);
        std::fs::write(&list, bytes).unwrap();
        d.done(&["projects", "new", name]).await;
        let list = list.display().to_string();
        d.done(&["projects", "add", name, "--files-from", &list])
            .await;
        assert_eq!(
            d.kept().1,
            documents(&[
                ("Une attaque à Djibo", DJIBO),
                ("2024-05-12 Niger les imams appellent au calme", IMAMS),
            ]),
            "{name}"
        );
        d.done(&["projects", "delete", name]).await;
    }
}

/// The titles of a list go to a project's documents: without a project, that is said rather than
/// the titles dropped in silence.
#[tokio::test(flavor = "multi_thread")]
async fn a_list_s_titles_without_a_project_are_said_to_need_one() {
    let mut d = Desk::new();
    let subtitles = d.path("interview.srt");
    std::fs::write(
        &subtitles,
        "1\n00:00:01,000 --> 00:00:02,000\nOù êtes-vous né ?\n",
    )
    .unwrap();
    let articles = d.list("a.txt", &[format!("{}\tA title", d.article(DJIBO))]);
    let interviews = d.list("b.txt", &[format!("{}\tA title", subtitles.display())]);
    let results = d.folder.results().display().to_string();
    let run = [
        "run",
        "-p",
        "letters",
        "--files-from",
        &articles,
        "--out",
        &results,
    ];
    let import = ["transcripts", "import", "--files-from", &interviews];
    for words in [run.as_slice(), import.as_slice()] {
        let cli = command_line(words).unwrap();
        let ran = crate::dispatch_with_shell(&mut d.shell, cli.command, false, Out::default());
        let (ended, said) = written(ran).await;
        assert_eq!(ended.unwrap(), Code::Done);
        let needs =
            "The list's titles are given to a project's documents: name one with --project.";
        assert!(said.iter().any(|line| line == needs), "{words:?}: {said:?}");
    }
}

/// A document is named by its title or its whole file's name first: another whose file's name
/// begins the same is not in the way.
#[tokio::test(flavor = "multi_thread")]
async fn a_title_comes_before_a_file_s_name_without_its_extension() {
    let mut d = Desk::new();
    d.done(&["projects", "new", "Press"]).await;
    let (djibo, other) = (d.article(DJIBO), d.article("other.pdf"));
    d.done(&["projects", "add", "press", &djibo, &other]).await;
    // The first now has the title the second's file would give it.
    for (named, title) in [("other", "A map"), (DJIBO, "other")] {
        d.done(&["projects", "rename-document", "press", named, title])
            .await;
    }
    d.done(&["projects", "rename-document", "press", "other", "Djibo"])
        .await;
    let kept = documents(&[("Djibo", DJIBO), ("A map", "other.pdf")]);
    assert_eq!(d.kept().1, kept);
    // None has it for a title any more: the file it is the name of, without its extension.
    d.done(&["projects", "rename-document", "press", "other", "Niger"])
        .await;
    assert_eq!(d.kept().1[1].0, "Niger");
}

/// A file typed through the folder above, beside its folder with the last separator a shell adds to
/// one it completes, is one file: it is read, and paid, once.
#[tokio::test(flavor = "multi_thread")]
async fn a_file_named_in_two_ways_is_read_once() {
    let mut d = Desk::new();
    let above = d.path("press").join("..").join("press");
    let around = above.join("other.pdf").display().to_string();
    let folder = format!("{}{}", d.path("press").display(), std::path::MAIN_SEPARATOR);
    let results = d.folder.results().display().to_string();
    let run = ["run", "-p", "letters", &around, &folder, "--out", &results];
    d.done(&run).await;
    let job = d.shell.engine.jobs().unwrap().pop().unwrap();
    assert_eq!(job.source_count, 3);
}
