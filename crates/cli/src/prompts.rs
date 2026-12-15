//! Prompts: the ready-made ones and the researcher's own, listed, shown and written from a
//! file. A prompt made here is the file the app's prompt editor saves, in the same folder, so
//! the app offers it too, and a pipeline names it.

use std::io::Read;
use std::path::{Path, PathBuf};

use kalamu_prompts::Preset;
use serde_json::json;

use crate::choose;
use crate::exit::{CliError, Code};
use crate::output::Out;
use crate::shell::Shell;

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
    pub description: Option<String>,
    /// Replace the researcher's own prompt already saved under this name.
    pub replace: bool,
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
/// each page or segment; or, `instructions_only`, the instructions alone, as a file
/// `prompts new --from` reads.
pub fn show(
    shell: &Shell,
    asked: &str,
    task: Option<&str>,
    instructions_only: bool,
    out: Out,
) -> Result<Code, CliError> {
    let tasks = match task {
        Some(t) => vec![choose::task(t)?],
        None => kalamu_core::Task::ALL.to_vec(),
    };
    let all = shell.engine.with_prompts(|l| l.list(None));
    let prompt = choose::prompt(&all, asked, &tasks)?;
    if out.json {
        out.say("", json!({ "event": "prompt", "prompt": prompt }));
        return Ok(Code::Done);
    }
    if instructions_only {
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
    let preset = Preset {
        id: replaced.unwrap_or_default(),
        name,
        description: asked.description.unwrap_or_default(),
        instructions,
        user_prompt,
        builtin: false,
        modified: false,
        ..start
    };
    let saved = shell
        .engine
        .with_prompts(|l| l.save(preset))
        .map_err(|e| CliError::Other(format!("the prompt cannot be saved: {e}")))?;
    out.say(
        format!(
            "Saved prompt “{}” ({}) for {}.",
            saved.name,
            saved.id,
            saved.task.as_str()
        ),
        json!({ "event": "prompt_saved", "id": saved.id, "name": saved.name, "task": saved.task }),
    );
    Ok(Code::Done)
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
