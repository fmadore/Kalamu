//! A question set made and edited from the command line, question by question, by the rules the
//! app's editor follows (`kalamu_prompts::QuestionEdit`): a question added with its key given
//! from its text when none is named, changed with its key kept, moved and removed; each edit
//! saved at once, so the set is checked as the editor's *Save* checks it, and an edit the set
//! could not be saved after is refused in words, nothing saved.

use std::path::PathBuf;

use kalamu_core::decision::{ChoiceOption, Question, QuestionKind, QuestionSet};
use kalamu_prompts::{QuestionEdit, QuestionLibrary, SavedQuestions};

use super::{file_error, find, said_saved};
use crate::exit::{CliError, Code};
use crate::headless::questions as shared;
use crate::output::Out;

/// A question's kind of answer, as `new`, `add` and `change` take it.
#[derive(clap::Args, Default)]
pub struct KindArgs {
    /// An option of a one-choice question, as NAME or NAME=WHAT IT MEANS; once per option, 2 to
    /// 255 of them. The model reads both.
    #[arg(long = "option", value_name = "OPTION", conflicts_with = "levels")]
    pub options: Vec<String>,
    /// A level of a scale, lowest first; once per level, 2 to 10 of them.
    #[arg(long = "level", value_name = "LEVEL")]
    pub levels: Vec<String>,
    /// For a yes or no question: what a yes means, where the question alone does not say; ""
    /// for nothing.
    #[arg(long, value_name = "TEXT", conflicts_with_all = ["options", "levels"])]
    pub yes_means: Option<String>,
    /// For a yes or no question: what a no means; "" for nothing.
    #[arg(long, value_name = "TEXT", conflicts_with_all = ["options", "levels"])]
    pub no_means: Option<String>,
}

/// What `questions new` takes.
#[derive(clap::Args)]
pub struct NewArgs {
    /// The set's name, as `run` will take it.
    #[arg(long)]
    pub name: String,
    /// A line saying what it is for, shown in the app's list.
    #[arg(long)]
    pub description: Option<String>,
    /// A file of questions: one the app's *Export* (or `questions export`) wrote holding one
    /// set, or JSON with a "questions" list as `questions show --json` writes it.
    #[arg(long, value_name = "FILE", conflicts_with = "text")]
    pub from: Option<PathBuf>,
    /// The first question, as the model reads it: "Is this page handwritten?".
    #[arg(long, required_unless_present = "from")]
    pub text: Option<String>,
    /// The first question's key, its name in answers and exports; made from its text otherwise.
    #[arg(long, conflicts_with = "from")]
    pub key: Option<String>,
    #[command(flatten)]
    pub kind: KindArgs,
    /// Replace your question set already saved under this name.
    #[arg(long)]
    pub replace: bool,
}

/// What `questions add` takes.
#[derive(clap::Args)]
pub struct AddArgs {
    /// The question set: its id or its name.
    pub set: String,
    /// The question, as the model reads it: "Is this page handwritten?".
    #[arg(long)]
    pub text: String,
    /// Its key, its name in answers and exports; made from its text otherwise.
    #[arg(long)]
    pub key: Option<String>,
    #[command(flatten)]
    pub kind: KindArgs,
}

/// What `questions change` takes.
#[derive(clap::Args)]
pub struct ChangeArgs {
    /// The question set: its id or its name.
    pub set: String,
    /// The question: its number, as `questions show` lists it, or its key.
    pub question: String,
    /// Its new text, as the model reads it; its key stays as it is.
    #[arg(long)]
    pub text: Option<String>,
    /// A new key: earlier exports name the question by the old one.
    #[arg(long)]
    pub key: Option<String>,
    /// Make it a yes or no question.
    #[arg(long, conflicts_with_all = ["options", "levels"])]
    pub yes_no: bool,
    #[command(flatten)]
    pub kind: KindArgs,
}

/// A set of the researcher's own, its first question from the options or every question from
/// a file; one already saved under the name is replaced only when asked.
pub fn new(library: &mut QuestionLibrary, asked: NewArgs, out: Out) -> Result<Code, CliError> {
    let name = asked.name.trim().to_string();
    if name.is_empty() {
        return Err(CliError::Usage("a question set needs a name".into()));
    }
    let replaced = match library.find(&name) {
        Some(s) if s.name.to_lowercase() == name.to_lowercase() && !asked.replace => {
            return Err(CliError::Usage(format!(
                "a question set “{}” is already saved: add --replace to replace it",
                s.name
            )));
        }
        Some(s) if s.name.to_lowercase() == name.to_lowercase() => s.id,
        _ => String::new(),
    };
    let set = match (&asked.from, asked.text) {
        (Some(file), _) => {
            if !asked.kind.options.is_empty()
                || !asked.kind.levels.is_empty()
                || asked.kind.yes_means.is_some()
                || asked.kind.no_means.is_some()
            {
                return Err(CliError::Usage(
                    "--from brings every question: its kinds come from the file".into(),
                ));
            }
            let file = crate::session::resolve(file);
            shared::questions_in(&file).map_err(|e| file_error(&file, e))?
        }
        (None, Some(text)) => QuestionSet {
            questions: vec![question(text, asked.key, &asked.kind, None)?],
        },
        (None, None) => {
            return Err(CliError::Usage(
                "give the first question with --text, or a file with --from".into(),
            ));
        }
    };
    let saved = save(
        library,
        SavedQuestions {
            id: replaced,
            name,
            description: asked.description.unwrap_or_default(),
            set,
        },
    )?;
    said_saved(&saved, out);
    Ok(Code::Done)
}

/// A question added after the others.
pub fn add(library: &mut QuestionLibrary, asked: AddArgs, out: Out) -> Result<Code, CliError> {
    let saved = find(library, &asked.set)?;
    let question = question(asked.text, asked.key, &asked.kind, None)?;
    edited(library, saved, QuestionEdit::Add { question }, out)
}

/// A question changed, what is not named kept: its key too, unless one is named.
pub fn change(
    library: &mut QuestionLibrary,
    asked: ChangeArgs,
    out: Out,
) -> Result<Code, CliError> {
    let saved = find(library, &asked.set)?;
    let index = number(&saved, &asked.question)?;
    let current = &saved.set.questions[index as usize].kind;
    let named = &asked.kind;
    let kind = if asked.yes_no || !named.options.is_empty() || !named.levels.is_empty() {
        Some(kind(named, asked.yes_no.then_some(current))?)
    } else if named.yes_means.is_some() || named.no_means.is_some() {
        if !matches!(current, QuestionKind::YesNo { .. }) {
            return Err(CliError::Usage(format!(
                "question {} is not a yes or no question: add --yes-no to make it one",
                index + 1
            )));
        }
        Some(kind(named, Some(current))?)
    } else {
        None
    };
    if asked.text.is_none() && asked.key.is_none() && kind.is_none() {
        return Err(CliError::Usage(
            "say what to change: --text, --key, --yes-no, --option, --level, --yes-means or \
             --no-means"
                .into(),
        ));
    }
    let edit = QuestionEdit::Change {
        question: index,
        instructions: asked.text.map(|t| t.trim().to_string()),
        key: asked.key,
        kind,
    };
    edited(library, saved, edit, out)
}

/// A question moved to the place `to`, from 1.
pub fn move_to(
    library: &mut QuestionLibrary,
    set: &str,
    question: &str,
    to: u32,
    out: Out,
) -> Result<Code, CliError> {
    let saved = find(library, set)?;
    let from = number(&saved, question)?;
    if to == 0 {
        return Err(CliError::Usage("places are numbered from 1".into()));
    }
    edited(library, saved, QuestionEdit::Move { from, to: to - 1 }, out)
}

pub fn remove(
    library: &mut QuestionLibrary,
    set: &str,
    question: &str,
    out: Out,
) -> Result<Code, CliError> {
    let saved = find(library, set)?;
    let question = number(&saved, question)?;
    edited(library, saved, QuestionEdit::Remove { question }, out)
}

/// The set with `edit` made, saved.
fn edited(
    library: &mut QuestionLibrary,
    saved: SavedQuestions,
    edit: QuestionEdit,
    out: Out,
) -> Result<Code, CliError> {
    let changed = saved
        .edit(edit)
        .map_err(|e| CliError::Usage(e.to_string()))?;
    let saved = save(library, changed)?;
    said_saved(&saved, out);
    Ok(Code::Done)
}

/// Saved through the library, which checks it as the editor's *Save* does.
fn save(library: &mut QuestionLibrary, saved: SavedQuestions) -> Result<SavedQuestions, CliError> {
    library
        .save(saved)
        .map_err(|e| CliError::Usage(format!("the question set cannot be saved: {e}")))
}

/// The question `asked` names, numbered from 0: its number from 1, or its key.
pub(crate) fn number(saved: &SavedQuestions, asked: &str) -> Result<u32, CliError> {
    let count = saved.set.questions.len();
    let found = match asked.trim().parse::<usize>() {
        Ok(n) if (1..=count).contains(&n) => Some(n - 1),
        Ok(_) => None,
        Err(_) => saved
            .set
            .questions
            .iter()
            .position(|q| q.key == asked.trim()),
    };
    found.and_then(|i| u32::try_from(i).ok()).ok_or_else(|| {
        CliError::NotFound(format!(
            "“{}” has no question “{asked}”: give its number (1 to {count}) or its key, as \
                 `questions show` lists them",
            saved.name
        ))
    })
}

/// A question of the kind the options say.
fn question(
    text: String,
    key: Option<String>,
    kind_args: &KindArgs,
    current: Option<&QuestionKind>,
) -> Result<Question, CliError> {
    Ok(Question {
        key: key.map(|k| k.trim().to_string()).unwrap_or_default(),
        instructions: text.trim().to_string(),
        kind: kind(kind_args, current)?,
    })
}

/// The kind the options say: a choice with options, a scale with levels, else yes or no, whose
/// descriptions not named are kept from `current` when it is one.
fn kind(asked: &KindArgs, current: Option<&QuestionKind>) -> Result<QuestionKind, CliError> {
    if !asked.options.is_empty() {
        return Ok(QuestionKind::Choice {
            options: asked.options.iter().map(|o| option(o)).collect(),
        });
    }
    if !asked.levels.is_empty() {
        return Ok(QuestionKind::Scale {
            levels: asked.levels.iter().map(|l| l.trim().to_string()).collect(),
        });
    }
    let (was_yes, was_no) = match current {
        Some(QuestionKind::YesNo { yes, no }) => (yes.clone(), no.clone()),
        _ => (None, None),
    };
    let described = |given: &Option<String>, was: Option<String>| match given {
        Some(text) if text.trim().is_empty() => None,
        Some(text) => Some(text.trim().to_string()),
        None => was,
    };
    Ok(QuestionKind::YesNo {
        yes: described(&asked.yes_means, was_yes),
        no: described(&asked.no_means, was_no),
    })
}

/// `NAME` or `NAME=WHAT IT MEANS`, split at the first `=`.
fn option(given: &str) -> ChoiceOption {
    match given.split_once('=') {
        Some((id, description)) => ChoiceOption {
            id: id.trim().to_string(),
            description: description.trim().to_string(),
        },
        None => ChoiceOption {
            id: given.trim().to_string(),
            description: String::new(),
        },
    }
}
