//! `kalamu-cli translation`: where a job's translations are worth reading against their
//! originals (#679), as its review marks them and *To check* lists them: paragraphs that nothing
//! seems to translate, numbers and terms of the glossary that are not in the translation, pages
//! of an unusual length. Each passage has a key, by which it is said to be right; what is said
//! changes neither the translation nor its corrections. Told on this computer from the texts
//! alone: nothing is sent.

mod args;
mod said;

use kalamu_core::Task;
use kalamu_engine::{LookedDoubt, LookedPage, TranslationReport};
use kalamu_shell::exports::{Asked, write_table};

use args::TranslationAction;

use crate::exit::{CliError, Code};
use crate::jobs::{find_job, find_setup, find_source};
use crate::output::{Out, short};
use crate::projects::say_written;
use crate::shell::Shell;

pub use args::TranslationArgs;
pub(crate) use said::in_words;

/// Runs `kalamu-cli translation`.
pub fn dispatch(shell: &Shell, asked: TranslationArgs, out: Out) -> Result<Code, CliError> {
    let engine = &shell.engine;
    let job = engine.job(find_job(engine, &asked.job)?)?;
    let setup = asked.setup.as_deref().map(|s| find_setup(&job, Some(s)));
    let setup = setup.transpose()?.map(|setup| setup.id);
    let source = asked.source.as_deref().map(|s| find_source(&job, s));
    let source = source.transpose()?.map(|source| source.id);
    let report = engine.translation_report(job.id, setup, source)?;
    let report = report.ok_or_else(|| {
        CliError::Usage(format!(
            "job {} translated nothing: it ran {}, where this looks at jobs of {}",
            short(job.id),
            job.task.as_str(),
            Task::Translation.as_str()
        ))
    })?;
    let Some(action) = asked.action else {
        said::list(&job, &report, asked.all, out);
        return Ok(Code::Done);
    };
    if asked.all {
        return Err(CliError::Usage(
            "--all says which passages to list, not which to change or write".into(),
        ));
    }
    let (keys, right) = match action {
        TranslationAction::Check { keys } => (keys, true),
        TranslationAction::Uncheck { keys } => (keys, false),
        TranslationAction::Export { file } => {
            let file = crate::session::resolve(&file);
            let json = report.json().map_err(|e| CliError::Other(e.to_string()))?;
            let written = write_table(&file, Asked::Json(json), &report.table(), &shell.exports);
            say_written(&file, written, out)?;
            return Ok(Code::Done);
        }
    };
    // Every passage named is found before any is said to be right.
    let keys = keys.iter().map(|key| find(&report, key));
    for key in keys.collect::<Result<Vec<&str>, CliError>>()? {
        // The same words lost from several pages are one key, on each of them.
        let pages = report.pages.iter().filter(|page| holds(page, key));
        for page in pages.clone() {
            engine.accept_translation_doubt(
                job.id,
                page.setup_id,
                page.source_id,
                page.index,
                key,
                right,
            )?;
        }
        said::checked(&job, key, pages.count(), right, out);
    }
    Ok(Code::Done)
}

fn holds(page: &LookedPage, key: &str) -> bool {
    page.doubts.iter().any(|doubt| doubt.key == key)
}

/// The passage whose key is, or begins with, what was typed.
fn find<'r>(report: &'r TranslationReport, asked: &str) -> Result<&'r str, CliError> {
    let typed = asked.trim().to_lowercase();
    let all = report.pages.iter().flat_map(|page| &page.doubts);
    let named = |doubt: &&LookedDoubt| !typed.is_empty() && doubt.key.starts_with(&typed);
    let mut found: Vec<&str> = all.filter(named).map(|doubt| doubt.key.as_str()).collect();
    found.sort_unstable();
    found.dedup();
    match found.as_slice() {
        [key] => Ok(key),
        [] => Err(CliError::NotFound(format!(
            "no passage “{asked}”: `kalamu-cli translation {} --all` lists them by their keys",
            short(report.job_id)
        ))),
        _ => Err(CliError::Usage(format!(
            "several passages start with “{asked}”: give more of the key"
        ))),
    }
}
