//! What is typed, checked against the task and the models chosen before anything is made.

use kalamu_catalog::{Catalog, LanguageSupport, ModelInfo};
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

/// The languages named, checked against what a model reads and whether it detects them. For one
/// it does not read, the task's models that name it among theirs are given, as New job does.
pub(super) fn check_languages(
    catalog: &Catalog,
    task: Task,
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
    if let LanguageSupport::List(supported) = &model.languages
        && !languages.codes().is_empty()
    {
        let codes = languages.codes().iter();
        let bad: Vec<_> = codes.filter(|code| !supported.contains(code)).collect();
        if (!model.detects_language && !bad.is_empty())
            || (model.detects_language && bad.len() == languages.codes().len())
        {
            let names = |m: &&ModelInfo| match &m.languages {
                LanguageSupport::List(list) => bad.iter().all(|code| list.contains(code)),
                LanguageSupport::Any(_) => false,
            };
            let others = catalog.offered_for(task, &[]).into_iter().filter(names);
            let others: Vec<&str> = others.map(|m| m.id.as_str()).collect();
            let instead = if others.is_empty() {
                "use the code of a language it reads (such as fr, en)".to_owned()
            } else {
                format!("choose a model that does ({})", others.join(", "))
            };
            let bad: Vec<&str> = bad.into_iter().map(|code| code.as_str()).collect();
            let bad = bad.join(", ");
            let model = &model.id;
            return Err(CliError::Usage(format!(
                "{model} does not read {bad}: {instead}"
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
        typed.push_str(&crate::session::read_file(file)?);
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
    let text = crate::session::read_file(file)?;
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

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use kalamu_core::{LanguageChoice, LanguageCode, ProviderId};

    use super::*;

    #[test]
    fn a_language_a_model_does_not_read_names_the_models_that_do() {
        let catalog = Catalog::bundled();
        let refused = |provider: &str, model: &str, code: &str| {
            let model = catalog.model(&ProviderId::new(provider), model).unwrap();
            let language = LanguageChoice::Explicit(vec![LanguageCode::new(code)]);
            let checked = check_languages(&catalog, Task::AudioTranscription, model, &language);
            checked.err().map(|e| e.to_string())
        };
        let whisper = refused("whisper", "whisper-large-v3-turbo", "dyu").unwrap();
        assert!(
            whisper.contains("does not read dyu: choose a model that does (omnilingual-asr-1b)"),
            "{whisper}"
        );
        let unknown = refused("whisper", "whisper-large-v3-turbo", "tlh").unwrap();
        assert!(
            unknown.contains("use the code of a language it reads"),
            "{unknown}"
        );
        assert_eq!(refused("omnilingual", "omnilingual-asr-1b", "dyu"), None);
        assert_eq!(refused("whisper", "whisper-large-v3-turbo", "fr"), None);
    }
}
