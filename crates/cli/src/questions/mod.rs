//! Question sets: the closed questions a quick decision asks of each file, saved under a name,
//! listed, shown, made, edited question by question, renamed, copied, deleted, exported and
//! imported. A set made here is the file the app's question-set editor saves, in the same
//! folder, so the app offers it too; every change goes through the app's own code: the library
//! and its folder through `crates/shell/src/questions.rs`, each edit through the editor's rules
//! (`kalamu_prompts::QuestionEdit`), and saving checks the set as the editor's *Save* does.

mod edit;

use std::path::{Path, PathBuf};

use clap::Subcommand;
use kalamu_core::decision::QuestionKind;
use kalamu_prompts::{QuestionLibrary, SavedQuestions};
use serde_json::{Value, json};

use crate::exit::{CliError, Code};
use crate::output::Out;
use crate::shell::Shell;
use kalamu_shell::questions::{self as shared, QuestionsError};

#[derive(Subcommand)]
pub enum QuestionsAction {
    /// Show a question set's questions, each with its kind, its key and its options or levels.
    Show {
        /// The question set: its id or its name.
        set: String,
    },
    /// Save a question set of your own: its first question from the options below, or every
    /// question from a file.
    New(Box<edit::NewArgs>),
    /// Add a question after the others: yes or no unless options or levels are given.
    Add(Box<edit::AddArgs>),
    /// Change a question: what is not named stays as it is, its key too.
    Change(Box<edit::ChangeArgs>),
    /// Move a question to another place.
    Move {
        /// The question set: its id or its name.
        set: String,
        /// The question: its number, as `questions show` lists it, or its key.
        question: String,
        /// Its new place, from 1.
        #[arg(long, value_name = "N")]
        to: u32,
    },
    /// Remove a question from a set.
    Remove {
        /// The question set: its id or its name.
        set: String,
        /// The question: its number, as `questions show` lists it, or its key.
        question: String,
    },
    /// Give a question set another name.
    Rename {
        /// The question set: its id or its name.
        set: String,
        /// Its new name.
        name: String,
    },
    /// Make a copy of a question set, to change without touching the first.
    Duplicate {
        /// The question set to copy: its id or its name.
        set: String,
        /// The copy's name.
        #[arg(long)]
        name: String,
    },
    /// Delete a question set; the jobs that asked it keep their answers.
    Delete {
        /// The question set: its id or its name.
        set: String,
        /// Do not ask for confirmation first.
        #[arg(long, short = 'y')]
        yes: bool,
    },
    /// Write question sets to a file to share, as the app's *Export* writes it.
    Export {
        /// The question sets: each by its id or its name.
        #[arg(required = true, value_name = "SET")]
        sets: Vec<String>,
        /// The file to write.
        #[arg(long, value_name = "FILE")]
        to: PathBuf,
        /// Replace the file when one is already there.
        #[arg(long)]
        replace: bool,
    },
    /// Add the question sets of a shared file as sets of your own.
    Import {
        /// The file the app's *Export* (or `questions export`) wrote.
        file: PathBuf,
    },
}

/// `questions` and its subcommands.
pub fn dispatch(
    shell: &Shell,
    action: Option<QuestionsAction>,
    out: Out,
) -> Result<Code, CliError> {
    let mut library = library(shell)?;
    match action {
        None => list(&library, out),
        Some(QuestionsAction::Show { set }) => show(&library, &set, out),
        Some(QuestionsAction::New(asked)) => edit::new(&mut library, *asked, out),
        Some(QuestionsAction::Add(asked)) => edit::add(&mut library, *asked, out),
        Some(QuestionsAction::Change(asked)) => edit::change(&mut library, *asked, out),
        Some(QuestionsAction::Move { set, question, to }) => {
            edit::move_to(&mut library, &set, &question, to, out)
        }
        Some(QuestionsAction::Remove { set, question }) => {
            edit::remove(&mut library, &set, &question, out)
        }
        Some(QuestionsAction::Rename { set, name }) => rename(&mut library, &set, &name, out),
        Some(QuestionsAction::Duplicate { set, name }) => duplicate(&mut library, &set, &name, out),
        Some(QuestionsAction::Delete { set, yes }) => delete(&mut library, &set, yes, out),
        Some(QuestionsAction::Export { sets, to, replace }) => {
            export(&library, &sets, &to, replace, out)
        }
        Some(QuestionsAction::Import { file }) => import(&mut library, &file, out),
    }
}

/// The data folder's saved question sets.
pub(crate) fn library(shell: &Shell) -> Result<QuestionLibrary, CliError> {
    shared::open(&shell.data)
        .map_err(|e| CliError::Other(format!("the question sets cannot be read: {e}")))
}

/// The saved set with the id `asked`, or named so (any case).
pub(crate) fn find(library: &QuestionLibrary, asked: &str) -> Result<SavedQuestions, CliError> {
    shared::find(library, asked).map_err(|e| match e {
        QuestionsError::NotFound(_) => {
            CliError::NotFound(format!("{e}: `kalamu-cli questions` lists them"))
        }
        e => CliError::Other(e.to_string()),
    })
}

/// The saved sets, by name.
fn list(library: &QuestionLibrary, out: Out) -> Result<Code, CliError> {
    let all = library.list();
    if all.is_empty() {
        out.note("No question set is saved yet: `kalamu-cli questions new` makes one.");
    }
    for saved in &all {
        out.say(
            format!(
                "{:<46} {:<13} {}",
                saved.id,
                count(saved.set.questions.len()),
                saved.name
            ),
            listed(saved),
        );
    }
    Ok(Code::Done)
}

/// A saved set as `questions --json` lists it.
pub(crate) fn listed(saved: &SavedQuestions) -> Value {
    json!({
        "event": "question_set",
        "id": saved.id,
        "name": saved.name,
        "description": saved.description,
        "questions": saved.set.questions.len(),
    })
}

/// A saved set as `questions show --json` writes it: the set as the app saves it.
pub(crate) fn shown(saved: &SavedQuestions) -> Value {
    json!({ "event": "question_set", "question_set": saved })
}

/// One set in full, its questions numbered from 1 as the other subcommands take them.
fn show(library: &QuestionLibrary, asked: &str, out: Out) -> Result<Code, CliError> {
    let saved = find(library, asked)?;
    if out.json {
        out.say("", shown(&saved));
        return Ok(Code::Done);
    }
    out.note(format!("{} ({})", saved.name, saved.id));
    if !saved.description.is_empty() {
        out.note(&saved.description);
    }
    for line in described(&saved) {
        out.note(line);
    }
    Ok(Code::Done)
}

/// The lines `questions show` writes for each question.
pub(crate) fn described(saved: &SavedQuestions) -> Vec<String> {
    let mut lines = Vec::new();
    for (i, q) in saved.set.questions.iter().enumerate() {
        lines.push(format!("{}. {}  [{}]", i + 1, q.instructions, q.key));
        match &q.kind {
            QuestionKind::YesNo { yes, no } => {
                lines.push("   yes or no".into());
                if let Some(yes) = yes {
                    lines.push(format!("   yes: {yes}"));
                }
                if let Some(no) = no {
                    lines.push(format!("   no: {no}"));
                }
            }
            QuestionKind::Choice { options } => {
                lines.push("   one choice among:".into());
                for o in options {
                    if o.description.is_empty() {
                        lines.push(format!("   - {}", o.id));
                    } else {
                        lines.push(format!("   - {}: {}", o.id, o.description));
                    }
                }
            }
            QuestionKind::Scale { levels } => {
                lines.push("   a scale, lowest first:".into());
                for (n, level) in levels.iter().enumerate() {
                    lines.push(format!("   {}. {level}", n + 1));
                }
            }
        }
    }
    lines
}

fn count(n: usize) -> String {
    if n == 1 {
        "1 question".into()
    } else {
        format!("{n} questions")
    }
}

/// Another name, one no other set has (`name (2)` when it is taken), as the app's list renames.
fn rename(
    library: &mut QuestionLibrary,
    asked: &str,
    name: &str,
    out: Out,
) -> Result<Code, CliError> {
    let saved = find(library, asked)?;
    let renamed = library
        .rename(&saved.id, name)
        .map_err(|e| CliError::Usage(format!("the question set cannot be renamed: {e}")))?;
    said_saved(&renamed, out);
    Ok(Code::Done)
}

/// A copy under a name not yet taken, as the editor's *Duplicate* makes it.
fn duplicate(
    library: &mut QuestionLibrary,
    asked: &str,
    name: &str,
    out: Out,
) -> Result<Code, CliError> {
    let saved = find(library, asked)?;
    let copy = library
        .duplicate(&saved.id, name)
        .map_err(|e| CliError::Usage(format!("the question set cannot be copied: {e}")))?;
    out.say(
        format!("Copied “{}” as “{}” ({}).", saved.name, copy.name, copy.id),
        json!({
            "event": "question_set_saved",
            "id": copy.id,
            "name": copy.name,
            "questions": copy.set.questions.len(),
            "copy_of": saved.id,
        }),
    );
    Ok(Code::Done)
}

/// A set deleted, as the editor's *Delete* does: asked first at a terminal, refused without
/// `--yes` elsewhere.
fn delete(
    library: &mut QuestionLibrary,
    asked: &str,
    yes: bool,
    out: Out,
) -> Result<Code, CliError> {
    let saved = find(library, asked)?;
    let question = format!("Delete the question set “{}”? [y/N] ", saved.name);
    if !yes && !crate::commands::confirmed(out, &question) {
        return Err(CliError::Usage(
            "nothing deleted: run again with --yes to delete without being asked".into(),
        ));
    }
    library
        .delete(&saved.id)
        .map_err(|e| CliError::Other(format!("the question set cannot be deleted: {e}")))?;
    out.say(
        format!("Deleted question set “{}”.", saved.name),
        json!({ "event": "question_set_deleted", "id": saved.id, "name": saved.name }),
    );
    Ok(Code::Done)
}

/// Sets written to a file to share, as the app's *Export* writes it; the file is replaced only
/// with `replace`, as the app's save dialog asks first.
fn export(
    library: &QuestionLibrary,
    asked: &[String],
    to: &Path,
    replace: bool,
    out: Out,
) -> Result<Code, CliError> {
    let mut ids: Vec<String> = Vec::new();
    for one in asked {
        let id = find(library, one)?.id;
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    let to = crate::session::resolve(to);
    if to.exists() && !replace {
        return Err(CliError::Usage(format!(
            "{} is already there: add --replace to replace it",
            to.display()
        )));
    }
    shared::export(library, &ids, &to).map_err(|e| CliError::Other(e.to_string()))?;
    out.say(
        format!(
            "Exported {} question set(s) to {}.",
            ids.len(),
            to.display()
        ),
        json!({ "event": "question_sets_exported", "ids": ids, "file": to }),
    );
    Ok(Code::Done)
}

/// The sets of a shared file added as the researcher's own, never replacing one already here.
fn import(library: &mut QuestionLibrary, file: &Path, out: Out) -> Result<Code, CliError> {
    let file = crate::session::resolve(file);
    let added = shared::import(library, &file).map_err(|e| file_error(&file, e))?;
    if added.is_empty() {
        out.note("The file holds no question sets.");
    }
    for saved in &added {
        out.say(
            format!("Imported question set “{}” ({}).", saved.name, saved.id),
            json!({
                "event": "question_set_imported",
                "id": saved.id,
                "name": saved.name,
                "questions": saved.set.questions.len(),
            }),
        );
    }
    Ok(Code::Done)
}

/// Why a file was not read: not found, unreadable, or not a file of question sets.
pub(crate) fn file_error(file: &Path, e: QuestionsError) -> CliError {
    match e {
        QuestionsError::File(_, io) if io.kind() == std::io::ErrorKind::NotFound => {
            CliError::NotFound(format!("{} cannot be found", file.display()))
        }
        QuestionsError::File(..) => CliError::Other(e.to_string()),
        e => CliError::Usage(format!(
            "{} cannot be read as question sets: {e}",
            file.display()
        )),
    }
}

pub(crate) fn said_saved(saved: &SavedQuestions, out: Out) {
    out.say(
        format!(
            "Saved question set “{}” ({}), {}.",
            saved.name,
            saved.id,
            count(saved.set.questions.len())
        ),
        json!({
            "event": "question_set_saved",
            "id": saved.id,
            "name": saved.name,
            "questions": saved.set.questions.len(),
        }),
    );
}
