//! `kalamu-cli projects new-files`, and `run --like` that reads what it added as an earlier job
//! read the rest (#589): a folder added to a project, looked in again as files land in it.

use std::path::PathBuf;

use kalamu_projects::Projects;
use serde_json::Value;

use super::job_commands::Desk;
use super::*;
use crate::Command;

/// How the command ended and its `--json` lines, as a script types it.
async fn cli(shell: &Shell, words: &[&str]) -> (Result<Code, CliError>, Vec<Value>) {
    let parsed = command_line(words).unwrap_or_else(|e| panic!("{words:?} not understood: {e}"));
    match parsed.command {
        Command::Run(args) => {
            let asked = (*args).asked().unwrap();
            printed(commands::run(shell, asked, OUT)).await
        }
        Command::Projects(args) => {
            printed(async { crate::projects::dispatch(shell, args, OUT) }).await
        }
        _ => panic!("not a command these tests run"),
    }
}

/// `projects new-files Entretiens …more`, which ended well.
async fn new_files(shell: &Shell, more: &[&str]) -> Vec<Value> {
    let mut words = vec!["projects", "new-files", "entretiens"];
    words.extend(more);
    let (ended, lines) = cli(shell, &words).await;
    assert_eq!(ended.unwrap(), Code::Done, "{words:?}");
    lines
}

/// The files said by these lines, new or left out.
fn files(lines: &[Value], left_out: bool) -> Vec<&str> {
    let said = lines
        .iter()
        .filter(|l| l["event"] == "new_file" && l["left_out"] == left_out);
    let mut names: Vec<_> = said
        .map(|l| l["file"]["file_name"].as_str().unwrap())
        .collect();
    names.sort_unstable();
    names
}

fn folders(lines: &[Value]) -> Vec<(&str, bool)> {
    let said = lines.iter().filter(|l| l["event"] == "project_folder");
    said.map(|l| {
        let folder = l["folder"].as_str().unwrap();
        (folder, l["looked_in"].as_bool().unwrap())
    })
    .collect()
}

fn nothing_new(lines: &[Value]) -> bool {
    lines.iter().any(|l| l["event"] == "nothing_new")
}

struct Entretiens {
    d: Desk,
    shell: Shell,
}

impl Entretiens {
    /// A project the scans' folder was added to: `b.pdf`, and `a.pdf` in the folder inside it.
    async fn new() -> Self {
        let d = Desk::new();
        let shell = d.shell();
        let it = Self { d, shell };
        let scans = it.at("");
        let made = cli(&it.shell, &["projects", "new", "Entretiens"]).await;
        assert_eq!(made.0.unwrap(), Code::Done);
        let add = ["projects", "add", "entretiens", &scans];
        let (ended, lines) = cli(&it.shell, &add).await;
        assert_eq!(ended.unwrap(), Code::Done);
        let added = lines.iter().filter(|l| l["event"] == "document");
        let mut added: Vec<_> = added.map(|l| l["file"].as_str().unwrap()).collect();
        added.sort_unstable();
        assert_eq!(added, ["a.pdf", "b.pdf"], "the .zip is no document");
        it
    }

    /// A path in the scans' folder, as it is typed.
    fn at(&self, name: &str) -> String {
        let scans = self.d.scans();
        let path = name.split('/').filter(|part| !part.is_empty());
        path.fold(scans, |p, part| p.join(part))
            .display()
            .to_string()
    }

    /// A PDF of so many pages lands there.
    fn land(&self, name: &str, pages: usize) -> String {
        let path = self.at(name);
        std::fs::create_dir_all(PathBuf::from(&path).parent().unwrap()).unwrap();
        let pdf = kalamu_media::sample_pdf(&vec![(595.0, 842.0); pages], false);
        std::fs::write(&path, pdf).unwrap();
        path
    }

    fn documents(&self) -> Vec<String> {
        let projects = Projects::new(self.shell.store.clone(), self.shell.store.clone());
        let project = projects.list().unwrap()[0].project.id;
        let view = projects.view(project).unwrap();
        let mut names: Vec<_> = view
            .documents
            .iter()
            .map(|d| d.document.source.file_name.clone())
            .collect();
        names.sort_unstable();
        names
    }
}

/// What landed since is listed until it is added; then it is read as the project's own last job
/// read the rest, which is not read again.
#[tokio::test(flavor = "multi_thread")]
async fn what_landed_since_is_added_and_read_as_the_rest_was() {
    let it = Entretiens::new().await;
    let shell = &it.shell;
    let scans = it.at("");
    let lines = new_files(shell, &[]).await;
    assert_eq!(folders(&lines), [(scans.as_str(), true)]);
    assert!(nothing_new(&lines) && files(&lines, false).is_empty());

    let results = it.d.f.results().display().to_string();
    let read = [
        "run",
        "-p",
        "letters",
        "--project",
        "entretiens",
        "--out",
        &results,
    ];
    assert_eq!(cli(shell, &read).await.0.unwrap(), Code::Done);
    let first = shell.engine.jobs().unwrap()[0].id;
    let paid = it.d.calls();

    it.land("1957/c.pdf", 5);
    let lines = new_files(shell, &[]).await;
    assert_eq!(files(&lines, false), ["c.pdf"]);
    assert!(!nothing_new(&lines));
    let like = lines.iter().find(|l| l["event"] == "read_like").unwrap();
    assert_eq!(like["like"]["job_id"], first.to_string());
    // Said again until something is done about it.
    assert_eq!(files(&new_files(shell, &[]).await, false), ["c.pdf"]);

    let lines = new_files(shell, &["add"]).await;
    assert!(lines.iter().any(|l| l["event"] == "read_like"));
    assert_eq!(it.documents(), ["a.pdf", "b.pdf", "c.pdf"]);
    assert!(nothing_new(&new_files(shell, &[]).await));
    assert!(nothing_new(&new_files(shell, &["add"]).await));

    let id = first.to_string();
    let like = [
        "run",
        "--like",
        &id[..8],
        "--project",
        "entretiens",
        "--only-new",
    ];
    let (ended, lines) = cli(shell, &like).await;
    assert_eq!(ended.unwrap(), Code::Done);
    let made = lines.iter().find(|l| l["event"] == "job_created").unwrap();
    assert_eq!(
        (&made["files"], &made["name"]),
        (&1.into(), &"c.pdf".into())
    );
    assert_eq!(it.d.calls(), paid + 5);
    let jobs = shell.engine.jobs().unwrap();
    let [first, second] = [first, jobs.iter().find(|j| j.id != first).unwrap().id]
        .map(|id| shell.engine.job(id).unwrap());
    assert_eq!(first.setups[0].model, second.setups[0].model);
    assert_eq!(first.setups[0].prompt, second.setups[0].prompt);
    assert_eq!(first.output, second.output, "the same formats and folder");
}

#[tokio::test(flavor = "multi_thread")]
async fn what_is_not_wanted_is_left_out_and_may_be_taken_back() {
    let it = Entretiens::new().await;
    let shell = &it.shell;
    new_files(shell, &[]).await;
    let blurred = it.land("blurred.pdf", 4);
    it.land("1957/c.pdf", 5);
    it.land("1957/d.pdf", 6);
    it.land("e.pdf", 7);

    let lines = new_files(shell, &["leave-out", &blurred]).await;
    assert_eq!(files(&lines, true), ["blurred.pdf"]);
    let lines = new_files(shell, &["--left-out"]).await;
    assert_eq!(files(&lines, true), ["blurred.pdf"]);
    assert_eq!(files(&lines, false), ["c.pdf", "d.pdf", "e.pdf"]);

    // A folder names what is new in it; what was left out is named itself.
    let box12 = ["projects", "collections", "entretiens", "new", "Box 12"];
    assert_eq!(cli(shell, &box12).await.0.unwrap(), Code::Done);
    let day = it.at("1957");
    let add = ["add", &day, &blurred, "--collection", "box 12"];
    new_files(shell, &add).await;
    let expected = ["a.pdf", "b.pdf", "blurred.pdf", "c.pdf", "d.pdf"];
    assert_eq!(it.documents(), expected);
    new_files(shell, &["leave-out"]).await;
    assert!(nothing_new(&new_files(shell, &[]).await));

    // Held already, not there, or of no kind Kalamu reads: none of them is new.
    for name in ["b.pdf", "gone.pdf", "letters.zip"] {
        let path = it.at(name);
        for action in ["add", "leave-out"] {
            let words = ["projects", "new-files", "entretiens", action, &path];
            let (ended, _) = cli(shell, &words).await;
            assert_eq!(ended.unwrap_err().code(), Code::NotFound, "{action} {name}");
        }
    }
    assert_eq!(it.documents(), expected);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_folder_is_looked_in_or_not_as_asked() {
    let it = Entretiens::new().await;
    let shell = &it.shell;
    new_files(shell, &[]).await;
    let scans = it.at("");
    let day = it.at("1957");
    it.land("1957/c.pdf", 5);
    it.land("e.pdf", 7);

    // One inside a folder looked through: the rest is still looked in.
    new_files(shell, &["stop", &day]).await;
    let lines = new_files(shell, &[]).await;
    assert_eq!(files(&lines, false), ["e.pdf"]);
    assert_eq!(folders(&lines), [(scans.as_str(), true), (&day, false)]);
    let lines = new_files(shell, &["look", &day, "--as-before"]).await;
    assert_eq!(files(&lines, false), ["c.pdf", "e.pdf"]);

    let lines = new_files(shell, &["stop", &scans]).await;
    assert_eq!(folders(&lines), [(scans.as_str(), false)]);
    let lines = new_files(shell, &[]).await;
    assert_eq!(folders(&lines), [(scans.as_str(), false)]);
    assert!(nothing_new(&lines));

    // Another folder: all it holds is new.
    let other = it.d.f.dir.path().join("Photographs");
    std::fs::create_dir_all(&other).unwrap();
    std::fs::copy(it.at("e.pdf"), other.join("f.pdf")).unwrap();
    let other = other.display().to_string();
    let lines = new_files(shell, &["look", &other]).await;
    assert_eq!(files(&lines, false), ["f.pdf"]);

    let elsewhere = it.d.f.results().display().to_string();
    let file = it.at("e.pdf");
    for (action, folder) in [
        ("stop", &elsewhere),
        ("look", &file),
        ("look", &it.at("gone")),
    ] {
        let words = ["projects", "new-files", "entretiens", action, folder];
        let (ended, _) = cli(shell, &words).await;
        assert_eq!(
            ended.unwrap_err().code(),
            Code::NotFound,
            "{action} {folder}"
        );
    }
}

/// A file that cannot be read does not keep the others from the project, and is still new once
/// they are in it. In a folder added, it is named too.
#[tokio::test(flavor = "multi_thread")]
async fn a_new_file_that_cannot_be_read_is_said_and_stays_new() {
    let it = Entretiens::new().await;
    let shell = &it.shell;
    new_files(shell, &[]).await;
    let broken = it.at("broken.pdf");
    std::fs::write(&broken, "%PDF-1.7 cut short").unwrap();
    it.land("c.pdf", 5);
    let (ended, lines) = cli(shell, &["projects", "new-files", "entretiens", "add"]).await;
    assert_eq!(ended.unwrap(), Code::Unfinished);
    let not_read = lines.iter().find(|l| l["event"] == "not_read").unwrap();
    assert_eq!(not_read["file"], "broken.pdf");
    assert_eq!(it.documents(), ["a.pdf", "b.pdf", "c.pdf"]);
    assert_eq!(files(&new_files(shell, &[]).await, false), ["broken.pdf"]);

    // Named, it stops the command before anything is added; in a folder named, it does not.
    let other = it.d.f.dir.path().join("Photographs");
    std::fs::create_dir_all(&other).unwrap();
    std::fs::copy(&broken, other.join("broken.pdf")).unwrap();
    std::fs::copy(it.land("d.pdf", 6), other.join("d.pdf")).unwrap();
    let other = other.display().to_string();
    let d = it.at("d.pdf");
    let (ended, _) = cli(shell, &["projects", "add", "entretiens", &d, &broken]).await;
    assert_eq!(ended.unwrap_err().code(), Code::Error);
    let (ended, _) = cli(shell, &["projects", "add", "entretiens", &other]).await;
    assert_eq!(ended.unwrap(), Code::Unfinished);
    assert_eq!(it.documents(), ["a.pdf", "b.pdf", "c.pdf", "d.pdf"]);

    // Of no kind Kalamu reads, or a folder with none: said, and nothing added.
    let zip = it.at("letters.zip");
    let (ended, _) = cli(shell, &["projects", "add", "entretiens", &zip]).await;
    assert_eq!(ended.unwrap_err().code(), Code::Error);
    let empty = it.d.f.dir.path().join("empty");
    std::fs::create_dir_all(&empty).unwrap();
    let empty = empty.display().to_string();
    let (ended, _) = cli(shell, &["projects", "add", "entretiens", &empty]).await;
    assert_eq!(ended.unwrap_err().code(), Code::NotFound);
}

/// `run --like` on files: a job's set-up whole, and no other choice beside it.
#[tokio::test(flavor = "multi_thread")]
async fn files_are_read_as_an_earlier_job_read_its_own() {
    let d = Desk::new();
    let shell = d.shell();
    let ended = commands::run(&shell, d.run(vec![d.f.letter()]), OUT).await;
    assert_eq!(ended.unwrap(), Code::Done);
    let first = d.job(&shell);
    let id = first.id.to_string();
    let b = d.scans().join("b.pdf").display().to_string();

    let (ended, lines) = cli(&shell, &["run", "--like", &id[..8], &b, "--dry-run"]).await;
    assert_eq!(ended.unwrap(), Code::Done);
    assert!(lines.iter().any(|l| l["event"] == "estimate"));
    assert_eq!(shell.engine.jobs().unwrap().len(), 1);

    let (ended, _) = cli(&shell, &["run", "--like", &id[..8], &b]).await;
    assert_eq!(ended.unwrap(), Code::Done);
    let jobs = shell.engine.jobs().unwrap();
    let second = jobs.iter().find(|j| j.id != first.id).unwrap();
    assert_eq!(second.name, "b.pdf", "not the first job's name");
    // Given to either, a file is not new to the set-up.
    let again = ["run", "--like", &id[..8], &b, "--only-new"];
    let (ended, lines) = cli(&shell, &again).await;
    assert_eq!(ended.unwrap(), Code::Done);
    assert!(nothing_new(&lines));

    let (ended, _) = cli(&shell, &["run", "--like", "ffffffff", &b]).await;
    assert_eq!(ended.unwrap_err().code(), Code::NotFound);
    for beside in [
        &["--pipeline", "letters"][..],
        &["--task", "analysis"],
        &["--model", "gemini/gemini-3.8-flash"],
    ] {
        let words = ["run", "--like", &id[..8], &b].into_iter();
        let words: Vec<&str> = words.chain(beside.iter().copied()).collect();
        assert!(command_line(words).is_err(), "{beside:?}");
    }
    assert!(command_line(["run", "--task", "analysis", &b, "--only-new"]).is_err());
}
