//! What a researcher names on the command line read as the app's choices: a task, a model of
//! the catalogue, a prompt of the library, a reasoning level the model takes, a format. Each is
//! refused with what would be accepted, rather than replaced by the nearest, so that a pipeline
//! made here runs what its maker typed.

use kalamu_catalog::{Catalog, ModelInfo};
use kalamu_core::{ExportFormat, LanguageChoice, LanguageCode, Pace, Task};
use kalamu_prompts::Preset;
use serde_json::json;

use crate::exit::CliError;

/// What is saved with the id `asked`, or named so, ignoring case, among `all`: a pipeline, a
/// workflow, a profile. `id_and_name` reads one's; `kind` and `lists` say what was looked for
/// and which command lists them.
pub(crate) fn saved<T: Clone>(
    all: &[T],
    asked: &str,
    id_and_name: impl Fn(&T) -> (&str, &str),
    (kind, lists): (&str, &str),
) -> Result<T, CliError> {
    let id = asked.trim();
    let name = id.to_lowercase();
    all.iter()
        .find(|saved| id_and_name(saved).0 == id)
        .or_else(|| {
            all.iter()
                .find(|saved| id_and_name(saved).1.to_lowercase() == name)
        })
        .cloned()
        .ok_or_else(|| {
            CliError::NotFound(format!(
                "no {kind} “{asked}”: `kalamu-cli {lists}` lists them"
            ))
        })
}

/// The task named `asked` (`text_extraction`, `text-extraction`), as `Task` writes it.
pub fn task(asked: &str) -> Result<Task, CliError> {
    serde_json::from_value(json!(asked.trim().replace('-', "_"))).map_err(|_| {
        let all: Vec<&str> = Task::ALL.iter().map(|t| t.as_str()).collect();
        CliError::NotFound(format!("no task “{asked}”: {}", all.join(", ")))
    })
}

/// The export format named `asked` (`page-xml`, `page_xml`).
pub fn format(asked: &str) -> Result<ExportFormat, CliError> {
    serde_json::from_value(json!(asked.trim().replace('-', "_"))).map_err(|_| {
        CliError::NotFound(format!(
            "no format “{asked}”: txt, markdown, docx, json, srt, vtt, csv, xlsx, \
             searchable-pdf, alto, page-xml or tei; bibtex, ris or csl-json for a bibliography"
        ))
    })
}

/// The pace named `asked`: `fast`, or `economy` (also `batch` or `cheaper`, as New job's
/// **Cheaper** names it) for the provider's batch service.
pub fn pace(asked: &str) -> Result<Pace, CliError> {
    match asked.trim().to_lowercase().as_str() {
        "fast" => Ok(Pace::Fast),
        "economy" | "batch" | "cheaper" => Ok(Pace::Economy),
        _ => Err(CliError::Usage(format!(
            "no pace “{asked}”: fast, or economy for the provider's batch service"
        ))),
    }
}

/// The model named `asked`: `provider/model` or the model's id alone when one provider has it,
/// an id the catalogue once gave a model included. A model replaced or retired is refused,
/// with its successor named, as New job no longer offers it.
pub fn model<'a>(catalog: &'a Catalog, asked: &str) -> Result<&'a ModelInfo, CliError> {
    let asked = asked.trim();
    let bare = |name: &str| -> Vec<&ModelInfo> {
        let mut found: Vec<&ModelInfo> = Vec::new();
        for provider in catalog.all_models().map(|m| &m.provider) {
            if let Some(m) = catalog.model(provider, name)
                && !found
                    .iter()
                    .any(|f| f.provider == m.provider && f.id == m.id)
            {
                found.push(m);
            }
        }
        found
    };
    let found: Vec<&ModelInfo> = match asked.split_once('/') {
        Some((provider, id)) => {
            let direct: Vec<&ModelInfo> = catalog
                .model(&kalamu_core::ProviderId::new(provider), id)
                .into_iter()
                .collect();
            // Own-server model IDs often contain `/` (e.g. `Qwen/Qwen2.5-VL-72B-Instruct`):
            // when the prefix before `/` is not a matching provider, search `asked` whole.
            if direct.is_empty() {
                bare(asked)
            } else {
                direct
            }
        }
        None => bare(asked),
    };
    let model = match found.as_slice() {
        [model] => *model,
        [] => {
            return Err(CliError::NotFound(format!(
                "no model “{asked}”: `kalamu-cli models` lists them"
            )));
        }
        several => {
            let names: Vec<String> = several
                .iter()
                .map(|m| format!("{}/{}", m.provider.as_str(), m.id))
                .collect();
            return Err(CliError::Usage(format!(
                "“{asked}” is {}: name its provider as well",
                names.join(" or ")
            )));
        }
    };
    if !model.is_offered() {
        let instead = model
            .successor
            .as_deref()
            .map_or_else(String::new, |s| format!(": use {s}"));
        return Err(CliError::Usage(format!(
            "{} is no longer offered{instead}",
            model.id
        )));
    }
    Ok(model)
}

/// The prompt named `asked` among `prompts` for `tasks`, in the order New job offers them: its
/// id, its name (any case), or the last word of a ready-made prompt's id (`handwritten` for
/// `text_extraction.handwritten`). Of several tasks' prompts that answer, the first task's;
/// several of one task are refused, with their ids.
pub fn prompt(prompts: &[Preset], asked: &str, tasks: &[Task]) -> Result<Preset, CliError> {
    let wanted = asked.trim();
    let lower = wanted.to_lowercase();
    let offered: Vec<&Preset> = prompts.iter().filter(|p| tasks.contains(&p.task)).collect();
    let by = |test: &dyn Fn(&Preset) -> bool| -> Vec<&Preset> {
        offered.iter().copied().filter(|p| test(p)).collect()
    };
    let found = [
        by(&|p| p.id == wanted),
        by(&|p| p.name.to_lowercase() == lower),
        by(&|p| {
            p.id.split_once('.')
                .is_some_and(|(_, end)| end.to_lowercase() == lower)
        }),
    ]
    .into_iter()
    .find(|f| !f.is_empty())
    .unwrap_or_default();
    // A name or last word several tasks have names the first task's prompt, in the order New
    // job offers the tasks: `handwritten` is the text extraction's, before the correction's.
    let first = tasks.iter().find(|t| found.iter().any(|p| p.task == **t));
    let found: Vec<&Preset> = found
        .into_iter()
        .filter(|p| Some(&p.task) == first)
        .collect();
    match found.as_slice() {
        [prompt] => Ok((*prompt).clone()),
        [] => Err(CliError::NotFound(format!(
            "no prompt “{asked}” for {}: `kalamu-cli prompts` lists them",
            tasks_words(tasks)
        ))),
        several => {
            let ids: Vec<&str> = several.iter().map(|p| p.id.as_str()).collect();
            Err(CliError::Usage(format!(
                "“{asked}” is {}: give the whole id, or the task with --task",
                ids.join(" or ")
            )))
        }
    }
}

/// The tasks in words, for a refusal.
fn tasks_words(tasks: &[Task]) -> String {
    tasks
        .iter()
        .map(|t| t.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

/// The reasoning level to keep for `model`: the one `asked` when the model takes it, refused
/// otherwise with the levels it takes; none asked, none kept, and the job settles the task's
/// suggestion when it is made, as New job's does.
pub fn reasoning(model: &ModelInfo, asked: Option<&str>) -> Result<Option<String>, CliError> {
    let Some(asked) = asked.map(str::trim) else {
        return Ok(None);
    };
    let Some(reasoning) = &model.reasoning else {
        return Err(CliError::Usage(format!(
            "{} takes no reasoning level",
            model.id
        )));
    };
    match reasoning
        .levels
        .iter()
        .find(|l| l.eq_ignore_ascii_case(asked))
    {
        Some(level) => Ok(Some(level.clone())),
        None => Err(CliError::Usage(format!(
            "{} takes the reasoning levels {}, not “{asked}”",
            model.id,
            reasoning.levels.join(", ")
        ))),
    }
}

/// The languages named, one code each (`fr`, `ar`); none for the model to detect them.
pub fn languages(asked: &[String]) -> Result<LanguageChoice, CliError> {
    let codes: Vec<LanguageCode> = asked
        .iter()
        .map(|c| c.trim())
        .filter(|c| !c.is_empty())
        .map(LanguageCode::new)
        .collect();
    if codes.iter().any(|c| {
        !c.as_str()
            .chars()
            .all(|ch| ch.is_ascii_alphabetic() || ch == '-')
    }) {
        return Err(CliError::Usage(
            "a language is a code such as fr, en or ar".into(),
        ));
    }
    Ok(if codes.is_empty() {
        LanguageChoice::Auto
    } else {
        LanguageChoice::Explicit(codes)
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use kalamu_core::Task;
    use kalamu_prompts::PromptLibrary;

    use super::*;

    #[test]
    fn a_ready_made_prompt_is_found_by_the_end_of_its_id_within_a_task() {
        let all = PromptLibrary::in_memory().list(None);
        let found = prompt(&all, "handwritten", &[Task::TextExtraction]).unwrap();
        assert_eq!(found.id, "text_extraction.handwritten");
        let found = prompt(&all, "Newspaper or magazine", &[Task::TextExtraction]).unwrap();
        assert_eq!(found.id, "text_extraction.newspaper");
    }

    #[test]
    fn a_last_word_two_tasks_have_names_the_first_tasks_prompt() {
        let all = PromptLibrary::in_memory().list(None);
        let both = [Task::TextExtraction, Task::TextCorrection];
        assert_eq!(
            prompt(&all, "handwritten", &both).unwrap().id,
            "text_extraction.handwritten"
        );
        assert_eq!(
            prompt(&all, "handwritten", &[Task::TextCorrection])
                .unwrap()
                .id,
            "text_correction.handwritten"
        );
        assert!(matches!(
            prompt(&all, "nothing-of-the-kind", &both),
            Err(CliError::NotFound(_))
        ));
    }

    #[test]
    fn a_model_is_found_alone_or_with_its_provider_and_its_levels_checked() {
        let catalog = Catalog::newest(None);
        let thinking = catalog
            .models
            .iter()
            .find(|m| m.is_offered() && m.reasoning.is_some())
            .unwrap();
        let alone = model(&catalog, &thinking.id).unwrap();
        let named = model(
            &catalog,
            &format!("{}/{}", thinking.provider.as_str(), thinking.id),
        )
        .unwrap();
        assert_eq!(alone.id, named.id);
        let level = thinking.reasoning.as_ref().unwrap().levels[0].clone();
        assert_eq!(
            reasoning(alone, Some(&level.to_uppercase())).unwrap(),
            Some(level)
        );
        assert!(reasoning(alone, Some("enormous")).is_err());
        assert!(matches!(
            model(&catalog, "no-such-model"),
            Err(CliError::NotFound(_))
        ));
        // Own-server model IDs containing `/` resolve without a `provider/` prefix too.
        let mut with_slash = catalog.clone();
        let mut custom = thinking.clone();
        custom.provider = kalamu_core::ProviderId::new("own-test");
        custom.id = "Qwen/Qwen2.5-VL-72B-Instruct".into();
        with_slash.models.push(custom);
        let found = model(&with_slash, "Qwen/Qwen2.5-VL-72B-Instruct").unwrap();
        assert_eq!(found.provider.as_str(), "own-test");
        assert_eq!(found.id, "Qwen/Qwen2.5-VL-72B-Instruct");
    }

    /// A decision model alone on its server is found by its id, as a job model is.
    #[test]
    fn a_server_with_nothing_but_a_decision_model_has_it_found() {
        let mut catalog = Catalog::newest(None);
        let mut decides = catalog.decision_models[0].clone();
        decides.0.provider = kalamu_core::ProviderId::new("own-decides");
        decides.0.id = "sorts-things".into();
        catalog.decision_models.push(decides);
        let found = model(&catalog, "sorts-things").unwrap();
        assert_eq!(found.provider.as_str(), "own-decides");
        assert!(found.does(Task::QuickDecision));
    }

    #[test]
    fn tasks_formats_and_languages_are_read_as_typed() {
        assert_eq!(task("text-extraction").unwrap(), Task::TextExtraction);
        assert!(task("ocr").is_err());
        assert_eq!(format("page-xml").unwrap(), ExportFormat::PageXml);
        assert_eq!(languages(&[]).unwrap(), LanguageChoice::Auto);
        assert_eq!(
            languages(&["FR".into(), "ar".into()]).unwrap(),
            LanguageChoice::Explicit(vec![LanguageCode::new("fr"), LanguageCode::new("ar")])
        );
        assert!(languages(&["fr;rm".into()]).is_err());
        assert_eq!(pace("Batch").unwrap(), Pace::Economy);
        assert_eq!(pace("fast").unwrap(), Pace::Fast);
        assert!(pace("slow").is_err());
    }
}
