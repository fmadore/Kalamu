//! `kalamu-cli profiles`: the export profiles of *Export descriptions*, the columns of a
//! project's descriptions export chosen, ordered and named, kept in the app's folder
//! (`export-profiles/`, `crates/shell/src/profiles.rs`) so the app offers what is saved here and the other
//! way round. Listed, shown, made from a starter, saved from a JSON file (`profiles show --json`
//! writes one), checked, copied, deleted, shared as a template and imported; and the fields a
//! project's analyses answered, for a column to take an answer from. `projects export
//! descriptions --profile` writes with one.

use std::path::{Path, PathBuf};

use clap::{Subcommand, ValueEnum};
use kalamu_core::{ExportProfile, ProfileStarter, ProfileValue};
use kalamu_prompts::ProfileLibrary;
use serde_json::json;

use super::{Ctx, find};
use crate::exit::{CliError, Code};
use crate::output::Out;
use crate::shell::Shell;
use kalamu_shell::profiles::{self as shared, NotShared};

#[derive(Subcommand)]
pub enum ProfilesAction {
    /// Show one profile: its columns in order, each with where its value comes from; with
    /// --json, the profile itself, which `profiles save` reads back.
    Show {
        /// The profile, by name (any case) or id.
        profile: String,
    },
    /// Make a profile from the columns a new one starts with, and save it.
    New {
        /// Its name.
        name: String,
        /// Every column of the default export, or the parts that have a Dublin Core term.
        #[arg(long, value_enum, default_value = "every")]
        from: Starter,
        /// Save over the profile already saved under this name.
        #[arg(long)]
        replace: bool,
    },
    /// Save a profile from a JSON file: one `profiles show --json` wrote, changed, a shared
    /// one, or written by hand. Checked first, as *Save profile* checks it.
    Save {
        /// The JSON file; - for the standard input.
        file: PathBuf,
        /// Save over the profile already saved under its name or id.
        #[arg(long)]
        replace: bool,
    },
    /// Say whether a profile in a JSON file can be saved, and what keeps it from it; nothing is
    /// saved.
    Check {
        /// The JSON file; - for the standard input.
        file: PathBuf,
    },
    /// Make a copy of a profile under a new name.
    Duplicate {
        /// The profile, by name (any case) or id.
        profile: String,
        /// The copy's name; a number is added when it is taken.
        #[arg(long)]
        name: String,
    },
    /// Delete a saved profile; files already exported stay as they are.
    Delete {
        /// The profile, by name (any case) or id.
        profile: String,
        /// Do not ask for confirmation first.
        #[arg(long, short = 'y')]
        yes: bool,
    },
    /// Write a profile as a file another Kalamu imports, its fixed texts left empty unless
    /// asked: they may belong to one project.
    Share {
        /// The profile, by name (any case) or id.
        profile: String,
        /// The file to write (.json is added).
        file: PathBuf,
        /// Keep the fixed texts in the file.
        #[arg(long)]
        fixed_texts: bool,
        /// Replace the file when one is already there.
        #[arg(long)]
        replace: bool,
    },
    /// Add a profile shared as a file, under a name not yet taken.
    Import {
        /// The JSON file a Kalamu shared.
        file: PathBuf,
    },
    /// The fields a project's analyses answered, by key: what an `answer` or `labelled` column
    /// names.
    Fields {
        /// The project, by name (any case) or the first characters of its id.
        project: String,
    },
}

/// What a new profile starts from.
#[derive(Clone, Copy, ValueEnum)]
pub enum Starter {
    Every,
    DublinCore,
}

impl From<Starter> for ProfileStarter {
    fn from(starter: Starter) -> Self {
        match starter {
            Starter::Every => Self::Every,
            Starter::DublinCore => Self::DublinCore,
        }
    }
}

/// Runs `kalamu-cli profiles`.
pub fn dispatch(shell: &Shell, action: Option<ProfilesAction>, out: Out) -> Result<Code, CliError> {
    let Some(action) = action else {
        return list(shell, out);
    };
    match action {
        ProfilesAction::Show { profile } => show(shell, &profile, out),
        ProfilesAction::New {
            name,
            from,
            replace,
        } => {
            // The rest as a profile's file leaves it: Kalamu's own defaults.
            let profile = serde_json::from_value(json!({
                "name": name,
                "columns": ProfileStarter::from(from).columns(),
                "updated_at": 0,
            }))
            .map_err(|e| CliError::Other(format!("the profile cannot be made: {e}")))?;
            save_one(shell, profile, replace, out)
        }
        ProfilesAction::Save { file, replace } => save_one(shell, read(&file)?, replace, out),
        ProfilesAction::Check { file } => check(&read(&file)?, out),
        ProfilesAction::Duplicate { profile, name } => duplicate(shell, &profile, &name, out),
        ProfilesAction::Delete { profile, yes } => delete(shell, &profile, yes, out),
        ProfilesAction::Share {
            profile,
            file,
            fixed_texts,
            replace,
        } => share(shell, &profile, &file, fixed_texts, replace, out),
        ProfilesAction::Import { file } => import(shell, &file, out),
        ProfilesAction::Fields { project } => fields(&Ctx::new(shell), &project, out),
    }
}

/// The app's profile library, in the data folder the command line holds.
fn library(shell: &Shell) -> Result<ProfileLibrary, CliError> {
    shared::open(&shell.data)
        .map_err(|e| CliError::Other(format!("the export profiles cannot be opened: {e}")))
}

/// The saved profile with the id `asked`, or named so, ignoring case.
pub(crate) fn named(shell: &Shell, asked: &str) -> Result<ExportProfile, CliError> {
    find(&library(shell)?, asked)
}

fn find(library: &ProfileLibrary, asked: &str) -> Result<ExportProfile, CliError> {
    let all = library.list();
    let wanted = asked.trim();
    all.iter()
        .find(|p| p.id == wanted)
        .or_else(|| {
            all.iter()
                .find(|p| p.name.to_lowercase() == wanted.to_lowercase())
        })
        .cloned()
        .ok_or_else(|| {
            CliError::NotFound(format!(
                "no export profile “{asked}”: `kalamu-cli profiles` lists them"
            ))
        })
}

fn list(shell: &Shell, out: Out) -> Result<Code, CliError> {
    let profiles = library(shell)?.list();
    if profiles.is_empty() {
        out.note(
            "No export profiles: make one in Kalamu's *Export descriptions*, or with \
             `kalamu-cli profiles new`.",
        );
    }
    for p in profiles {
        out.say(
            format!("{:<30} {} column(s)  {}", p.name, p.columns.len(), p.id),
            json!({
                "event": "profile",
                "id": p.id,
                "name": p.name,
                "columns": p.columns.len(),
            }),
        );
    }
    Ok(Code::Done)
}

fn show(shell: &Shell, asked: &str, out: Out) -> Result<Code, CliError> {
    let profile = named(shell, asked)?;
    if out.json {
        out.say("", json!({ "event": "profile", "profile": profile }));
        return Ok(Code::Done);
    }
    out.note(format!(
        "Export profile “{}” ({})",
        profile.name, profile.id
    ));
    for (i, column) in profile.columns.iter().enumerate() {
        out.note(format!(
            "  {:>2}. {:<28} {}",
            i + 1,
            column.heading,
            value_words(&column.value)
        ));
    }
    out.note(format!(
        "  between a list's items “{}”; an empty cell holds “{}”; line breaks {}",
        profile.list_separator,
        profile.missing,
        if profile.join_lines {
            "made a space"
        } else {
            "kept"
        }
    ));
    Ok(Code::Done)
}

/// Where a column takes its value from, in a few words.
fn value_words(value: &ProfileValue) -> String {
    match value {
        ProfileValue::DocumentId => "document id".into(),
        ProfileValue::Title => "title".into(),
        ProfileValue::FileName => "file name".into(),
        ProfileValue::Path => "path".into(),
        ProfileValue::Project => "project name".into(),
        ProfileValue::Collections => "collections".into(),
        ProfileValue::Tags => "tags".into(),
        ProfileValue::CitationKey => "citation key".into(),
        ProfileValue::Part { field } => format!("description: {}", field.as_str()),
        ProfileValue::From { field } => format!("where {} came from", field.as_str()),
        ProfileValue::Fixed { text } => format!("the text “{text}”"),
        ProfileValue::Status { task } => format!("{}: how far reviewed", task.as_str()),
        ProfileValue::Model { task } => format!("{}: model", task.as_str()),
        ProfileValue::Text { task } => format!("{}: text, as corrected", task.as_str()),
        ProfileValue::Answer { key } => format!("analysis: the answer “{key}”"),
        ProfileValue::Labelled { key } => {
            format!("analysis: the answer “{key}”, under the dictionary's labels")
        }
    }
}

/// A profile from a JSON file: what `profiles show --json` writes, a shared file, or the profile
/// alone; one written by hand needs no `id` nor `updated_at`.
fn read(file: &Path) -> Result<ExportProfile, CliError> {
    let text = if file.as_os_str() == "-" {
        crate::session::read_stdin_to_string()
            .map_err(|e| CliError::Other(format!("the standard input cannot be read: {e}")))?
    } else {
        crate::pipelines::read_file(file)?
    };
    let value: serde_json::Value = serde_json::from_str(&text)
        .map_err(|e| CliError::Usage(format!("{} is not JSON: {e}", file.display())))?;
    let mut value = match value.get("profile") {
        Some(inner) if inner.is_object() => inner.clone(),
        _ => value,
    };
    if let Some(fields) = value.as_object_mut() {
        fields.entry("updated_at").or_insert(json!(0));
    }
    serde_json::from_value(value).map_err(|e| {
        CliError::Usage(format!(
            "{} does not hold an export profile as `profiles show --json` writes it: {e}",
            file.display()
        ))
    })
}

/// What keeps `profile` from being saved, as *Save profile* says it, the column numbered from 1.
fn problem(profile: &ExportProfile, out: Out) -> Result<(), CliError> {
    match profile.clone().tidied().check() {
        Ok(()) => Ok(()),
        Err(e) => {
            out.say(
                format!("cannot be saved: {e}"),
                json!({ "event": "profile_problem", "problem": e, "code": e.code() }),
            );
            Err(CliError::Usage(format!("the profile cannot be saved: {e}")))
        }
    }
}

fn check(profile: &ExportProfile, out: Out) -> Result<Code, CliError> {
    problem(profile, out)?;
    out.say(
        format!("“{}” can be saved.", profile.name.trim()),
        json!({ "event": "profile_checked", "name": profile.name.trim() }),
    );
    Ok(Code::Done)
}

/// A profile saved as *Save profile* saves it, checked first. One already saved under its name
/// or id is saved over only with `replace`; an id not given by this folder (a profile from
/// another computer) makes a new profile.
fn save_one(
    shell: &Shell,
    mut profile: ExportProfile,
    replace: bool,
    out: Out,
) -> Result<Code, CliError> {
    problem(&profile, out)?;
    let mut library = library(shell)?;
    let saved = library.list();
    let by_id = saved
        .iter()
        .find(|p| !profile.id.is_empty() && p.id == profile.id);
    if by_id.is_none() {
        profile.id = String::new();
    }
    let name = profile.name.trim().to_lowercase();
    let by_name = saved.iter().find(|p| p.name.to_lowercase() == name);
    if let (Some(a), Some(b)) = (by_id, by_name)
        && a.id != b.id
    {
        return Err(CliError::Usage(format!(
            "another profile is already named “{}”: give this one another name",
            b.name
        )));
    }
    if let Some(existing) = by_id.or(by_name) {
        if !replace {
            return Err(CliError::Usage(format!(
                "a profile “{}” is already saved: add --replace to save over it",
                existing.name
            )));
        }
        profile.id = existing.id.clone();
    }
    let saved = library
        .save(profile)
        .map_err(|e| CliError::Usage(format!("the profile cannot be saved: {e}")))?;
    out.say(
        format!(
            "Saved export profile “{}” ({} column(s)).",
            saved.name,
            saved.columns.len()
        ),
        json!({ "event": "profile_saved", "profile": saved }),
    );
    Ok(Code::Done)
}

fn duplicate(shell: &Shell, asked: &str, name: &str, out: Out) -> Result<Code, CliError> {
    let mut library = library(shell)?;
    let profile = find(&library, asked)?;
    if name.trim().is_empty() {
        return Err(CliError::Usage("a profile needs a name".into()));
    }
    let copy = library
        .duplicate(&profile.id, name)
        .map_err(|e| CliError::Other(format!("the profile cannot be copied: {e}")))?;
    out.say(
        format!("Copied “{}” as “{}”.", profile.name, copy.name),
        json!({ "event": "profile_saved", "profile": copy, "copy_of": profile.id }),
    );
    Ok(Code::Done)
}

fn delete(shell: &Shell, asked: &str, yes: bool, out: Out) -> Result<Code, CliError> {
    let mut library = library(shell)?;
    let profile = find(&library, asked)?;
    let question = format!(
        "Delete the profile “{}”? Files already exported stay as they are. [y/N] ",
        profile.name
    );
    if !yes && !crate::commands::confirmed(out, &question) {
        return Err(CliError::Usage(
            "nothing deleted: run again with --yes to delete without being asked".into(),
        ));
    }
    library
        .delete(&profile.id)
        .map_err(|e| CliError::Other(format!("the profile cannot be deleted: {e}")))?;
    out.say(
        format!("Deleted export profile “{}”.", profile.name),
        json!({ "event": "profile_deleted", "id": profile.id, "name": profile.name }),
    );
    Ok(Code::Done)
}

fn not_shared(e: NotShared, file: &Path) -> CliError {
    match e {
        NotShared::Library(e) => CliError::Usage(format!("{}: {e}", file.display())),
        NotShared::File(e) => CliError::Other(format!("{}: {e}", file.display())),
    }
}

fn share(
    shell: &Shell,
    asked: &str,
    file: &Path,
    fixed_texts: bool,
    replace: bool,
    out: Out,
) -> Result<Code, CliError> {
    let library = library(shell)?;
    let profile = find(&library, asked)?;
    let file = super::files::absolute(file);
    let target = file.with_extension("json");
    if target.exists() && !replace {
        return Err(CliError::Usage(format!(
            "{} is already there: add --replace to write over it",
            target.display()
        )));
    }
    let written = shared::share(&library, &profile.id, fixed_texts, &file)
        .map_err(|e| not_shared(e, &target))?;
    out.say(
        format!(
            "Shared “{}” as {}{}.",
            profile.name,
            written.display(),
            if fixed_texts {
                ", its fixed texts kept"
            } else {
                ""
            }
        ),
        json!({
            "event": "profile_shared",
            "id": profile.id,
            "name": profile.name,
            "file": written,
            "fixed_texts": fixed_texts,
        }),
    );
    Ok(Code::Done)
}

fn import(shell: &Shell, file: &Path, out: Out) -> Result<Code, CliError> {
    let file = super::files::absolute(file);
    let mut library = library(shell)?;
    let saved = shared::import(&mut library, &file).map_err(|e| not_shared(e, &file))?;
    out.say(
        format!("Imported export profile “{}”.", saved.name),
        json!({ "event": "profile_imported", "profile": saved }),
    );
    Ok(Code::Done)
}

fn fields(ctx: &Ctx, asked: &str, out: Out) -> Result<Code, CliError> {
    let project = find::project(ctx, asked)?;
    let fields = ctx
        .projects
        .answer_fields(project.id)
        .map_err(find::refused)?;
    if fields.is_empty() {
        out.note(format!(
            "No analysis of “{}” answered a field yet.",
            project.name
        ));
    }
    for f in fields {
        out.say(
            format!("{:<24} {}", f.key, f.label),
            json!({ "event": "answer_field", "key": f.key, "label": f.label }),
        );
    }
    Ok(Code::Done)
}
