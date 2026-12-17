//! A quick decision's questions and resolution, as `run` and `pipelines new` take them: the
//! questions from a file of question sets as Kalamu exports it (`--questions-file`, read by
//! `kalamu_prompts::read_questions_file`, the same reading the app's import uses), and the
//! resolution among those the catalogue lists for the model. The engine checks the questions
//! again and settles the resolution when the job is made.

use kalamu_catalog::ModelInfo;
use kalamu_core::{QuestionSet, Task};

use super::Choices;
use crate::exit::CliError;

/// The questions `asked` names for `task`: for a quick decision, those of the file, required;
/// for another task, none, and a file given is refused.
pub fn asked(asked: &Choices, task: Task) -> Result<Option<QuestionSet>, CliError> {
    if task != Task::QuickDecision {
        if asked.questions_file.is_some() || asked.resolution.is_some() {
            return Err(CliError::Usage(format!(
                "--questions-file and --resolution are for quick_decision, not {}",
                task.as_str()
            )));
        }
        return Ok(None);
    }
    // A saved question set, chosen by its name, is read here once the question library is
    // reachable from the command line; until then the questions come from a file.
    let Some(path) = &asked.questions_file else {
        return Err(CliError::Usage(
            "a quick decision needs its questions: give --questions-file with a file of question \
             sets exported from Kalamu"
                .into(),
        ));
    };
    from_file(path, asked.question_set.as_deref()).map(Some)
}

/// The set of a file of question sets named `name` (any case), else its first.
pub fn from_file(path: &std::path::Path, name: Option<&str>) -> Result<QuestionSet, CliError> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| CliError::NotFound(format!("{} cannot be read: {e}", path.display())))?;
    let sets = kalamu_prompts::read_questions_file(&text).map_err(|e| {
        CliError::Usage(format!(
            "{} is not a file of question sets Kalamu can read: {e}",
            path.display()
        ))
    })?;
    let chosen = match name.map(str::trim) {
        Some(name) => sets
            .iter()
            .find(|s| s.name.trim().to_lowercase() == name.to_lowercase()),
        None => sets.first(),
    };
    match chosen {
        Some(saved) => Ok(saved.set.clone()),
        None if sets.is_empty() => Err(CliError::Usage(format!(
            "{} holds no question set",
            path.display()
        ))),
        None => Err(CliError::NotFound(format!(
            "no question set “{}” in {}: {}",
            name.unwrap_or_default(),
            path.display(),
            sets.iter()
                .map(|s| format!("“{}”", s.name))
                .collect::<Vec<_>>()
                .join(", ")
        ))),
    }
}

/// The resolution asked of `model` for `task`: one it offers, by name (any case); none when
/// none is asked, the model's default then.
pub fn resolution(
    model: &ModelInfo,
    task: Task,
    asked: Option<&str>,
) -> Result<Option<String>, CliError> {
    let Some(asked) = asked.map(str::trim).filter(|_| task == Task::QuickDecision) else {
        return Ok(None);
    };
    let offered: Vec<&str> = model.resolutions.iter().map(|r| r.name.as_str()).collect();
    match offered.iter().find(|r| r.eq_ignore_ascii_case(asked)) {
        Some(name) => Ok(Some((*name).to_string())),
        None if offered.is_empty() => Err(CliError::Usage(format!(
            "{} offers no choice of resolution: leave out --resolution",
            model.id
        ))),
        None => Err(CliError::Usage(format!(
            "{} reads at {}, not “{asked}”",
            model.id,
            offered.join(", ")
        ))),
    }
}
