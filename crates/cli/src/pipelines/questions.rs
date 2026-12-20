//! A quick decision's questions and resolution, as `run` and `pipelines new` take them: a set
//! saved in Kalamu, by its name or id (`--questions`, read by `kalamu_shell::questions::saved_set`,
//! the same library Prompts › Question sets keeps), or a set of a file of question sets as
//! Kalamu exports it (`--questions-file`, read by `kalamu_prompts::read_questions_file`, the
//! same reading the app's import uses); and the resolution among those the catalogue lists for
//! the model. The engine checks the questions again and settles the resolution when the job is
//! made.

use std::path::Path;

use kalamu_catalog::ModelInfo;
use kalamu_core::{QuestionSet, Task};

use super::Choices;
use crate::exit::CliError;
use kalamu_shell::questions::{self as saved, QuestionsError};

/// The questions asked and the name of the set they are, which the job's record keeps.
pub struct Asked {
    pub set: QuestionSet,
    pub name: String,
}

/// The questions `asked` names for `task`: for a quick decision, those of a saved set or of a
/// file, required; for another task, none, and a set or a file given is refused.
pub fn asked(data: &Path, asked: &Choices, task: Task) -> Result<Option<Asked>, CliError> {
    if task != Task::QuickDecision {
        if asked.questions.is_some() || asked.questions_file.is_some() || asked.resolution.is_some()
        {
            return Err(CliError::Usage(format!(
                "--questions, --questions-file and --resolution are for quick_decision, not {}",
                task.as_str()
            )));
        }
        return Ok(None);
    }
    match (&asked.questions, &asked.questions_file) {
        (Some(name), None) => from_library(data, name).map(Some),
        (None, Some(path)) => from_file(path, asked.question_set.as_deref()).map(Some),
        // clap refuses both together; said here too, for a caller that is not clap.
        (Some(_), Some(_)) => Err(CliError::Usage(
            "give --questions or --questions-file, not both".into(),
        )),
        (None, None) => Err(CliError::Usage(
            "a quick decision needs its questions: name a saved question set with --questions \
             (`kalamu-cli questions` lists them), or give --questions-file with a file of \
             question sets exported from Kalamu"
                .into(),
        )),
    }
}

/// The set saved in the data folder `data` with the id or name `name` (any case).
pub fn from_library(data: &Path, name: &str) -> Result<Asked, CliError> {
    let library = saved::open(data)
        .map_err(|e| CliError::Other(format!("the question sets cannot be read: {e}")))?;
    let found = saved::find(&library, name).map_err(|e| match e {
        QuestionsError::NotFound(_) => {
            CliError::NotFound(format!("{e}: `kalamu-cli questions` lists them"))
        }
        e => CliError::Other(e.to_string()),
    })?;
    let set = saved::saved_set(data, &found.id).map_err(|e| CliError::Usage(e.to_string()))?;
    Ok(Asked {
        set,
        name: found.name,
    })
}

/// The set of a file of question sets named `name` (any case), else its first.
pub fn from_file(path: &Path, name: Option<&str>) -> Result<Asked, CliError> {
    let path = crate::session::resolve(path);
    let text = std::fs::read_to_string(&path)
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
        Some(chosen) => Ok(Asked {
            set: chosen.set.clone(),
            name: chosen.name.clone(),
        }),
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
