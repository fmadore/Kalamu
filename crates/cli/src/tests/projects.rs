//! `kalamu-cli projects`, read as a researcher types it and run on a data folder of its own:
//! projects made, changed, kept on this computer (a job tied to one then refused) and deleted;
//! documents, collections, tags, ties to jobs and preferred results; a project file saved,
//! checked and opened, and its originals found again; memos; the exports. Organising sends
//! nothing: the stand-in is called only by the runs that make the jobs.

use clap::Parser;
use kalamu_core::ProjectId;

use super::*;

/// `kalamu-cli projects …args` on `shell`, as the program parses it.
fn projects(shell: &Shell, args: &[&str]) -> Result<Code, CliError> {
    let mut all = vec!["kalamu-cli", "projects"];
    all.extend_from_slice(args);
    let cli = crate::Cli::try_parse_from(all).unwrap();
    let crate::Command::Projects(asked) = cli.command else {
        panic!("not a projects command");
    };
    crate::projects::dispatch(shell, asked, OUT)
}

fn ok(shell: &Shell, args: &[&str]) {
    assert_eq!(projects(shell, args).unwrap(), Code::Done, "{args:?}");
}

fn the_project(shell: &Shell) -> kalamu_core::Project {
    let all = kalamu_projects::Projects::new(shell.store.clone(), shell.store.clone())
        .list()
        .unwrap();
    assert_eq!(all.len(), 1);
    all[0].project.clone()
}

fn view(shell: &Shell, id: ProjectId) -> kalamu_projects::ProjectView {
    kalamu_projects::Projects::new(shell.store.clone(), shell.store.clone())
        .view(id)
        .unwrap()
}

/// A finished job reading the letter, its id.
async fn letter_read(f: &Folder, shell: &Shell) -> String {
    let code = commands::run(shell, f.run(true, None), OUT).await.unwrap();
    assert_eq!(code, Code::Done);
    shell.engine.jobs().unwrap()[0].id.to_string()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_project_is_made_changed_archived_kept_here_and_deleted() {
    let f = Folder::new();
    f.agree_in_settings();
    let shell = f.shell();
    ok(
        &shell,
        &["new", "Entretiens", "--description", "Bamako, 2024"],
    );
    ok(&shell, &[]);
    ok(&shell, &["update", "entretiens", "--name", "Interviews"]);
    let p = the_project(&shell);
    assert_eq!(p.name, "Interviews");
    assert_eq!(p.description, "Bamako, 2024");
    ok(&shell, &["archive", &p.id.to_string()[..6]]);
    assert!(the_project(&shell).archived);
    ok(&shell, &["restore", "interviews"]);
    assert!(!the_project(&shell).archived);
    assert!(matches!(
        projects(&shell, &["show", "nothing of the kind"]),
        Err(CliError::NotFound(_))
    ));
    assert!(matches!(
        projects(&shell, &["update", "interviews"]),
        Err(CliError::Usage(_))
    ));

    // A job stopped at its ceiling, tied to the project, which is then kept on this computer:
    // resuming it is refused, as the app refuses it, and allowed again once that is lifted.
    let code = commands::run(&shell, f.run(false, Some(0.001)), OUT)
        .await
        .unwrap();
    assert_eq!(code, Code::Paused);
    let job = shell.engine.jobs().unwrap()[0].id.to_string();
    ok(&shell, &["link", "interviews", &job[..8]]);
    assert_eq!(view(&shell, p.id).documents.len(), 1);
    ok(&shell, &["keep", "interviews"]);
    assert!(the_project(&shell).kept_here.is_some());
    let read = f.calls();
    let refused = commands::resume(&shell, resume(&job, Some(1.0)), OUT).await;
    assert_eq!(refused.unwrap_err().code(), Code::KeptHere);
    assert_eq!(f.calls(), read);
    ok(&shell, &["lift-lock", "interviews"]);
    assert!(the_project(&shell).kept_here.is_none());
    let code = commands::resume(&shell, resume(&job, Some(1.0)), OUT)
        .await
        .unwrap();
    assert_eq!(code, Code::Done);

    ok(&shell, &["delete", "interviews"]);
    let left = kalamu_projects::Projects::new(shell.store.clone(), shell.store.clone())
        .list()
        .unwrap();
    assert!(left.is_empty());
    // The job and its results stay.
    assert_eq!(shell.engine.jobs().unwrap().len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn documents_collections_and_tags_are_organised_by_name() {
    let f = Folder::new();
    let shell = f.shell();
    let copy = f.dir.path().join("copy.pdf");
    std::fs::copy(f.letter(), &copy).unwrap();
    ok(&shell, &["new", "Letters"]);
    ok(&shell, &["collections", "letters", "new", "Dupuis"]);
    let letter = f.letter().display().to_string();
    let copy = copy.display().to_string();
    ok(
        &shell,
        &["add", "letters", &letter, &copy, "--collection", "dupuis"],
    );
    let p = the_project(&shell);
    let v = view(&shell, p.id);
    assert_eq!(v.documents.len(), 2);
    assert_eq!(v.collections[0].documents, 2);

    ok(&shell, &["show", "letters"]);
    ok(&shell, &["document", "letters", "letter.pdf"]);
    ok(
        &shell,
        &["rename-document", "letters", "letter.pdf", "First letter"],
    );
    ok(
        &shell,
        &["tag", "letters", "Kankan", "first letter", "copy.pdf"],
    );
    ok(&shell, &["untag", "letters", "kankan", "copy.pdf"]);
    ok(
        &shell,
        &["rename-tag", "letters", "kankan", "Kankan (Guinea)"],
    );
    let v = view(&shell, p.id);
    assert_eq!(v.tags.len(), 1);
    assert_eq!(v.tags[0].name, "Kankan (Guinea)");
    assert_eq!(v.tags[0].documents, 1);
    assert!(
        v.documents
            .iter()
            .any(|d| d.document.title == "First letter")
    );

    ok(
        &shell,
        &["collections", "letters", "remove", "dupuis", "copy.pdf"],
    );
    ok(
        &shell,
        &[
            "collections",
            "letters",
            "rename",
            "dupuis",
            "Father Dupuis",
        ],
    );
    ok(&shell, &["collections", "letters"]);
    let v = view(&shell, p.id);
    assert_eq!(v.collections[0].collection.name, "Father Dupuis");
    assert_eq!(v.collections[0].documents, 1);
    ok(
        &shell,
        &["collections", "letters", "delete", "father dupuis"],
    );
    assert!(view(&shell, p.id).collections.is_empty());

    ok(
        &shell,
        &["merge-documents", "letters", "copy.pdf", "first letter"],
    );
    assert_eq!(view(&shell, p.id).documents.len(), 1);
    ok(&shell, &["delete-documents", "letters", "first letter"]);
    assert!(view(&shell, p.id).documents.is_empty());
    assert!(matches!(
        projects(&shell, &["tag", "letters", "x", "nothing.pdf"]),
        Err(CliError::NotFound(_))
    ));
    assert_eq!(f.calls(), 0, "organising sends nothing");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_job_is_attached_preferred_and_detached() {
    let f = Folder::new();
    f.agree_in_settings();
    let shell = f.shell();
    let job = letter_read(&f, &shell).await;
    let calls = f.calls();
    ok(&shell, &["new", "Letters"]);
    let letter = f.letter().display().to_string();
    ok(&shell, &["add", "letters", &letter]);
    ok(&shell, &["attach", "letters", &job[..8], "--plan"]);
    let p = the_project(&shell);
    // The plan ties nothing.
    assert!(view(&shell, p.id).jobs.is_empty());
    // The job read the very file the document was added with: it is proposed, and tied.
    ok(&shell, &["attach", "letters", &job[..8]]);
    let v = view(&shell, p.id);
    assert_eq!(v.documents.len(), 1);
    assert_eq!(v.jobs.len(), 1);

    ok(
        &shell,
        &[
            "prefer",
            "letters",
            "letter.pdf",
            "--task",
            "text_extraction",
            "--job",
            &job[..8],
        ],
    );
    assert!(view(&shell, p.id).documents[0].tasks[0].preferred);
    ok(
        &shell,
        &[
            "prefer",
            "letters",
            "letter.pdf",
            "--task",
            "text_extraction",
            "--none",
        ],
    );
    assert!(!view(&shell, p.id).documents[0].tasks[0].preferred);

    ok(&shell, &["detach", "letters", "letter.pdf", &job[..8]]);
    assert!(view(&shell, p.id).jobs.is_empty());
    // Attached again as a new document of its own.
    ok(
        &shell,
        &["attach", "letters", &job[..8], "--choose", "letter.pdf=new"],
    );
    assert_eq!(view(&shell, p.id).documents.len(), 2);
    assert!(matches!(
        projects(
            &shell,
            &["attach", "letters", &job[..8], "--choose", "letter.pdf"]
        ),
        Err(CliError::Usage(_))
    ));
    assert_eq!(f.calls(), calls, "tying sends nothing");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_project_file_is_saved_checked_opened_and_its_originals_found_again() {
    let f = Folder::new();
    f.agree_in_settings();
    let shell = f.shell();
    let job = letter_read(&f, &shell).await;
    ok(&shell, &["new", "Letters"]);
    ok(&shell, &["link", "letters", &job[..8]]);
    let file = f.dir.path().join("letters.kalamu").display().to_string();
    ok(&shell, &["save", "letters", &file, "--plan"]);
    assert!(!Path::new(&file).exists());
    ok(&shell, &["save", "letters", &file]);
    assert!(Path::new(&file).exists());
    ok(&shell, &["open", &file, "--check"]);
    ok(&shell, &["open", &file]);
    let all = kalamu_projects::Projects::new(shell.store.clone(), shell.store.clone())
        .list()
        .unwrap();
    assert_eq!(all.len(), 2);
    // Its job would write beside the letter under the names the first one has: it takes others,
    // so a word corrected in one never writes over the other's files.
    let jobs = shell.engine.jobs().unwrap();
    assert_eq!(jobs.len(), 2);
    let named = |id: kalamu_core::JobId| shell.engine.job(id).unwrap().output.labelled;
    for summary in &jobs {
        assert_eq!(named(summary.id), summary.id.to_string() != job);
    }

    // The letter moved: found again by its fingerprint, and the project pointed at it.
    let moved = f.dir.path().join("moved");
    std::fs::create_dir_all(&moved).unwrap();
    std::fs::rename(f.letter(), moved.join("letter.pdf")).unwrap();
    let original = all
        .iter()
        .find(|s| s.project.created_at == the_oldest(&all))
        .unwrap()
        .project
        .id;
    let id = original.to_string();
    ok(
        &shell,
        &["find-originals", &id[..8], moved.to_str().unwrap()],
    );
    assert!(view(&shell, original).documents[0].missing);
    ok(
        &shell,
        &[
            "find-originals",
            &id[..8],
            moved.to_str().unwrap(),
            "--relink",
        ],
    );
    assert!(!view(&shell, original).documents[0].missing);
}

fn the_oldest(all: &[kalamu_projects::ProjectSummary]) -> kalamu_core::Timestamp {
    all.iter().map(|s| s.project.created_at).min().unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn memos_and_exports_are_written_where_asked() {
    let f = Folder::new();
    f.agree_in_settings();
    let shell = f.shell();
    let job = letter_read(&f, &shell).await;
    ok(&shell, &["new", "Letters"]);
    ok(&shell, &["link", "letters", &job[..8]]);
    let note = f.dir.path().join("note.md");
    std::fs::write(&note, "The hand changes on page 2.").unwrap();
    let note = note.display().to_string();
    ok(
        &shell,
        &[
            "memos",
            "letters",
            "new",
            "--title",
            "Hands",
            "--from",
            &note,
            "--document",
            "letter.pdf",
        ],
    );
    ok(
        &shell,
        &[
            "memos", "letters", "new", "--from", &note, "--theme", "Trade",
        ],
    );
    ok(&shell, &["memos", "letters"]);
    let out = f.dir.path().join("out");
    std::fs::create_dir_all(&out).unwrap();
    let memos = out.join("memos.md");
    ok(
        &shell,
        &["memos", "letters", "export", memos.to_str().unwrap()],
    );
    let written = std::fs::read_to_string(&memos).unwrap();
    assert!(written.contains("The hand changes on page 2."), "{written}");
    ok(&shell, &["memos", "letters", "delete", "hands"]);
    let p = the_project(&shell);
    let left = kalamu_projects::Projects::new(shell.store.clone(), shell.store.clone())
        .memos(p.id, None)
        .unwrap();
    assert_eq!(left.len(), 1);

    let descriptions = out.join("inventory.json");
    ok(
        &shell,
        &[
            "export",
            "descriptions",
            "letters",
            descriptions.to_str().unwrap(),
        ],
    );
    for ext in ["json", "xlsx", "csv"] {
        assert!(descriptions.with_extension(ext).exists(), "{ext}");
    }
    // A CSV of the researcher's beside the chosen name is never replaced.
    let review = out.join("review.json");
    std::fs::write(review.with_extension("csv"), "mine").unwrap();
    ok(
        &shell,
        &["export", "review", "letters", review.to_str().unwrap()],
    );
    assert_eq!(
        std::fs::read_to_string(review.with_extension("csv")).unwrap(),
        "mine"
    );
    assert!(out.join("review (2).csv").exists());
    // An analysis's table, here of a job with no fields, as the app writes it: a workbook and
    // a CSV beside it.
    let answers = out.join("answers.xlsx");
    ok(
        &shell,
        &[
            "export",
            "answers",
            "letters",
            &job[..8],
            answers.to_str().unwrap(),
        ],
    );
    assert!(answers.exists());
    assert!(answers.with_extension("csv").exists());
}
