//! `projects new-files`: what is new in the folders a project's documents came from (#589),
//! found, added and left out as the *Projects* page does it (`kalamu_shell::new_files`), and the
//! folders looked in. Nothing is added unasked, no job is started, and nothing is sent.

use std::path::{Path, PathBuf};

use kalamu_core::new_files::{is_inside, same_place};
use kalamu_core::{NewFile, NewFiles, NewInFolder, Project, ReadLike, StopSignal};
use kalamu_projects::FolderAsk;
use serde_json::json;

use super::find::{self, refused};
use super::organise::{ToAdd, add_files};
use super::{Ctx, NewFilesAction};
use crate::exit::{CliError, Code};
use crate::listed::Titles;
use crate::output::{Out, short};

pub fn dispatch(
    ctx: &Ctx,
    asked: &str,
    left_out: bool,
    action: Option<NewFilesAction>,
    out: Out,
) -> Result<Code, CliError> {
    match action {
        None => list(ctx, &find::project(ctx, asked)?, left_out, out),
        Some(NewFilesAction::Add { files, collection }) => {
            add(ctx, asked, &files, collection.as_deref(), out)
        }
        Some(NewFilesAction::LeaveOut { files }) => leave_out(ctx, asked, &files, out),
        Some(NewFilesAction::Look { folder, as_before }) => {
            look(ctx, asked, &folder, as_before, out)
        }
        Some(NewFilesAction::Stop { folder }) => stop(ctx, asked, &folder, out),
    }
}

fn found(ctx: &Ctx, project: &Project, left_out: bool) -> Result<NewFiles, CliError> {
    ctx.looker()
        .find(project.id, left_out, &StopSignal::default(), &mut |_| {})
        .map_err(refused)
}

/// Every folder looked in with what is new in it, those not looked in, and the jobs that read
/// the project's files of these kinds last.
fn list(ctx: &Ctx, project: &Project, left_out: bool, out: Out) -> Result<Code, CliError> {
    let found = found(ctx, project, left_out)?;
    for folder in &found.folders {
        say_folder(folder, out);
        for (files, left_out) in [(&folder.new, false), (&folder.left_out, true)] {
            for file in files {
                say_file(folder, file, left_out, out);
            }
        }
    }
    for folder in &found.not_looked_in {
        let why = if folder.stopped {
            "you asked not to"
        } else {
            "most of what it holds is not the project's"
        };
        out.say(
            format!("{}: not looked in, {why}", folder.folder),
            json!({
                "event": "project_folder",
                "folder": folder.folder,
                "looked_in": false,
                "stopped": folder.stopped,
            }),
        );
    }
    if found.folders.is_empty() {
        out.note(
            "No folder to look in: one is looked in once it gave the project two files, or was \
             added to it.",
        );
    }
    if found.folders.iter().all(|f| f.new.is_empty()) {
        out.say("Nothing new.", json!({ "event": "nothing_new" }));
    } else {
        out.note(format!(
            "`kalamu-cli projects new-files \"{0}\" add` adds what is new; `… leave-out` leaves \
             it out.",
            project.name
        ));
    }
    say_like(project, &found.like, "Once added:", out);
    Ok(Code::Done)
}

fn say_folder(folder: &NewInFolder, out: Out) {
    let with = if folder.deep {
        " and its sub-folders"
    } else {
        ""
    };
    let holds = if folder.away {
        "not there now, or it may not be read".to_string()
    } else if folder.cut_short {
        format!(
            "{} new, and too large to be looked through whole",
            folder.new.len()
        )
    } else {
        format!("{} new", folder.new.len())
    };
    out.say(
        format!("{}{with}: {holds}", folder.folder),
        json!({
            "event": "project_folder",
            "folder": folder.folder,
            "looked_in": true,
            "sub_folders": folder.deep,
            "new": folder.new.len(),
            "away": folder.away,
            "cut_short": folder.cut_short,
        }),
    );
}

fn say_file(folder: &NewInFolder, file: &NewFile, left_out: bool, out: Out) {
    let state = if left_out { "left out" } else { "new" };
    out.say(
        format!("  {state}  {}", file.path),
        json!({
            "event": "new_file",
            "folder": folder.folder,
            "left_out": left_out,
            "file": file,
        }),
    );
}

/// The job that read the project's files of each of these kinds last, and the command that
/// reads the new ones as it did, `once` they are added: what the app offers as New job's set-up.
fn say_like(project: &Project, like: &[ReadLike], once: &str, out: Out) {
    for like in like {
        let kind = serde_json::to_value(like.kind).unwrap_or_default();
        let kind = kind.as_str().unwrap_or_default();
        let job = short(like.job_id);
        out.say(
            format!(
                "{once} `kalamu-cli run --like {job} --project \"{}\" --only-new` reads, as job \
                 {job} “{}” read the project's last {kind} file, what it has not read yet.",
                project.name, like.name
            ),
            json!({ "event": "read_like", "like": like }),
        );
    }
}

/// Those of `files` that `asked` names, by their paths or by a folder they are in; all of them
/// when nothing is named, and refused when something named is none of them.
fn named<'a>(
    files: impl Iterator<Item = &'a NewFile>,
    asked: &[PathBuf],
) -> Result<Vec<NewFile>, CliError> {
    let files: Vec<&NewFile> = files.collect();
    let asked = asked.iter().map(|path| crate::kept_path(path));
    let asked: Vec<String> = asked.collect::<Result<_, _>>()?;
    if let Some(none) = asked
        .iter()
        .find(|asked| !files.iter().any(|f| is_inside(&f.path, asked)))
    {
        return Err(CliError::NotFound(format!(
            "{none} is not among what is new in this project's folders"
        )));
    }
    let wanted = |f: &&&NewFile| asked.is_empty() || asked.iter().any(|a| is_inside(&f.path, a));
    Ok(files.iter().filter(wanted).copied().cloned().collect())
}

/// Adds what is new to the project, or the files named, left out before or not. One that cannot
/// be read stays new, and the command ends as unfinished.
fn add(
    ctx: &Ctx,
    asked: &str,
    files: &[PathBuf],
    collection: Option<&str>,
    out: Out,
) -> Result<Code, CliError> {
    let view = find::view(ctx, asked)?;
    let collection = collection.map(|c| find::collection(&view, c)).transpose()?;
    let found = found(ctx, &view.project, !files.is_empty())?;
    let new = found.folders.iter().flat_map(|f| &f.new);
    let left_out = found.folders.iter().flat_map(|f| &f.left_out);
    let chosen = if files.is_empty() {
        new.cloned().collect()
    } else {
        // A folder named gives what is new in it; what was left out there is named itself.
        let itself = |f: &&NewFile| {
            files
                .iter()
                .filter_map(|asked| crate::kept_path(asked).ok())
                .any(|asked| same_place(&f.path, &asked))
        };
        named(new.chain(left_out.filter(itself)), files)?
    };
    if chosen.is_empty() {
        out.say("Nothing new to add.", json!({ "event": "nothing_new" }));
        return Ok(Code::Done);
    }
    let like = found.like.iter();
    let like: Vec<ReadLike> = like
        .filter(|like| chosen.iter().any(|f| f.kind == like.kind))
        .cloned()
        .collect();
    let paths: Vec<String> = chosen.into_iter().map(|f| f.path).collect();
    let to_add = ToAdd {
        paths: &paths,
        named: &[],
        titles: &Titles::default(),
    };
    let code = add_files(ctx, view.project.id, to_add, collection, out)?;
    say_like(&view.project, &like, "Now", out);
    Ok(code)
}

/// Leaves out what is new, or the files named: they are not said new again.
fn leave_out(ctx: &Ctx, asked: &str, files: &[PathBuf], out: Out) -> Result<Code, CliError> {
    let project = find::project(ctx, asked)?;
    let found = found(ctx, &project, false)?;
    let chosen = named(found.folders.iter().flat_map(|f| &f.new), files)?;
    if chosen.is_empty() {
        out.say(
            "Nothing new to leave out.",
            json!({ "event": "nothing_new" }),
        );
        return Ok(Code::Done);
    }
    ctx.projects
        .leave_out(project.id, &chosen)
        .map_err(refused)?;
    for folder in &found.folders {
        for file in folder.new.iter().filter(|f| chosen.contains(f)) {
            say_file(folder, file, true, out);
        }
    }
    Ok(Code::Done)
}

/// Looks in a folder from now on, then lists what is new, as the app does.
fn look(
    ctx: &Ctx,
    asked: &str,
    folder: &Path,
    as_before: bool,
    out: Out,
) -> Result<Code, CliError> {
    let project = find::project(ctx, asked)?;
    let folder = crate::kept_path(folder)?;
    if !Path::new(&folder).is_dir() {
        return Err(CliError::NotFound(format!("{folder} is not a folder")));
    }
    let ask = if as_before {
        FolderAsk::Look
    } else {
        FolderAsk::Through
    };
    if as_before && !ctx.looker().knows(project.id, &folder).map_err(refused)? {
        return Err(none_of_its_folders(&folder));
    }
    ctx.projects
        .ask_of_folder(project.id, &folder, ask)
        .map_err(refused)?;
    list(ctx, &project, false, out)
}

fn stop(ctx: &Ctx, asked: &str, folder: &Path, out: Out) -> Result<Code, CliError> {
    let project = find::project(ctx, asked)?;
    let folder = crate::kept_path(folder)?;
    if !ctx.looker().knows(project.id, &folder).map_err(refused)? {
        return Err(none_of_its_folders(&folder));
    }
    ctx.projects
        .ask_of_folder(project.id, &folder, FolderAsk::Stop)
        .map_err(refused)?;
    out.say(
        format!("{folder}: not looked in from now on"),
        json!({
            "event": "project_folder",
            "folder": folder,
            "looked_in": false,
            "stopped": true,
        }),
    );
    Ok(Code::Done)
}

fn none_of_its_folders(folder: &str) -> CliError {
    CliError::NotFound(format!(
        "{folder} is not one of the folders this project's documents came from: `kalamu-cli \
         projects new-files` lists them"
    ))
}
