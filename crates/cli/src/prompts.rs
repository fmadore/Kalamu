//! Prompts: the ready-made ones and the researcher's own, listed, shown, written from a file,
//! edited (a ready-made one as an edited copy the app can reset), duplicated, deleted, exported
//! and imported. A prompt made here is the file the app's prompt editor saves, in the same
//! folder, so the app offers it too, and a pipeline names it; every change goes through the
//! app's prompt library, which checks it as the editor's *Save* does.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use clap::Subcommand;
use kalamu_core::{AnalysisSchema, Task};
use kalamu_prompts::Preset;
use serde_json::json;

use crate::choose;
use crate::exit::{CliError, Code};
use crate::output::Out;
use crate::shell::Shell;

#[derive(Subcommand)]
pub enum PromptsAction {
    /// Show a prompt's instructions and the message sent with each page.
    Show {
        /// The prompt: its id or name, or the end of a ready-made one's id.
        prompt: String,
        /// The task, when a name answers for several.
        #[arg(long)]
        task: Option<String>,
        /// Only the instructions, as `prompts new --from` reads them back.
        #[arg(long, conflicts_with = "fields")]
        instructions: bool,
        /// Only an analysis's or a table of contents' fields, as JSON that `--fields` reads
        /// back.
        #[arg(long)]
        fields: bool,
    },
    /// Save a prompt of your own, its instructions read from a text or Markdown file.
    New {
        /// The prompt's name, as `pipelines new --prompt` takes it.
        #[arg(long)]
        name: String,
        /// The task it is for (text_extraction for OCR and HTR).
        #[arg(long)]
        task: String,
        /// The file of instructions, sent as the system prompt; - for the standard input.
        #[arg(long, value_name = "FILE")]
        from: PathBuf,
        /// The prompt to start from, for the message sent with each page and an analysis's
        /// fields (handwritten for HTR); the task's default otherwise.
        #[arg(long, value_name = "PROMPT")]
        like: Option<String>,
        /// A file with the message sent with each page or segment; the starting prompt's
        /// otherwise.
        #[arg(long, value_name = "FILE")]
        request: Option<PathBuf>,
        /// For an analysis or a table of contents: a JSON file of its fields, as
        /// `prompts show --fields` writes it; the starting prompt's otherwise.
        #[arg(long, value_name = "FILE")]
        fields: Option<PathBuf>,
        /// A line saying what it is for, shown in the app's list.
        #[arg(long)]
        description: Option<String>,
        /// Replace your prompt already saved under this name.
        #[arg(long)]
        replace: bool,
    },
    /// Change a prompt: yours, or a ready-made one, kept as an edited copy that `prompts
    /// delete` resets to the text Kalamu ships. What is not named stays as it is.
    Edit(Box<EditPromptArgs>),
    /// Make a copy of any prompt, yours to change.
    Duplicate {
        /// The prompt to copy: its id or name, or the end of a ready-made one's id.
        prompt: String,
        /// The copy's name.
        #[arg(long)]
        name: String,
        /// The task, when a name answers for several.
        #[arg(long)]
        task: Option<String>,
    },
    /// Delete a prompt of yours, or reset an edited ready-made one to the text Kalamu ships.
    Delete {
        /// The prompt: its id or name, or the end of a ready-made one's id.
        prompt: String,
        /// The task, when a name answers for several.
        #[arg(long)]
        task: Option<String>,
        /// Do not ask for confirmation first.
        #[arg(long, short = 'y')]
        yes: bool,
    },
    /// Write prompts to a JSON file to share, as Prompts' *Export* writes it.
    Export {
        /// The prompts: each by its id or name, or the end of a ready-made one's id.
        #[arg(required = true, value_name = "PROMPT")]
        prompts: Vec<String>,
        /// The JSON file to write.
        #[arg(long, value_name = "FILE")]
        to: PathBuf,
        /// The task, when a name answers for several.
        #[arg(long)]
        task: Option<String>,
        /// Replace the file when one is already there.
        #[arg(long)]
        replace: bool,
    },
    /// Add the prompts of a shared JSON file as prompts of your own.
    Import {
        /// The JSON file Prompts' *Export* (or `prompts export`) wrote.
        file: PathBuf,
    },
}

/// What `prompts edit` takes; boxed in [`PromptsAction`], which is otherwise small.
#[derive(clap::Args)]
pub struct EditPromptArgs {
    /// The prompt: its id or name, or the end of a ready-made one's id.
    pub prompt: String,
    /// The task, when a name answers for several.
    #[arg(long)]
    pub task: Option<String>,
    /// A new name.
    #[arg(long)]
    pub name: Option<String>,
    /// A new line saying what it is for.
    #[arg(long)]
    pub description: Option<String>,
    /// A file of new instructions, sent as the system prompt; - for the standard input.
    #[arg(long, value_name = "FILE")]
    pub from: Option<PathBuf>,
    /// A file with a new message sent with each page or segment.
    #[arg(long, value_name = "FILE")]
    pub request: Option<PathBuf>,
    /// For an analysis or a table of contents: a JSON file of its fields, as `prompts show
    /// --fields` writes it.
    #[arg(long, value_name = "FILE")]
    pub fields: Option<PathBuf>,
    /// For a table of contents: a file with the instructions that combine the pages' readings
    /// into entries.
    #[arg(long, value_name = "FILE")]
    pub combine: Option<PathBuf>,
    /// For an analysis: what your research is about, sent with every document; "" for none.
    #[arg(long)]
    pub question: Option<String>,
    /// For an analysis: a file of your themes or interview guide, one per line; an empty file
    /// for none.
    #[arg(long, value_name = "FILE")]
    pub themes: Option<PathBuf>,
}

/// What `prompts new` was asked.
#[derive(Debug, Default)]
pub struct NewPrompt {
    pub name: String,
    pub task: String,
    /// The instructions, a text or Markdown file; `-` for the standard input.
    pub from: PathBuf,
    /// The prompt it starts from, for what the file does not replace (the message sent with
    /// each page, an analysis's fields); the task's default when absent.
    pub like: Option<String>,
    /// The message sent with each page or segment, from a file; the starting prompt's when
    /// absent.
    pub request: Option<PathBuf>,
    /// An analysis's or a table of contents' fields, from a JSON file; the starting prompt's
    /// when absent.
    pub fields: Option<PathBuf>,
    pub description: Option<String>,
    /// Replace the researcher's own prompt already saved under this name.
    pub replace: bool,
}

/// `prompts` and its subcommands; `task` is `prompts --task`, which the list and `show` take.
pub fn dispatch(
    shell: &Shell,
    action: Option<PromptsAction>,
    task: Option<&str>,
    out: Out,
) -> Result<Code, CliError> {
    let or_task = |t: Option<String>| t.or(task.map(str::to_string));
    match action {
        None => list(shell, task, out),
        Some(PromptsAction::Show {
            prompt,
            task: t,
            instructions,
            fields,
        }) => {
            let what = if fields {
                Shown::Fields
            } else if instructions {
                Shown::Instructions
            } else {
                Shown::All
            };
            show_as(shell, &prompt, or_task(t).as_deref(), what, out)
        }
        Some(PromptsAction::New {
            name,
            task,
            from,
            like,
            request,
            fields,
            description,
            replace,
        }) => new(
            shell,
            NewPrompt {
                name,
                task,
                from,
                like,
                request,
                fields,
                description,
                replace,
            },
            out,
        ),
        Some(PromptsAction::Edit(asked)) => {
            let mut asked = *asked;
            asked.task = or_task(asked.task);
            edit(shell, asked, out)
        }
        Some(PromptsAction::Duplicate {
            prompt,
            name,
            task: t,
        }) => duplicate(shell, &prompt, or_task(t).as_deref(), &name, out),
        Some(PromptsAction::Delete {
            prompt,
            task: t,
            yes,
        }) => delete(shell, &prompt, or_task(t).as_deref(), yes, out),
        Some(PromptsAction::Export {
            prompts,
            to,
            task: t,
            replace,
        }) => export(shell, &prompts, or_task(t).as_deref(), &to, replace, out),
        Some(PromptsAction::Import { file }) => import(shell, &file, out),
    }
}

/// What `prompts show` writes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shown {
    All,
    Instructions,
    Fields,
}

/// The prompts, ready-made first, for one task or all.
pub fn list(shell: &Shell, task: Option<&str>, out: Out) -> Result<Code, CliError> {
    let task = task.map(choose::task).transpose()?;
    for p in shell.engine.with_prompts(|l| l.list(task)) {
        out.say(
            format!(
                "{:<38} {:<20} {:<9} {}",
                p.id,
                p.task.as_str(),
                kind(&p),
                p.name
            ),
            json!({
                "event": "prompt",
                "id": p.id,
                "task": p.task,
                "name": p.name,
                "kind": kind(&p),
            }),
        );
    }
    Ok(Code::Done)
}

/// One prompt in full: the instructions sent as the system prompt and the message sent with
/// each page or segment; or the instructions alone, as a file `prompts new --from` reads; or an
/// analysis's or a table of contents' fields alone, as JSON `--fields` reads back (with
/// `--json` too, the file a script writes).
fn show_as(
    shell: &Shell,
    asked: &str,
    task: Option<&str>,
    what: Shown,
    out: Out,
) -> Result<Code, CliError> {
    let prompt = find(shell, asked, task)?;
    if what == Shown::Fields {
        let Some(schema) = &prompt.schema else {
            return Err(CliError::Usage(format!(
                "“{}” is a {} prompt, which has no fields: only an analysis's and a table of \
                 contents' have",
                prompt.name,
                prompt.task.as_str()
            )));
        };
        let text = serde_json::to_string_pretty(schema)
            .map_err(|e| CliError::Other(format!("the fields cannot be written: {e}")))?;
        // The file itself in both forms: what `--fields` reads back.
        let _ = writeln!(std::io::stdout().lock(), "{text}");
        return Ok(Code::Done);
    }
    if out.json {
        out.say("", json!({ "event": "prompt", "prompt": prompt }));
        return Ok(Code::Done);
    }
    if what == Shown::Instructions {
        out.note(prompt.instructions.trim_end());
        return Ok(Code::Done);
    }
    out.note(format!(
        "{} ({}, {}, {})",
        prompt.name,
        prompt.id,
        prompt.task.as_str(),
        kind(&prompt)
    ));
    if !prompt.description.is_empty() {
        out.note(&prompt.description);
    }
    out.note("\n--- instructions ---");
    out.note(prompt.instructions.trim_end());
    out.note("\n--- sent with each page or segment ---");
    out.note(prompt.user_prompt.trim_end());
    if let Some(combine) = &prompt.merge_instructions {
        out.note("\n--- combining the pages into entries ---");
        out.note(combine.trim_end());
    }
    if let Some(schema) = &prompt.schema {
        out.note("\n--- fields (prompts show --fields writes them as JSON) ---");
        out.note(kalamu_prompts::describe(schema).trim_end());
    }
    if let Some(question) = &prompt.question {
        out.note("\n--- what the research is about ---");
        out.note(question.trim_end());
    }
    if let Some(themes) = &prompt.themes {
        out.note("\n--- themes or interview guide ---");
        out.note(themes.trim_end());
    }
    Ok(Code::Done)
}

/// A prompt of the researcher's own, its instructions read from a file, the rest from the
/// prompt it starts from; one of theirs already saved under the name is replaced only when
/// asked. A ready-made prompt is never replaced here: the app edits those.
pub fn new(shell: &Shell, asked: NewPrompt, out: Out) -> Result<Code, CliError> {
    let name = asked.name.trim().to_string();
    if name.is_empty() {
        return Err(CliError::Usage("a prompt needs a name".into()));
    }
    let task = choose::task(&asked.task)?;
    let all = shell.engine.with_prompts(|l| l.list(None));
    let same_name = all
        .iter()
        .find(|p| p.task == task && p.name.to_lowercase() == name.to_lowercase());
    let replaced = match same_name {
        Some(p) if p.builtin => {
            return Err(CliError::Usage(format!(
                "“{}” is a ready-made prompt: give yours another name",
                p.name
            )));
        }
        Some(p) if !asked.replace => {
            return Err(CliError::Usage(format!(
                "a prompt “{}” is already saved: add --replace to replace it",
                p.name
            )));
        }
        Some(p) => Some(p.id.clone()),
        None => None,
    };
    let start = match asked.like.as_deref() {
        Some(like) => choose::prompt(&all, like, &[task])?,
        None => shell.engine.with_prompts(|l| l.default_for(task)),
    };
    if asked.from.as_os_str() == "-"
        && asked
            .request
            .as_deref()
            .is_some_and(|p| p.as_os_str() == "-")
    {
        return Err(CliError::Usage(
            "--from and --request cannot both read from standard input (-)".into(),
        ));
    }
    let instructions = read_text(&asked.from)?;
    if instructions.trim().is_empty() {
        return Err(CliError::Usage(format!(
            "{} holds no instructions",
            shown(&asked.from)
        )));
    }
    let user_prompt = match &asked.request {
        Some(file) => read_text(file)?,
        None => start.user_prompt.clone(),
    };
    let schema = match &asked.fields {
        Some(file) => Some(read_fields(file, task)?),
        None => start.schema.clone(),
    };
    let preset = Preset {
        id: replaced.unwrap_or_default(),
        name,
        description: asked.description.unwrap_or_default(),
        instructions,
        user_prompt,
        builtin: false,
        modified: false,
        schema,
        ..start
    };
    let saved = save(shell, preset)?;
    said_saved(&saved, out);
    Ok(Code::Done)
}

/// A prompt changed as the app's prompt editor changes it, what is not named kept: the
/// researcher's own saved under its id, a ready-made one kept as an edited copy under the
/// shipped id, which `prompts delete` resets. Checked by the library as the editor's *Save* is
/// (an analysis needs fields, a table of contents its combining instructions).
pub fn edit(shell: &Shell, asked: EditPromptArgs, out: Out) -> Result<Code, CliError> {
    let mut prompt = find(shell, &asked.prompt, asked.task.as_deref())?;
    let stdin = [&asked.from, &asked.request, &asked.combine, &asked.themes]
        .iter()
        .filter(|f| f.as_deref().is_some_and(|p| p.as_os_str() == "-"))
        .count();
    if stdin > 1 {
        return Err(CliError::Usage(
            "only one file can be read from standard input (-)".into(),
        ));
    }
    let has_fields = matches!(prompt.task, Task::Analysis | Task::Contents);
    if asked.fields.is_some() && !has_fields {
        return Err(CliError::Usage(format!(
            "“{}” is a {} prompt, which has no fields",
            prompt.name,
            prompt.task.as_str()
        )));
    }
    if asked.combine.is_some() && prompt.task != Task::Contents {
        return Err(CliError::Usage(
            "--combine is a table of contents' second step: this prompt has none".into(),
        ));
    }
    if (asked.question.is_some() || asked.themes.is_some()) && prompt.task != Task::Analysis {
        return Err(CliError::Usage(
            "--question and --themes belong to an analysis's prompt".into(),
        ));
    }
    let mut changed = false;
    if let Some(name) = asked.name {
        let name = name.trim().to_string();
        if name.is_empty() {
            return Err(CliError::Usage("a prompt needs a name".into()));
        }
        prompt.name = name;
        changed = true;
    }
    if let Some(description) = asked.description {
        prompt.description = description.trim().to_string();
        changed = true;
    }
    if let Some(file) = &asked.from {
        let instructions = read_text(file)?;
        if instructions.trim().is_empty() {
            return Err(CliError::Usage(format!(
                "{} holds no instructions",
                shown(file)
            )));
        }
        prompt.instructions = instructions;
        changed = true;
    }
    if let Some(file) = &asked.request {
        prompt.user_prompt = read_text(file)?;
        changed = true;
    }
    if let Some(file) = &asked.fields {
        prompt.schema = Some(read_fields(file, prompt.task)?);
        changed = true;
    }
    if let Some(file) = &asked.combine {
        prompt.merge_instructions = Some(read_text(file)?);
        changed = true;
    }
    if let Some(question) = asked.question {
        prompt.question = Some(question);
        changed = true;
    }
    if let Some(file) = &asked.themes {
        prompt.themes = Some(read_text(file)?);
        changed = true;
    }
    if !changed {
        return Err(CliError::Usage(
            "say what to change: --name, --description, --from, --request, --fields, \
             --combine, --question or --themes"
                .into(),
        ));
    }
    let saved = save(shell, prompt)?;
    said_saved(&saved, out);
    Ok(Code::Done)
}

/// A copy of any prompt under a new name, the researcher's own, as Prompts' *Duplicate* makes
/// it.
pub fn duplicate(
    shell: &Shell,
    asked: &str,
    task: Option<&str>,
    name: &str,
    out: Out,
) -> Result<Code, CliError> {
    let prompt = find(shell, asked, task)?;
    let name = name.trim();
    if name.is_empty() {
        return Err(CliError::Usage("a prompt needs a name".into()));
    }
    let taken = shell
        .engine
        .with_prompts(|l| l.list(Some(prompt.task)))
        .into_iter()
        .any(|p| p.name.to_lowercase() == name.to_lowercase());
    if taken {
        return Err(CliError::Usage(format!(
            "a prompt “{name}” is already saved for {}: give the copy another name",
            prompt.task.as_str()
        )));
    }
    let saved = shell
        .engine
        .with_prompts(|l| l.duplicate(&prompt.id, name))
        .map_err(|e| CliError::Other(format!("the prompt cannot be copied: {e}")))?;
    out.say(
        format!(
            "Copied “{}” as “{}” ({}).",
            prompt.name, saved.name, saved.id
        ),
        json!({
            "event": "prompt_saved",
            "id": saved.id,
            "name": saved.name,
            "task": saved.task,
            "copy_of": prompt.id,
        }),
    );
    Ok(Code::Done)
}

/// A prompt of the researcher's own deleted, or an edited ready-made one reset to the text
/// Kalamu ships, as Prompts' *Delete* and *Reset* do. Asked first at a terminal; refused
/// without `--yes` elsewhere. A saved pipeline that names a deleted prompt of the researcher's
/// can no longer make a job until it names another, as in the app: those are named.
pub fn delete(
    shell: &Shell,
    asked: &str,
    task: Option<&str>,
    yes: bool,
    out: Out,
) -> Result<Code, CliError> {
    let prompt = find(shell, asked, task)?;
    let question = match (prompt.builtin, prompt.modified) {
        (true, false) => {
            return Err(CliError::Usage(format!(
                "“{}” is ready-made and unchanged: there is nothing to delete or reset",
                prompt.name
            )));
        }
        (true, true) => format!(
            "Reset “{}” to the text Kalamu ships? Your changes to it are lost. [y/N] ",
            prompt.name
        ),
        (false, _) => format!("Delete your prompt “{}”? [y/N] ", prompt.name),
    };
    if !yes && !crate::commands::confirmed(out, &question) {
        return Err(CliError::Usage(
            "nothing deleted: run again with --yes to delete without being asked".into(),
        ));
    }
    shell
        .engine
        .with_prompts(|l| l.delete(&prompt.id))
        .map_err(|e| CliError::Other(format!("the prompt cannot be deleted: {e}")))?;
    let reset = prompt.builtin;
    if !reset {
        for pipeline in shell.pipelines.list().iter().filter(|p| {
            p.setups
                .iter()
                .any(|s| s.preset_id.as_deref() == Some(prompt.id.as_str()))
        }) {
            out.note(format!(
                "  the pipeline “{}” named it: give it another prompt before running it",
                pipeline.name
            ));
        }
    }
    out.say(
        if reset {
            format!("Reset “{}” to the text Kalamu ships.", prompt.name)
        } else {
            format!("Deleted prompt “{}”.", prompt.name)
        },
        json!({
            "event": if reset { "prompt_reset" } else { "prompt_deleted" },
            "id": prompt.id,
            "name": prompt.name,
        }),
    );
    Ok(Code::Done)
}

/// Prompts written to a JSON file to share, as Prompts' *Export* writes it; the file is replaced
/// only with `replace`, as the app's save dialog asks first.
pub fn export(
    shell: &Shell,
    asked: &[String],
    task: Option<&str>,
    to: &Path,
    replace: bool,
    out: Out,
) -> Result<Code, CliError> {
    let mut ids: Vec<String> = Vec::new();
    for one in asked {
        let id = find(shell, one, task)?.id;
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    if to.exists() && !replace {
        return Err(CliError::Usage(format!(
            "{} is already there: add --replace to replace it",
            to.display()
        )));
    }
    let text = shell
        .engine
        .with_prompts(|l| l.export(&ids))
        .map_err(|e| CliError::Other(format!("the prompts cannot be exported: {e}")))?;
    crate::headless::exports::write_whole(to, text.as_bytes())
        .map_err(|e| CliError::Other(format!("{} cannot be written: {e}", to.display())))?;
    out.say(
        format!("Exported {} prompt(s) to {}.", ids.len(), to.display()),
        json!({ "event": "prompts_exported", "ids": ids, "file": to }),
    );
    Ok(Code::Done)
}

/// The prompts of a shared file added as the researcher's own, as Prompts' *Import* adds them:
/// never replacing one already here.
pub fn import(shell: &Shell, file: &Path, out: Out) -> Result<Code, CliError> {
    let text = crate::pipelines::read_file(file)?;
    let added = shell
        .engine
        .with_prompts(|l| l.import(&text))
        .map_err(|e| CliError::Other(format!("{} cannot be imported: {e}", file.display())))?;
    if added.is_empty() {
        out.note("The file holds no prompts.");
    }
    for p in &added {
        out.say(
            format!(
                "Imported prompt “{}” ({}) for {}.",
                p.name,
                p.id,
                p.task.as_str()
            ),
            json!({ "event": "prompt_imported", "id": p.id, "name": p.name, "task": p.task }),
        );
    }
    Ok(Code::Done)
}

/// The prompt named `asked` (id, name, or the end of a ready-made one's id), among one task's
/// prompts or every task's, the dictionary's included, which the app edits too.
fn find(shell: &Shell, asked: &str, task: Option<&str>) -> Result<Preset, CliError> {
    let tasks = match task {
        Some(t) => vec![choose::task(t)?],
        None => Task::ALL.to_vec(),
    };
    let all = shell.engine.with_prompts(|l| l.list(None));
    choose::prompt(&all, asked, &tasks)
}

/// Saved through the library, which checks it as the editor's *Save* does.
fn save(shell: &Shell, preset: Preset) -> Result<Preset, CliError> {
    shell
        .engine
        .with_prompts(|l| l.save(preset))
        .map_err(|e| CliError::Usage(format!("the prompt cannot be saved: {e}")))
}

fn said_saved(saved: &Preset, out: Out) {
    out.say(
        format!(
            "Saved prompt “{}” ({}) for {}.",
            saved.name,
            saved.id,
            saved.task.as_str()
        ),
        json!({
            "event": "prompt_saved",
            "id": saved.id,
            "name": saved.name,
            "task": saved.task,
            "kind": kind(saved),
        }),
    );
}

/// An analysis's or a table of contents' fields from a JSON file, as `prompts show --fields`
/// writes them: `{"fields": [...]}`, or the list alone.
fn read_fields(file: &Path, task: Task) -> Result<AnalysisSchema, CliError> {
    if !matches!(task, Task::Analysis | Task::Contents) {
        return Err(CliError::Usage(format!(
            "a {} prompt has no fields: only an analysis's and a table of contents' have",
            task.as_str()
        )));
    }
    let text = read_text(file)?;
    let value: serde_json::Value = serde_json::from_str(&text)
        .map_err(|e| CliError::Usage(format!("{} is not JSON: {e}", shown(file))))?;
    let value = if value.is_array() {
        json!({ "fields": value })
    } else {
        value
    };
    serde_json::from_value(value).map_err(|e| {
        CliError::Usage(format!(
            "{} does not hold fields as `prompts show --fields` writes them: {e}",
            shown(file)
        ))
    })
}

/// As the app's Prompts marks it: Default, Edited, or Yours.
fn kind(p: &Preset) -> &'static str {
    match (p.builtin, p.modified) {
        (true, false) => "default",
        (true, true) => "edited",
        (false, _) => "yours",
    }
}

/// A file's text, or the standard input's for `-`.
fn read_text(path: &Path) -> Result<String, CliError> {
    if path.as_os_str() == "-" {
        let mut text = String::new();
        std::io::stdin()
            .read_to_string(&mut text)
            .map_err(|e| CliError::Other(format!("the standard input cannot be read: {e}")))?;
        return Ok(text);
    }
    std::fs::read_to_string(path)
        .map_err(|e| CliError::Other(format!("{} cannot be read: {e}", path.display())))
}

fn shown(path: &Path) -> String {
    if path.as_os_str() == "-" {
        "the standard input".into()
    } else {
        path.display().to_string()
    }
}
