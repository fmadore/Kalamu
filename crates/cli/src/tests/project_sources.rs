//! New work on a project's documents, as the *Projects* page starts it: `run --project` and
//! `runs start --project`, the documents chosen by name, collection or tag, a file no longer
//! there and a YouTube video left out and said, the work tied to the project; and refused, with
//! nothing made or sent, when the project is kept on this computer.

use kalamu_core::ProjectId;
use kalamu_projects::Projects;

use super::job_commands::Desk;
use super::workflows::Bench;
use super::*;
use crate::Command;
use crate::workflows::runs;

/// The command line's words, as a script types them, run on `shell`.
async fn cli(shell: &Shell, words: &[&str]) -> Result<Code, CliError> {
    let parsed = command_line(words).unwrap_or_else(|e| panic!("{words:?} not understood: {e}"));
    match parsed.command {
        Command::Run(args) => commands::run(shell, (*args).asked()?, OUT).await,
        Command::Runs(asked) => runs::dispatch(shell, asked, OUT).await,
        _ => panic!("not a command these tests run"),
    }
}

fn projects(shell: &Shell) -> Projects {
    Projects::new(shell.store.clone(), shell.store.clone())
}

/// *Entretiens*: the letter, tagged *Letters*; the scans' two PDFs in the collection *Box 12*;
/// a page whose file has since gone, and a YouTube video.
fn entretiens(d: &Desk, shell: &Shell) -> ProjectId {
    let projects = projects(shell);
    let project = projects.create("Entretiens", "").unwrap().id;
    let read = |path: PathBuf| shell.engine.inspect(&[path]).pop().unwrap().unwrap().0;
    let letter = projects
        .add_documents(project, vec![read(d.f.letter())], None)
        .unwrap();
    projects.tag_documents(project, &letter, "Letters").unwrap();
    let scans = d.scans();
    let box12 = projects.create_collection(project, "Box 12").unwrap().id;
    projects
        .add_documents(
            project,
            vec![
                read(scans.join("b.pdf")),
                read(scans.join("inner").join("a.pdf")),
            ],
            Some(box12),
        )
        .unwrap();
    let gone = d.f.dir.path().join("gone.pdf");
    std::fs::write(&gone, kalamu_media::sample_pdf(&[(595.0, 842.0)], false)).unwrap();
    projects
        .add_documents(project, vec![read(gone.clone())], None)
        .unwrap();
    std::fs::remove_file(gone).unwrap();
    let video = shell
        .engine
        .inspect_links(&["https://www.youtube.com/watch?v=dQw4w9WgXcQ"])
        .pop()
        .unwrap()
        .unwrap();
    projects.add_documents(project, vec![video], None).unwrap();
    project
}

/// `--only-new` leaves out the project's documents that the pipeline has read (the letter, and
/// `a.pdf`, which holds the very same pages), and ties the job of the others.
#[tokio::test(flavor = "multi_thread")]
async fn only_the_documents_a_pipeline_has_not_read_are_read() {
    let d = Desk::new();
    let shell = d.shell();
    let project = entretiens(&d, &shell);
    let results = path(&d.f.results());
    let run = async |more: &[&str]| {
        let mut words = vec![
            "run",
            "-p",
            "letters",
            "--project",
            "entretiens",
            "--only-new",
        ];
        words.extend(["--out", &results]);
        words.extend(more);
        cli(&shell, &words).await.unwrap()
    };
    assert_eq!(run(&["--tag", "letters"]).await, Code::Done);
    let letter = shell.engine.jobs().unwrap()[0].id;
    assert_eq!(run(&[]).await, Code::Done);
    let jobs = shell.engine.jobs().unwrap();
    let others = jobs.iter().find(|job| job.id != letter).unwrap().id;
    let sources = shell.engine.job(others).unwrap().sources;
    let read: Vec<&str> = sources.iter().map(|s| s.file_name.as_str()).collect();
    assert_eq!(read, ["b.pdf"]);
    // All of them read: nothing more is made.
    assert_eq!(run(&[]).await, Code::Done);
    let view = projects(&shell).view(project).unwrap();
    assert_eq!((view.jobs.len(), view.documents.len()), (2, 5));
    assert_eq!(shell.engine.jobs().unwrap().len(), 2);
}

fn path(p: &Path) -> String {
    p.display().to_string()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_job_reads_a_projects_documents_chosen_as_its_page_chooses_them_and_is_tied_to_it() {
    let d = Desk::new();
    let shell = d.shell();
    let project = entretiens(&d, &shell);
    let results = path(&d.f.results());

    // A collection's documents, the job tied to the project in it.
    let code = cli(
        &shell,
        &[
            "run",
            "-p",
            "letters",
            "--project",
            "entretiens",
            "--collection",
            "box 12",
            "--out",
            &results,
        ],
    )
    .await
    .unwrap();
    assert_eq!(code, Code::Done);
    let job = d.job(&shell);
    let mut read: Vec<&str> = job.sources.iter().map(|s| s.file_name.as_str()).collect();
    read.sort_unstable();
    assert_eq!(read, ["a.pdf", "b.pdf"]);
    let view = projects(&shell).view(project).unwrap();
    assert_eq!(view.jobs, [job.id]);
    let box12 = view.collections[0].collection.id;
    let in_box = view
        .documents
        .iter()
        .filter(|r| r.collections.contains(&box12))
        .count();
    assert_eq!(
        in_box, 2,
        "no new document: the job's files are the collection's"
    );
    assert_eq!(view.documents.len(), 5);

    // By tag, then by name: one document each; all of them, the gone file and the video left
    // out, priced and nothing made.
    let calls = d.calls();
    let dry = |more: &'static [&'static str]| {
        let mut words = vec![
            "run",
            "-p",
            "letters",
            "--project",
            "entretiens",
            "--dry-run",
        ];
        words.extend_from_slice(more);
        words
    };
    assert_eq!(
        cli(&shell, &dry(&["--tag", "letters"])).await.unwrap(),
        Code::Done
    );
    assert_eq!(
        cli(&shell, &dry(&["--document", "b.pdf"])).await.unwrap(),
        Code::Done
    );
    assert_eq!(cli(&shell, &dry(&[])).await.unwrap(), Code::Done);
    assert_eq!(shell.engine.jobs().unwrap().len(), 1);
    assert_eq!(d.calls(), calls);

    // What chooses nothing is refused; the documents and files of other runs are not mixed.
    let refused = cli(&shell, &dry(&["--tag", "nothing"])).await;
    assert!(matches!(refused, Err(CliError::Usage(_))), "{refused:?}");
    let refused = cli(&shell, &dry(&["--document", "gone.pdf"])).await;
    assert!(matches!(refused, Err(CliError::Usage(_))), "{refused:?}");
    let refused = cli(&shell, &dry(&["--collection", "box 13"])).await;
    assert!(matches!(refused, Err(CliError::NotFound(_))), "{refused:?}");
    // Files named are what is read: they are not chosen among the documents as well.
    let of_files = ["run", "-p", "letters", "--project", "e", "x.pdf"];
    for choice in ["--tag", "--document"] {
        let mut mixed = of_files.to_vec();
        mixed.extend([choice, "x"]);
        assert!(command_line(mixed).is_err(), "{choice}");
    }
    assert!(command_line(of_files).is_ok());
    assert!(command_line(["run", "-p", "letters", "--tag", "x"]).is_err());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_projects_documents_are_refused_work_that_leaves_when_it_is_kept_here() {
    let d = Desk::new();
    let shell = d.shell();
    let project = entretiens(&d, &shell);
    projects(&shell).set_kept_here(project, true).unwrap();
    for more in [&[][..], &["--dry-run"][..]] {
        let mut words = vec![
            "run",
            "-p",
            "letters",
            "--project",
            "entretiens",
            "--allow-send",
        ];
        words.extend_from_slice(more);
        let Err(e) = cli(&shell, &words).await else {
            panic!("not refused: {words:?}");
        };
        assert_eq!(e.code(), Code::KeptHere, "{e}");
        assert!(
            e.to_string()
                .contains("“Entretiens” is kept on this computer"),
            "{e}"
        );
    }
    assert!(shell.engine.jobs().unwrap().is_empty());
    assert_eq!(d.calls(), 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_workflow_runs_on_a_projects_documents_tied_to_it_and_is_refused_once_kept() {
    let b = Bench::new();
    b.settings("");
    let shell = b.shell();
    b.save(false, false);
    let projects = projects(&shell);
    let project = projects.create("Entretiens", "").unwrap().id;
    let (letter, _) = shell
        .engine
        .inspect(&[b.f.letter()])
        .pop()
        .unwrap()
        .unwrap();
    projects.add_documents(project, vec![letter], None).unwrap();
    let results = path(&b.f.results());
    let start = [
        "runs",
        "start",
        "letters, read and listed",
        "--project",
        "entretiens",
        "--out",
        &results,
    ];

    let code = cli(&shell, &start).await.unwrap();
    assert_eq!(code, Code::Done);
    let views = shell.engine.run_views().unwrap();
    assert_eq!(views.len(), 1);
    assert_eq!(views[0].run.project, Some(project));
    let job = views[0].steps[0].job.as_ref().unwrap().id;
    assert!(
        projects.view(project).unwrap().jobs.contains(&job),
        "the step's job is tied"
    );

    projects.set_kept_here(project, true).unwrap();
    let calls = b.calls();
    let Err(e) = cli(&shell, &start).await else {
        panic!("not refused");
    };
    assert_eq!(e.code(), Code::KeptHere, "{e}");
    assert_eq!(shell.engine.run_views().unwrap().len(), 1);
    assert_eq!(b.calls(), calls);
}

/// Files named are read by the run and become the project's documents, titled as their list says,
/// before the step that reads them has ended or, for a run waiting for its turn, begun.
#[tokio::test(flavor = "multi_thread")]
async fn a_workflow_runs_on_files_that_become_a_new_project_s_documents() {
    let b = Bench::new();
    b.settings("");
    let shell = b.shell();
    b.save(false, false);
    let list = b.f.dir.path().join("list.txt");
    std::fs::write(
        &list,
        format!("{}\tA letter to the governor", path(&b.f.letter())),
    )
    .unwrap();
    let (list, results) = (path(&list), path(&b.f.results()));
    let start = [
        "runs",
        "start",
        "letters, read and listed",
        "--files-from",
        &list,
        "--project",
        "Letters",
        "--make-project",
        "--out",
        &results,
    ];
    let (ended, lines) = printed(cli(&shell, &start)).await;
    assert_eq!(ended.unwrap(), Code::Done);
    let projects = projects(&shell);
    let all = projects.list().unwrap();
    assert_eq!(all.len(), 1);
    let view = projects.view(all[0].project.id).unwrap();
    assert_eq!(view.jobs.len(), 1);
    let titles: Vec<&str> = view
        .documents
        .iter()
        .map(|d| d.document.title.as_str())
        .collect();
    assert_eq!(titles, ["A letter to the governor"]);
    let titled = lines.iter().find(|l| l["event"] == "titled").unwrap();
    assert_eq!(titled["documents"].as_array().unwrap().len(), 1);
}
