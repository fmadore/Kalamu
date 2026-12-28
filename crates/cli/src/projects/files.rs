//! What a project reads or writes as files: the project saved as one file, opened and checked;
//! its originals found again in a folder; its memos; its descriptions, an analysis's answers
//! and its review list exported. Each is the app's work, from the job database
//! (`ProjectArchive`), `kalamu_projects` and `kalamu-shell` (the room on the disk asked first, the
//! table written beside a file without replacing one Kalamu did not write). Nothing is sent.

use std::path::{Path, PathBuf};

use kalamu_core::disk::TooLittleRoom;
use kalamu_core::{MemoTarget, ProjectFileProgress, ProjectFileVerdict, StopSignal};
use kalamu_projects::QueueSelection;
use serde_json::json;

use super::find::{self, refused};
use super::{Ctx, ExportAction, MemoAction};
use crate::exit::{CliError, Code};
use crate::output::{Out, short};
use kalamu_shell::exports::{Asked, TableNotWritten, write_table, write_whole};
use kalamu_shell::projects::{self as shared, FileRefused, NotLookedFor, NotRead};

/// No progress is drawn: a command waits for the file, then says what it holds.
fn quiet(_: ProjectFileProgress) {}

pub(super) fn room(room: TooLittleRoom) -> CliError {
    const MB: u64 = 1_000_000;
    CliError::Other(format!(
        "too little room on the disk: {} MB free where {} MB are needed; nothing was written",
        room.free / MB,
        room.needed / MB
    ))
}

fn file_refused(e: FileRefused) -> CliError {
    match e {
        FileRefused::Room(r) => room(r),
        FileRefused::File(e) => CliError::Other(e.to_string()),
    }
}

pub(super) fn not_read(e: NotRead) -> CliError {
    match e {
        NotRead::Project(e) => refused(e),
        NotRead::Engine(e) => e.into(),
        NotRead::Dictionary(e) => CliError::Other(e.to_string()),
    }
}

/// Absolute, so that what is said names the file wherever the command ran.
pub(super) fn absolute(path: &Path) -> PathBuf {
    crate::session::resolve(path)
}

/// The project saved as one file, or what it would hold.
pub fn save(
    ctx: &Ctx,
    asked: &str,
    file: &Path,
    with_originals: bool,
    plan: bool,
    out: Out,
) -> Result<Code, CliError> {
    let project = find::project(ctx, asked)?;
    let places = shared::places(&ctx.shell.data);
    if plan {
        let plan = ctx
            .archive
            .plan_project_file(project.id, &places)
            .map_err(|e| CliError::Other(e.to_string()))?;
        out.say(
            format!(
                "“{}”: {} documents, {} jobs, {} bytes of results; {} originals ({} bytes, {} \
                 missing)",
                plan.name,
                plan.documents,
                plan.jobs,
                plan.results_bytes,
                plan.originals,
                plan.originals_bytes,
                plan.originals_missing
            ),
            json!({ "event": "project_file_plan", "plan": plan }),
        );
        return Ok(Code::Done);
    }
    let file = absolute(file);
    let saved = shared::save_project_file(
        ctx.archive.as_ref(),
        project.id,
        &file,
        with_originals,
        &places,
        &quiet,
    )
    .map_err(file_refused)?;
    out.say(
        format!(
            "wrote {} ({} bytes, {} originals in it)",
            saved.path, saved.bytes, saved.originals
        ),
        json!({ "event": "written", "file": saved.path, "saved": saved }),
    );
    if saved.originals_left > 0 {
        out.note(format!(
            "{} originals were not found and are not in the file",
            saved.originals_left
        ));
    }
    Ok(Code::Done)
}

/// A project file opened as a new project, or only checked.
pub fn open(ctx: &Ctx, file: &Path, check: bool, out: Out) -> Result<Code, CliError> {
    let file = absolute(file);
    let places = shared::places(&ctx.shell.data);
    if check {
        let checked = ctx
            .archive
            .check_project_file(&file, &places, &quiet)
            .map_err(|e| CliError::Other(e.to_string()))?;
        let verdict = match checked.verdict {
            ProjectFileVerdict::Whole => "opens as it was saved",
            ProjectFileVerdict::Incomplete => "opens, but texts its jobs read are not in it",
            ProjectFileVerdict::Damaged => "is damaged: opening it would be refused",
        };
        out.say(
            format!(
                "“{}” {verdict} ({} documents, {} jobs, {} originals)",
                checked.name, checked.documents, checked.jobs, checked.originals
            ),
            json!({ "event": "project_file_check", "check": checked }),
        );
        for name in &checked.damaged {
            out.note(format!("  damaged: {name}"));
        }
        if checked.verdict == ProjectFileVerdict::Damaged {
            return Err(CliError::Other(format!(
                "{} is damaged: its files no longer match their fingerprints",
                file.display()
            )));
        }
        return Ok(Code::Done);
    }
    let opened = shared::open_project_file(
        ctx.archive.as_ref(),
        &ctx.shell.engine,
        &file,
        &ctx.shell.data,
        &places,
        &quiet,
    )
    .map_err(file_refused)?;
    out.say(
        format!(
            "opened project {} “{}”: {} documents, {} jobs, {} originals",
            short(opened.project_id),
            opened.name,
            opened.documents,
            opened.jobs,
            opened.originals
        ),
        json!({ "event": "project_opened", "opened": opened }),
    );
    Ok(Code::Done)
}

/// A project's missing originals looked for in `folder`, and relinked when asked.
pub fn find_originals(
    ctx: &Ctx,
    asked: &str,
    folder: &Path,
    relink: bool,
    out: Out,
) -> Result<Code, CliError> {
    let project = find::project(ctx, asked)?;
    let folder = crate::kept_path(folder)?;
    let searched = shared::find_originals(
        &ctx.projects,
        project.id,
        &folder,
        &StopSignal::default(),
        &mut |_| {},
    )
    .map_err(|e| match e {
        NotLookedFor::Project(e) => refused(e),
        NotLookedFor::Folder(e) => CliError::Other(e.to_string()),
    })?;
    for found in &searched.found {
        out.say(
            format!("found {} at {}", found.path, found.found),
            json!({ "event": "original_found", "found": found }),
        );
    }
    for missing in &searched.missing {
        out.say(
            format!("still missing {}", missing.path),
            json!({ "event": "original_missing", "missing": missing }),
        );
    }
    for different in &searched.different {
        out.note(format!(
            "a file of the same name holds something else: {}",
            serde_json::to_value(different).unwrap_or_default()
        ));
    }
    if searched.cut_short {
        out.note("The folder was too large to look through whole: some files were not looked at.");
    }
    if relink && !searched.found.is_empty() {
        let relinked = ctx
            .archive
            .relink_originals(project.id, &searched.found)
            .map_err(|e| CliError::Other(e.to_string()))?;
        out.say(
            format!("{relinked} documents now name the files found"),
            json!({ "event": "relinked", "documents": relinked }),
        );
    } else if !searched.found.is_empty() {
        out.note("Nothing changed: run again with --relink to point the project at them.");
    }
    Ok(Code::Done)
}

/// The text of a memo: a file, or the standard input for `-`.
pub(super) fn read_text(from: &Path) -> Result<String, CliError> {
    if from.as_os_str() == "-" {
        return crate::session::read_stdin_to_string()
            .map_err(|e| CliError::Other(format!("the standard input cannot be read: {e}")));
    }
    let from = crate::session::resolve(from);
    std::fs::read_to_string(&from)
        .map_err(|e| CliError::Other(format!("{} cannot be read: {e}", from.display())))
}

/// A memo's target in a few words.
fn target_words(target: &MemoTarget, titles: &dyn Fn(kalamu_core::DocumentId) -> String) -> String {
    match target {
        MemoTarget::Document { document_id } => format!("on “{}”", titles(*document_id)),
        MemoTarget::Theme { theme } => format!("on the theme “{theme}”"),
        MemoTarget::Quotation { .. } => "on a quotation".into(),
        MemoTarget::Job { job_id } => format!("on the job {}", &job_id.to_string()[..8]),
    }
}

/// A project's memos listed, written, deleted or exported.
pub fn memos(
    ctx: &Ctx,
    asked: &str,
    action: Option<MemoAction>,
    out: Out,
) -> Result<Code, CliError> {
    let view = find::view(ctx, asked)?;
    let project = view.project.id;
    let title = |d: kalamu_core::DocumentId| {
        view.documents
            .iter()
            .find(|r| r.document.id == d)
            .map_or_else(|| short(d), |r| r.document.title.clone())
    };
    match action {
        None => {
            let memos = ctx.projects.memos(project, None).map_err(refused)?;
            if memos.is_empty() {
                out.note("No memos.");
            }
            for m in memos {
                out.say(
                    format!(
                        "{}  {}  {}",
                        short(m.id),
                        target_words(&m.target, &title),
                        m.title
                    ),
                    json!({ "event": "memo", "memo": m }),
                );
            }
        }
        Some(MemoAction::New {
            title: heading,
            from,
            document,
            theme,
            memo,
        }) => {
            let body = read_text(&from)?;
            let existing = match memo {
                Some(asked) => {
                    let all = ctx.projects.memos(project, None).map_err(refused)?;
                    Some(find::memo(&all, &asked, &view.project.name)?.clone())
                }
                None => None,
            };
            let target = match (document, theme, &existing) {
                (Some(d), _, _) => MemoTarget::Document {
                    document_id: find::document(&view, &d)?,
                },
                (None, Some(theme), _) => MemoTarget::Theme {
                    theme: theme.trim().to_string(),
                },
                (None, None, Some(m)) => m.target.clone(),
                (None, None, None) => {
                    return Err(CliError::Usage(
                        "say what the memo is about: --document or --theme".into(),
                    ));
                }
            };
            let saved = ctx
                .projects
                .save_memo(project, target, &heading, &body, existing.map(|m| m.id))
                .map_err(refused)?;
            out.say(
                format!(
                    "saved memo {} {}",
                    short(saved.id),
                    target_words(&saved.target, &title)
                ),
                json!({ "event": "memo", "memo": saved }),
            );
        }
        Some(MemoAction::Delete { memo }) => {
            let all = ctx.projects.memos(project, None).map_err(refused)?;
            let id = find::memo(&all, &memo, &view.project.name)?.id;
            ctx.projects.delete_memo(project, id).map_err(refused)?;
            out.say(
                format!("deleted memo {}", short(id)),
                json!({ "event": "deleted", "memo": id }),
            );
        }
        Some(MemoAction::Export { file }) => {
            let markdown = ctx.projects.memos_export(project).map_err(refused)?;
            let file = absolute(&file);
            write_whole(&file, markdown.as_bytes()).map_err(|e| {
                CliError::Other(format!("{} cannot be written: {e}", file.display()))
            })?;
            written(out, &file);
        }
    }
    Ok(Code::Done)
}

fn written(out: Out, file: &Path) {
    out.say(
        format!("wrote {}", file.display()),
        json!({ "event": "written", "file": file }),
    );
}

/// A table export written where asked, its files said, renamed ones too.
pub(super) fn table(
    ctx: &Ctx,
    file: &Path,
    asked: Asked,
    table: &kalamu_core::Table,
    out: Out,
) -> Result<Code, CliError> {
    let file = absolute(file);
    let written = write_table(&file, asked, table, &ctx.shell.exports);
    say_written(&file, written, out)?;
    Ok(Code::Done)
}

/// The files an export wrote said, or why it wrote none.
pub(crate) fn say_written(
    file: &Path,
    written: Result<Vec<(PathBuf, bool)>, TableNotWritten>,
    out: Out,
) -> Result<(), CliError> {
    let files = written.map_err(|e| match e {
        TableNotWritten::Made(m) => CliError::Other(format!("the table cannot be made: {m}")),
        TableNotWritten::NoName(p) => {
            CliError::Other(format!("no free name is left beside {}", p.display()))
        }
        TableNotWritten::File(e) => {
            CliError::Other(format!("{} cannot be written: {e}", file.display()))
        }
    })?;
    for (path, renamed) in files {
        if renamed {
            out.note(format!(
                "(a file of yours had its name: {} written instead)",
                path.display()
            ));
        }
        self::written(out, &path);
    }
    Ok(())
}

/// A project's descriptions, an analysis's answers, its documents compared, its review list or a
/// selection that went on, written to files.
pub fn export(ctx: &Ctx, what: ExportAction, out: Out) -> Result<Code, CliError> {
    match what {
        ExportAction::Descriptions {
            project,
            file,
            collection,
            profile,
        } => {
            let view = find::view(ctx, &project)?;
            let collection = collection
                .map(|c| find::collection(&view, &c))
                .transpose()?;
            let profile = match profile {
                Some(asked) => Some(super::profiles::named(ctx.shell, &asked)?),
                None => None,
            };
            let store = ctx.shell.store.clone();
            let dictionary =
                kalamu_dictionary::Dictionary::new(store.clone(), store.clone(), store);
            let (json, rows) = shared::descriptions(
                &ctx.projects,
                &dictionary,
                view.project.id,
                collection,
                profile.as_ref(),
            )
            .map_err(not_read)?;
            table(ctx, &file, Asked::Json(json), &rows, out)
        }
        ExportAction::Answers {
            project,
            job,
            file,
            setup,
        } => {
            let p = find::project(ctx, &project)?;
            let id = crate::jobs::find_job(&ctx.shell.engine, &job)?;
            let setup = find::setup(&ctx.shell.engine.job(id)?, setup.as_deref())?;
            let rows = ctx
                .projects
                .answers_table(p.id, id, setup)
                .map_err(refused)?;
            table(ctx, &file, Asked::Workbook, &rows, out)
        }
        ExportAction::Review {
            project,
            file,
            collection,
            documents,
        } => {
            let view = find::view(ctx, &project)?;
            let selection = match (collection, documents.is_empty()) {
                (Some(c), _) => QueueSelection::Collection {
                    id: find::collection(&view, &c)?,
                },
                (None, false) => QueueSelection::Documents {
                    ids: find::documents(&view, &documents)?,
                },
                (None, true) => QueueSelection::Project,
            };
            let manifest = shared::review_manifest(
                &ctx.projects,
                &ctx.shell.engine,
                view.project.id,
                &selection,
            )
            .map_err(not_read)?;
            let json = manifest.json().map_err(refused)?;
            table(ctx, &file, Asked::Json(json), &manifest.table(), out)
        }
        ExportAction::Selection {
            project,
            selection,
            file,
        } => {
            let p = find::project(ctx, &project)?;
            let all = ctx.projects.handoffs(p.id).map_err(refused)?;
            let id = super::continued::one_of(&all, &selection, &p.name)?.id;
            let record = ctx.projects.handoff(id).map_err(refused)?;
            let manifest = ctx.projects.selection_manifest(record).map_err(refused)?;
            let json = manifest.json().map_err(refused)?;
            table(ctx, &file, Asked::Json(json), &manifest.table(), out)
        }
        ExportAction::Matrix {
            project,
            file,
            profile,
            asked,
        } => super::matrix::export(ctx, &project, &file, *asked, profile.as_deref(), out),
        ExportAction::Evidence {
            project,
            file,
            asked,
        } => super::matrix::export_evidence(ctx, &project, &file, *asked, out),
        ExportAction::Qda { project, file } => super::qda::project(ctx, &project, &file, out),
    }
}
