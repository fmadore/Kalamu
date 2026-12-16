//! `kalamu-cli compare`: a finished job compared with another model, or the same one asked
//! otherwise, as the app's *Compare with another model* makes it (#361); and what a comparison
//! shows, read from what is stored: the documents it is scored on, its error rates, how far an
//! analysis's set-ups agree, and where two readings differ word by word. Making a comparison
//! goes through the engine ([`kalamu_engine::Engine::compare_job`]), refused for a project kept
//! on this computer and sent only with consent; reading never sends anything.

mod make;
mod read;

use std::path::PathBuf;

use clap::{Args, Subcommand};
use kalamu_core::Pace;
use kalamu_engine::Estimate;

use crate::exit::{CliError, Code};
use crate::output::Out;
use crate::shell::Shell;

pub(crate) use make::{make, request, scope, started};

/// What `kalamu-cli compare` takes.
#[derive(Args)]
pub struct CompareArgs {
    #[command(subcommand)]
    action: CompareAction,
}

#[derive(Subcommand)]
enum CompareAction {
    /// Compare a finished job with another model, or the same one asked otherwise, on its files
    /// or some of them, then follow the comparison until it ends; with --estimate, only say
    /// what it would cost. Only the new model is paid for.
    With(Box<WithArgs>),
    /// The files of a finished job you corrected or marked as reviewed: what a comparison made
    /// from it is scored against.
    Reviewed {
        /// The job, by its id or its first characters as `jobs` lists them.
        job: String,
    },
    /// A job's error rates against the pages you corrected or marked as reviewed, set-up by
    /// set-up; with --file, one file's, and how far the set-ups agree page by page.
    Scores {
        /// The job, by its id or its first characters as `jobs` lists them.
        job: String,
        /// One file of the job, by its name as `status` lists it.
        #[arg(long, value_name = "FILE")]
        file: Option<String>,
    },
    /// How far the set-ups of an analysis agree, field by field, over the whole job.
    Agreement {
        /// The job, by its id or its first characters as `jobs` lists them.
        job: String,
    },
    /// Where two set-ups of a job read one file differently, word by word, corrections
    /// included.
    Diff {
        /// The job, by its id or its first characters as `jobs` lists them.
        job: String,
        /// The file, by its name as `status` lists it; the job's only one by default.
        #[arg(long, value_name = "FILE")]
        file: Option<String>,
        /// The set-up read first, by label or id, as `status` lists it.
        #[arg(long, value_name = "SETUP")]
        setup: String,
        /// The set-up compared with it, by label or id.
        #[arg(long, value_name = "SETUP")]
        with: String,
    },
    /// Where two text files differ, word by word, as the review sets two readings side by side.
    DiffFiles {
        /// The text read first.
        left: PathBuf,
        /// The text compared with it.
        right: PathBuf,
    },
}

/// What `compare with` takes.
#[derive(Args)]
pub struct WithArgs {
    /// The finished job, by its id or its first characters as `jobs` lists them.
    job: String,
    #[command(flatten)]
    choice: Choice,
    /// Only this file of the job, by its name as `status` lists it; repeated for several.
    #[arg(long = "file", value_name = "FILE")]
    files: Vec<String>,
    /// Every file of the job, even when some were corrected or reviewed: by default only those
    /// are compared, as the app's dialog offers first.
    #[arg(long, conflicts_with = "files")]
    all: bool,
    #[command(flatten)]
    go: Go,
}

/// The model a comparison adds, and how it is asked.
#[derive(Args, Default)]
pub struct Choice {
    /// The model, as `models` lists it: its id, or provider/id.
    #[arg(long)]
    pub(crate) model: String,
    /// Another prompt than the earlier job's, as `prompts` lists them: its id or name, or the
    /// end of a ready-made one's id.
    #[arg(long)]
    pub(crate) prompt: Option<String>,
    /// How much the model thinks, among the levels `models` lists for it; otherwise the level
    /// `models --task` stars for the job's task, whatever level the earlier job used.
    #[arg(long, value_name = "LEVEL")]
    pub(crate) reasoning: Option<String>,
}

/// What a command that makes a job from finished work may do: its name and ceiling, consent
/// for this run, or the estimate alone.
#[derive(Args, Default)]
pub struct Go {
    /// The new job's name; the earlier one's, with what it is, by default.
    #[arg(long)]
    pub(crate) name: Option<String>,
    /// The most the new job may spend, in US dollars; Settings' default ceiling otherwise.
    #[arg(long, value_name = "USD")]
    pub(crate) ceiling: Option<f64>,
    /// Agree, for this run only, to send to providers you have not agreed to in the app. It sends
    /// the files to the providers of the models named.
    #[arg(long, visible_alias = "yes", short = 'y')]
    pub(crate) allow_send: bool,
    /// Only say what it would cost: no job is made and nothing is sent.
    #[arg(long)]
    pub(crate) estimate: bool,
}

/// Runs `kalamu-cli compare`.
pub async fn dispatch(shell: &Shell, args: CompareArgs, out: Out) -> Result<Code, CliError> {
    match args.action {
        CompareAction::With(asked) => {
            let WithArgs {
                job,
                choice,
                files,
                all,
                go,
            } = *asked;
            make::with(shell, &job, &choice, &files, all, go, out).await
        }
        CompareAction::Reviewed { job } => read::reviewed(shell, &job, out),
        CompareAction::Scores { job, file } => read::scores(shell, &job, file.as_deref(), out),
        CompareAction::Agreement { job } => read::agreement(shell, &job, out),
        CompareAction::Diff {
            job,
            file,
            setup,
            with,
        } => read::diff(shell, &job, file.as_deref(), &setup, &with, out),
        CompareAction::DiffFiles { left, right } => read::diff_files(&left, &right, out),
    }
}

/// An estimate's price at the job's pace: economy mode's batches cost less than the usual price.
pub(crate) fn at_pace(pace: Pace, estimate: &Estimate) -> Option<f64> {
    match pace {
        Pace::Fast => estimate.total_usd,
        Pace::Economy => estimate.total_economy_usd.or(estimate.total_usd),
    }
}

/// Whether an estimate is all on this computer, nothing to pay, as New job says it (#412).
pub(crate) fn nothing_to_pay(estimate: &Estimate) -> bool {
    !estimate.rows.is_empty() && estimate.rows.iter().all(|r| r.nothing_to_pay)
}
