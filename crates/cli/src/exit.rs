//! What the command line ends with: an exit code a script can rely on, and, when it fails, a
//! sentence saying why (in English in this first increment: the interface's translation files
//! are the window's).
//!
//! | Code | Meaning |
//! | --- | --- |
//! | 0 | Done: the job completed, or the list was written. |
//! | 1 | An error: the database, a file, an export that could not be written. |
//! | 2 | The command or its arguments were not understood. |
//! | 3 | The data folder cannot be used now: Kalamu or another `kalamu-cli` is using it, its move waits for the app, or it cannot be found. |
//! | 4 | Sending needs the researcher's consent: run again with `--allow-send` (or `--yes`). |
//! | 5 | Refused: a project kept on this computer, whose files may not leave it. |
//! | 6 | The job ended unfinished: some pieces failed, or it was cancelled; or some files could not be read (`--only-new`, a folder added to a project, its new files, subtitles looked at). |
//! | 7 | The job is paused: a spending ceiling was reached, or Kalamu paused it (a lost connection, a disk too full). A watch ends so too, once what it may spend is spent. |
//! | 8 | Not found: the pipeline, the job or the format named. |
//! | 9 | Something waits for you: a workflow run at a step to review, then `kalamu-cli runs approve`; or a reviewed selection that changed since you were shown it (`projects continue`). |
//! | 130 | Stopped with Ctrl+C: a job is paused, and `kalamu-cli resume` goes on with it; an answer a project asked for is kept if it came, and asking again costs nothing; nothing is saved of a server being found or tried; a watch has ended. |

use kalamu_catalog::CannotRun;
use kalamu_core::{ProviderError, ProviderId};
use kalamu_engine::EngineError;

/// The exit codes in the table above.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Code {
    Done = 0,
    Error = 1,
    Usage = 2,
    InUse = 3,
    Consent = 4,
    KeptHere = 5,
    Unfinished = 6,
    Paused = 7,
    NotFound = 8,
    /// A workflow run stopped at a step that waits for the researcher's review, or a selection
    /// approved that is no longer the one shown.
    Waiting = 9,
    Interrupted = 130,
}

impl Code {
    pub fn number(self) -> u8 {
        self as u8
    }

    /// The code a `kalamu-cli` ended with; none for another number, the system's own when it
    /// stopped the program.
    pub fn from_number(number: i32) -> Option<Self> {
        [
            Self::Done,
            Self::Error,
            Self::Usage,
            Self::InUse,
            Self::Consent,
            Self::KeptHere,
            Self::Unfinished,
            Self::Paused,
            Self::NotFound,
            Self::Waiting,
            Self::Interrupted,
        ]
        .into_iter()
        .find(|code| i32::from(code.number()) == number)
    }
}

/// Why a command failed.
#[derive(Debug, thiserror::Error)]
pub enum CliError {
    /// The data folder cannot be used now.
    #[error("{0}")]
    InUse(String),
    /// Providers the files would be sent to without the researcher's consent: their names.
    #[error(
        "this job sends your files to {0}, which you have not agreed to in Kalamu: run again \
         with --allow-send to agree for this run"
    )]
    Consent(String),
    /// Text other than a job's files (a project's passages, its quotations) that would be sent
    /// without the researcher's consent: the sentence saying what, to whom, and how to agree.
    #[error("{0}")]
    SendRefused(String),
    #[error("{0}")]
    NotFound(String),
    /// Refused while a project is kept on this computer: what would have left it.
    #[error("{0}")]
    KeptHere(String),
    #[error("{0}")]
    Usage(String),
    /// Ctrl+C while a server was waited for.
    #[error("{0}")]
    Interrupted(String),
    /// Why a reading a watch started failed, as the reading said it, when no later file would
    /// change it.
    #[error("{message}")]
    Reading { code: Code, message: String },
    #[error(transparent)]
    Engine(EngineError),
    #[error("{0}")]
    Other(String),
}

impl CliError {
    /// A model that cannot run now, by its name: a key to add, a download to make.
    pub fn cannot_run(provider: &ProviderId, model: String, why: CannotRun) -> Self {
        match why {
            CannotRun::KeyMissing => EngineError::MissingKey(provider.to_string()).into(),
            CannotRun::NotDownloaded => {
                EngineError::NotReady(ProviderError::NotInstalled(model)).into()
            }
            CannotRun::Unavailable => Self::Other(format!("{model} cannot run here now")),
        }
    }

    pub fn code(&self) -> Code {
        match self {
            Self::InUse(_) => Code::InUse,
            Self::Consent(_) | Self::SendRefused(_) => Code::Consent,
            Self::NotFound(_) => Code::NotFound,
            Self::KeptHere(_) => Code::KeptHere,
            Self::Usage(_) => Code::Usage,
            Self::Interrupted(_) => Code::Interrupted,
            Self::Reading { code, .. } => *code,
            Self::Engine(e) => engine_code(e),
            Self::Other(_) => Code::Error,
        }
    }
}

/// The engine's refusals that a script tells apart; a workflow step's, by what refused it.
fn engine_code(error: &EngineError) -> Code {
    match error {
        EngineError::KeptHere { .. } => Code::KeptHere,
        // The engine's own refusal, when a command did not ask before it: the same code.
        EngineError::Consent { .. } => Code::Consent,
        EngineError::MonthCeiling => Code::Paused,
        EngineError::Step { source, .. } => engine_code(source),
        // A quick decision sorted by a question it lacks, or at thresholds that cannot be.
        EngineError::Sort(
            kalamu_core::decision::SortError::NoSuchQuestion(_)
            | kalamu_core::decision::SortError::NoSuchOption { .. },
        ) => Code::NotFound,
        EngineError::Sort(_)
        | EngineError::ChosenPages { .. }
        | EngineError::ReadWhole(_)
        | EngineError::Reference(_) => Code::Usage,
        _ => Code::Error,
    }
}

impl From<EngineError> for CliError {
    fn from(error: EngineError) -> Self {
        match error {
            // The app names its *Use this text*: here it is an option.
            EngineError::CitedNeedsText(file) => Self::Usage(format!(
                "{file} is not a text, and this prompt quotes what it reads: read it into text \
                 first, then run this prompt on that job's text with --text-of"
            )),
            error => Self::Engine(error),
        }
    }
}

impl From<kalamu_core::StoreError> for CliError {
    fn from(error: kalamu_core::StoreError) -> Self {
        Self::Engine(error.into())
    }
}
