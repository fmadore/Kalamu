//! `kalamu-cli`: Kalamu without its window, for power users who script around it (#345). A
//! second shell beside the app, wired as the app is (`src-tauri/src/headless`, compiled into
//! both), on the same data folder and job database by default: jobs made here appear in the app
//! and the other way round. Everything goes through the engine, so a project kept on this
//! computer, consent to send, the spending ceilings and resuming hold here as in the app
//! ([decision](../../../docs/decisions/2026-12-12-a-command-line-beside-the-app.md)).
//!
//! Not shipped in the installers yet: built and tested on every system CI builds.

// The app's own launch code that needs no window, shared rather than copied.
#[path = "../../../src-tauri/src/headless/mod.rs"]
mod headless;

mod about;
mod catalog;
mod choose;
mod commands;
mod compare;
mod copies;
mod decide;
mod diagnostics;
mod exit;
mod jobs;
mod keys;
mod library;
mod offline;
mod ollama;
mod output;
mod pipelines;
mod projects;
mod prompts;
mod questions;
mod sample;
mod servers;
mod settings;
mod shell;
mod spending;
mod starts;
mod storage;
#[cfg(test)]
mod tests;
mod units;
mod workflows;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

use crate::exit::{CliError, Code};
use crate::output::Out;
use crate::shell::{Choices, Shell};

/// Kalamu's command line: make pipelines and prompts, run a pipeline or a workflow on files, list
/// jobs, export results.
///
/// It uses the app's data folder and job database, and refuses to start while Kalamu (or another
/// kalamu-cli) is using them. Keys come from KALAMU_<PROVIDER>_API_KEY, then the system keychain
/// where Kalamu's Settings saved them.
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
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run a saved pipeline on files, folders, a finished job's text, a project's documents or
    /// a library's volume, and follow the job until it ends; or, with --dry-run, only say what
    /// it would cost.
    Run(Box<commands::RunArgs>),
    /// Go on with a paused or interrupted job where it stopped.
    Resume(commands::ResumeArgs),
    /// Put a job's failed pieces back and follow it until it ends.
    Retry(commands::ResumeArgs),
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
    /// Keep, set aside or leave to check a finished quick decision's files at two thresholds of
    /// one question, and give the project's documents Keep or Set aside; or, with --dry-run,
    /// only count them, with --list, print one group's files.
    Decide(Box<decide::DecideArgs>),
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
        /// txt, markdown, docx, json, srt, vtt, csv, xlsx, searchable-pdf, alto or page-xml.
        format: String,
        /// The folder to write into; the current folder by default.
        #[arg(long, value_name = "FOLDER", default_value = ".")]
        to: PathBuf,
        /// Only this file of the job, by its name as `status` lists it.
        #[arg(long, value_name = "FILE")]
        source: Option<String>,
    },
    /// List the models Kalamu offers, your servers' among them, with their reasoning levels.
    Models {
        /// Only those for this task (text_extraction, audio_transcription, analysis…); the
        /// level a job of it starts at is starred.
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
    /// What a library's IIIF manifest address holds: a volume's pages and description, or a
    /// collection's volumes. Nothing is fetched; `run --library` fetches and reads it.
    Library(library::LibraryArgs),
}

/// The stack the command line runs on. The system's own for a program's first thread (1 MB on
/// Windows) is too small for reading the arguments of this many subcommands and for the future
/// that holds each of them: `kalamu-cli --version` ended there with a stack overflow.
const STACK: usize = 16 * 1024 * 1024;

fn main() -> ExitCode {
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
    // `info`) says more, as the app's log does. What a command must say it says itself.
    let filter =
        tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "error".into());
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .try_init();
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
    let out = Out { json: cli.json };
    match dispatch(cli, out).await {
        Ok(code) => ExitCode::from(code.number()),
        Err(e) => {
            let code = e.code().number();
            out.error(&e, code);
            ExitCode::from(code)
        }
    }
}

async fn dispatch(cli: Cli, out: Out) -> Result<Code, CliError> {
    let keychain = !cli.no_keychain;
    let mut shell = Shell::open(&Choices {
        data_dir: cli.data_dir,
        keychain: !cli.no_keychain,
    })?;
    match cli.command {
        Command::Run(args) => commands::run(&shell, (*args).asked()?, out).await,
        Command::Resume(args) => commands::resume(&shell, args.asked()?, out).await,
        Command::Retry(args) => commands::retry(&shell, args.asked()?, out).await,
        Command::Rename { job, name } => jobs::rename(&shell, &job, &name, out),
        Command::Delete(args) => jobs::delete(&shell, args, out).await,
        Command::Text(args) => jobs::text(&shell, args, out),
        Command::Decide(asked) => decide::decide(&shell, *asked, out),
        Command::Jobs => jobs::jobs(&shell, out),
        Command::Status { job } => jobs::status(&shell, &job, out),
        Command::Export {
            job,
            format,
            to,
            source,
        } => jobs::export(&shell, &job, &format, &to, source.as_deref(), out),
        Command::Models { task, refresh } => {
            if refresh {
                catalog::refresh(&shell, kalamu_catalog::UPDATE_URL, out).await?;
            }
            commands::models(&shell, task.as_deref(), out)
        }
        Command::Pipelines { action } => pipelines::dispatch(&mut shell, action, out),
        Command::Prompts { action, task } => {
            prompts::dispatch(&shell, action, task.as_deref(), out)
        }
        Command::Questions { action } => questions::dispatch(&shell, action, out),
        Command::Workflows { action } => workflows::dispatch(&shell, action, out),
        Command::Runs(asked) => workflows::runs::dispatch(&shell, asked, out).await,
        Command::Projects(asked) => projects::dispatch(&shell, asked, out),
        Command::Settings { action } => settings::dispatch(&mut shell, action, out),
        Command::Spending { action, year } => spending::dispatch(&shell, action, year, out),
        Command::Keys { action } => {
            let system = keys::SystemKeychain;
            let env = |name: &str| std::env::var(name).ok();
            let read = keys::CliKeys::new(keychain);
            let places = keys::KeyPlaces {
                keychain: keychain.then_some(&system as &dyn keys::Keychain),
                env: &env,
                keys: &read,
            };
            keys::dispatch(&shell, action, &places, &keys::read_typed, out).await
        }
        Command::Storage { action } => storage::dispatch(&shell, action, out),
        Command::Diagnostics { action } => {
            diagnostics::dispatch(&shell, action, &diagnostics::app_logs(&shell), out)
        }
        Command::Copies { action } => copies::dispatch(&shell, action, out),
        Command::About => about::about(&shell, &diagnostics::app_logs(&shell), out),
        Command::Servers { action } => servers::wired(&mut shell, action, keychain, out).await,
        Command::Offline { action } => offline::dispatch(&shell, action, out).await,
        Command::Ollama { action, server } => {
            ollama::wired(&shell, action, server.as_deref(), out).await
        }
        Command::Compare(asked) => compare::dispatch(&shell, asked, out).await,
        Command::Sample(asked) => sample::dispatch(&shell, asked, out).await,
        Command::Interview(asked) => starts::interview_of_job(&shell, *asked, out).await,
        Command::Profiles { action } => projects::profiles::dispatch(&shell, action, out),
        Command::Qda(asked) => projects::qda::job(&shell, asked, out),
        Command::Units(asked) => units::dispatch(&shell, asked, out),
        Command::Library(asked) => library::read(&shell, &library::client(), asked, out).await,
    }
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
