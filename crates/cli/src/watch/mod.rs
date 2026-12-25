//! `watch`: a folder where scans or recordings land, each new file read with a saved pipeline
//! as soon as it is whole (#589). The app itself never starts a job alone; here the researcher
//! runs the watch, says what it may spend and send, and Ctrl+C ends it.
//!
//! The watch waits in the terminal's own program, which holds neither the data folder nor an
//! engine, and starts a `kalamu-cli run --only-new` for the files that landed ([`program`]):
//! one reading at a time, so that what they spend is counted before the next. Asked first what
//! its pipeline is and where it sends ([`check`]), it then looks at the folder ([`landed`]) and
//! goes by how each reading ends ([`follow`]).

mod check;
mod follow;
mod landed;
mod program;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests;

use std::ffi::OsString;
use std::future::Future;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use tokio::sync::watch;

use check::Plan;
pub(crate) use check::check;
use follow::{Done, Watch};
use landed::Folder;
use program::Program;

use crate::exit::{CliError, Code};
use crate::output::Out;

/// `watch`: the folder, the pipeline, and what its readings may do.
#[derive(clap::Args)]
pub struct WatchArgs {
    /// The folder to watch, with the folders in it.
    folder: PathBuf,
    /// The saved pipeline each new file is read with, by name (any case) or id.
    #[arg(long, short)]
    pipeline: String,
    /// Write the results into this folder, rather than where the pipeline says.
    #[arg(long, value_name = "FOLDER")]
    out: Option<PathBuf>,
    /// The most all its readings together may spend, in US dollars: the watch ends there.
    /// Settings' default ceiling for a job otherwise.
    #[arg(long, value_name = "USD")]
    ceiling: Option<f64>,
    /// Agree, for as long as it runs, to send the new files to providers you have not agreed to
    /// in the app.
    #[arg(long, visible_alias = "yes", short = 'y')]
    allow_send: bool,
    /// Read the files already in the folder too, those this pipeline has not been given yet:
    /// what landed since the last watch.
    #[arg(long)]
    existing: bool,
    /// How long a file must stay as it is before it is read: more for a scanner, or a network
    /// drive, that writes it slowly.
    #[arg(long, value_name = "SECONDS", default_value_t = 5, value_parser = clap::value_parser!(u64).range(1..=3600))]
    settle: u64,
    /// What the watch asks a `kalamu-cli` of its own before it waits, and again when a file
    /// cannot be read (`check.rs`).
    #[arg(long, hide = true)]
    check: bool,
    /// With --check: the providers agreed to for this watch.
    #[arg(long, hide = true, value_name = "PROVIDER", requires = "check")]
    agreed: Vec<String>,
}

impl WatchArgs {
    /// Whether this is the watch itself, which waits in the terminal's own program.
    pub(crate) fn waits(&self) -> bool {
        !self.check
    }

    /// The words that ask its check of a `kalamu-cli`, with the paths as they were found.
    fn as_check(&self, folder: &str, to: Option<&str>) -> Vec<OsString> {
        let mut words: Vec<OsString> = vec![
            "watch".into(),
            "--check".into(),
            "--pipeline".into(),
            self.pipeline.clone().into(),
        ];
        if let Some(to) = to {
            words.extend(["--out".into(), to.into()]);
        }
        if let Some(ceiling) = self.ceiling {
            words.extend(["--ceiling".into(), ceiling.to_string().into()]);
        }
        words.push(folder.into());
        words
    }
}

/// What the watch asks of a `kalamu-cli`.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Ask<'a> {
    /// These files read, those the pipeline has already left out.
    New {
        files: &'a [String],
        ceiling_usd: Option<f64>,
    },
    /// A job cut short gone on with.
    Rest { job: &'a str },
    /// Whether the pipeline can still read, and may still send.
    Check,
}

/// How that ended, by its lines and its exit code.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Turn {
    /// None when the system stopped it.
    pub code: Option<Code>,
    /// The job it made, or went on with.
    pub job: Option<String>,
    /// The files that job reads.
    pub files: u64,
    /// The new files no job was given, by their paths.
    pub not_read: Vec<String>,
    /// Whether the job ended with pages that failed, or was cancelled.
    pub unfinished: bool,
    /// What the job has cost, all in all.
    pub cost_usd: f64,
    /// Whether the job is paused at its ceiling.
    pub at_ceiling: bool,
    pub error: Option<String>,
}

/// Who reads for the watch: a `kalamu-cli` of its own ([`Program`]), or a test's stand-in.
pub(crate) trait Reads {
    fn ask(&self, plan: &Plan, ask: Ask<'_>) -> impl Future<Output = io::Result<Turn>>;
}

/// How often the folder is looked at; less often when it takes long, as on a network drive.
const LOOK: Duration = Duration::from_secs(2);

/// How long before a reading is tried again that the data folder did not let start.
const AGAIN: Duration = Duration::from_secs(10);

/// Watches the folder until Ctrl+C, a ceiling, or something no later file would change.
/// `shared` are the options every command takes, as this one was given them.
pub(crate) async fn watch(
    asked: WatchArgs,
    shared: Vec<OsString>,
    out: Out,
) -> Result<Code, CliError> {
    let folder = crate::kept_path(&asked.folder)?;
    let root = Path::new(&folder);
    if !root.exists() {
        return Err(CliError::NotFound(format!("{folder} cannot be found")));
    }
    if !root.is_dir() {
        return Err(CliError::Usage(format!(
            "{folder} is a file, and a watch waits for files to land in a folder: `run` reads a \
             file"
        )));
    }
    crate::checked_ceiling(asked.ceiling)?;
    let to = asked.out.as_deref().map(crate::kept_path).transpose()?;
    let stop = interrupts();
    let failed = |e: io::Error| CliError::Other(format!("kalamu-cli cannot start itself: {e}"));
    let program =
        Program::new(shared, asked.as_check(&folder, to.as_deref()), to, out).map_err(failed)?;
    let (plan, checked) = program
        .first_check(asked.allow_send)
        .await
        .map_err(failed)?;
    let Some(plan) = plan else {
        // Refused, and said why.
        return Ok(match checked.code {
            Some(code) => code,
            None if *stop.borrow() > 0 => Code::Interrupted,
            None => Code::Error,
        });
    };
    let results = plan.results.clone().map(PathBuf::from);
    let settle = Duration::from_secs(asked.settle);
    let mut watch = Watch {
        folder: Folder::new(root, results.as_deref(), plan.task, settle),
        reads: program,
        plan,
        out,
        stop,
        look: LOOK,
        again: AGAIN,
        gone: false,
        held: false,
        done: Done::default(),
    };
    watch.start(&folder, asked.existing)?;
    watch.follow().await
}

/// Counts each Ctrl+C from now on, one pressed while the folder is looked at included.
fn interrupts() -> watch::Receiver<u32> {
    let (tell, told) = watch::channel(0);
    let mut pressed = crate::session::cancel_handle();
    tokio::spawn(async move {
        while pressed.next().await {
            tell.send_modify(|times| *times += 1);
        }
    });
    told
}
