//! What is typed, checked against the task and the models chosen before anything is made.

use kalamu_catalog::ModelInfo;
use kalamu_core::{FieldKind, Task};
use kalamu_prompts::Preset;

use super::Choices;
use crate::exit::CliError;
use crate::shell::Shell;

/// `--prompt` or `--reasoning` given once for every model, or once per `--model`.
pub(super) fn once_or_each(given: usize, models: usize, flag: &str) -> Result<(), CliError> {
    if given > 1 && given != models {
        return Err(CliError::Usage(format!(
            "give {flag} once for every model, or once per --model in the same order ({given} \
             given for {models} model(s))"
        )));
    }
    Ok(())
}

/// The languages named, checked against what a model reads and whether it detects them.
pub(super) fn check_languages(
    model: &ModelInfo,
    languages: &kalamu_core::LanguageChoice,
) -> Result<(), CliError> {
    // A model that takes no language (a decision model) is never asked one, as New job asks
    // none of it.
    if !model.takes_language {
        return Ok(());
    }
    if !model.detects_language && languages.codes().is_empty() {
        return Err(CliError::Usage(format!(
            "{} does not detect the language: name the document's language with --language (such as fr or en)",
            model.id
        )));
    }
    if let kalamu_catalog::LanguageSupport::List(supported) = &model.languages
        && !languages.codes().is_empty()
    {
        let bad: Vec<&str> = languages
            .codes()
            .iter()
            .map(|c| c.as_str())
            .filter(|code| !supported.iter().any(|s| s.as_str() == *code))
            .collect();
        if (!model.detects_language && !bad.is_empty())
            || (model.detects_language && bad.len() == languages.codes().len())
        {
            return Err(CliError::Usage(format!(
                "{} does not read {}: use ISO 639-1 codes it supports (such as fr, en)",
                model.id,
                bad.join(", ")
            )));
        }
    }
    Ok(())
}

/// Batch mode only where the provider batches the task with this model and the prompt is not
/// always sent at once (cited analyses, layout-preserving OCR correction).
pub(super) fn economy(
    shell: &Shell,
    task: Task,
    model: &ModelInfo,
    prompt: &Preset,
) -> Result<(), CliError> {
    if !shell
        .engine
        .provider(&model.provider)?
        .batches(task, &model.id)
    {
        return Err(CliError::Usage(format!(
            "{} has no batch service for {}: leave out --pace economy",
            model.id,
            task.as_str()
        )));
    }
    let always_at_once = (task == Task::TextCorrection
        && prompt.id == kalamu_core::KEEP_LAYOUT_PRESET)
        || (task == Task::Analysis
            && prompt.schema.as_ref().is_some_and(|s| {
                s.fields
                    .iter()
                    .any(|f| matches!(f.kind, FieldKind::Cited { .. }))
            }));
    if always_at_once {
        return Err(CliError::Usage(format!(
            "“{}” is always sent at once and cannot use --pace economy",
            prompt.name
        )));
    }
    Ok(())
}

/// The models' ids, joined.
pub(super) fn ids(models: &[&ModelInfo]) -> String {
    models
        .iter()
        .map(|m| m.id.as_str())
        .collect::<Vec<_>>()
        .join(" and ")
}

/// Names and words to spell from `--vocabulary` and `--vocabulary-file`, tidied as
/// New job tidies them.
pub(super) fn collect_vocabulary(
    asked: &Choices,
    task: Task,
    models: &[&ModelInfo],
) -> Result<Option<String>, CliError> {
    let mut typed = asked.vocabulary.join("\n");
    if let Some(file) = &asked.vocabulary_file {
        typed.push('\n');
        typed.push_str(&super::read_file(file)?);
    }
    let terms = kalamu_catalog::vocabulary_of(&typed);
    if terms.is_empty() {
        return Ok(None);
    }
    if task != Task::AudioTranscription {
        return Err(CliError::Usage(
            "--vocabulary and --vocabulary-file apply to audio_transcription only".into(),
        ));
    }
    if !models.iter().any(|m| m.vocabulary) {
        return Err(CliError::Usage(format!(
            "{} does not take names and words to spell (--vocabulary)",
            ids(models)
        )));
    }
    Ok(Some(terms))
}

/// The glossary of `--glossary`, its terms tidied; refused for another task, or when the file
/// gives no term.
pub(super) fn read_glossary(asked: &Choices, task: Task) -> Result<Option<String>, CliError> {
    let Some(file) = &asked.glossary else {
        return Ok(None);
    };
    if task != Task::Translation {
        return Err(CliError::Usage(
            "--glossary applies to translation only".into(),
        ));
    }
    let text = super::read_file(file)?;
    match kalamu_core::glossary::settled(&text) {
        Some(terms) => Ok(Some(terms)),
        None => Err(CliError::Usage(format!(
            "{} gives no term: write one a line with its translation, as in “medersa = madrasa”",
            file.display()
        ))),
    }
}

/// Validates task-specific New job flags (`--translate`, `--diarize`, `--no-diarize`,
/// `--no-timestamps`, `--speakers`, `--page-before`, `--with-page`) against the chosen task and
/// models.
pub(super) fn check_task_options(
    asked: &Choices,
    task: Task,
    models: &[&ModelInfo],
) -> Result<(), CliError> {
    if asked.translate {
        if task != Task::AudioTranscription {
            return Err(CliError::Usage(
                "--translate applies to audio_transcription only".into(),
            ));
        }
        if !models.iter().any(|m| m.translates) {
            return Err(CliError::Usage(format!(
                "{} cannot translate speech into English (--translate)",
                ids(models)
            )));
        }
    }
    if (asked.diarize || asked.no_diarize || asked.no_timestamps || asked.speakers.is_some())
        && task != Task::AudioTranscription
    {
        return Err(CliError::Usage(
            "--diarize, --no-diarize, --no-timestamps and --speakers apply to audio_transcription \
             only"
                .into(),
        ));
    }
    if let Some(n) = asked.speakers
        && n == 0
    {
        return Err(CliError::Usage("--speakers must be at least 1".into()));
    }
    if asked.page_before && task != Task::Analysis {
        return Err(CliError::Usage(
            "--page-before applies to records analysis jobs only".into(),
        ));
    }
    if asked.with_page && task != Task::TextCorrection {
        return Err(CliError::Usage(
            "--with-page applies to text_correction only".into(),
        ));
    }
    Ok(())
}
