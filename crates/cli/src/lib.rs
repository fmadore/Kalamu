//! `kalamu-cli`: Kalamu without its window, for power users who script around it (#345). A
//! second shell beside the app, wired as the app is (`kalamu-shell`, which both depend on), on the same data folder and job database by default: jobs made here appear in the app
//! and the other way round. When the desktop app is open on the same data folder, `kalamu-cli`
//! hands its command to the running app over the local loopback channel ([`ipc`]) so both share
//! one live engine; when the app is closed, `kalamu-cli` runs standalone as before. Everything
//! goes through the engine, so a project kept on this computer, consent to send, the spending
//! ceilings and resuming hold here as in the app
//! ([decision](../../../docs/decisions/2026-12-12-a-command-line-beside-the-app.md)).

mod about;
mod bibliographies;
mod calibrate;
mod catalog;
mod choose;
mod commands;
mod compare;
mod copies;
mod decide;
mod diagnostics;
mod exit;
mod handshake;
mod host;
pub mod ipc;
mod jobs;
mod keys;
mod library;
mod listed;
mod ocr;
mod offline;
mod ollama;
mod output;
mod pipelines;
mod projects;
mod prompts;
mod questions;
mod register_checks;
mod sample;
mod servers;
mod session;
mod settings;
mod shell;
mod spending;
mod starts;
mod storage;
#[cfg(test)]
mod tests;
mod transcripts;
mod translations;
mod units;
mod warnings;
mod watch;
mod workflows;

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};

use crate::exit::{CliError, Code};
use crate::output::Out;
use crate::shell::{Choices, OpenedShell, Shell};

/// Kalamu's command line: make pipelines and prompts, run a pipeline or a workflow on files, list
/// jobs, export results.
///
/// It uses the app's data folder and job database. When Kalamu is open on the same data folder,
/// commands are handed to the running app over a local loopback channel so jobs appear live in
/// the window; when Kalamu is closed, `kalamu-cli` runs standalone. Keys come from
/// KALAMU_<PROVIDER>_API_KEY, then the system keychain where Kalamu's Settings saved them.
#[derive(Parser)]
#[command(name = "kalamu-cli", version, about)]
struct Cli {
    /// Use this data folder instead of the app's.
    #[arg(long, global = true, value_name = "FOLDER")]
    data_dir: Option<PathBuf>,
    /// One JSON object a line, for scripts.
    #[arg(long, global = true)]
    json: bool,
    /// Read keys from the environment only, never from the system keychain.
    #[arg(long, global = true)]
    no_keychain: bool,
    /// With --json: the words for a person in each line too, and the notes between (what
    /// `watch` asks of the readings it starts).
    #[arg(long, global = true, hide = true, requires = "json")]
    said: bool,
    #[command(subcommand)]
    command: Command,
}

impl Cli {
    fn out(&self) -> Out {
        Out {
            json: self.json,
            said: self.said,
        }
    }
}

#[derive(Subcommand)]
enum Command {
    /// Run a saved pipeline on files, folders, a finished job's text, a project's documents or
    /// a library's volume, and follow the job until it ends; or, with --dry-run, only say what
    /// it would cost.
    Run(Box<commands::RunArgs>),
    /// Watch a folder, and read each new file that lands in it with a saved pipeline, until
    /// Ctrl+C: for scans or recordings read as they are made.
    Watch(watch::WatchArgs),
    /// Go on with a paused or interrupted job where it stopped.
    Resume(commands::ResumeArgs),
    /// Put a job's failed pieces back and follow it until it ends.
    Retry(commands::ResumeArgs),
    /// Pause a job the open app runs: the pages in progress finish first, and are kept. Asked
    /// again while they do, stop them at once. A job followed in a terminal pauses with Ctrl+C.
    Pause {
        /// The job, by its id or its first characters as `jobs` lists them.
        job: String,
    },
    /// Cancel a job the open app runs: the pages already sent finish first, and are paid for.
    Cancel {
        /// The job, by its id or its first characters as `jobs` lists them.
        job: String,
    },
    /// Give a job another name; the files it wrote keep theirs.
    Rename {
        /// The job, by its id or its first characters as `jobs` lists them.
        job: String,
        /// Its new name.
        name: String,
    },
    /// Delete jobs and their results from Kalamu; the files they wrote stay on the disk.
    Delete(jobs::DeleteArgs),
    /// Write a job's text on the standard output, corrections included: what its .txt files
    /// hold. For a quick decision, each file's answers, as `run` said them when it ended.
    Text(jobs::TextArgs),
    /// Keep, set aside or leave to check a finished quick decision's files, at two thresholds of
    /// one question or of several, and give the project's documents Keep or Set aside; or, with
    /// --dry-run, only count them, with --list, print one group's files.
    Decide(Box<decide::DecideArgs>),
    /// Check a quick decision's thresholds on a sample of its files decided by hand: which files
    /// to decide, how many each threshold gets right, and the two that leave the fewest to check.
    Calibrate(Box<calibrate::CalibrateArgs>),
    /// List the jobs, newest first.
    Jobs,
    /// Say where one job stands.
    Status {
        /// The job, by its id or its first characters as `jobs` lists them.
        job: String,
    },
    /// Write a job's results in one format, from what is stored: nothing is sent.
    Export {
        /// The job, by its id or its first characters as `jobs` lists them.
        job: String,
        /// txt, markdown, docx, json, srt, vtt, csv, xlsx, searchable-pdf, alto, page-xml or tei;
        /// for a bibliography, bibtex, ris or csl-json too.
        format: String,
        /// The folder to write into; the current folder by default.
        #[arg(long, value_name = "FOLDER", default_value = ".")]
        to: PathBuf,
        /// Only this file of the job, by its name as `status` lists it.
        #[arg(long, value_name = "FILE")]
        source: Option<String>,
        /// Replace files of the same names already in the folder.
        #[arg(long)]
        replace: bool,
    },
    /// List the models Kalamu offers, your servers' among them, with their reasoning levels, or
    /// the resolutions a decision model reads pages at.
    Models {
        /// Only those for this task (text_extraction, audio_transcription, analysis,
        /// quick_decision…); the level a job of it starts at is starred.
        #[arg(long)]
        task: Option<String>,
        /// Check Kalamu's repository for an updated model list first, and keep it when newer.
        #[arg(long)]
        refresh: bool,
    },
    /// List the saved pipelines, or show, make, delete, export or import one.
    Pipelines {
        #[command(subcommand)]
        action: Option<pipelines::PipelinesAction>,
    },
    /// List the prompts, show one, make your own from a file, edit, copy, delete, export or
    /// import them.
    Prompts {
        #[command(subcommand)]
        action: Option<prompts::PromptsAction>,
        /// Only those for this task.
        #[arg(long)]
        task: Option<String>,
    },
    /// List the saved question sets for a quick decision, or show, make, edit question by
    /// question, rename, copy, delete, export or import one.
    Questions {
        #[command(subcommand)]
        action: Option<questions::QuestionsAction>,
    },
    /// List the saved workflows, or show, save from a file, copy, delete, export or import one.
    Workflows {
        #[command(subcommand)]
        action: Option<workflows::WorkflowsAction>,
    },
    /// Workflow runs: start one on files and follow it, list them, show one, approve a step
    /// that waits, resume, cancel or delete one.
    Runs(workflows::runs::RunsArgs),
    /// List the projects, or show, make, change or delete one; its documents, collections,
    /// tags, memos, ties to jobs, project file and exports.
    Projects(projects::ProjectsArgs),
    /// List the settings, the app's, or change one.
    Settings {
        #[command(subcommand)]
        action: Option<settings::SettingsAction>,
    },
    /// What your work cost, by month, provider, model and project; or the ledger exported.
    Spending {
        #[command(subcommand)]
        action: Option<spending::SpendingAction>,
        /// Only this year.
        #[arg(long)]
        year: Option<i32>,
    },
    /// Which providers have a key, and where it comes from; or save, test or remove one.
    Keys {
        #[command(subcommand)]
        action: Option<keys::KeysAction>,
    },
    /// What the data folder takes, part by part; or unused answers and listening copies cleared.
    Storage {
        #[command(subcommand)]
        action: Option<storage::StorageAction>,
    },
    /// What a diagnostics file for a bug report holds; or the file saved.
    Diagnostics {
        #[command(subcommand)]
        action: Option<diagnostics::DiagnosticsAction>,
    },
    /// The job database's safety copies and their second place; or a copy brought in.
    Copies {
        #[command(subcommand)]
        action: Option<copies::CopiesAction>,
    },
    /// This version, its folders, and a newer release when the model list names one.
    About,
    /// Your own servers (Ollama, or any OpenAI-style server): listed, or one found, its models
    /// tried and saved, or removed.
    Servers {
        #[command(subcommand)]
        action: Option<servers::ServersAction>,
    },
    /// The offline engines' models: listed, or one downloaded or removed.
    Offline {
        #[command(subcommand)]
        action: Option<offline::OfflineAction>,
    },
    /// Ollama on this computer and the models Kalamu suggests for it; or one downloaded by it.
    Ollama {
        #[command(subcommand)]
        action: Option<ollama::OllamaAction>,
        /// A server of yours instead, by its name (any case) or id: one whose address is on
        /// this computer, such as an SSH tunnel's end.
        #[arg(long, global = true, value_name = "SERVER")]
        server: Option<String>,
    },
    /// A finished job compared with another model; its scores, agreement and differences.
    Compare(compare::CompareArgs),
    /// After a sample: the rest of its pages, or another model on them; or a project's review
    /// pages drawn at random.
    Sample(sample::SampleArgs),
    /// Analyse a finished job's interview transcript for its themes and quotations, with your
    /// research question, as the app's *Analyse this interview* does.
    Interview(Box<starts::InterviewArgs>),
    /// Export profiles: the columns of a project's descriptions export, listed, shown, made,
    /// saved from a file, checked, copied, deleted, shared or imported.
    Profiles {
        #[command(subcommand)]
        action: Option<projects::profiles::ProfilesAction>,
    },
    /// Write an analysis that quotes the text as a project for QDA software (NVivo, MAXQDA,
    /// ATLAS.ti): a REFI-QDA .qdpx file.
    Qda(projects::qda::QdaArgs),
    /// A table of contents' items: listed, made from its entries, changed one by one, or
    /// exported as PDFs with their list.
    Units(units::UnitsArgs),
    /// The works a job's publications cite: listed with what there is to check, corrected,
    /// left out, joined or split, or written as one BibTeX, RIS or CSL JSON file.
    References(Box<bibliographies::ReferencesArgs>),
    /// Where a job's translations are worth reading against their originals (a paragraph that
    /// nothing seems to translate, a number or a term of the glossary that is not there): listed,
    /// said to be right, or written as a report. Nothing is sent.
    Translation(translations::TranslationArgs),
    /// Subtitle files (.srt, .vtt) as timed transcripts: looked at, imported as a finished job,
    /// or one paired with the recording it was made of. No model is asked, and nothing is sent.
    Transcripts(transcripts::TranscriptsArgs),
    /// PAGE XML and ALTO XML files as placed extractions: checked offline, imported as a finished
    /// job, or paired with scans or a PDF. No model is asked, and nothing is sent.
    Ocr(ocr::OcrArgs),
    /// What a library's IIIF manifest address holds: a volume's pages and description, or a
    /// collection's volumes. Nothing is fetched; `run --library` fetches and reads it.
    Library(library::LibraryArgs),
    /// Pre-export consistency checks on register rows and extracted tables: manage named check
    /// sets, preview field mappings, run locally, record acknowledgements/deferrals, and export
    /// exceptions. Nothing is sent.
    Checks(register_checks::ChecksArgs),
}

/// The stack the command line runs on. The system's own for a program's first thread (1 MB on
/// Windows) is too small for reading the arguments of this many subcommands and for the future
/// that holds each of them: `kalamu-cli --version` ended there with a stack overflow.
const STACK: usize = 16 * 1024 * 1024;

/// Entry point of the `kalamu-cli` binary.
pub fn main_entry() -> ExitCode {
    let ran = std::thread::Builder::new()
        .name("kalamu-cli".into())
        .stack_size(STACK)
        .spawn(|| {
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .thread_stack_size(STACK)
                .build()?;
            Ok::<_, std::io::Error>(runtime.block_on(Box::pin(run())))
        })
        .map(std::thread::JoinHandle::join);
    match ran {
        Ok(Ok(Ok(code))) => code,
        Ok(Ok(Err(e))) | Err(e) => {
            eprintln!("kalamu-cli could not start: {e}");
            ExitCode::from(Code::Error.number())
        }
        // A panic has already said what it was.
        Ok(Err(_)) => ExitCode::from(Code::Error.number()),
    }
}

async fn run() -> ExitCode {
    // Errors on the standard error, never in the output a script reads; `RUST_LOG=warn` (or
    // `info`) says more, as the app's log does. What a command must say it says itself. lopdf calls
    // an error every oddity of a PDF's fonts, which stops nothing and which nobody can act on.
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| "error,lopdf=off".into());
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .try_init();
    // As the system gives them: a file's name need not be UTF-8 (`name_not_utf8`).
    let raw_args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(e) => {
            // `--help` and `--version` are not errors.
            let code = if e.use_stderr() {
                Code::Usage
            } else {
                Code::Done
            };
            let _ = e.print();
            return ExitCode::from(code.number());
        }
    };
    let out = cli.out();
    match dispatch_local_or_ipc(cli, raw_args, out).await {
        Ok(code) => code,
        Err(e) => {
            let code = e.code().number();
            out.error(&e, code);
            ExitCode::from(code)
        }
    }
}

async fn dispatch_local_or_ipc(
    cli: Cli,
    raw_args: Vec<OsString>,
    out: Out,
) -> Result<ExitCode, CliError> {
    let keychain = !cli.no_keychain;
    let command = match cli.command {
        // Neither the data folder nor the open app is asked for while it waits.
        Command::Watch(asked) if asked.waits() => {
            let mut shared: Vec<OsString> = Vec::new();
            if let Some(folder) = cli.data_dir {
                shared.extend(["--data-dir".into(), folder.into()]);
            }
            if cli.no_keychain {
                shared.push("--no-keychain".into());
            }
            let code = watch::watch(asked, shared, out).await?;
            return Ok(ExitCode::from(code.number()));
        }
        command => command,
    };
    match Shell::open_or_delegate(&Choices {
        data_dir: cli.data_dir,
        keychain,
    })? {
        OpenedShell::Local(mut shell) => {
            let code = dispatch_with_shell(&mut shell, command, keychain, out).await?;
            Ok(ExitCode::from(code.number()))
        }
        OpenedShell::AppRunning(folder) => {
            if let Some(code) = ipc::connect_and_run(&folder, raw_args, cli.no_keychain).await? {
                return Ok(code);
            }
            Err(CliError::InUse(format!(
                "Kalamu is open on {} (it does not expose a local CLI channel): close Kalamu \
                 first, or pass --data-dir to use another folder",
                folder.display()
            )))
        }
    }
}

/// Runs a CLI command inside the open desktop app on behalf of a connected `kalamu-cli` client
/// (#345). Caller must have already entered [`session::scope`].
pub(crate) async fn run_connected(app: &ipc::LiveApp, args: Vec<String>) -> u8 {
    let argv = std::iter::once("kalamu-cli".to_string()).chain(args);
    let cli = match Cli::try_parse_from(argv) {
        Ok(cli) => cli,
        Err(e) => {
            let rendered = e.render().to_string();
            if e.use_stderr() {
                session::write_stderr(&rendered);
                return Code::Usage.number();
            }
            for line in rendered.lines() {
                session::write_stdout_line(line);
            }
            return Code::Done.number();
        }
    };
    let out = cli.out();
    let changed = side_effects(&cli.command);
    let mut shell = match Shell::from_live(app) {
        Ok(shell) => shell,
        Err(e) => {
            let code = e.code().number();
            out.error(&e, code);
            return code;
        }
    };
    let result = dispatch_with_shell(&mut shell, cli.command, !cli.no_keychain, out).await;
    if changed.any() {
        app.host.changed(changed);
    }
    match result {
        Ok(code) => code.number(),
        Err(e) => {
            let code = e.code().number();
            out.error(&e, code);
            code
        }
    }
}

fn side_effects(command: &Command) -> ipc::Changed {
    ipc::Changed {
        catalog: matches!(command, Command::Models { refresh: true, .. }),
        offline: matches!(command, Command::Offline { action: Some(_) }),
        pipelines: matches!(command, Command::Pipelines { action: Some(_) }),
        workflows: matches!(command, Command::Workflows { action: Some(_) }),
        profiles: matches!(command, Command::Profiles { action: Some(_) }),
        questions: matches!(command, Command::Questions { action: Some(_) }),
        register_checks: matches!(command, Command::Checks(asked) if asked.changes_sets()),
        kept: matches!(command, Command::Projects(asked) if asked.changes_kept()),
        jobs: match command {
            Command::Rename { .. } | Command::Delete(_) => true,
            Command::Transcripts(asked) => asked.changes_jobs(),
            Command::Ocr(asked) => asked.changes_jobs(),
            _ => false,
        },
        projects: match command {
            // A project made for new work (`run`, `runs start`) is told as it is made: the
            // command goes on for as long as the work.
            Command::Projects(asked) => asked.changes_list(),
            _ => false,
        },
    }
}

async fn dispatch_with_shell(
    shell: &mut Shell,
    command: Command,
    keychain: bool,
    out: Out,
) -> Result<Code, CliError> {
    match command {
        Command::Run(args) => commands::run(shell, (*args).asked()?, out).await,
        // The watch itself never comes here (`dispatch_local_or_ipc`): only what it asks first.
        Command::Watch(asked) => watch::check(shell, &asked),
        Command::Resume(args) => commands::resume(shell, args.asked()?, out).await,
        Command::Retry(args) => commands::retry(shell, args.asked()?, out).await,
        Command::Pause { job } => jobs::pause(shell, &job, out),
        Command::Cancel { job } => jobs::cancel(shell, &job, out),
        Command::Rename { job, name } => jobs::rename(shell, &job, &name, out),
        Command::Delete(args) => jobs::delete(shell, args, out).await,
        Command::Text(args) => jobs::text(shell, args, out),
        Command::Decide(asked) => decide::decide(shell, *asked, out),
        Command::Calibrate(asked) => calibrate::calibrate(shell, *asked, out),
        Command::Jobs => jobs::jobs(shell, out),
        Command::Status { job } => jobs::status(shell, &job, out),
        Command::Export {
            job,
            format,
            to,
            source,
            replace,
        } => jobs::export(
            shell,
            &job,
            &format,
            &jobs::ExportTo {
                folder: to,
                replace,
            },
            source.as_deref(),
            out,
        ),
        Command::Models { task, refresh } => {
            if refresh {
                catalog::refresh(shell, kalamu_catalog::UPDATE_URL, out).await?;
            }
            commands::models(shell, task.as_deref(), out)
        }
        Command::Pipelines { action } => pipelines::dispatch(shell, action, out),
        Command::Prompts { action, task } => prompts::dispatch(shell, action, task.as_deref(), out),
        Command::Questions { action } => questions::dispatch(shell, action, out),
        Command::Workflows { action } => workflows::dispatch(shell, action, out),
        Command::Runs(asked) => workflows::runs::dispatch(shell, asked, out).await,
        Command::Projects(asked) => projects::dispatch(shell, asked, out),
        Command::Settings { action } => settings::dispatch(shell, action, out),
        Command::Spending { action, year } => spending::dispatch(shell, action, year, out),
        Command::Keys { action } => {
            let held = shell.key_places(keychain);
            let env = held.env();
            keys::dispatch(shell, action, &held.places(&env), &keys::read_typed, out).await
        }
        Command::Storage { action } => storage::dispatch(shell, action, out),
        Command::Diagnostics { action } => {
            diagnostics::dispatch(shell, action, &diagnostics::app_logs(shell), out)
        }
        Command::Copies { action } => copies::dispatch(shell, action, out),
        Command::About => about::about(shell, &diagnostics::app_logs(shell), out),
        Command::Servers { action } => servers::wired(shell, action, keychain, out).await,
        Command::Offline { action } => offline::dispatch(shell, action, out).await,
        Command::Ollama { action, server } => {
            ollama::wired(shell, action, server.as_deref(), out).await
        }
        Command::Compare(asked) => compare::dispatch(shell, asked, out).await,
        Command::Sample(asked) => sample::dispatch(shell, asked, out).await,
        Command::Interview(asked) => starts::interview_of_job(shell, *asked, out).await,
        Command::Profiles { action } => projects::profiles::dispatch(shell, action, out),
        Command::Qda(asked) => projects::qda::job(shell, asked, out),
        Command::Units(asked) => units::dispatch(shell, asked, out),
        Command::References(asked) => bibliographies::dispatch(shell, *asked, out),
        Command::Translation(asked) => translations::dispatch(shell, asked, out),
        Command::Transcripts(asked) => transcripts::dispatch(shell, asked, out),
        Command::Ocr(asked) => ocr::dispatch(shell, asked, out),
        Command::Library(asked) => library::read(shell, &library::client(), asked, out).await,
        Command::Checks(asked) => register_checks::dispatch(shell, asked, out),
    }
}

/// A path given at the terminal as Kalamu keeps one: absolute, and text ([`name_not_utf8`]).
pub(crate) fn kept_path(path: &Path) -> Result<String, CliError> {
    let path = session::resolve(path);
    match path.to_str() {
        Some(text) => Ok(text.to_string()),
        None => Err(CliError::Usage(name_not_utf8(&path.display().to_string()))),
    }
}

/// Refuses to write over a file already there without `--replace`, as the app's save dialog asks
/// first.
pub(crate) fn not_over(file: &Path, replace: bool) -> Result<(), CliError> {
    if replace || !file.exists() {
        return Ok(());
    }
    Err(CliError::Usage(format!(
        "{} is already there: add --replace to replace it",
        file.display()
    )))
}

/// Why a file or a folder whose name is not UTF-8 cannot be used: Linux keeps names as bytes,
/// and one written by an old system, or taken out of an old archive, may hold others, while
/// Kalamu keeps every path as text. `name` is the name as well as it can be shown.
pub(crate) fn name_not_utf8(name: &str) -> String {
    format!(
        "“{name}”: this name is not written in UTF-8, the encoding Kalamu keeps names in: rename \
         it first"
    )
}

/// A ceiling above nothing, as Start takes it.
fn checked_ceiling(ceiling: Option<f64>) -> Result<Option<f64>, CliError> {
    match ceiling {
        Some(c) if !(c.is_finite() && c > 0.0) => Err(CliError::Usage(
            "a ceiling is an amount above zero, in US dollars".into(),
        )),
        other => Ok(other),
    }
}
