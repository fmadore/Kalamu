//! `kalamu-cli decide`: a finished quick decision's files kept, set aside or left to check by
//! hand at two thresholds of one question, as the job page's *Sort and decide* sorts them and
//! *Apply* gives them, by the same code (`crates/shell/src/decided.rs`, over the engine's
//! `decision_sort` and `kalamu_projects`' tags and record). `--dry-run` says the three counts;
//! `--list` prints one group's files, a path a line, for a script to pipe into another `run`.
//! Nothing is ever sent: the answers are already stored.

use clap::{Args, ValueEnum};
use kalamu_core::Task;
use kalamu_core::decision::{Group, SortAsked};
use serde_json::json;

use crate::exit::{CliError, Code};
use crate::jobs::{find_job, find_setup};
use crate::output::{Out, short};
use crate::shell::Shell;
use kalamu_shell::decided::{self, ApplyChoices, NotDecided};

/// What `decide` takes.
#[derive(Args, Default)]
pub struct DecideArgs {
    /// The quick decision job, by its id or its first characters as `jobs` lists them.
    pub(crate) job: String,
    /// The question to sort by, by its key (`text <job> --json` names each).
    #[arg(long, value_name = "KEY")]
    pub(crate) question: String,
    /// For a question with options, the option whose probability is measured.
    #[arg(long, value_name = "OPTION")]
    pub(crate) option: Option<String>,
    /// Keep the files at or above this: a probability from 0 to 1, or for a scale its mean
    /// level (from 1).
    #[arg(long, value_name = "NUMBER", allow_negative_numbers = true)]
    pub(crate) keep_at: f64,
    /// Set aside the files below this; between the two, a file is left to check by hand. The
    /// same as --keep-at to leave none.
    #[arg(long, value_name = "NUMBER", allow_negative_numbers = true)]
    pub(crate) set_aside_below: f64,
    /// The job's set-up, by label or id, when it ran several.
    #[arg(long)]
    pub(crate) setup: Option<String>,
    /// Only say how many files fall in each group, and with --json each file; nothing is
    /// tagged.
    #[arg(long)]
    pub(crate) dry_run: bool,
    /// Print one group's files, one path a line, and tag nothing.
    #[arg(long, value_name = "GROUP", conflicts_with = "dry_run")]
    pub(crate) list: Option<Listed>,
    /// Also overwrite decisions given by hand (a screening's Keep or Set aside, a file to
    /// check decided in the app); they are left as they are otherwise.
    #[arg(long)]
    pub(crate) overwrite_by_hand: bool,
    /// Take Keep or Set aside off the files left to check; they keep it otherwise.
    #[arg(long)]
    pub(crate) clear_to_check: bool,
    /// Record what a sample of this many files, decided by hand, says of the thresholds
    /// (`calibrate` names the files).
    #[arg(long, value_name = "FILES", value_parser = clap::value_parser!(u32).range(1..))]
    pub(crate) sample: Option<u32>,
}

/// A group `--list` prints.
#[derive(Clone, Copy, ValueEnum)]
pub(crate) enum Listed {
    Kept,
    Check,
    SetAside,
}

impl Listed {
    fn group(self) -> Group {
        match self {
            Self::Kept => Group::Kept,
            Self::Check => Group::Check,
            Self::SetAside => Group::SetAside,
        }
    }
}

/// A refusal to sort or decide, with its exit code.
pub(crate) fn refused(e: NotDecided) -> CliError {
    match e {
        NotDecided::Engine(e) => e.into(),
        NotDecided::Project(e) => crate::projects::refused(e),
        NotDecided::NoProject => CliError::Usage(
            "keeping and setting aside need the job's files in a project: tie the job to one \
             with `kalamu-cli projects attach`; --list writes each group's files without one"
                .into(),
        ),
    }
}

/// A probability to two decimals, a level to one.
fn number(value: Option<f64>, scale: bool) -> String {
    match value {
        Some(v) if scale => format!("{v:.1}"),
        Some(v) => format!("{v:.2}"),
        None => "no answer".into(),
    }
}

/// Runs `kalamu-cli decide`.
pub fn decide(shell: &Shell, asked: DecideArgs, out: Out) -> Result<Code, CliError> {
    let id = find_job(&shell.engine, &asked.job)?;
    let job = shell.engine.job(id)?;
    if job.task != Task::QuickDecision {
        return Err(CliError::Usage(format!(
            "job {} is not a quick decision: `decide` sorts a quick decision's answers",
            short(id)
        )));
    }
    let setup = find_setup(&job, asked.setup.as_deref())?.id;
    let sort = SortAsked {
        question: asked.question.trim().to_string(),
        option: asked.option.clone(),
        keep_at: asked.keep_at,
        set_aside_below: asked.set_aside_below,
    };
    let projects = kalamu_projects::Projects::new(shell.store.clone(), shell.store.clone());
    let words = decided::words_for_setting(&shell.settings.language);
    let view =
        decided::view(&shell.engine, &projects, id, Some(setup), &sort, &words).map_err(refused)?;
    let scale = matches!(
        view.sort.question.kind,
        kalamu_core::decision::QuestionKind::Scale { .. }
    );

    if let Some(listed) = asked.list {
        let group = listed.group();
        for file in view.sort.files.iter().filter(|f| f.placed.group == group) {
            out.say(
                &file.path,
                json!({
                    "event": "file",
                    "group": group,
                    "file": file.file_name,
                    "path": file.path,
                    "source": file.source_id,
                    "value": file.placed.value,
                }),
            );
        }
        return Ok(Code::Done);
    }

    // A threshold belongs to the model as it stood: said before anything is decided.
    if view.sort.models.len() > 1 {
        out.say(
            format!(
                "Note: these answers came from more than one exact model ({}): a threshold set \
                 on one does not carry to the other.",
                view.sort.models.join(", ")
            ),
            json!({ "event": "models_mixed", "models": view.sort.models }),
        );
    }
    if asked.dry_run {
        if out.json {
            for (file, decision) in view.sort.files.iter().zip(&view.decisions) {
                out.say(
                    "",
                    json!({
                        "event": "file",
                        "file": file.file_name,
                        "path": file.path,
                        "source": file.source_id,
                        "value": file.placed.value,
                        "group": file.placed.group,
                        "why": file.placed.why,
                        "decision": decision.decision,
                        "by_hand": decision.by_hand,
                    }),
                );
            }
        }
        out.say(
            view.sort.counts.words(),
            json!({
                "event": "counts",
                "kept": view.sort.counts.kept,
                "check": view.sort.counts.check,
                "set_aside": view.sort.counts.set_aside,
                "keep_at": view.sort.keep_at,
                "set_aside_below": view.sort.set_aside_below,
            }),
        );
        if view.projects.is_empty() {
            out.note("None of these files is a project's document: there is nothing to tag.");
        }
        return Ok(Code::Done);
    }

    let applied = decided::apply(
        &shell.engine,
        &projects,
        id,
        Some(setup),
        &sort,
        ApplyChoices {
            overwrite_by_hand: asked.overwrite_by_hand,
            clear_check: asked.clear_to_check,
            sample: asked.sample,
        },
        &words,
    )
    .map_err(refused)?;
    out.say(
        view.sort.counts.words(),
        json!({
            "event": "counts",
            "kept": view.sort.counts.kept,
            "check": view.sort.counts.check,
            "set_aside": view.sort.counts.set_aside,
        }),
    );
    for project in &applied {
        let by_hand = if asked.overwrite_by_hand {
            format!("{} decided by hand overwritten", project.overwritten)
        } else {
            format!("{} decided by hand left as they were", project.left_by_hand)
        };
        out.say(
            format!(
                "“{}”: {} kept, {} set aside, {} cleared; {by_hand}; recorded in a memo on the \
                 job (kept at or above {}, set aside below {})",
                project.project_name,
                project.kept,
                project.set_aside,
                project.cleared,
                number(Some(view.sort.keep_at), scale),
                number(Some(view.sort.set_aside_below), scale),
            ),
            json!({ "event": "applied", "project": project.project_id, "applied": project }),
        );
    }
    Ok(Code::Done)
}
