//! A prompt of the researcher's own made, changed, copied and deleted (`prompts new`, `edit`,
//! `duplicate`, `delete`), through the library the app's *Prompts* page saves with.

use super::*;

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
